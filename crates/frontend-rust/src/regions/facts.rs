//! Retained region facts: each checked body's graph and the region types
//! its walk gave the values the body evaluates.
//!
//! The loan check proves loans over BodyIR, whose values carry type
//! checking's region-insensitive types. The walk therefore records, per
//! expression node, the region type it evaluated and the type a coercion
//! gave it, the region of a borrow (`&place`, a `ref` capture) and of a
//! coercion's reborrow, and each binding's region type. Graph regions
//! stay tagged ([`Rg`]) inside region types; [`BodyFacts::number`] gives
//! their graph number once the body is complete. The facts are recorded
//! only when a loan view or an executable asks for them.

use super::graph::{Graph, Rg};
use super::rty::{RTy, RTypes};
use crate::names::{FxMap, NONE};
use crate::syntax::{Ast, Kind, NodeId, UnOp};
use crate::types::AdjustKind;
use crate::types::ty::Region;

pub const FLAG_RELATE: u8 = 1 << 0;
pub const FLAG_CAST: u8 = 1 << 1;
pub const FLAG_PROMOTED: u8 = 1 << 2;
pub const FLAG_EXTENDED: u8 = 1 << 3;
pub const FLAG_CONST_REF: u8 = 1 << 4;
pub const FLAG_MOVED: u8 = 1 << 5;

/// The node that records the borrow an overloaded comparison makes of its
/// right operand: the operand's own, unless a promoted borrow the operand
/// makes itself has it (`s == 1.name()` borrows `1`). What the operand gives
/// is a temporary that ends with the comparison then, so its borrow is
/// recorded at the first node inside that has no promoted borrow.
pub fn operand_node(
    ast: &Ast,
    operand: NodeId,
    mut promoted: impl FnMut(NodeId) -> bool,
) -> NodeId {
    let mut node = operand;
    while promoted(node) {
        node = match ast.node(node).kind {
            Kind::MethodCall(id) => ast.method(id).receiver,
            Kind::GenericMethodCall { receiver, .. } => receiver,
            Kind::Call { callee, .. } => callee,
            Kind::Index { value, .. } | Kind::Field { value, .. } => value,
            Kind::Unary {
                op: UnOp::Deref,
                operand,
            } => operand,
            _ => break,
        };
    }
    node
}

/// The region facts of one expression node (20 bytes).
#[derive(Clone, Copy, Debug)]
pub struct NodeFacts {
    /// The value the node evaluated, before any coercion ([`NONE`] when
    /// not evaluated).
    pub value: RTy,
    /// The type a coercion at the node gave the value, or [`NONE`].
    pub coerced: RTy,
    /// The region of the borrow the node makes, or [`NONE`].
    pub borrow: Rg,
    /// The region of the reborrow a coercion at the node makes, or
    /// [`NONE`].
    pub reborrow: Rg,
    /// Packed boolean flags (`FLAG_RELATE`, `FLAG_CAST`, `FLAG_PROMOTED`,
    /// `FLAG_EXTENDED`, `FLAG_CONST_REF`, `FLAG_MOVED`).
    pub flags: u8,
}

impl Default for NodeFacts {
    #[inline]
    fn default() -> NodeFacts {
        NodeFacts {
            value: NONE,
            coerced: NONE,
            borrow: NONE,
            reborrow: NONE,
            flags: 0,
        }
    }
}

impl NodeFacts {
    /// Whether a coercion at the node related differing types without a
    /// reborrow.
    #[inline]
    pub fn relate(self) -> bool {
        (self.flags & FLAG_RELATE) != 0
    }

    /// Whether a coercion at the node met a mutable reference of the
    /// target's own region, which moves.
    #[inline]
    pub fn moved(self) -> bool {
        (self.flags & FLAG_MOVED) != 0
    }

    /// Whether the node's reborrow is a raw pointer cast's operand's,
    /// which body construction makes at the cast itself.
    #[inline]
    pub fn cast(self) -> bool {
        (self.flags & FLAG_CAST) != 0
    }

    /// Whether the node's borrow is of promoted constant storage.
    #[inline]
    pub fn promoted(self) -> bool {
        (self.flags & FLAG_PROMOTED) != 0
    }

    /// Whether the node's borrow is in an extending context, so a
    /// borrowed temporary lives to the end of the enclosing block.
    #[inline]
    pub fn extended(self) -> bool {
        (self.flags & FLAG_EXTENDED) != 0
    }

    /// Whether the node is a shared by-reference binding of constant
    /// storage: rustc promotes the borrowed temporary (`let ref a = 5;`),
    /// so its storage end leaves the loan valid.
    #[inline]
    pub fn const_ref(self) -> bool {
        (self.flags & FLAG_CONST_REF) != 0
    }

    #[inline]
    pub fn set_relate(&mut self) {
        self.flags |= FLAG_RELATE;
    }

    #[inline]
    pub fn set_moved(&mut self) {
        self.flags |= FLAG_MOVED;
    }

    #[inline]
    pub fn set_cast(&mut self) {
        self.flags |= FLAG_CAST;
    }

    #[inline]
    pub fn set_promoted(&mut self, v: bool) {
        if v {
            self.flags |= FLAG_PROMOTED;
        } else {
            self.flags &= !FLAG_PROMOTED;
        }
    }

    #[inline]
    pub fn set_extended(&mut self, v: bool) {
        if v {
            self.flags |= FLAG_EXTENDED;
        } else {
            self.flags &= !FLAG_EXTENDED;
        }
    }

    #[inline]
    pub fn or_extended(&mut self, v: bool) {
        if v {
            self.flags |= FLAG_EXTENDED;
        }
    }

    #[inline]
    pub fn set_const_ref(&mut self, v: bool) {
        if v {
            self.flags |= FLAG_CONST_REF;
        } else {
            self.flags &= !FLAG_CONST_REF;
        }
    }
}

/// What the region check makes of a coercion
/// ([`RegionFacts::coercions`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coercion {
    Adjust(AdjustKind),
    /// A mutable reference of the target's own region moves: type
    /// checking's reborrow of it, made without its regions, is none.
    Move,
}

/// Reusable epoch-stamped open-addressed map with dense `entries: Vec<(u32, V)>`.
/// `reset()` is O(1) (bumps epoch + clears `entries`), iteration touches only
/// live entries (never scanning empty buckets after a large body), and table
/// capacity is bounded by the single largest body rather than file AST size.
pub struct EpochMap<V> {
    epoch: u32,
    /// `(epoch, key, index_in_entries)`. Length is 0 or a power of two.
    slots: Vec<(u32, u32, u32)>,
    pub entries: Vec<(u32, V)>,
}

impl<V> Default for EpochMap<V> {
    fn default() -> EpochMap<V> {
        EpochMap {
            epoch: 1,
            slots: Vec::new(),
            entries: Vec::new(),
        }
    }
}

impl<V> EpochMap<V> {
    #[inline]
    fn hash(k: u32) -> usize {
        let h = k.wrapping_mul(0x9E37_79B9);
        (h ^ (h >> 16)) as usize
    }

    #[inline]
    pub fn reset(&mut self) {
        self.entries.clear();
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            for s in &mut self.slots {
                s.0 = 0;
            }
            self.epoch = 1;
        }
    }

    #[cold]
    #[inline(never)]
    fn grow(&mut self) {
        let new_cap = (self.slots.len() * 2).max(64);
        self.slots.clear();
        self.slots.resize(new_cap, (0, 0, 0));
        self.epoch = 1;
        let mask = new_cap - 1;
        for (idx, &(k, _)) in self.entries.iter().enumerate() {
            let mut i = Self::hash(k) & mask;
            while self.slots[i].0 == 1 {
                i = (i + 1) & mask;
            }
            self.slots[i] = (1, k, idx as u32);
        }
    }

    #[inline]
    pub fn get(&self, key: &u32) -> Option<&V> {
        if self.entries.is_empty() {
            return None;
        }
        let key = *key;
        let mask = self.slots.len() - 1;
        let epoch = self.epoch;
        let mut i = Self::hash(key) & mask;
        loop {
            let s = self.slots[i];
            if s.0 != epoch {
                return None;
            }
            if s.1 == key {
                return Some(&self.entries[s.2 as usize].1);
            }
            i = (i + 1) & mask;
        }
    }

    #[inline]
    pub fn get_or_default(&mut self, key: u32) -> &mut V
    where
        V: Default,
    {
        if (self.entries.len() + 1) * 2 > self.slots.len() {
            self.grow();
        }
        let mask = self.slots.len() - 1;
        let epoch = self.epoch;
        let mut i = Self::hash(key) & mask;
        loop {
            let s = self.slots[i];
            if s.0 != epoch {
                let pos = self.entries.len() as u32;
                self.slots[i] = (epoch, key, pos);
                self.entries.push((key, V::default()));
                return &mut self.entries[pos as usize].1;
            }
            if s.1 == key {
                return &mut self.entries[s.2 as usize].1;
            }
            i = (i + 1) & mask;
        }
    }

    #[inline]
    pub fn insert(&mut self, key: u32, val: V) {
        if (self.entries.len() + 1) * 2 > self.slots.len() {
            self.grow();
        }
        let mask = self.slots.len() - 1;
        let epoch = self.epoch;
        let mut i = Self::hash(key) & mask;
        loop {
            let s = self.slots[i];
            if s.0 != epoch {
                let pos = self.entries.len() as u32;
                self.slots[i] = (epoch, key, pos);
                self.entries.push((key, val));
                return;
            }
            if s.1 == key {
                self.entries[s.2 as usize].1 = val;
                return;
            }
            i = (i + 1) & mask;
        }
    }

    pub fn remove(&mut self, key: u32) -> Option<V> {
        if self.entries.is_empty() {
            return None;
        }
        let mask = self.slots.len() - 1;
        let epoch = self.epoch;
        let mut i = Self::hash(key) & mask;
        loop {
            let s = self.slots[i];
            if s.0 != epoch {
                return None;
            }
            if s.1 == key {
                let pos = s.2 as usize;
                let mut hole = i;
                let mut j = (hole + 1) & mask;
                while self.slots[j].0 == epoch {
                    let ideal = Self::hash(self.slots[j].1) & mask;
                    if j.wrapping_sub(ideal) & mask >= j.wrapping_sub(hole) & mask {
                        self.slots[hole] = self.slots[j];
                        hole = j;
                    }
                    j = (j + 1) & mask;
                }
                self.slots[hole].0 = 0;
                let (_, val) = self.entries.swap_remove(pos);
                if let Some(&(moved_key, _)) = self.entries.get(pos) {
                    let mut k = Self::hash(moved_key) & mask;
                    loop {
                        if self.slots[k].0 == epoch && self.slots[k].1 == moved_key {
                            self.slots[k].2 = pos as u32;
                            break;
                        }
                        k = (k + 1) & mask;
                    }
                }
                return Some(val);
            }
            i = (i + 1) & mask;
        }
    }
}

/// Reusable per-body recorder kept alive across every checked body in `Rx`.
/// Common tables use [`EpochMap`] and flat `Vec`s so `reset()` is O(1) and
/// common bodies perform zero heap allocations during recording.
#[derive(Default)]
pub struct Recorder {
    pub nodes: EpochMap<NodeFacts>,
    /// [`BodyFacts::own_blocks`].
    pub own_blocks: FxMap<u32, NodeFacts>,
    /// Each binding definition's region type (drained from `Walk::locals`).
    pub locals: Vec<(u32, RTy)>,
    /// Each dot call's method item region type (its callee value shares
    /// the call's node, whose value is the result).
    pub callees: Vec<(u32, RTy)>,
    /// Each closure node's by-reference capture loan regions, in capture
    /// order: a range of [`Recorder::capture_loans`].
    pub capture_at: FxMap<u32, (u32, u32)>,
    pub capture_loans: Vec<Rg>,
    /// A `for` loop's call results by call node: `into_iter`'s at the
    /// loop, `next`'s at its pattern; its hidden iterator and scrutinee
    /// locals have them too.
    pub for_results: FxMap<u32, RTy>,
    /// A `?`'s call results by its node: `branch`'s `ControlFlow<R,
    /// O>`, then `from_residual`'s (the return type's instance) or a
    /// `try` block's exit type; the node's own value is the output `O`.
    pub try_results: FxMap<u32, (RTy, RTy)>,
    /// An `.await`'s future and the result of polling it, by its node:
    /// the hidden local's type and `poll`'s call's.
    pub await_results: FxMap<u32, (RTy, RTy)>,
    /// Each dot call's impl region variables and the receiver regions
    /// they stand for ([`BodyView::receivers`]).
    pub receivers: Vec<(Rg, Rg)>,
    /// [`BodyView::operands`].
    pub operands: Vec<(Rg, Rg)>,
    /// [`BodyView::per_use`].
    pub per_use: Vec<Rg>,
    /// [`BodyView::deref_steps`].
    pub deref_steps: FxMap<u32, Vec<(Rg, RTy)>>,
    /// [`BodyView::coerce_steps`].
    pub coerce_steps: FxMap<u32, Vec<(Rg, RTy)>>,
    /// [`BodyView::closure_sig`].
    pub closure_sigs: FxMap<u32, Vec<Rg>>,
    /// [`BodyView::receiver_formal`].
    pub receiver_formals: FxMap<u32, RTy>,
}

impl Recorder {
    /// Clears all per-body buffers while retaining allocated capacities.
    pub fn reset(&mut self) {
        self.nodes.reset();
        self.locals.clear();
        self.callees.clear();
        self.receivers.clear();
        self.operands.clear();
        self.per_use.clear();
        if !self.own_blocks.is_empty() {
            self.own_blocks.clear();
        }
        if !self.capture_at.is_empty() {
            self.capture_at.clear();
        }
        if !self.capture_loans.is_empty() {
            self.capture_loans.clear();
        }
        if !self.for_results.is_empty() {
            self.for_results.clear();
        }
        if !self.try_results.is_empty() {
            self.try_results.clear();
        }
        if !self.await_results.is_empty() {
            self.await_results.clear();
        }
        if !self.deref_steps.is_empty() {
            self.deref_steps.clear();
        }
        if !self.coerce_steps.is_empty() {
            self.coerce_steps.clear();
        }
        if !self.closure_sigs.is_empty() {
            self.closure_sigs.clear();
        }
        if !self.receiver_formals.is_empty() {
            self.receiver_formals.clear();
        }
    }

    #[inline]
    pub fn node(&mut self, node: u32) -> &mut NodeFacts {
        self.nodes.get_or_default(node)
    }

    /// Removes and returns the recorded facts for `node`, if any.
    #[inline]
    pub fn take_node(&mut self, node: u32) -> Option<NodeFacts> {
        self.nodes.remove(node)
    }

    /// Overwrites (or inserts) the recorded facts for `node`.
    #[inline]
    pub fn set_node(&mut self, node: u32, val: NodeFacts) {
        self.nodes.insert(node, val);
    }

    #[inline]
    pub fn insert_callee(&mut self, node: u32, ty: RTy) {
        self.callees.push((node, ty));
    }
}

/// Crate-wide flat arenas storing the common per-body tables contiguously
/// so common bodies require zero individual heap allocations.
#[derive(Default)]
pub struct FactsArenas {
    /// Sorted by node index within each body's `(lo, hi)` range.
    pub nodes: Vec<(u32, NodeFacts)>,
    /// Sorted by binding def within each body's `(lo, hi)` range.
    pub locals: Vec<(u32, RTy)>,
    /// Sorted by call node within each body's `(lo, hi)` range.
    pub callees: Vec<(u32, RTy)>,
    /// Requirements `long: short` by graph number, in creation order.
    pub edges: Vec<(u32, u32)>,
    /// Per hidden region, whether it is a placeholder.
    pub hidden: Vec<bool>,
    /// Pairs `(a, r)` by graph number of a dot call's impl region `a`
    /// and its receiver's region `r`.
    pub receivers: Vec<(u32, u32)>,
    /// The graph numbers, ascending, of the fresh early lifetime
    /// arguments of each body's item uses.
    pub per_use: Vec<u32>,
}

impl FactsArenas {
    pub const fn new() -> FactsArenas {
        FactsArenas {
            nodes: Vec::new(),
            locals: Vec::new(),
            callees: Vec::new(),
            edges: Vec::new(),
            hidden: Vec::new(),
            receivers: Vec::new(),
            per_use: Vec::new(),
        }
    }

    /// Releases excessive spare doubling capacity once all bodies are recorded.
    pub fn shrink_excess(&mut self) {
        fn trim<T>(v: &mut Vec<T>) {
            if v.capacity() > v.len() + (v.len() >> 3) + 1024 {
                v.shrink_to_fit();
            }
        }
        trim(&mut self.nodes);
        trim(&mut self.locals);
        trim(&mut self.callees);
        trim(&mut self.edges);
        trim(&mut self.hidden);
        trim(&mut self.receivers);
        trim(&mut self.per_use);
    }
}

pub static EMPTY_ARENAS: FactsArenas = FactsArenas::new();

/// Rarely populated per-body tables boxed out of [`BodyFacts`] so common
/// bodies stay small and allocation-free.
pub struct RareFacts {
    /// Each late-bound region of a closure body with each region outside
    /// the body that what outlives it from there must outlive too
    /// ([`Graph::raised`]): a loan so required lives on with that region.
    pub raised: Vec<(u32, u32)>,
    /// Pairs `(a, r)` by graph number of an overloaded operator's type
    /// argument region `a` and its operand's region `r`.
    pub operands: Vec<(u32, u32)>,
    /// An async or `gen` block's facts in its own body, whose value's
    /// are in [`FactsArenas::nodes`].
    pub own_blocks: FxMap<u32, NodeFacts>,
    /// Each closure node's by-reference capture loan regions, in capture
    /// order (a range of `capture_loans`).
    pub capture_at: FxMap<u32, (u32, u32)>,
    pub capture_loans: Vec<Rg>,
    /// [`Recorder::for_results`].
    pub for_results: FxMap<u32, RTy>,
    /// [`Recorder::try_results`].
    pub try_results: FxMap<u32, (RTy, RTy)>,
    /// [`Recorder::await_results`].
    pub await_results: FxMap<u32, (RTy, RTy)>,
    /// Per dot call with overloaded receiver steps.
    pub deref_steps: FxMap<u32, Vec<(Rg, RTy)>>,
    /// Per node whose reference coercion has overloaded steps.
    pub coerce_steps: FxMap<u32, Vec<(Rg, RTy)>>,
    /// Per closure the body walked, the graph numbers of its call
    /// signature's inferred regions.
    pub closure_sigs: FxMap<u32, Vec<u32>>,
    /// The loans view's: each dot call's receiver formal its autoref is
    /// constrained to.
    pub receiver_formals: FxMap<u32, RTy>,
}

/// One checked body (80 bytes): its source, its region counts, slice ranges
/// into [`FactsArenas`], and boxed rare tables when non-empty.
pub struct BodyFacts {
    pub source: (u32, u32),
    pub universals: u32,
    pub vars: u32,
    pub hidden: (u32, u32),
    pub edges: (u32, u32),
    pub nodes: (u32, u32),
    pub locals: (u32, u32),
    pub callees: (u32, u32),
    pub receivers: (u32, u32),
    pub per_use: (u32, u32),
    /// Rarely-populated per-body tables, boxed only when non-empty.
    pub rare: Option<Box<RareFacts>>,
}

impl BodyFacts {
    /// Finalizes `rec` and `g` into `arenas`, resetting `rec` for reuse by
    /// the next body without freeing its buffers.
    pub fn finish_into(
        source: (u32, u32),
        g: &Graph,
        rec: &mut Recorder,
        arenas: &mut FactsArenas,
    ) -> BodyFacts {
        let raised = if g.assumptions.is_empty() || g.hidden.is_empty() {
            Vec::new()
        } else {
            let mut raised: Vec<(u32, u32)> = (g.raised().into_iter())
                .flat_map(|(late, above)| above.into_iter().map(move |long| (late, long)))
                .collect();
            raised.sort_unstable();
            raised
        };
        let has_rare = !raised.is_empty()
            || !rec.operands.is_empty()
            || !rec.own_blocks.is_empty()
            || !rec.capture_at.is_empty()
            || !rec.capture_loans.is_empty()
            || !rec.for_results.is_empty()
            || !rec.try_results.is_empty()
            || !rec.await_results.is_empty()
            || !rec.deref_steps.is_empty()
            || !rec.coerce_steps.is_empty()
            || !rec.closure_sigs.is_empty()
            || !rec.receiver_formals.is_empty();
        let rare = has_rare.then(|| {
            Box::new(RareFacts {
                raised,
                operands: rec
                    .operands
                    .iter()
                    .map(|&(a, r)| (g.number(a), g.number(r)))
                    .collect(),
                own_blocks: std::mem::take(&mut rec.own_blocks),
                capture_at: std::mem::take(&mut rec.capture_at),
                capture_loans: std::mem::take(&mut rec.capture_loans),
                for_results: std::mem::take(&mut rec.for_results),
                try_results: std::mem::take(&mut rec.try_results),
                await_results: std::mem::take(&mut rec.await_results),
                deref_steps: std::mem::take(&mut rec.deref_steps),
                coerce_steps: std::mem::take(&mut rec.coerce_steps),
                closure_sigs: std::mem::take(&mut rec.closure_sigs)
                    .into_iter()
                    .map(|(id, rgs)| (id, rgs.into_iter().map(|r| g.number(r)).collect()))
                    .collect(),
                receiver_formals: std::mem::take(&mut rec.receiver_formals),
            })
        });

        let hidden_start = arenas.hidden.len() as u32;
        arenas
            .hidden
            .extend(g.hidden.iter().map(|h| h.placeholder && h.scope.is_none()));
        let hidden = (hidden_start, arenas.hidden.len() as u32);

        let edges_start = arenas.edges.len() as u32;
        arenas.edges.extend(
            g.edges
                .iter()
                .map(|e| (g.number(e.long), g.number(e.short))),
        );
        let edges = (edges_start, arenas.edges.len() as u32);

        if rec.nodes.entries.len() > 1 {
            rec.nodes.entries.sort_unstable_by_key(|&(k, _)| k);
        }
        let nodes_start = arenas.nodes.len() as u32;
        arenas.nodes.extend_from_slice(&rec.nodes.entries);
        let nodes = (nodes_start, arenas.nodes.len() as u32);

        if rec.locals.len() > 1 {
            rec.locals.sort_unstable_by_key(|&(k, _)| k);
        }
        let locals_start = arenas.locals.len() as u32;
        arenas.locals.extend_from_slice(&rec.locals);
        let locals = (locals_start, arenas.locals.len() as u32);

        if rec.callees.len() > 1 {
            rec.callees.sort_by_key(|&(k, _)| k);
            let mut w = 0usize;
            for r in 0..rec.callees.len() {
                let cur = rec.callees[r];
                if w > 0 && rec.callees[w - 1].0 == cur.0 {
                    rec.callees[w - 1].1 = cur.1;
                } else {
                    rec.callees[w] = cur;
                    w += 1;
                }
            }
            rec.callees.truncate(w);
        }
        let callees_start = arenas.callees.len() as u32;
        arenas.callees.extend_from_slice(&rec.callees);
        let callees = (callees_start, arenas.callees.len() as u32);

        let receivers_start = arenas.receivers.len() as u32;
        arenas.receivers.extend(
            rec.receivers
                .iter()
                .map(|&(a, r)| (g.number(a), g.number(r))),
        );
        let receivers = (receivers_start, arenas.receivers.len() as u32);

        let per_use_start = arenas.per_use.len() as u32;
        arenas
            .per_use
            .extend(rec.per_use.iter().map(|&a| g.number(a)));
        let s = per_use_start as usize;
        if arenas.per_use.len() > s + 1 {
            arenas.per_use[s..].sort_unstable();
            let mut w = s + 1;
            for r in s + 1..arenas.per_use.len() {
                if arenas.per_use[r] != arenas.per_use[w - 1] {
                    arenas.per_use[w] = arenas.per_use[r];
                    w += 1;
                }
            }
            arenas.per_use.truncate(w);
        }
        let per_use = (per_use_start, arenas.per_use.len() as u32);

        rec.reset();
        BodyFacts {
            source,
            universals: g.universals,
            vars: g.vars,
            hidden,
            edges,
            nodes,
            locals,
            callees,
            receivers,
            per_use,
            rare,
        }
    }

    /// The number of graph regions.
    #[inline]
    pub fn count(&self) -> usize {
        2 + self.universals as usize + self.vars as usize + (self.hidden.1 - self.hidden.0) as usize
    }

    /// A lightweight read view pairing this body's ranges with `arenas`.
    #[inline]
    pub fn view<'a>(&'a self, arenas: &'a FactsArenas) -> BodyView<'a> {
        BodyView { body: self, arenas }
    }
}

/// A lightweight `Copy` view of one checked body's facts in [`FactsArenas`].
#[derive(Clone, Copy)]
pub struct BodyView<'a> {
    pub body: &'a BodyFacts,
    pub arenas: &'a FactsArenas,
}

impl<'a> BodyView<'a> {
    #[inline]
    pub fn source(self) -> (u32, u32) {
        self.body.source
    }

    #[inline]
    pub fn universals(self) -> u32 {
        self.body.universals
    }

    #[inline]
    pub fn hidden(self) -> &'a [bool] {
        let (lo, hi) = self.body.hidden;
        &self.arenas.hidden[lo as usize..hi as usize]
    }

    #[inline]
    pub fn edges(self) -> &'a [(u32, u32)] {
        let (lo, hi) = self.body.edges;
        &self.arenas.edges[lo as usize..hi as usize]
    }

    #[inline]
    pub fn nodes(self) -> &'a [(u32, NodeFacts)] {
        let (lo, hi) = self.body.nodes;
        &self.arenas.nodes[lo as usize..hi as usize]
    }

    #[inline]
    pub fn locals(self) -> &'a [(u32, RTy)] {
        let (lo, hi) = self.body.locals;
        &self.arenas.locals[lo as usize..hi as usize]
    }

    #[inline]
    pub fn callees(self) -> &'a [(u32, RTy)] {
        let (lo, hi) = self.body.callees;
        &self.arenas.callees[lo as usize..hi as usize]
    }

    #[inline]
    pub fn receivers(self) -> &'a [(u32, u32)] {
        let (lo, hi) = self.body.receivers;
        &self.arenas.receivers[lo as usize..hi as usize]
    }

    #[inline]
    pub fn per_use(self) -> &'a [u32] {
        let (lo, hi) = self.body.per_use;
        &self.arenas.per_use[lo as usize..hi as usize]
    }

    #[inline]
    pub fn raised(self) -> &'a [(u32, u32)] {
        self.body
            .rare
            .as_deref()
            .map_or(&[], |r| r.raised.as_slice())
    }

    #[inline]
    pub fn operands(self) -> &'a [(u32, u32)] {
        self.body
            .rare
            .as_deref()
            .map_or(&[], |r| r.operands.as_slice())
    }

    #[inline]
    pub fn own_block(self, node: u32) -> Option<&'a NodeFacts> {
        self.body
            .rare
            .as_deref()
            .and_then(|r| r.own_blocks.get(&node))
    }

    #[inline]
    pub fn for_result(self, node: u32) -> Option<RTy> {
        self.body
            .rare
            .as_deref()
            .and_then(|r| r.for_results.get(&node).copied())
    }

    #[inline]
    pub fn try_result(self, node: u32) -> Option<(RTy, RTy)> {
        self.body
            .rare
            .as_deref()
            .and_then(|r| r.try_results.get(&node).copied())
    }

    #[inline]
    pub fn await_result(self, node: u32) -> Option<(RTy, RTy)> {
        self.body
            .rare
            .as_deref()
            .and_then(|r| r.await_results.get(&node).copied())
    }

    #[inline]
    pub fn has_coerce_steps(self) -> bool {
        self.body
            .rare
            .as_deref()
            .is_some_and(|r| !r.coerce_steps.is_empty())
    }

    #[inline]
    pub fn has_steps(self) -> bool {
        self.body
            .rare
            .as_deref()
            .is_some_and(|r| !r.deref_steps.is_empty() || !r.coerce_steps.is_empty())
    }

    #[inline]
    pub fn deref_steps(self, node: u32) -> Option<&'a [(Rg, RTy)]> {
        self.body
            .rare
            .as_deref()
            .and_then(|r| r.deref_steps.get(&node).map(Vec::as_slice))
    }

    #[inline]
    pub fn coerce_steps(self, node: u32) -> Option<&'a [(Rg, RTy)]> {
        self.body
            .rare
            .as_deref()
            .and_then(|r| r.coerce_steps.get(&node).map(Vec::as_slice))
    }

    #[inline]
    pub fn capture_loan(self, source: u32, seen: u32) -> Option<Rg> {
        let rare = self.body.rare.as_deref()?;
        let &(start, end) = rare.capture_at.get(&source)?;
        let at = start + seen - 1;
        (at < end).then(|| rare.capture_loans[at as usize])
    }

    #[inline]
    pub fn closure_sig(self, id: u32) -> Option<&'a [u32]> {
        self.body
            .rare
            .as_deref()
            .and_then(|r| r.closure_sigs.get(&id).map(Vec::as_slice))
    }

    #[inline]
    pub fn receiver_formal(self, node: u32) -> Option<RTy> {
        self.body
            .rare
            .as_deref()
            .and_then(|r| r.receiver_formals.get(&node).copied())
    }

    /// The number of graph regions.
    #[inline]
    pub fn count(self) -> usize {
        self.body.count()
    }

    /// A tagged region's graph number.
    #[inline]
    pub fn number(self, rg: Rg) -> u32 {
        super::graph::number(self.body.universals, self.body.vars, rg)
    }

    /// Whether a numbered region holds every point of the body: `'static`,
    /// a universal or a placeholder.
    #[inline]
    pub fn is_rigid(self, number: u32) -> bool {
        let first_var = 2 + self.body.universals;
        let first_hidden = first_var + self.body.vars;
        number == 0
            || (2..first_var).contains(&number)
            || (number >= first_hidden && self.hidden()[(number - first_hidden) as usize])
    }

    #[inline]
    pub fn node(self, node: u32) -> Option<&'a NodeFacts> {
        let slice = self.nodes();
        if slice.len() <= 8 {
            for (k, v) in slice {
                if *k == node {
                    return Some(v);
                }
            }
            return None;
        }
        slice
            .binary_search_by_key(&node, |&(k, _)| k)
            .ok()
            .map(|i| &slice[i].1)
    }

    #[inline]
    pub fn local(self, def: u32) -> Option<RTy> {
        let slice = self.locals();
        if slice.len() <= 8 {
            for &(k, v) in slice {
                if k == def {
                    return Some(v);
                }
            }
            return None;
        }
        slice
            .binary_search_by_key(&def, |&(k, _)| k)
            .ok()
            .map(|i| slice[i].1)
    }

    #[inline]
    pub fn callee(self, node: u32) -> Option<RTy> {
        let slice = self.callees();
        if slice.len() <= 8 {
            for &(k, v) in slice {
                if k == node {
                    return Some(v);
                }
            }
            return None;
        }
        slice
            .binary_search_by_key(&node, |&(k, _)| k)
            .ok()
            .map(|i| slice[i].1)
    }

    /// Pushes the graph numbers of the free regions a value of type `ty`
    /// can hold, deduplicated, in first
    /// appearance order, `'static` and the local region omitted.
    pub fn regions_of(self, rt: &RTypes, ty: RTy, out: &mut Vec<u32>) {
        if ty == NONE {
            return;
        }
        let from = out.len();
        // A short list is searched; a long one (a closure environment's
        // regions, one per capture) is indexed.
        let mut seen: Option<crate::names::FxMap<u32, ()>> = None;
        let mut push = |n: u32, out: &mut Vec<u32>| {
            if n <= 1 {
                return;
            }
            let found = match out.len() - from {
                len if len < 16 => out[from..].contains(&n),
                _ => {
                    let map =
                        seen.get_or_insert_with(|| out[from..].iter().map(|&m| (m, ())).collect());
                    map.insert(n, ()).is_some()
                }
            };
            if !found {
                out.push(n);
            }
        };
        rt.visit_live(ty, 0, &mut |region: Region, _| {
            if region.as_bound().is_some() {
                return;
            }
            if let Some(rg) = region.as_var() {
                push(self.number(rg), out);
            }
        });
        let Some(rare) = self.body.rare.as_deref() else {
            return;
        };
        if rare.closure_sigs.is_empty() {
            return;
        }
        let mut ids = Vec::new();
        rt.live_closures(ty, &mut ids);
        for id in ids {
            for &n in rare.closure_sigs.get(&id).into_iter().flatten() {
                push(n, out);
            }
        }
    }
}

/// The retained facts of a crate: its region types and each checked body
/// in the region check's order.
pub struct Retained {
    pub rt: RTypes,
    pub bodies: Vec<BodyFacts>,
    pub arenas: FactsArenas,
    /// The canonical regions of the bodies' identities.
    pub canon: super::ident::Canon,
    /// The regions the defining bodies' checks chose for the hidden types
    /// ([`super::published`]).
    pub hidden: super::published::Slots,
}

impl Retained {
    pub fn new(rt: RTypes, bodies: Vec<BodyFacts>, arenas: FactsArenas) -> Retained {
        let canon = super::ident::Canon::new(&bodies);
        Retained {
            rt,
            bodies,
            arenas,
            canon,
            hidden: Vec::new(),
        }
    }

    /// No facts: identities are erased types.
    pub fn empty() -> Retained {
        Retained::new(RTypes::new(), Vec::new(), FactsArenas::new())
    }

    /// The borrows of promoted constant storage, by node key.
    pub fn promoted(&self) -> FxMap<u64, ()> {
        let mut out = FxMap::default();
        for body in &self.bodies {
            let (lo, hi) = body.nodes;
            for &(node, n) in &self.arenas.nodes[lo as usize..hi as usize] {
                if n.promoted() {
                    out.insert(crate::names::node_key(body.source.0, node), ());
                }
            }
        }
        out
    }

    /// The borrows in extending contexts, whose temporaries live to the
    /// end of the enclosing block, by node key.
    pub fn extended(&self) -> FxMap<u64, ()> {
        let mut out = FxMap::default();
        for body in &self.bodies {
            let (lo, hi) = body.nodes;
            for &(node, n) in &self.arenas.nodes[lo as usize..hi as usize] {
                if n.extended() && !n.promoted() {
                    out.insert(crate::names::node_key(body.source.0, node), ());
                }
            }
        }
        out
    }

    /// The adjustments the region check's coercions make, by node key: a
    /// reborrow, or the constraint of a value to a differing type; or the
    /// move in place of type checking's reborrow.
    pub fn coercions(&self) -> FxMap<u64, Coercion> {
        let mut out = FxMap::default();
        for body in &self.bodies {
            let (lo, hi) = body.nodes;
            for &(node, n) in &self.arenas.nodes[lo as usize..hi as usize] {
                let kind = if n.cast() {
                    continue;
                } else if n.reborrow != NONE {
                    Coercion::Adjust(AdjustKind::Reborrow)
                } else if n.relate() {
                    Coercion::Adjust(AdjustKind::Equality)
                } else if n.moved() {
                    Coercion::Move
                } else {
                    continue;
                };
                out.insert(crate::names::node_key(body.source.0, node), kind);
            }
        }
        out
    }
}
