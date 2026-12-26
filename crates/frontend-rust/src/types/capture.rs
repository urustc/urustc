//! Capture analysis: each closure's captured places, their permissions
//! and the closure's kind, from its typed body.
//!
//! Once the crate's typing ends (its facts sorted), each closure's body
//! is walked as rustc's `ExprUseVisitor` walks it: a place an operand
//! copies is read (a shared borrow), one it moves is consumed (by value),
//! a borrow borrows it shared or mutably, an assignment mutates it, and a
//! wildcard `let` only inspects it (a fake read, no capture). A place is
//! a root binding with field and dereference projections; one rooted at a
//! binding outside the closure is a use of an upvar. Inner closures are
//! analyzed first: their captures are uses in the closure around them.
//!
//! The uses then pass rustc's precision rules
//! (`process_collected_capture_information`): indexing captures the whole
//! array, a shared borrow through a shared reference stops after that
//! reference's deref, the kind follows the strongest use (`FnOnce` for a
//! move, `FnMut` for a mutable or unique borrow), a `move` closure
//! captures by value up to its first dereference, a by-value use of a
//! non-Copy place stops at an aggregate with a destructor, and places
//! merge into their nearest captured ancestor with the strongest mode
//! (rustc's `compute_min_captures`). Captures keep their roots' first-use
//! order and, within a root, their places' order.

use super::closure::{Capture, CaptureMode, Step};
use super::ty::{List, Region, TyId, TyKind, Types};
use super::{AdjustKind, CastKind, Cx, Fact, TResult, TypeError};

/// Shared typed description of a `&mut T` raw-pointer reborrow — either a
/// coercion ([`AdjustKind::RawPointer`]) or a direct cast
/// ([`CastKind::PointerToPointer`]) — exposing the reborrowed operand node,
/// raw pointer target type, and access mode (`Shared` for `*const T`,
/// `Mutable` for `*mut T`). Consumed by both capture analysis and body
/// construction so both phases classify reborrows identically.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RawReborrow {
    pub operand: NodeId,
    pub target: TyId,
    pub mode: CaptureMode,
}

impl RawReborrow {
    pub(crate) fn is_mutable(self) -> bool {
        self.mode == CaptureMode::Mutable
    }
}

fn raw_pointer_mode(types: &Types, target: TyId) -> Option<CaptureMode> {
    match types.kind(target) {
        TyKind::Pointer { mutable, .. } => Some(if mutable {
            CaptureMode::Mutable
        } else {
            CaptureMode::Shared
        }),
        _ => None,
    }
}

/// The raw-pointer coercion reborrow at `node` itself when `node` has type
/// `&mut T` and an [`AdjustKind::RawPointer`] adjustment.
pub(crate) fn raw_reborrow_at<'a>(
    types: &Types,
    ty: impl Fn(NodeId) -> TyId,
    facts: impl Fn(NodeId) -> &'a [(u64, Fact)],
    node: NodeId,
) -> Option<RawReborrow> {
    let node_ty = ty(node);
    if node_ty == NONE || !matches!(types.kind(node_ty), TyKind::Reference { mutable: true, .. }) {
        return None;
    }
    facts(node).iter().find_map(|&(_, f)| match f {
        Fact::Adjust {
            kind: AdjustKind::RawPointer,
            target,
        } => Some(RawReborrow {
            operand: node,
            target,
            mode: raw_pointer_mode(types, target)?,
        }),
        _ => None,
    })
}

/// The raw-pointer coercion reborrow at `node` or through unadjusted
/// `Kind::Group` wrappers.
pub(crate) fn raw_reborrow_under_groups<'a>(
    ast: &Ast,
    types: &Types,
    ty: impl Fn(NodeId) -> TyId,
    facts: impl Fn(NodeId) -> &'a [(u64, Fact)],
    mut node: NodeId,
) -> Option<RawReborrow> {
    loop {
        if let Some(found) = raw_reborrow_at(types, &ty, &facts, node) {
            return Some(found);
        }
        if facts(node)
            .iter()
            .any(|&(_, f)| matches!(f, Fact::Adjust { .. }))
        {
            return None;
        }
        match ast.node(node).kind {
            Kind::Group(inner) => node = inner,
            _ => return None,
        }
    }
}

/// The raw-pointer cast reborrow fact on `Kind::Cast` node `node` when it
/// casts `&mut T` to `*const T` or `*mut T`, regardless of whether the
/// operand is a place expression or already adjusted.
pub(crate) fn cast_raw_reborrow_fact<'a>(
    ast: &Ast,
    types: &Types,
    facts: impl Fn(NodeId) -> &'a [(u64, Fact)],
    node: NodeId,
) -> Option<RawReborrow> {
    let Kind::Cast { value, .. } = ast.node(node).kind else {
        return None;
    };
    facts(node).iter().find_map(|&(_, f)| match f {
        Fact::Cast {
            kind: CastKind::PointerToPointer,
            source,
            target,
        } if matches!(types.kind(source), TyKind::Reference { mutable: true, .. }) => {
            Some(RawReborrow {
                operand: value,
                target,
                mode: raw_pointer_mode(types, target)?,
            })
        }
        _ => None,
    })
}

/// The raw-pointer cast reborrow on `Kind::Cast` node `node` when its `&mut T`
/// operand (through any `Kind::Group` wrappers) carries no adjustments of its
/// own, so a place operand is reborrowed in place rather than moved.
pub(crate) fn cast_raw_reborrow<'a>(
    ast: &Ast,
    types: &Types,
    facts: impl Fn(NodeId) -> &'a [(u64, Fact)],
    adjusted: impl Fn(NodeId) -> bool,
    node: NodeId,
) -> Option<RawReborrow> {
    let reborrow = cast_raw_reborrow_fact(ast, types, &facts, node)?;
    let mut inner = reborrow.operand;
    loop {
        if adjusted(inner) {
            return None;
        }
        match ast.node(inner).kind {
            Kind::Group(child) => inner = child,
            _ => break,
        }
    }
    Some(reborrow)
}

/// Trait obligations on closure types met before capture analysis stated
/// their environments (rustc's are ambiguous until upvar inference and
/// selected again after it). They hold for now and are checked once
/// every closure's captures are known ([`Cx::check_closure_obligations`]):
/// Copy and Clone from the environment's fields, auto traits from them
/// too (`move || p` with `p: *const u8` is not `Send`).
#[derive(Default)]
pub struct Owed {
    /// Auto trait walks that met an unstated closure: a proof that grew
    /// it is not cached, and its goal is recorded.
    pub waits: u32,
    /// Proved goals whose proofs met one, proved again.
    pub goals: Vec<super::autotraits::Leak>,
    /// Those whose proofs also met a generated body: they wait for what
    /// its suspensions hold ([`super::witness`]).
    pub held: Vec<super::witness::Waiting>,
    /// The impl members `(impl, trait member, own)` whose trait results'
    /// bounds met one ([`super::autotraits::Leaks::results`]), checked
    /// again with the goals, at each step.
    pub results: Vec<(u32, u32, u32)>,
    keys: FxMap<(u32, u32, Box<[TyId]>), ()>,
    /// Whether a use's built-in obligations are being checked, so that a
    /// Copy or Clone need an unstated closure fails may wait.
    pub owing: bool,
    /// The Copy or Clone needs of the use being checked that waited.
    pub scratch: Vec<(TyId, u8)>,
    copies: Vec<OwedCopy>,
}

/// A Copy or Clone need of a use that waited on a closure's environment.
struct OwedCopy {
    ty: TyId,
    need: u8,
    /// A repeated array element's failure, `None` for a generic argument's.
    failure: Option<&'static str>,
    body: u32,
    file: u32,
    node: NodeId,
    aliases: Vec<Region>,
}

impl Owed {
    /// Records the needs of [`Owed::scratch`] at use `node` of body `body`.
    pub fn stamp(&mut self, body: u32, file: u32, node: NodeId, aliases: &[Region]) {
        for (ty, need) in std::mem::take(&mut self.scratch) {
            let aliases = aliases.to_vec();
            self.copies.push(OwedCopy {
                ty,
                need,
                failure: None,
                body,
                file,
                node,
                aliases,
            });
        }
    }

    /// Records that element `ty`, repeated at `node` of body `body`, must be
    /// Copy, or fail with `failure`.
    pub fn repeat(
        &mut self,
        (body, file, node): (u32, u32, NodeId),
        ty: TyId,
        aliases: &[Region],
        failure: &'static str,
    ) {
        self.copies.push(OwedCopy {
            ty,
            need: super::adt::COPY,
            failure: Some(failure),
            body,
            file,
            node,
            aliases: aliases.to_vec(),
        });
    }

    /// Records proved goal `trait_def` of `targs`, whose proof met an
    /// unstated closure, failing with `error`.
    pub fn defer_goal(
        &mut self,
        body: u32,
        trait_def: u32,
        targs: Vec<TyId>,
        file: u32,
        node: NodeId,
        error: TypeError,
    ) {
        let key = (body, trait_def, targs.clone().into_boxed_slice());
        if self.keys.insert(key, ()).is_none() {
            let owners = Vec::new();
            let leak = super::autotraits::Leak {
                body,
                owners,
                def: trait_def,
                targs,
                file,
                node,
                error,
            };
            self.goals.push(leak);
        }
    }
}
use crate::lexer::Span;
use crate::names::{DefKind, FxMap, NONE, Ns, node_key};
use crate::syntax::{Ast, BinOp, Kind, NodeId, UnOp};

pub(super) const KIND_MISMATCH: &str =
    "trait obligation requires an unambiguous matching assumption or implementation";

/// A collected use: a place and its mode.
#[derive(Clone, Debug)]
struct Use {
    root: u32,
    root_ty: TyId,
    /// Steps with the type each applies to.
    path: Vec<(Step, TyId)>,
    ty: TyId,
    mode: CaptureMode,
    node: u32,
}

/// An evaluated place expression: a root binding and its projections.
#[derive(Clone, Debug)]
struct PlaceExpr {
    root: u32,
    root_ty: TyId,
    path: Vec<(Step, TyId)>,
    ty: TyId,
}

/// What a closure's expression spans: the bindings declared in it are its
/// own.
#[derive(Clone, Copy)]
pub(super) struct Extent {
    file: u32,
    lo: u32,
    hi: u32,
    /// The closure's name scope: a binding a macro expansion inside it
    /// declares is its own too, though its span is the macro's.
    scope: u32,
}

impl Extent {
    /// Whether binding `def` is declared inside the closure: its span is
    /// (the common case), or its name scope is under the closure's. A
    /// binding a `macro_rules!` expansion declares has the definition's
    /// span (`match (&$e,) { args => .. }`; core's `debug_assert!` in
    /// `io/error/repr_bitpacked.rs`'s `unwrap_or_else` closure), which
    /// may lie outside the closure or in another file.
    pub(super) fn declares(&self, k: &crate::names::Crate, def: u32) -> bool {
        let d = &k.defs[def as usize];
        if d.file == self.file {
            let ast = &k.files[d.file as usize].ast;
            let at = ast.node(NodeId::from_index(d.node)).span.lo;
            if at >= self.lo && at < self.hi {
                return true;
            }
        }
        let mut scope = d.scope;
        while scope != NONE && self.scope != NONE {
            if scope == self.scope {
                return true;
            }
            scope = k.scopes[scope as usize].parent;
        }
        false
    }
}

/// The walk of one closure body.
struct Walk<'w, 'a> {
    cx: &'w mut Cx<'a>,
    file: u32,
    ast: &'a Ast,
    extent: Extent,
    uses: Vec<Use>,
    fakes: Vec<Use>,
    /// The calls of closure values, by node key, sorted.
    call_keys: &'w [u64],
    /// The patterns of constants that are not evaluated yet, sorted.
    constants: &'w [u32],
    budget: u32,
    /// The call argument being consumed and its callee's declared
    /// parameter type, or [`NONE`].
    argument: (u32, TyId),
}

/// The uses' paths as a trie, the indexed path representation capture
/// merging runs on: a root binding's node is keyed by `(NONE, def)`, a
/// step's by `(parent, step key)`. A use finds its captured ancestor on
/// its parent chain and its captured descendants in its subtree instead
/// of being compared with every other use.
#[derive(Default)]
struct PathTrie {
    edges: FxMap<(u32, u64), u32>,
    parent: Vec<u32>,
    first_child: Vec<u32>,
    next_sibling: Vec<u32>,
    /// The use at each node ([`NONE`] if none): a processed use's index,
    /// then a root's live capture entry.
    slot: Vec<u32>,
}

impl PathTrie {
    fn clear(&mut self) {
        self.edges.clear();
        self.parent.clear();
        self.first_child.clear();
        self.next_sibling.clear();
        self.slot.clear();
    }

    fn child(&mut self, parent: u32, key: u64) -> u32 {
        if let Some(&n) = self.edges.get(&(parent, key)) {
            return n;
        }
        let n = self.parent.len() as u32;
        self.edges.insert((parent, key), n);
        self.parent.push(parent);
        self.first_child.push(NONE);
        self.slot.push(NONE);
        match parent {
            NONE => self.next_sibling.push(NONE),
            p => {
                self.next_sibling.push(self.first_child[p as usize]);
                self.first_child[p as usize] = n;
            }
        }
        n
    }

    /// The node of `root`'s place `path`.
    fn node(&mut self, root: u32, path: &[(Step, TyId)]) -> u32 {
        let mut n = self.child(NONE, u64::from(root));
        for &(s, _) in path {
            n = self.child(n, s.key());
        }
        n
    }

    /// The live entry nearest above `node` (a strict ancestor's).
    fn live_ancestor(&self, node: u32) -> u32 {
        let mut at = self.parent[node as usize];
        while at != NONE {
            if self.slot[at as usize] != NONE {
                return self.slot[at as usize];
            }
            at = self.parent[at as usize];
        }
        NONE
    }

    /// The live entries strictly below `node`, cleared from their nodes,
    /// in entry order; `node`'s subtree is then detached: nothing below
    /// a live capture becomes one (its uses merge into an ancestor).
    fn take_descendants(&mut self, node: u32, out: &mut Vec<u32>) {
        out.clear();
        let mut stack = vec![self.first_child[node as usize]];
        while let Some(mut n) = stack.pop() {
            while n != NONE {
                if self.slot[n as usize] != NONE {
                    out.push(self.slot[n as usize]);
                    self.slot[n as usize] = NONE;
                }
                stack.push(self.first_child[n as usize]);
                n = self.next_sibling[n as usize];
            }
        }
        self.first_child[node as usize] = NONE;
        out.sort_unstable();
    }
}

impl Cx<'_> {
    /// Analyzes every closure's captures (inner closures first), states
    /// their shapes, checks the kinds callable goals required and fixes
    /// closure calls' callee borrows.
    pub(super) fn analyze_captures(&mut self) -> TResult<()> {
        let count = self.out.closures.recs.len();
        if count == 0 {
            return Ok(());
        }
        // The calls of closure values, by node key (a sorted index).
        let mut call_keys: Vec<u64> = self.out.closures.calls.iter().map(|&(k, _)| k).collect();
        call_keys.sort_unstable();
        // A nested constant is selected before the shallower one after it,
        // whose pattern has the lower number.
        let mut constants: Vec<u32> = self.pattern_consts.iter().map(|d| d.pat).collect();
        constants.sort_unstable();
        let mut trie = PathTrie::default();
        let placed = self.placed_calls();
        let mut failed: Option<((u32, u32), &str)> = None;
        for id in self.closure_order() {
            // What its member's own clauses make `Copy` is captured by
            // reference (`fn g(self) -> impl Fn() -> T where T: Copy`).
            self.out
                .records
                .enter_body(self.out.closures.recs[id as usize].def);
            self.analyze_closure(id, (&call_keys, &constants), &mut trie);
            self.settle_placed(id, &placed, &mut failed)?;
        }
        self.out.records.enter_body(NONE);
        self.number_closures();
        // The kinds callable goals required, in goal order.
        let needs = std::mem::take(&mut self.out.closures.needs);
        if (needs.iter()).any(|&(id, kind, ..)| self.lacks_kind(id, kind))
            && let Some(failure) = self.kind_failure(&needs)
            && failed.is_none_or(|f| failure.0 < f.0)
        {
            failed = Some(failure);
        }
        let failed = failed.map(|((file, offset), message)| TypeError::new(file, offset, message));
        if let Some(e) = self.check_closure_obligations(failed)? {
            return Err(e);
        }
        self.out.closures.needs = needs;
        self.patch_closure_calls();
        Ok(())
    }

    /// The first failure, by position, of the closure kinds' `failed` and
    /// the obligations that waited on closure environments ([`Owed`]).
    fn check_closure_obligations(
        &mut self,
        failed: Option<TypeError>,
    ) -> TResult<Option<TypeError>> {
        let mut first = failed;
        let mut fail = |e: TypeError| {
            if first
                .as_ref()
                .is_none_or(|f| (e.file, e.offset) < (f.file, f.offset))
            {
                first = Some(e);
            }
        };
        // A goal's failure wins over a built-in need's at the same use
        // (a source client's `F: Clone` is both; the reference reports
        // the trait obligation).
        for g in std::mem::take(&mut self.closure_owed.goals) {
            let env = self.assumptions(g.body);
            let waits = self.closure_owed.waits;
            if !self.holds_settled(&g, &env)? {
                fail(self.owed_failure(&g));
            } else if self.closure_owed.waits != waits {
                let waiting = super::witness::Waiting { goal: g, env };
                self.closure_owed.held.push(waiting);
            }
        }
        let results = std::mem::take(&mut self.closure_owed.results);
        let (failed, unstated) = self.keep_results(results)?;
        self.closure_owed.results = unstated;
        if let Some(e) = failed {
            fail(e);
        }
        for c in std::mem::take(&mut self.closure_owed.copies) {
            self.out.records.enter_body(c.body);
            let env = self.assumptions(c.body);
            let given = super::envbounds::Given {
                sized: &[],
                aliases: &c.aliases,
                env: &env,
            };
            let message = self.missing_trait_given(c.ty, c.need, given);
            self.out.records.enter_body(NONE);
            if let Some(message) = message {
                fail(self.error(c.file, c.node, c.failure.unwrap_or(message)));
            }
        }
        Ok(first)
    }

    /// The closures' symbol numbers: source order, after every source
    /// provider's (an imported closure keeps its provider's).
    fn number_closures(&mut self) {
        let mut order: Vec<(u32, u32, u32)> = Vec::with_capacity(self.out.closures.recs.len());
        for (id, r) in self
            .out
            .closures
            .recs
            .iter()
            .enumerate()
            .filter(|(_, r)| !r.is_imported())
        {
            let lo = self.span(r.file, NodeId::from_index(r.node)).lo;
            order.push((r.file, lo, id as u32));
        }
        order.sort_unstable();
        let first = self.provider_closures();
        for (index, &(_, _, id)) in order.iter().enumerate() {
            self.out.closures.recs[id as usize].index = first + index as u32;
        }
    }

    /// Each closure call's callee borrow under its closure's kind.
    fn patch_closure_calls(&mut self) {
        let calls = std::mem::take(&mut self.out.closures.calls);
        for &(key, id) in &calls {
            let kind = self.out.types.closures[id as usize].kind;
            let borrow = [1u8, 2, 0][kind as usize];
            let lo = self.out.facts.partition_point(|&(k, _)| k < key);
            let mut at = lo;
            while at < self.out.facts.len() && self.out.facts[at].0 == key {
                if let Fact::Callable {
                    derefs, receiver, ..
                } = self.out.facts[at].1
                {
                    // The plain types view's call borrowed in its own
                    // region ([`Body::closure_borrow`]).
                    let region = match self.out.closures.call_regions.get(&key) {
                        Some(&raw) => Region::from_raw(raw),
                        None => Region::AUTOREF,
                    };
                    let receiver = match borrow {
                        0 => receiver,
                        b => self.out.types.intern(TyKind::Reference {
                            mutable: b == 2,
                            region,
                            referent: receiver,
                        }),
                    };
                    self.out.facts[at].1 = Fact::Callable {
                        borrow,
                        derefs,
                        receiver,
                    };
                }
                at += 1;
            }
        }
        self.out.closures.calls = calls;
    }

    /// rustc's `closure_analyze` order: a closure after the closures
    /// inside it, siblings in source order, so a closure called inside
    /// a later one has its kind (`adjusted-places/call-mutable`: `||
    /// r()` for `r: &mut G` captures `*r` mutably). Nesting is the
    /// closures' name scopes', not their spans: a closure in a macro's
    /// argument inside another has the expansion's span (core's
    /// `io/error.rs`: `|fmt| write!(fmt, .., fmt::from_fn(|fmt| ..))`).
    /// A post-order walk of the nesting forest, each level by span; the
    /// nearest enclosing closure is found once per scope (memoized), so
    /// the work is the closures plus the scopes between them.
    ///
    /// An expansion's text follows its file's, so spans do not order the
    /// closures of a body holding one an expansion wrote (`let mut c =
    /// vec![|x| n += x]; let mut g = || c[0](1);`): that body's are in the
    /// order it was typed, a closure before a later one that names it.
    fn closure_order(&self) -> Vec<u32> {
        let recs = &self.out.closures.recs;
        // A provider's closure has no source.
        let spans: Vec<_> = (recs.iter())
            .map(|r| {
                let span = match r.is_imported() {
                    true => Span { lo: 0, hi: 0 },
                    false => self.span(r.file, NodeId::from_index(r.node)),
                };
                (r.file, span.hi, std::cmp::Reverse(span.lo))
            })
            .collect();
        let mut typed = FxMap::default();
        for (r, &at) in recs.iter().zip(&spans) {
            if !r.is_imported() && !self.expansion.is_source(r.file, at.2.0) {
                typed.insert(r.def, at);
            }
        }
        for (r, &at) in recs.iter().zip(&spans) {
            if let Some(first) = typed.get_mut(&r.def) {
                *first = at.min(*first);
            }
        }
        let key = |id: u32| {
            let first = typed.get(&recs[id as usize].def);
            (*first.unwrap_or(&spans[id as usize]), id)
        };
        let scopes: Vec<u32> = recs.iter().map(|r| self.closure_scope(r)).collect();
        let is_future = |id: usize| self.out.types.closures[id].is_call_future();
        let mut of_scope: FxMap<u32, u32> = FxMap::default();
        for (id, &s) in scopes.iter().enumerate() {
            if s != NONE && !is_future(id) {
                of_scope.insert(s, id as u32);
            }
        }
        // Per scope reached, its nearest enclosing closure (or NONE).
        let mut nearest: FxMap<u32, u32> = FxMap::default();
        let mut path: Vec<u32> = Vec::new();
        let mut kids: Vec<Vec<u32>> = vec![Vec::new(); recs.len()];
        let mut roots: Vec<u32> = Vec::new();
        // A provider's closure has nothing to analyze, and an async
        // closure's futures are stated with it.
        for (id, &s) in scopes
            .iter()
            .enumerate()
            .filter(|&(id, _)| !recs[id].is_imported() && !is_future(id))
        {
            let mut at = if s == NONE {
                NONE
            } else {
                self.k.scopes[s as usize].parent
            };
            path.clear();
            let found = loop {
                if at == NONE {
                    break NONE;
                }
                if let Some(&c) = of_scope.get(&at) {
                    break c;
                }
                if let Some(&c) = nearest.get(&at) {
                    break c;
                }
                path.push(at);
                at = self.k.scopes[at as usize].parent;
            };
            for &p in &path {
                nearest.insert(p, found);
            }
            match found {
                NONE => roots.push(id as u32),
                parent => kids[parent as usize].push(id as u32),
            }
        }
        let mut order = Vec::with_capacity(recs.len());
        roots.sort_unstable_by_key(|&id| std::cmp::Reverse(key(id)));
        // `(closure, expanded)`: a closure is emitted once its children are.
        let mut stack: Vec<(u32, bool)> = roots.into_iter().map(|id| (id, false)).collect();
        while let Some((id, expanded)) = stack.pop() {
            if expanded {
                order.push(id);
                continue;
            }
            stack.push((id, true));
            let mut inner = std::mem::take(&mut kids[id as usize]);
            inner.sort_unstable_by_key(|&c| std::cmp::Reverse(key(c)));
            stack.extend(inner.into_iter().map(|c| (c, false)));
        }
        order
    }

    /// The name scope name resolution opened for closure `r`, keyed by
    /// its owner's module's file inclusion (a guest crate's unit is not
    /// its file).
    fn closure_scope(&self, r: &super::closure::ClosureRec) -> u32 {
        let k = self.k;
        let module = k
            .defs
            .get(r.def as usize)
            .and_then(|d| k.scopes.get(d.scope as usize))
            .map_or(NONE, |s| s.module);
        let unit = k.modules.get(module as usize).map_or(r.file, |m| m.unit);
        k.scope_of
            .get(&node_key(unit, r.node))
            .copied()
            .unwrap_or(NONE)
    }

    /// What closure `r`'s expression spans.
    pub(super) fn closure_extent(&self, r: &super::closure::ClosureRec) -> Extent {
        let span = self.span(r.file, NodeId::from_index(r.node));
        Extent {
            file: r.file,
            lo: span.lo,
            hi: span.hi,
            scope: self.closure_scope(r),
        }
    }

    fn analyze_closure(
        &mut self,
        id: u32,
        (call_keys, constants): (&[u64], &[u32]),
        trie: &mut PathTrie,
    ) {
        let r = &self.out.closures.recs[id as usize];
        let (file, node, body, is_move) = (r.file, r.node, r.body, r.is_move);
        // An `async fn`'s body holds its parameters, stated with it.
        if r.of_fn {
            let fields = self.out.types.closures[id as usize].fields;
            self.state_environment(id, fields, 2);
            return;
        }
        let generated = self.out.types.closures[id as usize].generated.is_some();
        let ast = &self.k.files[file as usize].ast;
        let extent = self.closure_extent(r);
        let mut walk = Walk {
            cx: self,
            file,
            ast,
            extent,
            uses: Vec::new(),
            fakes: Vec::new(),
            call_keys,
            constants,
            budget: 1 << 20,
            argument: (NONE, NONE),
        };
        match ast.node(NodeId::from_index(body)).kind {
            // An async or `gen` block's own statements.
            Kind::Block { stmts, tail, .. } if body == node => walk.statements(stmts, tail),
            _ => walk.consume(NodeId::from_index(body)),
        }
        let (uses, fakes) = (
            std::mem::take(&mut walk.uses),
            std::mem::take(&mut walk.fakes),
        );
        // Before edition 2021 of the closure's origin a closure captures
        // whole variables (rustc's `enable_precise_capture`, the edition
        // rules's hosted `capture_scope`).
        let precise = self.edition_at(file, extent.lo) >= crate::edition::Edition::E2021;
        // Without precise captures a variable that is only inspected (`let
        // _ = x`, `match x { _ => .. }`) is captured too: rustc seeds every
        // mentioned upvar, by value in a `move` closure, and those only
        // inspected follow the used ones.
        let mut uses = uses;
        if !precise {
            uses.extend(fakes.iter().cloned());
        }
        // A `move` async closure's futures borrow what they use of it but
        // through a shared reference, which they copy.
        let held = |u: &Use| {
            !(u.path.iter()).any(|&(step, ty)| {
                let ty = self.out.types.kind(ty);
                step == Step::Deref && matches!(ty, TyKind::Reference { mutable: false, .. })
            })
        };
        let held = is_move && uses.iter().any(held);
        let (captures, kind) = self.process_uses(uses, (is_move, precise), trie);
        let kind = kind.max(self.out.closures.recs[id as usize].expected_kind);
        let is_async = self.out.types.closures[id as usize].futures.is_some();
        let lends = is_async
            && kind != 2
            && (held || !super::asyncclosure::are_shared(&self.out.types, &captures));
        let fake_reads = fakes
            .into_iter()
            .map(|mut u| {
                restrict_precision(&self.out.types, &self.out.records, &mut u);
                self.capture_of(u)
            })
            .collect();
        let mut fields = Vec::with_capacity(captures.len());
        for c in &captures {
            fields.push(self.capture_field(c));
        }
        let fields = self.out.types.intern_list(&fields);
        // Resuming a generated body takes its whole environment.
        self.state_environment(id, fields, if generated { 2 } else { kind });
        let r = &mut self.out.closures.recs[id as usize];
        r.captures = captures;
        r.fake_reads = fake_reads;
        self.state_futures(id, lends);
    }

    /// States closure `id`'s environment of field types `fields` and its
    /// kind, with its type and its body's signature.
    pub(super) fn state_environment(&mut self, id: u32, fields: List, kind: u8) {
        let shape = self.out.types.closures[id as usize];
        let ty = self.out.types.intern(TyKind::Closure {
            id,
            args: List::EMPTY,
            targs: shape.identity,
        });
        // The plain types view's record names the environment, but an
        // `async fn` body's; its call signature follows the listed types.
        let call = match self.types_view {
            true => {
                if !self.out.closures.recs[id as usize].of_fn {
                    self.out.types.intern(TyKind::Tuple(fields));
                }
                self.out.closures.late_calls.push(id);
                NONE
            }
            false => {
                let known = self.out.suspension;
                call_signature(
                    &mut self.out.types,
                    &self.out.records,
                    &known,
                    (id, kind, ty),
                )
            }
        };
        let shape = &mut self.out.types.closures[id as usize];
        shape.kind = kind;
        shape.ty = ty;
        shape.call = call;
        self.out.types.state_fields(id, fields);
    }

    /// A capture's environment field type.
    fn capture_field(&mut self, c: &Capture) -> TyId {
        match c.mode {
            CaptureMode::ByValue => c.ty,
            mode => self.out.types.intern(TyKind::Reference {
                mutable: mode != CaptureMode::Shared,
                region: Region::AUTOREF,
                referent: c.ty,
            }),
        }
    }

    fn capture_of(&self, u: Use) -> Capture {
        let tys = (0..u.path.len())
            .map(|k| u.path.get(k + 1).map_or(u.ty, |&(_, t)| t))
            .collect();
        Capture {
            root: u.root,
            root_ty: u.root_ty,
            path: u.path.iter().map(|&(s, _)| s).collect(),
            tys,
            mode: u.mode,
            ty: u.ty,
            node: u.node,
        }
    }

    /// rustc's capture rules over the collected uses: the captures in
    /// environment order and the closure's kind.
    fn process_uses(
        &mut self,
        uses: Vec<Use>,
        (is_move, precise): (bool, bool),
        trie: &mut PathTrie,
    ) -> (Vec<Capture>, u8) {
        trie.clear();
        let mut kind = 0u8;
        let mut processed: Vec<(Use, u32)> = Vec::new();
        for mut u in uses {
            restrict_precision(&self.out.types, &self.out.records, &mut u);
            truncate_for_optimization(&self.out.types, &mut u);
            match u.mode {
                CaptureMode::ByValue => kind = 2,
                CaptureMode::Mutable | CaptureMode::Unique => kind = kind.max(1),
                CaptureMode::Shared => {}
            }
            if is_move {
                if let Some(at) = u.path.iter().position(|&(s, _)| s == Step::Deref) {
                    truncate(&self.out.types, &mut u, at);
                }
                u.mode = CaptureMode::ByValue;
            } else if u.mode == CaptureMode::ByValue
                && let Some(at) = u.path.iter().position(|&(s, _)| s == Step::Deref)
            {
                truncate(&self.out.types, &mut u, at);
            }
            self.restrict_for_drop(&mut u);
            // Without precise captures each use captures its root, by the
            // strongest mode, the kind kept (rustc's seeded root
            // captures merged by `compute_min_captures`).
            if !precise {
                truncate(&self.out.types, &mut u, 0);
            }
            // The same place merges into its first use.
            let node = trie.node(u.root, &u.path);
            match trie.slot[node as usize] {
                NONE => {
                    trie.slot[node as usize] = processed.len() as u32;
                    processed.push((u, node));
                }
                at => {
                    let p = &mut processed[at as usize].0;
                    if u.mode > p.mode {
                        p.mode = u.mode;
                        p.node = u.node;
                    }
                }
            }
        }
        // rustc's `compute_min_captures`: per root in first-use order,
        // each place merged into its captured ancestor. A root's entries
        // keep their insertion order; a merged one leaves a hole.
        trie.slot.fill(NONE);
        let mut roots: Vec<Vec<Option<Use>>> = Vec::new();
        let mut root_at: FxMap<u32, u32> = FxMap::default();
        let mut below = Vec::new();
        for (mut u, node) in processed {
            let at = *root_at.entry(u.root).or_insert_with(|| {
                roots.push(Vec::new());
                roots.len() as u32 - 1
            });
            let list = &mut roots[at as usize];
            let ancestor = trie.live_ancestor(node);
            if ancestor != NONE {
                // A descendant: the ancestor takes its mode, a mutable
                // borrow through a `&mut` deref as a unique one.
                let a = list[ancestor as usize]
                    .as_mut()
                    .expect("a live capture entry");
                truncate(&self.out.types, &mut u, a.path.len());
                if u.mode > a.mode {
                    a.mode = u.mode;
                    a.node = u.node;
                }
                continue;
            }
            trie.take_descendants(node, &mut below);
            for &e in &below {
                let mut p = list[e as usize].take().expect("a live capture entry");
                truncate(&self.out.types, &mut p, u.path.len());
                if p.mode > u.mode {
                    u.mode = p.mode;
                    u.node = p.node;
                }
            }
            trie.slot[node as usize] = list.len() as u32;
            list.push(Some(u));
        }
        // A root's captures are in its fields' order, which is the order
        // the closure destroys them in: capturing every field keeps the
        // order the whole value has (rustc's `compute_min_captures`).
        let fields = |u: &Use| -> Vec<u32> {
            let field = |&(step, _): &(Step, TyId)| match step {
                Step::Field(at) => Some(at),
                _ => None,
            };
            u.path.iter().filter_map(field).collect()
        };
        let mut out = Vec::new();
        for list in roots {
            let mut list: Vec<Use> = list.into_iter().flatten().collect();
            if list.len() > 1 {
                list.sort_by_cached_key(fields);
            }
            out.extend(list.into_iter().map(|u| self.capture_of(u)));
        }
        (out, kind)
    }

    /// rustc's `restrict_precision_for_drop_types`: a non-Copy place
    /// moved into the closure stops at the first aggregate with a
    /// destructor.
    fn restrict_for_drop(&mut self, u: &mut Use) {
        if u.mode != CaptureMode::ByValue || self.out.records.is_copy(&self.out.types, u.ty) {
            return;
        }
        for at in 0..u.path.len() {
            let before = u.path[at].1;
            let destructor = self
                .out
                .records
                .template_of_ty(&self.out.types, before)
                .is_some_and(|a| self.out.records.adts[a as usize].drop != NONE);
            if destructor {
                truncate(&self.out.types, u, at);
                return;
            }
        }
    }
}

/// The signature of the body of closure `id` of kind `kind` and type `ty`
/// (a generated body's: [`super::ty::Types::resumed_signature`]).
fn call_signature(
    types: &mut super::ty::Types,
    adts: &super::adt::Adts,
    known: &super::generated::Suspension,
    (id, kind, ty): (u32, u8, TyId),
) -> TyId {
    let shape = types.closures[id as usize];
    match shape.generated {
        Some(_) => types.resumed_signature(adts, known, id, ty),
        None => closure_call_signature(types, shape.sig, kind, ty),
    }
}

/// Closure body's signature for signature `sig`, kind `kind` and
/// closure type `ty`: the environment receiver (`&Self` for `Fn`, `&mut
/// Self` for `FnMut`, `Self` for `FnOnce`), then the inputs.
fn closure_call_signature(types: &mut super::ty::Types, sig: TyId, kind: u8, ty: TyId) -> TyId {
    let receiver = match kind {
        2 => ty,
        k => types.intern(TyKind::Reference {
            mutable: k == 1,
            region: Region::AUTOREF,
            referent: ty,
        }),
    };
    match types.kind(sig) {
        TyKind::Function {
            binders,
            params,
            result,
            ..
        } => {
            let mut inputs = vec![receiver];
            inputs.extend_from_slice(types.list(params));
            types.function(u32::from(binders), &inputs, result, false)
        }
        _ => NONE,
    }
}

/// The plain types view's closure call signatures, after every type it
/// lists: the reference interns none for a closure without captures
/// (`ffi-unwind/boundary`), and the bodies need them.
pub(super) fn intern_late_calls(out: &mut super::Typed) {
    let late = std::mem::take(&mut out.closures.late_calls);
    if late.is_empty() {
        return;
    }
    out.types.unlist_rest();
    for id in late {
        let shape = out.types.closures[id as usize];
        let what = (id, shape.kind, shape.ty);
        let call = call_signature(&mut out.types, &out.adts, &out.suspension, what);
        out.types.closures[id as usize].call = call;
    }
}

/// rustc's `truncate_place_to_len_and_update_capture_kind`: a mutable
/// borrow whose dropped projections dereference a `&mut` becomes unique.
fn truncate(types: &super::ty::Types, u: &mut Use, len: usize) {
    if len >= u.path.len() {
        return;
    }
    if u.mode == CaptureMode::Mutable {
        let through_mut = u.path[len..].iter().any(|&(s, before)| {
            s == Step::Deref
                && matches!(types.kind(before), TyKind::Reference { mutable: true, .. })
        });
        if through_mut {
            u.mode = CaptureMode::Unique;
        }
    }
    u.ty = match u.path.get(len) {
        Some(&(_, before)) => before,
        None => u.ty,
    };
    u.path.truncate(len);
}

/// rustc's `restrict_capture_precision`: an index captures its whole
/// array; nothing is captured through a raw pointer or inside a union
/// (`restrict_precision_for_unsafe`).
fn restrict_precision(types: &super::ty::Types, adts: &super::adt::Adts, u: &mut Use) {
    for at in 0..u.path.len() {
        let (step, before) = u.path[at];
        let union = || {
            adts.of_ty(types, before)
                .is_some_and(|a| adts.adts[a as usize].is_union)
        };
        if step == Step::Index
            || step == Step::Deref && matches!(types.kind(before), TyKind::Pointer { .. })
            || union()
        {
            truncate(types, u, at);
            return;
        }
    }
}

/// rustc's `truncate_capture_for_optimization`: projections after the
/// last deref of a shared reference are not captured.
fn truncate_for_optimization(types: &super::ty::Types, u: &mut Use) {
    let Some(at) = u.path.iter().rposition(|&(s, _)| s == Step::Deref) else {
        return;
    };
    if matches!(
        types.kind(u.path[at].1),
        TyKind::Reference { mutable: false, .. }
    ) {
        truncate(types, u, at + 1);
    }
}

impl Walk<'_, '_> {
    fn ty(&self, node: NodeId) -> TyId {
        self.cx.out.node_types[self.file as usize]
            .get(node.index() as usize)
            .copied()
            .unwrap_or(NONE)
    }

    fn facts(&self, node: NodeId) -> &[(u64, Fact)] {
        let key = node_key(self.file, node.index());
        let facts = &self.cx.out.facts;
        let lo = facts.partition_point(|&(k, _)| k < key);
        let hi = lo + facts[lo..].partition_point(|&(k, _)| k == key);
        &facts[lo..hi]
    }

    fn is_copy(&self, ty: TyId) -> bool {
        ty != NONE && self.cx.out.records.is_copy(&self.cx.out.types, ty)
    }

    /// The upvar a path names: a local binding outside the closure.
    fn upvar(&self, node: NodeId) -> Option<u32> {
        let def = self.cx.reference(self.file, node, Ns::Value)?;
        let d = &self.cx.k.defs[def as usize];
        if !matches!(d.kind, DefKind::Local | DefKind::Parameter)
            || self.extent.declares(self.cx.k, def)
        {
            return None;
        }
        Some(def)
    }

    /// The place expression `node` evaluates, if it is one rooted at an
    /// upvar (with its field autoderefs).
    fn place(&self, node: NodeId) -> Option<PlaceExpr> {
        let ast = self.ast;
        match ast.node(node).kind {
            Kind::Group(inner) => self.place(inner),
            // Nor is a source core's overloaded dereference.
            Kind::Field { .. }
            | Kind::Unary {
                op: UnOp::Deref, ..
            } if self
                .facts(node)
                .iter()
                .any(|&(_, f)| matches!(f, Fact::Method { .. })) =>
            {
                None
            }
            Kind::Name | Kind::Path { .. } => {
                let root = self.upvar(node)?;
                Some(PlaceExpr {
                    root,
                    root_ty: self.ty(node),
                    path: Vec::new(),
                    ty: self.ty(node),
                })
            }
            Kind::Field { value, .. } => {
                let mut p = self.place(value)?;
                let mut derefs = 0;
                let mut field = NONE;
                for &(_, f) in self.facts(node) {
                    match f {
                        Fact::AutoDeref(n) => derefs = n,
                        Fact::Field(i) => field = i,
                        _ => {}
                    }
                }
                for _ in 0..derefs {
                    self.deref(&mut p);
                }
                if field == NONE {
                    return None;
                }
                // An aggregate's field fact is its field index.
                let adts = &self.cx.out.records;
                if let Some(a) = adts.template_of_ty(&self.cx.out.types, p.ty) {
                    field -= adts.variants[adts.adts[a as usize].first as usize].first;
                }
                p.path.push((Step::Field(field), p.ty));
                p.ty = self.ty(node);
                Some(p)
            }
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => {
                let mut p = self.place(operand)?;
                self.place_referent(p.ty)?;
                self.deref(&mut p);
                Some(p)
            }
            // An overloaded index is no place of its base: its base is
            // its method's receiver ([`Captures::walk`]).
            Kind::Index { .. }
                if self
                    .facts(node)
                    .iter()
                    .any(|&(_, f)| matches!(f, Fact::Method { .. } | Fact::DerefStep { .. })) =>
            {
                None
            }
            // An element (captured as its whole array).
            Kind::Index { value, .. } => {
                let mut p = self.place(value)?;
                for &(_, f) in self.facts(node) {
                    if let Fact::AutoDeref(n) = f {
                        for _ in 0..n {
                            self.deref(&mut p);
                        }
                    }
                }
                p.path.push((Step::Index, p.ty));
                p.ty = self.ty(node);
                Some(p)
            }
            _ => None,
        }
    }

    fn deref(&self, p: &mut PlaceExpr) {
        if let Some(referent) = self.place_referent(p.ty) {
            p.path.push((Step::Deref, p.ty));
            p.ty = referent;
        }
    }

    /// The type of the place a dereference of a place of type `ty` names.
    /// alloc's `Box` owns its pointee, a place of its own, as the body
    /// builder projects it: `p.normals` of `p: &mut Box<S>` is
    /// `(**p).normals`.
    fn place_referent(&self, ty: TyId) -> Option<TyId> {
        let types = &self.cx.out.types;
        match types.kind(ty) {
            TyKind::Reference { referent, .. } => Some(referent),
            TyKind::Pointer { pointee, .. } => Some(pointee),
            TyKind::Adt { def, targs, .. } if def == self.cx.k.owned_box_def() => {
                types.list(targs).first().copied()
            }
            _ => None,
        }
    }

    /// A use of place `p`. Any but a move is a borrow (rustc's `borrow`
    /// delegate, which copies, reborrows and assignments reach too): one
    /// into a packed aggregate borrows the aggregate, and a place behind
    /// a raw pointer is borrowed shared whatever the use (raw pointers
    /// don't inherit mutability).
    fn record(&mut self, p: PlaceExpr, mode: CaptureMode, node: NodeId) {
        self.record_within(p, mode, node, usize::MAX);
    }

    /// [`Self::record`], of no more than `cut` steps of the place.
    fn record_within(&mut self, p: PlaceExpr, mode: CaptureMode, node: NodeId, cut: usize) {
        let mut u = Use {
            root: p.root,
            root_ty: p.root_ty,
            path: p.path,
            ty: p.ty,
            mode,
            node: node.index(),
        };
        truncate(&self.cx.out.types, &mut u, cut);
        if mode != CaptureMode::ByValue {
            let types = &self.cx.out.types;
            let adts = &self.cx.out.records;
            let packed = |&(step, before): &(Step, TyId)| {
                matches!(step, Step::Field(_))
                    && adts
                        .of_ty(types, before)
                        .is_some_and(|a| adts.adts[a as usize].repr.packed != 0)
            };
            // The whole place decides: a packed truncation can drop the
            // raw dereference (`*s.p = 5` with `s` packed captures `s`
            // shared).
            let raw = u.path.iter().any(|&(step, before)| {
                step == Step::Deref && matches!(types.kind(before), TyKind::Pointer { .. })
            });
            if let Some(at) = u.path.iter().position(packed) {
                truncate(types, &mut u, at);
            }
            if raw {
                u.mode = CaptureMode::Shared;
            }
        }
        self.uses.push(u);
    }

    /// Whether the walk may continue.
    fn step(&mut self) -> bool {
        self.budget = self.budget.saturating_sub(1);
        self.budget > 0
    }

    /// `node`'s value is consumed: a place is copied or moved (or
    /// reborrowed by its coercion), anything else walked.
    fn consume(&mut self, node: NodeId) {
        if !self.step() {
            return;
        }
        if let Some(mut p) = self.place(node) {
            // A coercion through overloaded `Deref` steps borrows the
            // place its first step dereferences.
            let step = self.facts(node).iter().find_map(|&(_, f)| match f {
                Fact::CoerceStep {
                    signature, derefs, ..
                } => Some((signature, derefs)),
                _ => None,
            });
            if let Some((signature, derefs)) = step {
                for _ in 0..derefs {
                    self.deref(&mut p);
                }
                let mutable = match self.cx.out.types.kind(signature) {
                    TyKind::Function { params, .. } => {
                        let formal = self.cx.out.types.list(params)[0];
                        matches!(
                            self.cx.out.types.kind(formal),
                            TyKind::Reference { mutable: true, .. }
                        )
                    }
                    _ => false,
                };
                let mode = if mutable {
                    CaptureMode::Mutable
                } else {
                    CaptureMode::Shared
                };
                self.index_operands(node);
                self.record(p, mode, node);
                return;
            }
            // A coercion's reborrow borrows the place it dereferences.
            for at in 0..self.facts(node).len() {
                if let Fact::Reborrow {
                    borrow,
                    derefs,
                    unsize,
                } = self.facts(node)[at].1
                    && (self.reborrowed_argument(node, p.ty)
                        || !self.noop_reborrow(node, p.ty, derefs, unsize))
                {
                    for _ in 0..derefs {
                        self.deref(&mut p);
                    }
                    let mutable = matches!(
                        self.cx.out.types.kind(borrow),
                        TyKind::Reference { mutable: true, .. }
                    );
                    let mode = if mutable {
                        CaptureMode::Mutable
                    } else {
                        CaptureMode::Shared
                    };
                    self.index_operands(node);
                    self.record(p, mode, node);
                    return;
                }
            }
            if let Some(reborrow) = self.raw_reborrow(node) {
                self.deref(&mut p);
                self.index_operands(reborrow.operand);
                self.record(p, reborrow.mode, reborrow.operand);
                return;
            }
            if self.reborrowed_argument(node, p.ty) {
                self.deref(&mut p);
                self.index_operands(node);
                self.record(p, CaptureMode::Shared, node);
                return;
            }
            let mode = if self.is_copy(p.ty) {
                CaptureMode::Shared
            } else {
                CaptureMode::ByValue
            };
            self.index_operands(node);
            self.record(p, mode, node);
            return;
        }
        self.walk(node);
    }

    /// rustc's `coerce_borrowed_pointer` skips the reborrow of a shared
    /// reference coerced to its own type under a named region (`'static`
    /// or a signature's): the use copies the reference, so `||x` with
    /// `x: &'static u8` returning `&'static u8` borrows `x` itself
    /// (`shared-reborrow-captures/root`). A closure's expected result
    /// is its signature's unopened child here, naming the body's
    /// lifetimes one binder in: `||v` for `v: &'a u8` in `fn ret<'a>(v:
    /// &'a u8) -> impl Fn() -> &'a u8` borrows `v` too (rustc E0373).
    fn noop_reborrow(&mut self, node: NodeId, ty: TyId, derefs: u8, unsize: bool) -> bool {
        let TyKind::Reference {
            mutable: false,
            region,
            ..
        } = self.cx.out.types.kind(ty)
        else {
            return false;
        };
        if derefs != 1 || unsize || region.as_var().is_some() {
            return false;
        }
        let target = self.facts(node).iter().find_map(|&(_, f)| match f {
            Fact::Adjust {
                kind: super::AdjustKind::Reborrow,
                target,
            } => Some(target),
            _ => None,
        });
        let Some(target) = target else {
            return false;
        };
        if target == ty {
            return true;
        }
        let types = &mut self.cx.out.types;
        let inner = matches!(types.kind(target), TyKind::Reference { region, .. }
            if region.as_bound().is_some_and(|(depth, _)| depth > 0));
        inner && !types.binds_within(target, 1) && types.unshift(target, 1) == ty
    }

    /// Whether `node` carries any adjustment fact.
    fn has_adjust(&self, node: NodeId) -> bool {
        self.facts(node)
            .iter()
            .any(|&(_, f)| matches!(f, Fact::Adjust { .. }))
    }

    /// Typed raw-pointer coercion reborrow at `node` (under any unadjusted
    /// groups), shared with [`crate::bodies::place`].
    fn raw_reborrow(&self, node: NodeId) -> Option<RawReborrow> {
        raw_reborrow_under_groups(
            self.ast,
            &self.cx.out.types,
            |n| self.ty(n),
            |n| self.facts(n),
            node,
        )
    }

    /// Typed raw-pointer cast reborrow at `node`, shared with
    /// [`crate::bodies::place`].
    fn cast_reborrow(&self, node: NodeId) -> Option<RawReborrow> {
        cast_raw_reborrow(
            self.ast,
            &self.cx.out.types,
            |n| self.facts(n),
            |n| self.has_adjust(n),
            node,
        )
    }

    /// The index operands inside a place expression.
    fn index_operands(&mut self, node: NodeId) {
        match self.ast.node(node).kind {
            Kind::Group(inner)
            | Kind::Field { value: inner, .. }
            | Kind::Unary { operand: inner, .. } => self.index_operands(inner),
            Kind::Index { value, index } => {
                self.index_operands(value);
                self.consume(index);
            }
            _ => {}
        }
    }

    /// `node` is borrowed: a place is borrowed, anything else walked.
    fn borrow(&mut self, node: NodeId, mode: CaptureMode) {
        if let Some(p) = self.place(node) {
            self.index_operands(node);
            self.record(p, mode, node);
            return;
        }
        self.walk(node);
    }

    /// `node` is assigned.
    fn mutate(&mut self, node: NodeId) {
        if let Some(p) = self.place(node) {
            self.index_operands(node);
            self.record(p, CaptureMode::Mutable, node);
            return;
        }
        self.walk(node);
    }

    /// `node` is inspected without a read (a wildcard's initializer).
    fn inspect(&mut self, node: NodeId) {
        if let Some(p) = self.place(node) {
            self.fakes.push(Use {
                root: p.root,
                root_ty: p.root_ty,
                path: p.path,
                ty: p.ty,
                mode: CaptureMode::Shared,
                node: node.index(),
            });
            self.index_operands(node);
            return;
        }
        self.walk(node);
    }

    fn list(&mut self, items: crate::syntax::ListId) {
        let ast = self.ast;
        for &raw in ast.list(items) {
            self.consume(NodeId::from_index(raw));
        }
    }

    /// A call's arguments with its callee's declared parameter types
    /// `formals`: a shared reference passed for a declared reference
    /// parameter is reborrowed (the target, the callee's instantiated
    /// parameter, has fresh regions in rustc's `coerce_borrowed_pointer`,
    /// never the argument's own type: `|| take(x)` captures `*x`;
    /// `inline-specialized/captured-late`), one for a type parameter
    /// copied.
    fn arguments(&mut self, items: crate::syntax::ListId, formals: &[TyId]) {
        let ast = self.ast;
        for (at, &raw) in ast.list(items).iter().enumerate() {
            self.argument = (raw, formals.get(at).copied().unwrap_or(NONE));
            self.consume(NodeId::from_index(raw));
        }
        self.argument = (NONE, NONE);
    }

    /// The declared parameter types of callee `callee`'s signature: a
    /// function item's own (its definition's, before its arguments) or a
    /// pointer's (empty for any other callee).
    fn formals(&self, callee: NodeId) -> Vec<TyId> {
        let types = &self.cx.out.types;
        let ty = self.ty(callee);
        let sig = match (ty != NONE).then(|| types.kind(ty)) {
            Some(TyKind::FnItem { def, .. }) => {
                match self
                    .cx
                    .out
                    .def_ty
                    .get(def as usize)
                    .map(|&t| (t, t != NONE))
                {
                    Some((own, true)) => match types.kind(own) {
                        TyKind::FnItem { sig, .. } => sig,
                        _ => return Vec::new(),
                    },
                    _ => return Vec::new(),
                }
            }
            Some(TyKind::Function { .. }) => ty,
            _ => return Vec::new(),
        };
        match types.kind(sig) {
            TyKind::Function { params, .. } => types.list(params).to_vec(),
            _ => Vec::new(),
        }
    }

    /// Whether argument `node` of place type `ty` is a shared reference
    /// its callee declares a shared reference parameter for, of another
    /// lifetime than `'static` (a `'static` one is the argument's own
    /// type, rustc's no-op `&*x`).
    fn reborrowed_argument(&self, node: NodeId, ty: TyId) -> bool {
        let (argument, formal) = self.argument;
        let types = &self.cx.out.types;
        let shared = |t: TyId| match (t != NONE).then(|| types.kind(t)) {
            Some(TyKind::Reference {
                mutable: false,
                region,
                ..
            }) => Some(region),
            _ => None,
        };
        argument == node.index()
            && shared(ty).is_some()
            && shared(formal).is_some_and(|r| r != Region::STATIC)
    }

    /// The uses inside `node`, whose own value is not a place use.
    fn walk(&mut self, node: NodeId) {
        if !self.step() {
            return;
        }
        let ast = self.ast;
        match ast.node(node).kind {
            Kind::Group(inner) => self.consume(inner),
            Kind::Attributed { .. } => {
                let source = &self.cx.k.files[self.file as usize];
                if let Some(owned) = crate::names::walk::active(ast, &source.configured, node)
                    && owned != node
                {
                    self.consume(owned);
                }
            }
            Kind::Tuple(items) | Kind::Array(items) => self.list(items),
            Kind::Repeat { value, .. } => self.consume(value),
            Kind::Unary { op, operand } => match op {
                UnOp::Borrow => self.borrow(operand, CaptureMode::Shared),
                UnOp::BorrowMut => self.borrow(operand, CaptureMode::Mutable),
                UnOp::RawConst => self.borrow(operand, CaptureMode::Shared),
                UnOp::RawMut => self.borrow(operand, CaptureMode::Mutable),
                UnOp::Deref
                    if self
                        .facts(node)
                        .iter()
                        .any(|&(_, f)| matches!(f, Fact::Method { .. })) =>
                {
                    self.receiver(node, operand)
                }
                _ => self.consume(operand),
            },
            Kind::Binary { op, left, right } => {
                if super::destructure::destructures(ast, node).is_some() {
                    self.destructure(left, right);
                } else if op.assigns() {
                    if op == BinOp::Assign {
                        self.mutate(left);
                    } else {
                        // A compound assignment reads and writes its place.
                        self.mutate(left);
                    }
                    self.consume(right);
                } else if op.is_comparison()
                    && self
                        .facts(node)
                        .iter()
                        .any(|&(_, f)| matches!(f, Fact::Method { .. }))
                {
                    // An overloaded comparison borrows both operands
                    // (its method's autoref'd arguments, rustc's by-ref
                    // binop adjustments).
                    self.borrow(left, CaptureMode::Shared);
                    self.borrow(right, CaptureMode::Shared);
                } else {
                    self.consume(left);
                    self.consume(right);
                }
            }
            Kind::Range { start, end, .. } => {
                if let Some(s) = start {
                    self.consume(s);
                }
                if let Some(e) = end {
                    self.consume(e);
                }
            }
            Kind::Cast { value, .. } => {
                if let Some(reborrow) = self.cast_reborrow(node)
                    && let Some(mut p) = self.place(reborrow.operand)
                {
                    self.deref(&mut p);
                    self.index_operands(reborrow.operand);
                    self.record(p, reborrow.mode, reborrow.operand);
                } else {
                    self.consume(value);
                }
            }
            Kind::Call { callee, args } => {
                self.callee(node, callee);
                let formals = self.formals(callee);
                self.arguments(args, &formals);
            }
            Kind::MethodCall(id) => {
                let m = *ast.method(id);
                self.receiver(node, m.receiver);
                self.list(m.args);
            }
            Kind::GenericMethodCall { receiver, args, .. } => {
                self.receiver(node, receiver);
                self.list(args);
            }
            Kind::Index { value, index } => {
                // An overloaded one borrows its base as its method's
                // receiver, after its index: the reference's capture
                // order (`index-capture/dynamic-index-captured`).
                if self
                    .facts(node)
                    .iter()
                    .any(|&(_, f)| matches!(f, Fact::Method { .. } | Fact::DerefStep { .. }))
                {
                    self.consume(index);
                    self.receiver(node, value);
                } else {
                    self.consume(value);
                    self.consume(index);
                }
            }
            Kind::Field { value, .. }
                if self
                    .facts(node)
                    .iter()
                    .any(|&(_, f)| matches!(f, Fact::Method { .. })) =>
            {
                self.receiver(node, value)
            }
            Kind::Field { value, .. } => self.consume(value),
            Kind::Struct { fields, base, .. } => {
                let configured = &self.cx.k.files[self.file as usize].configured;
                for (_, value) in crate::names::walk::field_inits(ast, configured, fields) {
                    self.consume(value);
                }
                if let Some(b) = base {
                    self.consume(b);
                }
            }
            Kind::Block { flavor, .. } if flavor.is_coroutine() => self.nested(node),
            Kind::Block { stmts, tail, .. } | Kind::Expansion { items: stmts, tail } => {
                self.statements(stmts, tail)
            }
            Kind::If { cond, then, els } => {
                self.condition(cond);
                self.consume(then);
                if let Some(e) = els {
                    self.consume(e);
                }
            }
            Kind::LetCondition { pat, value } => self.binding_use(pat, value),
            Kind::Loop(inner) | Kind::TryBlock(inner) => self.consume(inner),
            Kind::While { cond, body } => {
                self.condition(cond);
                self.consume(body);
            }
            Kind::For { iter, body, .. } => {
                self.consume(iter);
                self.consume(body);
            }
            Kind::Label { body, .. } => self.consume(body),
            Kind::Return(Some(v)) | Kind::Yield(Some(v)) | Kind::Break { value: Some(v), .. } => {
                self.consume(v)
            }
            Kind::Match { scrutinee, arms } => {
                let source = &self.cx.k.files[self.file as usize];
                let arm_nodes: Vec<NodeId> = ast
                    .list(arms)
                    .iter()
                    .filter_map(|&r| {
                        crate::names::walk::active(ast, &source.configured, NodeId::from_index(r))
                    })
                    .collect();
                for (i, &arm) in arm_nodes.iter().enumerate() {
                    let Kind::Arm { pat, guard, body } = ast.node(arm).kind else {
                        continue;
                    };
                    if i == 0 {
                        self.pattern_use(pat, scrutinee, false);
                    } else {
                        self.pattern_bindings(pat, scrutinee);
                    }
                    if let Some(g) = guard {
                        self.consume(g);
                    }
                    self.consume(body);
                }
                if arm_nodes.is_empty() {
                    self.inspect(scrutinee);
                }
            }
            Kind::Closure { .. } => self.nested(node),
            Kind::ConstClosure(inner) => self.consume(inner),
            _ => {}
        }
    }

    /// A block's statements and tail.
    fn statements(&mut self, stmts: crate::syntax::ListId, tail: Option<NodeId>) {
        let ast = self.ast;
        for &raw in ast.list(stmts) {
            self.stmt(NodeId::from_index(raw));
        }
        if let Some(t) = tail {
            self.consume(t);
        }
    }

    /// A condition (an `if`'s or `while`'s), possibly a `let` chain.
    fn condition(&mut self, cond: NodeId) {
        self.consume(cond);
    }

    fn stmt(&mut self, node: NodeId) {
        let ast = self.ast;
        match ast.node(node).kind {
            Kind::Let(id) => {
                let stmt = *ast.let_stmt(id);
                // A `let` statement reads only what its pattern tests
                // (rustc's `walk_local` without the scrutinee borrow `if
                // let` adds): its binding-free parts only inspect the
                // place (`let (_, _) = s` captures nothing).
                if let Some(init) = stmt.init {
                    self.pattern_use(stmt.pat, init, false);
                }
                if let Some(els) = stmt.els {
                    self.consume(els);
                }
            }
            Kind::Statement { expr, .. } => self.consume(expr),
            Kind::Attributed { .. } => {
                let source = &self.cx.k.files[self.file as usize];
                if let Some(owned) = crate::names::walk::active(ast, &source.configured, node)
                    && owned != node
                {
                    self.stmt(owned);
                }
            }
            Kind::Item(_) | Kind::EmptyStatement => {}
            _ => self.consume(node),
        }
    }

    /// An `if let` or `while let` pattern binding `value`: unlike a
    /// `match`'s or a `let` statement's, any but a wildcard or a plain
    /// binding reads the whole place (rustc's `walk_expr` borrows a `let`
    /// expression's scrutinee).
    fn binding_use(&mut self, pat: NodeId, value: NodeId) {
        self.pattern_use(pat, value, true);
    }

    /// The uses pattern `pat` makes of `value`'s place, read whole too if
    /// `reads`.
    fn pattern_use(&mut self, pat: NodeId, value: NodeId, reads: bool) {
        if self.place(value).is_none() {
            self.consume(value);
            return;
        }
        self.pattern_bindings_at(pat, value, reads);
    }

    fn pattern_bindings(&mut self, pat: NodeId, value: NodeId) {
        if self.place(value).is_some() {
            self.pattern_bindings_at(pat, value, false);
        }
    }

    fn pattern_bindings_at(&mut self, pat: NodeId, value: NodeId, reads: bool) {
        let ast = self.ast;
        let mut pat = pat;
        while let Kind::Group(inner) = ast.node(pat).kind {
            pat = inner;
        }
        match ast.node(pat).kind {
            // The coercion of a discarded value still reborrows it.
            Kind::Wildcard if self.is_reborrowed(value) => self.consume(value),
            Kind::Wildcard => self.inspect(value),
            Kind::Binding {
                by_ref: false,
                sub: None,
                ..
            } => self.consume_as(value, self.binding_ty(pat)),
            Kind::Binding {
                by_ref: true,
                mutable,
                sub: None,
                ..
            } => {
                let mode = if mutable {
                    CaptureMode::Mutable
                } else {
                    CaptureMode::Shared
                };
                self.borrow(value, mode);
            }
            _ => self.structured(pat, value, reads),
        }
    }

    /// The uses structured pattern `pat` makes of `value`'s place: each
    /// part its own ([`Self::subpattern_uses`]). A place no use captures
    /// whole is inspected where the closure is formed too (rustc's fake
    /// read of the scrutinee).
    fn structured(&mut self, pat: NodeId, value: NodeId, reads: bool) {
        // A coerced reference is reborrowed as any use's.
        let Some(place) = self.place(value).filter(|_| !self.is_reborrowed(value)) else {
            return self.consume(value);
        };
        let Some(root) = self.cx.out.patterns.root(self.file, pat.index()) else {
            // A pattern the typer selected nothing for is read whole.
            return self.borrow(value, CaptureMode::Shared);
        };
        let whole = place.path.len();
        let first = self.uses.len();
        if reads {
            self.record(place.clone(), CaptureMode::Shared, value);
        }
        self.subpattern_uses(root, place, value);
        match self.uses[first..].iter().any(|u| u.path.len() <= whole) {
            true => self.index_operands(value),
            false => self.inspect(value),
        }
    }

    /// The uses selected pattern `root` makes of `place` (rustc's
    /// `walk_pat`), in preorder: a binding uses the place it binds, by its
    /// mode (the default binding modes': `match own { P(next) => **next +=
    /// 1 }` for `own: &mut E` binds `next` by `ref mut`); a tested
    /// constant, a discriminant of several variants and a slice's length
    /// are read; a wildcard uses nothing. What lies within one of several
    /// variants is captured as the whole enum, as an array's or slice's
    /// elements are ([`restrict_precision`]).
    fn subpattern_uses(&mut self, root: u32, place: PlaceExpr, node: NodeId) {
        use super::select::{Capture as Mode, FieldSel, PatKind};
        // Each pattern with its place and the length of the place's path
        // at the outermost such enum.
        let mut stack = vec![(root, place, usize::MAX)];
        while let Some((pat, mut place, cut)) = stack.pop() {
            let kind = self.cx.out.patterns.pats[pat as usize].kind;
            match kind {
                // A constant or a string literal, until it is evaluated.
                PatKind::Wildcard if self.constants.binary_search(&pat).is_ok() => {
                    self.record_within(place, CaptureMode::Shared, node, cut)
                }
                PatKind::Wildcard => {}
                PatKind::Range(_) | PatKind::Text(_) => {
                    self.record_within(place, CaptureMode::Shared, node, cut)
                }
                PatKind::Bind {
                    local,
                    capture,
                    sub,
                    ..
                } => {
                    let mode = match capture {
                        Mode::Value if !self.is_copy(local) => CaptureMode::ByValue,
                        Mode::RefMut => CaptureMode::Mutable,
                        Mode::Value | Mode::Ref => CaptureMode::Shared,
                    };
                    if sub != NONE {
                        stack.push((sub, place.clone(), cut));
                    }
                    self.record_within(place, mode, node, cut);
                }
                PatKind::Deref { pat, .. } => {
                    self.deref(&mut place);
                    stack.push((pat, place, cut));
                }
                PatKind::Product { first, end, .. } | PatKind::Slice { first, end, .. } => {
                    let (adts, pats) = (&self.cx.out.records, &self.cx.out.patterns);
                    let adt = adts.template_of_ty(&self.cx.out.types, place.ty);
                    let adt = adt.map(|a| &adts.adts[a as usize]);
                    // (A `#[non_exhaustive]` enum counts as several in its
                    // own crate too.)
                    let several = adt.is_some_and(|a| a.count > 1 || a.is_enum && a.non_exhaustive);
                    let cut = match several {
                        true => cut.min(place.path.len()),
                        false => cut,
                    };
                    let fields = adt.map_or(0, |a| adts.variants[a.first as usize].first);
                    for f in pats.fields_of(first, end).iter().rev() {
                        let step = match f.sel {
                            FieldSel::Tuple(at) => Step::Field(at),
                            FieldSel::Nominal(field) => Step::Field(field - fields),
                            _ => Step::Index,
                        };
                        let mut part = place.clone();
                        part.path.push((step, place.ty));
                        part.ty = pats.pats[f.pat as usize].input;
                        stack.push((f.pat, part, cut));
                    }
                    // (`[..]` tests no length.)
                    let length = matches!(
                        kind,
                        PatKind::Slice { minimum, exact, .. } if exact || minimum != 0
                    );
                    if several || length {
                        self.record_within(place, CaptureMode::Shared, node, cut);
                    }
                }
                PatKind::Or { first, end } => {
                    for &alt in self.cx.out.patterns.alts_of(first, end).iter().rev() {
                        stack.push((alt, place.clone(), cut));
                    }
                }
            }
        }
    }

    /// Whether a coercion reborrows `value`.
    fn is_reborrowed(&self, value: NodeId) -> bool {
        let reborrow = |&(_, fact): &(u64, Fact)| matches!(fact, Fact::Reborrow { .. });
        self.facts(value).iter().any(reborrow) || self.raw_reborrow(value).is_some()
    }

    fn binding_ty(&self, pat: NodeId) -> TyId {
        self.ty(pat)
    }

    /// `value`'s place consumed as a binding of type `ty` would.
    fn consume_as(&mut self, value: NodeId, ty: TyId) {
        // A coerced reference reborrows as any use does (`let y: &u8 = x`
        // captures `*x`).
        let Some(p) = self.place(value).filter(|_| !self.is_reborrowed(value)) else {
            self.consume(value);
            return;
        };
        let copy = if ty != NONE {
            self.is_copy(ty)
        } else {
            self.is_copy(p.ty)
        };
        let mode = if copy {
            CaptureMode::Shared
        } else {
            CaptureMode::ByValue
        };
        self.index_operands(value);
        self.record(p, mode, value);
    }

    /// A destructuring assignment: its right operand used as a `let` of
    /// the assignee's shape with a fresh binding per leaf would (rustc's
    /// desugaring), then each leaf mutated.
    fn destructure(&mut self, left: NodeId, right: NodeId) {
        let source = &self.cx.k.files[self.file as usize];
        let entries = super::destructure::assignees(self.ast, &source.configured, left);
        let leaves = || {
            entries
                .iter()
                .filter(|e| e.kind == super::destructure::AssigneeKind::Place)
        };
        if self.place(right).is_none() {
            self.consume(right);
        } else {
            self.destructured_uses(&entries, right);
        }
        for e in leaves() {
            self.mutate(e.outer);
        }
    }

    /// The uses the leaves of assignee `entries` make of the parts of
    /// `right`'s place, as [`Self::subpattern_uses`].
    fn destructured_uses(&mut self, entries: &[super::destructure::Assignee], right: NodeId) {
        use super::destructure::AssigneeKind;
        use super::select::FieldSel;
        let Some(root) = self.place(right) else {
            return;
        };
        let (first, whole) = (self.uses.len(), root.path.len());
        let mut places: Vec<PlaceExpr> = Vec::with_capacity(entries.len());
        for e in entries {
            let mut place = match e.parent {
                NONE => root.clone(),
                parent => {
                    let mut place = places[parent as usize].clone();
                    let adts = &self.cx.out.records;
                    let types = &self.cx.out.types;
                    let input = place.ty;
                    let part = e.part(&entries[parent as usize], input, (types, adts), |init| {
                        (self.facts(init).iter()).find_map(|&(_, fact)| match fact {
                            Fact::Field(field) => Some(field),
                            _ => None,
                        })
                    });
                    let step = match part {
                        Some(FieldSel::Tuple(at)) => Step::Field(at),
                        Some(FieldSel::Nominal(field)) => {
                            let adt = adts.template_of_ty(types, input);
                            let first = adt.map_or(0, |adt| {
                                adts.variants[adts.adts[adt as usize].first as usize].first
                            });
                            Step::Field(field - first)
                        }
                        _ => Step::Index,
                    };
                    place.path.push((step, input));
                    place
                }
            };
            if e.parent != NONE {
                place.ty = self.ty(e.outer);
            }
            if e.kind == AssigneeKind::Place {
                let mode = match self.is_copy(place.ty) {
                    true => CaptureMode::Shared,
                    false => CaptureMode::ByValue,
                };
                self.record(place.clone(), mode, right);
            }
            places.push(place);
        }
        match self.uses[first..].iter().any(|u| u.path.len() <= whole) {
            true => self.index_operands(right),
            false => self.inspect(right),
        }
    }

    /// A call's callee: a closure value is borrowed (or moved) as its
    /// kind says; any other callee is consumed.
    fn callee(&mut self, call: NodeId, callee: NodeId) {
        let mut found = None;
        for &(_, f) in self.facts(call) {
            if let Fact::Callable {
                derefs, receiver, ..
            } = f
            {
                found = Some((derefs, receiver));
            }
        }
        let Some((derefs, receiver)) = found else {
            self.consume(callee);
            return;
        };
        let Some(mut p) = self.place(callee) else {
            self.consume(callee);
            return;
        };
        // An aggregate callee's overloaded `Deref` steps borrow it, as
        // a receiver's.
        if let Some((derefs, borrow)) = self.step_borrow(call) {
            for _ in 0..derefs {
                self.deref(&mut p);
            }
            let mode = match borrow {
                2 => CaptureMode::Mutable,
                _ => CaptureMode::Shared,
            };
            self.record(p, mode, call);
            return;
        }
        for _ in 0..derefs {
            self.deref(&mut p);
        }
        let kind = match self.cx.out.types.kind(receiver) {
            TyKind::Closure { id, .. } => {
                let key = node_key(self.file, call.index());
                match self.call_keys.binary_search(&key).is_ok() {
                    true => self.cx.out.types.closures[id as usize].kind,
                    false => 2,
                }
            }
            TyKind::Reference { mutable, .. } => u8::from(mutable),
            _ => {
                // A callable bound's: the fact's borrow.
                let mut borrow = 0;
                for &(_, f) in self.facts(call) {
                    if let Fact::Callable { borrow: b, .. } = f {
                        borrow = b;
                    }
                }
                [2u8, 0, 1][borrow as usize]
            }
        };
        let mode = match kind {
            0 => CaptureMode::Shared,
            1 => CaptureMode::Mutable,
            _ if self.is_copy(p.ty) => CaptureMode::Shared,
            _ => CaptureMode::ByValue,
        };
        self.record(p, mode, call);
    }

    /// The dereferences before call `call`'s first overloaded `Deref` step
    /// and that step's borrow (1 shared, 2 mutable), if it has one.
    fn step_borrow(&self, call: NodeId) -> Option<(u8, u8)> {
        self.facts(call).iter().find_map(|&(_, f)| match f {
            Fact::DerefStep {
                signature, derefs, ..
            } => Some((derefs, 1 + u8::from(self.cx.mutable_receiver(signature)))),
            _ => None,
        })
    }

    /// A method call's receiver: borrowed or consumed after its
    /// autoderefs.
    fn receiver(&mut self, call: NodeId, receiver: NodeId) {
        let mut found = None;
        for &(_, f) in self.facts(call) {
            if let Fact::Method { derefs, borrow, .. } = f {
                found = Some((derefs, borrow));
            }
        }
        // A receiver's overloaded `Deref` steps borrow the place its
        // first step dereferences, as that call's autoref.
        let Some((derefs, borrow)) = self.step_borrow(call).or(found) else {
            self.consume(receiver);
            return;
        };
        let Some(mut p) = self.place(receiver) else {
            self.consume(receiver);
            return;
        };
        for _ in 0..derefs {
            self.deref(&mut p);
        }
        // A by-value pick of a reference receiver reborrows it (rustc's
        // `pick_by_value_method` inserts `&*` or `&mut *`).
        if borrow == 0
            && let TyKind::Reference { mutable, .. } = self.cx.out.types.kind(p.ty)
        {
            self.deref(&mut p);
            self.index_operands(receiver);
            let mode = if mutable {
                CaptureMode::Mutable
            } else {
                CaptureMode::Shared
            };
            self.record(p, mode, receiver);
            return;
        }
        let mode = match borrow {
            0 if self.is_copy(p.ty) => CaptureMode::Shared,
            0 => CaptureMode::ByValue,
            1 => CaptureMode::Shared,
            _ => CaptureMode::Mutable,
        };
        self.index_operands(receiver);
        self.record(p, mode, receiver);
    }

    /// A nested closure: its captures of this closure's upvars are uses.
    fn nested(&mut self, node: NodeId) {
        let key = node_key(self.file, node.index());
        let Some(&id) = self.cx.out.closures.of_node.get(&key) else {
            return;
        };
        let rec = self.cx.out.closures.recs[id as usize].clone();
        // A capture and a fake read can be equal (`match x { _ => .., y
        // => y }` inspects and reads `x` at one node): each is told by
        // its list, not by its value.
        let captured = rec.captures.len();
        for (at, c) in rec.captures.iter().chain(rec.fake_reads.iter()).enumerate() {
            if self.extent.declares(self.cx.k, c.root) {
                continue;
            }
            let path = self.typed_path(c);
            let Some((path, ty)) = path else {
                continue;
            };
            let mode = match c.mode {
                CaptureMode::ByValue if self.is_copy(ty) => CaptureMode::Shared,
                m => m,
            };
            let u = Use {
                root: c.root,
                root_ty: c.root_ty,
                path,
                ty,
                mode,
                node: node.index(),
            };
            if at >= captured {
                self.fakes.push(u);
            } else {
                self.uses.push(u);
            }
        }
    }

    /// A capture's steps with the types each applies to, from its root's
    /// type.
    fn typed_path(&mut self, c: &Capture) -> Option<(Vec<(Step, TyId)>, TyId)> {
        let mut ty = c.root_ty;
        if ty == NONE {
            return None;
        }
        let mut path = Vec::with_capacity(c.path.len());
        for &s in c.path.iter() {
            path.push((s, ty));
            ty = match s {
                Step::Deref => self.place_referent(ty)?,
                Step::Field(i) => self.cx.field_type(ty, i)?,
                Step::Index => return None,
            };
        }
        Some((path, ty))
    }
}

impl Cx<'_> {
    /// The type of field `i` of tuple or aggregate `ty`.
    pub(super) fn field_type(&mut self, ty: TyId, i: u32) -> Option<TyId> {
        match self.out.types.kind(ty) {
            TyKind::Tuple(items) => self.out.types.list(items).get(i as usize).copied(),
            TyKind::Closure { id, targs, .. } => {
                let fields = self.out.types.closure_fields(id, targs);
                self.out.types.list(fields).get(i as usize).copied()
            }
            TyKind::Adt { targs, .. } => {
                let a = self.out.records.template_of_ty(&self.out.types, ty)?;
                let first = self.out.records.variants
                    [self.out.records.adts[a as usize].first as usize]
                    .first;
                let template = self.out.records.fields.get((first + i) as usize)?.ty;
                let args = self.out.types.list(targs).to_vec();
                Some(self.out.types.subst(
                    template,
                    super::ty::Subst {
                        regions: None,
                        types: &args,
                    },
                ))
            }
            _ => None,
        }
    }
}
