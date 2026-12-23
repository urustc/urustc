//! The semantic view's writeback of deferred borrows (PA20): the
//! preorder writeback walk interns each deferred borrow as it leaves the
//! borrow's node (a join's borrows at the join), and a lexical pick's
//! types as it leaves the pick's receiver (`loop110/prefix_r1`,
//! `region-obligation-pending`).

use super::body::{Body, PFact};
use super::infer::T;
use super::ty::{Region, TyId, TyKind};
use super::{RegionRecord, TResult};
use crate::names::{FxMap, NONE};
use crate::syntax::{Kind, NodeId};

/// A coercion whose types the semantic view interns as the body ends:
/// the record whose actual is a lazy expression borrow, and that borrow;
/// a reborrow's same-shape record and fact (by index), the actual
/// referent under the expected region, and the borrow.
pub(super) struct DeferredBorrow {
    pub(super) lazy: Option<(usize, T)>,
    /// The coercion record of a local's initializer, whose actual and
    /// expected types are patched in as the borrow interns.
    pub(super) late: Option<usize>,
    pub(super) record: usize,
    pub(super) fact: usize,
    pub(super) under: Option<(Region, T)>,
    pub(super) borrow: Option<(bool, Region, T)>,
    /// The reborrow's two records whose inferred target is interned here.
    pub(super) target: Option<(usize, T)>,
    /// A local's type the `late` record expects, interned just before
    /// its initializer's borrow.
    pub(super) open: Option<T>,
    /// A coercion into a raw pointer ([`Body::pointer_coercion`]), whose
    /// reborrow's record is `record`.
    pub(super) pointer: Option<PointerBorrow>,
}

/// A coercion into a raw pointer at `node`, whose types the semantic view
/// interns as writeback leaves the node: the source's type, an unsizing
/// coercion's source pointee under the target pointer, then a mutable
/// reference's reborrow; `record` is the `pointer` record relating the
/// source pointee's pointer to the target pointer type.
#[derive(Clone, Copy)]
pub(super) struct PointerBorrow {
    pub(super) node: u32,
    pub(super) from: T,
    pub(super) unsized_source: Option<T>,
    pub(super) reborrow: Option<T>,
    pub(super) record: Option<(u32, T)>,
}

/// The open nodes of the semantic view's preorder writeback walk, with
/// what each one's exit interns.
#[derive(Default)]
pub(super) struct ExitWalk {
    /// The open nodes, outermost first, with their spans.
    stack: Vec<(u32, u32, u32)>,
    /// The deferred borrows not yet interned, by index.
    pending: Vec<Option<DeferredBorrow>>,
    /// The deferred borrows each node's exit interns.
    at_exit: FxMap<u32, Vec<usize>>,
    /// The lexical pick each receiver's exit interns.
    pick_after: FxMap<u32, u32>,
    /// The lexical picks the walk interned.
    picked: FxMap<u32, ()>,
    /// The inherent pick each receiver's exit interns, with its callee
    /// and autoref borrow.
    inherent_after: FxMap<u32, (u32, T, Option<T>)>,
    /// The instantiated signature of each such pick, by call.
    signatures: FxMap<u32, Option<T>>,
    /// The inline constants whose exit interns their holder's instance,
    /// with their result and their node's type, written there.
    inline_after: FxMap<u32, (T, Option<T>)>,
    /// The closures whose exit lists their types: id and type.
    closure_after: FxMap<u32, (u32, TyId)>,
}

impl Body<'_, '_> {
    /// Resolves the body's node types as it ends (moved from
    /// [`Body::finish`]); the semantic view's in preorder (`nested-drop-
    /// zero`: an outer struct expression's type before its fields'), a
    /// call's instantiated signature after its callee's item. A call whose
    /// result names a late-bound region of its item resolves after both
    /// (PA21 `composite-copy`; probes `/tmp/l130/B/probes/k*`: `f(&v)` for
    /// `fn f<T>(x: &T) -> &T` interns `f::<u8>`'s item and signature
    /// before the call's `&'1 u8`; `fn f<T>(x: T) -> (T, u16)` does not
    /// wait). Returns the lazy nodes, interned with the deferred
    /// coercions.
    pub(super) fn write_nodes(&mut self, root_error: &super::TypeError) -> TResult<Vec<usize>> {
        self.nodes.sort_by_key(|&(node, _)| node);
        let order: Vec<usize> = match self.cx.semantics {
            true => {
                let ast = self.ast;
                // Keys computed once; nodes are distinct.
                let mut keys: Vec<(u32, std::cmp::Reverse<u32>, std::cmp::Reverse<u32>, usize)> =
                    self.nodes
                        .iter()
                        .enumerate()
                        .map(|(at, &(node, _))| {
                            let span = ast.node(NodeId::from_index(node)).span;
                            (
                                span.lo,
                                std::cmp::Reverse(span.hi),
                                std::cmp::Reverse(node),
                                at,
                            )
                        })
                        .collect();
                keys.sort_unstable();
                keys.into_iter().map(|k| k.3).collect()
            }
            false => (0..self.nodes.len()).collect(),
        };
        self.open_keys();
        self.intern_chosen();
        if !self.sem.lexical_picks.is_empty() {
            self.first_picks()?;
        }
        let mut lazy_nodes: Vec<usize> = Vec::new();
        // The late calls waiting for their callee, with their callee.
        let mut waiting: Vec<(u32, usize)> = Vec::new();
        self.order_prefix_checks();
        let mut walk = self.exit_walk();
        let (order, early) = match &walk {
            Some(w) if !w.closure_after.is_empty() => self.closure_bodies_first(order, w),
            _ => (order, 0),
        };
        // The types interned as the walk reaches a node: sorted by node
        // (stable, so in creation order within one), each node's range.
        let mut pending = std::mem::take(&mut self.sem.pattern_opens);
        pending.sort_by_key(|&(node, _)| node);
        let mut opens: FxMap<u32, (u32, u32)> = FxMap::default();
        for (at, &(node, _)) in pending.iter().enumerate() {
            opens.entry(node).or_insert((at as u32, at as u32)).1 = at as u32 + 1;
        }
        // The types view's deferred calls, by receiver ([`super::viewcall`]).
        self.view_calls.sort_by_key(|c| std::cmp::Reverse(c.0));
        self.order_view_operators();
        // A wildcard has no place: a type it met still open follows its
        // initializer's (`let _ = choose(&x, &y);`).
        let mut wildcards: Vec<usize> = Vec::new();
        for (step, at) in order.into_iter().enumerate() {
            let (node, t) = self.nodes[at];
            if !self.view_calls.is_empty() {
                self.flush_view_calls(node, true);
            }
            if let Some(walk) = &mut walk {
                self.exit_enter(walk, node)?;
                // A closure whose signature names no free region is listed
                // as the walk enters it, before its body's types (the
                // reference: `audit143/joins/a19`, `let f: fn(u8) -> u8 =
                // |x| { let t = (x, 1u64); t.0 };` lists the closure before
                // `(u8, u64)`); one that does, as the walk leaves it.
                if let Some(&(id, ty)) = walk.closure_after.get(&node) {
                    if self.closure_listed_on_entry(id) {
                        walk.closure_after.remove(&node);
                        self.closure_exit(id, ty);
                    } else if self.sem.called_closures.contains_key(&id) {
                        self.closure_enter(id);
                    }
                }
                // An inline constant's holder writes its type as the walk
                // leaves it, after its body's ([`Body::inline_instance`]).
                if let Some(entry) = walk.inline_after.get_mut(&node) {
                    entry.1 = Some(t);
                    if !opens.is_empty()
                        && let Some((from, to)) = opens.remove(&node)
                    {
                        for at in from..to {
                            let _ = self.resolve(pending[at as usize].1);
                        }
                    }
                    continue;
                }
            }
            if !opens.is_empty()
                && let Some((from, to)) = opens.remove(&node)
            {
                for at in from..to {
                    let _ = self.resolve(pending[at as usize].1);
                }
            }
            if step >= early
                && (!self.sem.prefix_checks.is_empty() || !self.sem.equality_tails.is_empty())
            {
                self.prefix_checks_before(node);
            }
            if self.is_lazy(t) || self.sem.deferred_joins.contains_key(&t) {
                lazy_nodes.push(at);
                continue;
            }
            if self.cx.semantics
                && matches!(self.ast.node(NodeId::from_index(node)).kind, Kind::Wildcard)
                && self.met_open(t)
            {
                wildcards.push(at);
                continue;
            }
            if !self.sem.late_calls.is_empty()
                && let Some(head) = self.late_call(node)
            {
                waiting.push((head, at));
                continue;
            }
            if !self.sem.extra_subjects.is_empty() && self.sem.extra_subjects.contains_key(&node) {
                self.item_subjects(node, t);
            }
            if !self.sem.proofs.callable_tails.is_empty() {
                self.callable_tail(node, t);
            }
            self.write_node(node, t, root_error)?;
            if self.cx.patterns_view
                && let Some(ty) = t.as_canon()
            {
                self.cx.out.types.reveal(ty);
            }
            if !self.view_operators.is_empty() {
                self.list_view_operators(node);
            }
            // A call's instantiated signature follows its callee's item.
            if let Some(&sig) = self.sem.call_sigs.get(&node) {
                if let Some(&callee) = self.sem.site.results.get(&node) {
                    self.site_result(callee);
                }
                let _ = self.resolve(sig);
            }
            if !self.sem.proofs.callable_heads.is_empty() {
                self.callable_head(node);
            }
            while let Some(k) = waiting.iter().position(|&(head, _)| head == node) {
                let (_, call) = waiting.remove(k);
                let (call, t) = self.nodes[call];
                self.write_node(call, t, root_error)?;
            }
        }
        for (_, call) in waiting {
            let (call, t) = self.nodes[call];
            self.write_node(call, t, root_error)?;
        }
        self.flush_view_calls(NONE, true);
        if let Some(walk) = walk {
            self.exit_rest(walk)?;
        }
        for at in wildcards {
            let (node, t) = self.nodes[at];
            self.write_node(node, t, root_error)?;
        }
        for (node, t) in std::mem::take(&mut self.sem.inline_unwritten) {
            self.write_node(node, t, root_error)?;
        }
        Ok(lazy_nodes)
    }

    /// Lists the eager argument types where the reference interned them
    /// ([`super::semantic::Pending::eager_args`]), once the body's types
    /// are interned.
    pub(super) fn list_eager_args(&mut self) {
        for (at, t) in std::mem::take(&mut self.sem.eager_args) {
            if let Some(ty) = self.resolve(t) {
                self.cx.out.types.list_earlier(at, ty);
            }
        }
    }

    /// The callee of late call `node` ([`Pending::late_calls`](super::
    /// semantic::Pending)), or of the one statement `node` evaluates.
    fn late_call(&self, node: u32) -> Option<u32> {
        if let Some(&head) = self.sem.late_calls.get(&node) {
            return Some(head);
        }
        match self.ast.node(NodeId::from_index(node)).kind {
            Kind::Statement { expr, .. } => self.sem.late_calls.get(&expr.index()).copied(),
            _ => None,
        }
    }

    /// Interns the subjects naming their binder of the quantified extra
    /// goals of the item use at `node` (of type `t`), in their bound
    /// form, after the item's arguments and signature and before the item
    /// (reference probes `/tmp/l132/D/q/q5.rs`, `q9.rs`: `for<'a> (&'a T,
    /// u16): Copy` interns `(&'^0 u8, u16)` between `f::<u8>`'s signature
    /// and item).
    fn item_subjects(&mut self, node: u32, t: T) {
        if let super::infer::View::FnItem(_, sig, c) = self.view(t) {
            for at in 0..self.inf.child_count(c, &self.cx.out.types) {
                let x = self.inf.child(c, &self.cx.out.types, at);
                let _ = self.resolve(x);
            }
            let _ = self.resolve(sig);
        }
        for s in self
            .sem
            .extra_subjects
            .get(&node)
            .cloned()
            .unwrap_or_default()
        {
            let _ = self.resolve(s);
        }
    }

    /// Resolves node `node`'s type `t` and records it.
    fn write_node(&mut self, node: u32, t: T, root_error: &super::TypeError) -> TResult<()> {
        if self.cx.semantics && !self.cx.out.assoc.declared_fns.is_empty() {
            self.written_item(t);
        }
        let ty = self.resolve(t).ok_or_else(|| root_error.clone())?;
        let node = NodeId::from_index(node);
        if self.cx.semantics {
            self.list_use_equalities(ty);
            self.list_built_storage(node, ty);
        }
        self.cx.set_node_type(self.file, node, ty);
        Ok(())
    }

    /// Interns the picks that come before the walk, those whose `Self`
    /// only literals left open ([`Body::intern_open_picks`]).
    fn first_picks(&mut self) -> TResult<()> {
        let mut picks = std::mem::take(&mut self.sem.lexical_picks);
        let mut open = Vec::new();
        picks.retain(|n| {
            let late = self.sem.deferred_picks.get(n).and_then(|d| d.late.as_ref());
            let first = late.is_some_and(|late| late.open);
            if first {
                open.push(*n);
            }
            !first
        });
        self.sem.lexical_picks = picks;
        self.intern_open_picks(open)
    }

    /// The semantic view's writeback walk, which takes the deferred
    /// borrows; `None` outside it or when nothing is deferred.
    pub(super) fn exit_walk(&mut self) -> Option<ExitWalk> {
        if !self.cx.semantics
            || (self.deferred_borrows.is_empty()
                && self.sem.deferred_picks.is_empty()
                && self.sem.inline_exits.is_empty()
                && self.sem.closure_exits.is_empty()
                && self.sem.closure_late.is_empty())
        {
            return None;
        }
        let mut walk = ExitWalk::default();
        for (node, t) in std::mem::take(&mut self.sem.inline_exits) {
            walk.inline_after.insert(node, (t, None));
        }
        let late = std::mem::take(&mut self.sem.closure_late);
        for (node, id, ty) in std::mem::take(&mut self.sem.closure_exits)
            .into_iter()
            .chain(late)
        {
            walk.closure_after.insert(node, (id, ty));
        }
        let borrows = std::mem::take(&mut self.deferred_borrows);
        for (i, d) in borrows.iter().enumerate() {
            let node = self.borrow_node(i, d);
            walk.at_exit.entry(node).or_default().push(i);
        }
        walk.pending = borrows.into_iter().map(Some).collect();
        for &n in &self.sem.lexical_picks {
            if let Kind::MethodCall(m) = self.ast.node(NodeId::from_index(n)).kind {
                walk.pick_after
                    .insert(self.ast.method(m).receiver.index(), n);
            }
        }
        // An inherent pick's probe steps, adjusted receiver and autoref
        // borrow intern as the walk leaves its receiver too, between the
        // borrows before and after it (reference probes: `let g = &1u16;
        // let f = p.first(); let h = &2i8;` interns `&'static P`, `&'4 P`
        // between `g`'s and `h`'s; `p.first(&1u16)` before its argument's).
        for c in &self.sem.calls {
            let n = c.node.index();
            if c.origin == super::semantic::Origin::Inherent
                && self
                    .sem
                    .deferred_picks
                    .get(&n)
                    .is_some_and(|d| d.late.is_none())
                && let Kind::MethodCall(m) = self.ast.node(c.node).kind
            {
                walk.inherent_after.insert(
                    self.ast.method(m).receiver.index(),
                    (n, c.callee, c.borrowed),
                );
                walk.signatures.insert(n, None);
            }
        }
        if !walk.signatures.is_empty() {
            for &(node, fact) in self.facts.iter() {
                if let PFact::Call { signature } = fact
                    && let Some(slot) = walk.signatures.get_mut(&node)
                {
                    *slot = Some(signature);
                }
            }
        }
        Some(walk)
    }

    /// The semantic view's writeback `order` with the closures the walk
    /// lists on entry ([`Body::closure_listed_on_entry`]), outside other
    /// closures and inline constants, first, each with its body, in
    /// source order; and their count of nodes. The reference writes back
    /// a closure as a body of its own as its holder's writeback begins:
    /// `let t = (1u16, 2u32); let f: fn(u8) -> u8 = |x| x;` lists the
    /// closure before `(u16, u32)`, and `let f: fn(u8) -> u8 = |x| { let
    /// s = (x, 1u64); s.0 };` it before `(u8, u64)`. Its body's prefix
    /// checks keep their place.
    fn closure_bodies_first(&mut self, order: Vec<usize>, walk: &ExitWalk) -> (Vec<usize>, usize) {
        let span = |n: u32| self.ast.node(NodeId::from_index(n)).span;
        // The holders outermost first; one sweep finds the closures no
        // other holder contains.
        let mut holders: Vec<(u32, std::cmp::Reverse<u32>, u32)> = (walk.closure_after.keys())
            .chain(walk.inline_after.keys())
            .map(|&n| (span(n).lo, std::cmp::Reverse(span(n).hi), n))
            .collect();
        holders.sort_unstable();
        let mut open: Vec<u32> = Vec::new();
        let mut firsts: FxMap<u32, ()> = FxMap::default();
        for (_, std::cmp::Reverse(hi), node) in holders {
            while open.last().is_some_and(|&h| h < hi) {
                open.pop();
            }
            if open.is_empty()
                && let Some(&(id, _)) = walk.closure_after.get(&node)
                && self.closure_listed_on_entry(id)
            {
                firsts.insert(node, ());
            }
            open.push(hi);
        }
        if firsts.is_empty() {
            return (order, 0);
        }
        let mut early = Vec::new();
        let mut rest = Vec::with_capacity(order.len());
        let mut within: Option<(u32, u32)> = None;
        for at in order {
            let node = self.nodes[at].0;
            let s = span(node);
            if let Some((lo, hi)) = within
                && lo <= s.lo
                && s.hi <= hi
            {
                early.push(at);
                continue;
            }
            within = None;
            if firsts.contains_key(&node) {
                within = Some((s.lo, s.hi));
                early.push(at);
                continue;
            }
            rest.push(at);
        }
        let count = early.len();
        early.extend(rest);
        (early, count)
    }

    /// Enters `node` (in preorder), first leaving the open nodes that do
    /// not contain it.
    pub(super) fn exit_enter(&mut self, walk: &mut ExitWalk, node: u32) -> TResult<()> {
        let span = self.ast.node(NodeId::from_index(node)).span;
        while let Some(&(n, lo, hi)) = walk.stack.last() {
            if lo <= span.lo && span.hi <= hi {
                break;
            }
            walk.stack.pop();
            self.exit_node(walk, n)?;
        }
        walk.stack.push((node, span.lo, span.hi));
        Ok(())
    }

    /// Interns what leaving node `n` interns.
    fn exit_node(&mut self, walk: &mut ExitWalk, n: u32) -> TResult<()> {
        for i in walk.at_exit.remove(&n).unwrap_or_default() {
            if let Some(d) = walk.pending[i].take() {
                walk.pending[i] = self.intern_actual(d);
            }
        }
        if let Some((t, own)) = walk.inline_after.remove(&n) {
            let before = self.cx.out.types.len() as TyId;
            let mut instance = None;
            if let Some(own) = own {
                match self.resolve(own) {
                    Some(ty) => {
                        self.cx.set_node_type(self.file, NodeId::from_index(n), ty);
                        instance = Some(ty);
                    }
                    None => self.sem.inline_unwritten.push((n, own)),
                }
            }
            if let Some(ty) = self.resolve(t) {
                let fresh = instance.is_some_and(|i| i != ty && i >= before);
                self.inline_instance(NodeId::from_index(n), ty, fresh);
            }
        }
        if let Some((id, ty)) = walk.closure_after.remove(&n) {
            self.closure_exit(id, ty);
        }
        if let Some(pick) = walk.pick_after.remove(&n) {
            walk.picked.insert(pick, ());
            self.intern_lexical_pick(pick)?;
        }
        // Its callee between (`former-pa18-boundary`).
        if let Some((pick, callee, borrowed)) = walk.inherent_after.remove(&n) {
            let _ = self.intern_deferred_pick(pick);
            if let Some(item) = self.resolve(callee) {
                self.list_use_equalities(item);
            }
            // Then its instantiated signature (`anonymous-inputs/
            // inherent-method`: `fn(&'1 S, u8) -> u8` before `&'2 S`).
            if let Some(&Some(sig)) = walk.signatures.get(&pick) {
                let _ = self.resolve(sig);
            }
            if let Some(b) = borrowed {
                let _ = self.resolve(b);
            }
        }
        Ok(())
    }

    /// Leaves the walk's open nodes. The borrows no exit interned stay
    /// deferred, ahead of those deferred during the walk, and the picks
    /// no exit interned stay pending.
    pub(super) fn exit_rest(&mut self, mut walk: ExitWalk) -> TResult<()> {
        while let Some((n, _, _)) = walk.stack.pop() {
            self.exit_node(&mut walk, n)?;
        }
        let rest: Vec<DeferredBorrow> = walk.pending.into_iter().flatten().collect();
        let later = std::mem::replace(&mut self.deferred_borrows, rest);
        self.deferred_borrows.extend(later);
        if !walk.picked.is_empty() {
            self.sem
                .lexical_picks
                .retain(|p| !walk.picked.contains_key(p));
        }
        Ok(())
    }

    /// Interns deferred borrow `at` now, leaving an empty one in its place.
    pub(super) fn flush_borrow(&mut self, at: usize) {
        let empty = DeferredBorrow {
            lazy: None,
            late: None,
            record: 0,
            fact: 0,
            under: None,
            borrow: None,
            target: None,
            open: None,
            pointer: None,
        };
        if let Some(slot) = self.deferred_borrows.get_mut(at) {
            let d = std::mem::replace(slot, empty);
            self.intern_borrow(d);
        }
    }

    /// Interns the deferred reborrows' types into their records and facts.
    pub(super) fn intern_borrows(&mut self) {
        if self.cx.patterns_view {
            self.cx.out.types.reveal_rest();
        }
        for d in std::mem::take(&mut self.deferred_borrows) {
            self.intern_borrow(d);
        }
        for t in std::mem::take(&mut self.sem.literal_borrows) {
            self.cx.out.types.reveal_parts(t);
        }
    }

    /// How many borrows the semantic view deferred so far.
    pub(super) fn deferred_count(&self) -> usize {
        self.deferred_borrows.len()
    }

    /// The node whose writeback exit interns deferred borrow `d`, the
    /// `at`th: a join's, else its coercion's.
    fn borrow_node(&self, at: usize, d: &DeferredBorrow) -> u32 {
        if let Some(p) = &d.pointer {
            return p.node;
        }
        if let Some(&node) = self.sem.join_borrows.get(&at) {
            return node;
        }
        let record = match (d.late, d.lazy) {
            (Some(at), _) => self.regions.get(at),
            (None, Some((at, _))) => self.regions.get(at),
            (None, None) => self.regions.get(d.record),
        };
        match record {
            Some(RegionRecord::Coercion { source, .. }) => source.1,
            _ => NONE,
        }
    }

    /// Interns deferred borrow `d` as the walk leaves its node; one only
    /// literals left open, whose referents name different regions,
    /// interns its source there and the rest once the walk ends
    /// (`selection/tuple-receiver/inferred-key`).
    fn intern_actual(&mut self, mut d: DeferredBorrow) -> Option<DeferredBorrow> {
        if let (Some((_, x)), Some((_, _, referent)), Some((at, t))) = (d.under, d.borrow, d.lazy)
            && referent.as_canon().is_none()
            && self.resolve(x) != self.resolve(referent)
        {
            if let Some(ty) = self.resolve(t)
                && let RegionRecord::Coercion { actual, .. } = &mut self.regions[at]
            {
                *actual = ty;
            }
            d.lazy = None;
            return Some(d);
        }
        self.intern_borrow(d);
        None
    }

    fn intern_borrow(&mut self, d: DeferredBorrow) {
        if let Some(p) = d.pointer {
            self.intern_pointer(d.record, p);
            return;
        }
        {
            if let (Some((_, t)), Some(at)) = (d.lazy, d.late) {
                let open = d.open.and_then(|e| self.resolve(e));
                let ty = self.resolve(t);
                if let (
                    Some(ty),
                    Some(RegionRecord::Coercion {
                        actual, expected, ..
                    }),
                ) = (ty, self.regions.get_mut(at))
                {
                    *actual = ty;
                    if let Some(e) = open {
                        *expected = e;
                    }
                }
                return;
            }
            if let Some((at, t)) = d.lazy
                && let Some(ty) = self.resolve(t)
                && let RegionRecord::Coercion { actual, .. } = &mut self.regions[at]
            {
                *actual = ty;
            }
            if let Some((at, t)) = d.target
                && let Some(ty) = self.resolve(t)
            {
                for record in &mut self.regions[at..at + 2] {
                    if let RegionRecord::Coercion { expected, .. } = record {
                        *expected = ty;
                    }
                }
            }
            let Some((mutable, region, referent)) = d
                .borrow
                .and_then(|(m, r, t)| self.resolve(t).map(|t| (m, r, t)))
            else {
                return;
            };
            if !self.sem.literal_borrows.is_empty()
                && let Some(RegionRecord::Coercion { actual, .. }) =
                    d.record.checked_sub(1).and_then(|at| self.regions.get(at))
            {
                self.cx.out.types.reveal_parts(*actual);
            }
            if let Some((region, x)) = d.under
                && let Some(x) = self.resolve(x)
                && x != referent
            {
                self.cx.out.types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent: x,
                });
            }
            let borrow = self.cx.out.types.intern(TyKind::Reference {
                mutable,
                region,
                referent,
            });
            if let RegionRecord::Coercion { actual, .. } = &mut self.regions[d.record] {
                *actual = borrow;
            }
            if let (_, PFact::Reborrow { borrow: b, .. }) = &mut self.facts[d.fact] {
                *b = borrow;
            }
        }
    }
}
