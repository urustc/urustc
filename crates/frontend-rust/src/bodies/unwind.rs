//! Unwind edges: in a body built for LowIR, a call that may unwind ends
//! its block with an edge to its cleanup ([`Term::Unwind`]), and in an
//! unwinding session the destruction at a scope's exit is followed by a
//! cleanup point ([`Term::Cleanup`]), as the reference's body IR has
//! them.
//!
//! Each edge's cleanup chain destroys, innermost first, what leaving
//! every scope would at that point: the pending owning temporaries and
//! the owning storage, but the call's own result and what the exit
//! before a cleanup point destroyed. The chains are blocks after the
//! body's others, in their edges' block order, each ending in the body's
//! resume block
//! ([`Term::Resume`], allocated at the first edge). An edge without
//! anything to destroy goes to the resume block itself.
//!
//! In a hosted unit the chains share their ends: an edge's goes on in the
//! chain of the last edge every way here passes, from the first place that
//! both destroy and nothing changed since ([`Builder::share_chain`]). What
//! a place still holds is then known where it is destroyed. Once a body has
//! repeated its cleanup [`REPEATS`] times over for that, its edges share
//! changed places too and drop flags tell. A body's cleanup so grows with
//! its owned values, not with its calls times them.
//!
//! Under `--panic=abort` only a call that can carry a foreign unwind has
//! an edge: of a foreign function or through a function pointer with an
//! unwinding C ABI. Under `--panic=unwind` every call of the Rust or an
//! unwinding C ABI has one, a constructor's and a diverging one's too,
//! and so does every checked statement (an integer operation, an index),
//! whose failure panics through the runtime.

use super::build::Builder;
use super::extended::Entry;
use super::{Block, Place, StmtKind, Term};
use crate::names::{FxMap, NONE};
use crate::syntax::NodeId;
use crate::types::ty::{TyId, TyKind};

/// How often a body may destroy its owned values in cleanup chains, on
/// average, to keep drop flags out of them, past the first [`FREE`] parts.
const REPEATS: u32 = 2;
const FREE: u32 = 64;

/// Which calls and exits of a LowIR body have unwind edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edges {
    /// A body built for checking alone.
    #[default]
    None,
    /// `--panic=abort`: the calls that can carry a foreign unwind.
    Abort,
    /// `--panic=unwind`: every unwinding call and cleanup point.
    Unwind,
}

/// An unwind edge of the body being built.
#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    block: u32,
    /// Its chain's first link, or [`NONE`].
    chain: u32,
    /// How many of the body's statements come before it.
    stmts: u32,
    /// The last edge every way to this one passes, or [`NONE`], how many it
    /// passes, and one of them further back ([`Chains::common`]).
    before: u32,
    depth: u32,
    jump: u32,
}

/// A place a cleanup chain destroys and the chain after it.
#[derive(Clone, Copy, Debug)]
struct Link {
    place: Place,
    next: u32,
    /// The chain's length from here.
    length: u32,
    /// Whether the chain's block ends before it: an edge leads here, or
    /// several places go on here.
    begins: bool,
    /// Whether another link goes on here.
    entered: bool,
    /// The block it begins once built, or [`NONE`].
    block: u32,
}

/// The unwind edges of the body being built and their chains.
#[derive(Debug, Default)]
pub(super) struct Chains {
    edges: Vec<Edge>,
    links: Vec<Link>,
    /// Per block, the last edge every way to it known so far passes, or
    /// [`NONE`].
    anchors: Vec<u32>,
    /// What the edge being built destroys, innermost first.
    places: Vec<Place>,
    /// Per owner, the statement that last changed its initialization, of
    /// the first `scanned`.
    changed: FxMap<Place, u32>,
    scanned: u32,
    /// Per owner that fields were moved out of, how many parts its
    /// destruction has, and the types it is destroyed field by field in.
    widths: FxMap<Place, u32>,
    opened: FxMap<(Place, TyId), ()>,
    /// The parts of every place some chain destroys, and how many the
    /// chains repeat.
    parts: u32,
    repeated: u32,
}

impl Chains {
    pub(super) fn clear(&mut self) {
        self.edges.clear();
        self.links.clear();
        self.anchors.clear();
        self.changed.clear();
        self.scanned = 0;
        self.widths.clear();
        self.opened.clear();
        (self.parts, self.repeated) = (0, 0);
    }

    /// Counts a new block.
    pub(super) fn block(&mut self) {
        self.anchors.push(NONE);
    }

    /// Records a way to `block` from block `from` (or [`NONE`], an unknown
    /// one), the `first` or another.
    pub(super) fn enter(&mut self, block: u32, from: u32, first: bool) {
        let here = match from {
            NONE => NONE,
            from => self.anchors[from as usize],
        };
        let known = self.anchors[block as usize];
        self.anchors[block as usize] = match first {
            true => here,
            false => self.common(known, here),
        };
    }

    /// The last edge that both `a` and `b` are or pass.
    fn common(&self, mut a: u32, mut b: u32) -> u32 {
        let depth = |e: u32| self.edges.get(e as usize).map_or(0, |e| e.depth);
        while a != b {
            if depth(a) < depth(b) {
                std::mem::swap(&mut a, &mut b);
            }
            // (Edges of one depth jump equally far.)
            let from = self.edges[a as usize];
            if depth(a) > depth(b) {
                let far = depth(from.jump) >= depth(b);
                a = if far { from.jump } else { from.before };
            } else {
                let to = self.edges[b as usize];
                (a, b) = match from.jump == to.jump {
                    true => (from.before, to.before),
                    false => (from.jump, to.jump),
                };
            }
        }
        a
    }

    /// Adds an edge from `block` with `chain`, after `stmts` statements;
    /// the ways to its next block pass it.
    fn edge(&mut self, block: u32, next: u32, chain: u32, stmts: u32) {
        let before = self.anchors[block as usize];
        let of = |e: u32| {
            self.edges
                .get(e as usize)
                .map_or((0, NONE), |e| (e.depth, e.jump))
        };
        let (depth, jump) = of(before);
        let (middle, far) = of(jump);
        let jump = match depth - middle == middle - of(far).0 && before != NONE {
            true => far,
            false => before,
        };
        self.anchors[next as usize] = self.edges.len() as u32;
        self.edges.push(Edge {
            block,
            chain,
            stmts,
            before,
            depth: depth + 1,
            jump,
        });
    }

    /// The chain that destroys the places, but the last ones, which `rest`
    /// destroys.
    fn link(&mut self, own: usize, rest: u32) -> u32 {
        let mut chain = rest;
        for i in (0..own).rev() {
            let mut length = 1;
            if chain != NONE {
                let next = &mut self.links[chain as usize];
                next.begins |= std::mem::replace(&mut next.entered, true);
                length += next.length;
            }
            self.links.push(Link {
                place: self.places[i],
                next: chain,
                length,
                begins: false,
                entered: false,
                block: NONE,
            });
            chain = self.links.len() as u32 - 1;
        }
        if chain != NONE {
            self.links[chain as usize].begins = true;
        }
        chain
    }
}

impl Builder<'_> {
    /// Ends the current block after call `value` with an unwind edge if
    /// the call may unwind.
    pub(super) fn call_edge(&mut self, value: u32, signature: TyId, callee: u32, source: NodeId) {
        if self.edges == super::Edges::None || !self.drops || !self.live() {
            return;
        }
        let TyKind::Function { c_abi, .. } = self.typed.types.kind(signature) else {
            return;
        };
        let edge = match self.edges {
            super::Edges::Unwind => c_abi.is_rust() || c_abi.unwinds(),
            _ => c_abi.unwinds() && self.foreign_callee(callee),
        };
        if !edge {
            return;
        }
        // The call's result is not made yet when it unwinds.
        let floor = match self.owned.last() {
            Some(last) if last.value == value => self.owned.len() - 1,
            _ => self.owned.len(),
        };
        self.unwind_edge(false, (self.depth(), floor as u32, NONE), source);
    }

    /// Ends the current block after a checked statement (an integer
    /// operation's overflow or divisor test, an index's bound) with an
    /// unwind edge under `--panic=unwind`: its failure panics through the
    /// runtime (the reference's `binary Plus`, `project` of an index).
    pub(super) fn check_edge(&mut self, source: NodeId) {
        if self.edges != super::Edges::Unwind || !self.drops || !self.live() {
            return;
        }
        let floor = self.owned.len() as u32;
        self.unwind_edge(false, (self.depth(), floor, NONE), source);
    }

    /// Whether evaluating `rvalue` checks its integer operands: `+ - * /
    /// % << >>`, and a signed negation of no literal.
    pub(super) fn checks(&self, rvalue: super::Rvalue) -> bool {
        use crate::syntax::BinOp;
        use crate::types::ty::as_int;
        match rvalue {
            super::Rvalue::Binary { op, left, .. } => {
                matches!(
                    op,
                    BinOp::Add
                        | BinOp::Sub
                        | BinOp::Mul
                        | BinOp::Div
                        | BinOp::Rem
                        | BinOp::Shl
                        | BinOp::Shr
                ) && as_int(self.value_ty(left)).is_some()
            }
            super::Rvalue::Unary {
                negate: true,
                literal: false,
                operand,
            } => as_int(self.value_ty(operand)).is_some_and(|i| i.is_signed()),
            _ => false,
        }
    }

    /// Whether `callee` is a foreign function or a function pointer.
    fn foreign_callee(&self, callee: u32) -> bool {
        let mut ty = self.value_ty(callee);
        while let TyKind::Reference { referent, .. } = self.typed.types.kind(ty) {
            ty = referent;
        }
        match self.typed.types.kind(ty) {
            TyKind::FnItem { def, .. } => self.k.foreign.contains_key(&def),
            TyKind::Function { .. } => true,
            _ => false,
        }
    }

    /// A cleanup point after an exit's destruction in an unwinding
    /// session: its chain keeps the storage below `depth`, the owning
    /// temporaries below `floor` and an exited scope's `kept` result.
    pub(super) fn cleanup_point(&mut self, depth: u32, floor: u32, kept: u32, source: NodeId) {
        if self.edges == super::Edges::Unwind && self.drops && self.live() {
            self.unwind_edge(true, (depth, floor, kept), source);
        }
    }

    /// Runs exit `f` with its interrupted result `(value, local)`
    /// ([`Builder::interrupted`]).
    pub(super) fn interrupting(&mut self, result: (u32, u32), f: impl FnOnce(&mut Self)) {
        self.interrupted = result;
        f(self);
        self.interrupted = (NONE, NONE);
    }

    /// Whether an exit's destruction is followed by cleanup points.
    pub(super) fn cleans_up(&self) -> bool {
        self.edges == super::Edges::Unwind && self.drops && self.live()
    }

    /// Whether the unit is a hosted one, whose cleanup chains share their
    /// ends.
    pub(super) fn shares_chains(&self) -> bool {
        self.k.hosted && self.typed.layouts.source
    }

    fn unwind_edge(&mut self, split: bool, keep: (u32, u32, u32), source: NodeId) {
        if self.resume == NONE {
            self.resume = self.alloc_block();
            let at = self.out.stmts.len() as u32;
            let block = &mut self.out.blocks[(self.base_block + self.resume) as usize];
            *block = Block {
                first: at,
                end: at,
                term: Term::Resume,
                source: self.body_root.index(),
            };
        }
        let resume = self.resume;
        let next = self.alloc_block();
        self.chains.places.clear();
        self.chain_of(keep);
        let (own, rest) = match self.shares_chains() {
            true => self.share_chain(),
            false => (self.chains.places.len(), NONE),
        };
        let chain = self.chains.link(own, rest);
        let block = self.cursor;
        let term = match split {
            false => Term::Unwind {
                next,
                cleanup: resume,
                resume,
            },
            true => Term::Cleanup {
                next,
                cleanup: resume,
                resume,
            },
        };
        self.terminate(term, source);
        let stmts = self.out.stmts.len() as u32;
        self.chains.edge(block, next, chain, stmts);
        self.switch_to(next, source);
    }

    /// How many of the current edge's places its chain destroys itself, and
    /// the chain that destroys the others: the longest end of the chain of
    /// the last edge every way here passes that destroys the same places,
    /// none of them stored to, moved out of or destroyed since. What is
    /// initialized at either edge is so the same. Past the body's budget
    /// for repeating places, they may have changed.
    fn share_chain(&mut self) -> (usize, u32) {
        let count = self.chains.places.len();
        let anchor = self.chains.anchors[self.cursor as usize];
        let Some(&Edge { chain, stmts, .. }) = self.chains.edges.get(anchor as usize) else {
            self.chains.parts += count as u32;
            return (count, NONE);
        };
        if count == 0 || chain == NONE {
            self.chains.parts += count as u32;
            return (count, NONE);
        }
        self.scan_changes(stmts);
        let chains = &self.chains;
        let mut at = chain;
        while chains.links[at as usize].length as usize > count {
            at = chains.links[at as usize].next;
        }
        let first = count - chains.links[at as usize].length as usize;
        let (mut own, mut rest) = (first, at);
        // What is left to share when places that changed are not repeated.
        let mut same = (first, at);
        for (i, place) in chains.places.iter().enumerate().skip(first) {
            let link = chains.links[at as usize];
            at = link.next;
            if link.place != *place {
                (own, rest) = (i + 1, at);
                same = (own, rest);
            } else if chains.changed.get(place).is_some_and(|&s| s >= stmts) {
                (own, rest) = (i + 1, at);
            }
        }
        let repeats = chains.places[same.0..own].iter();
        let repeats: u32 = repeats
            .map(|place| chains.widths.get(place).map_or(1, |width| 1 + width))
            .sum();
        let chains = &mut self.chains;
        chains.parts += same.0 as u32;
        if chains.repeated + repeats > FREE + REPEATS * chains.parts {
            return same;
        }
        chains.repeated += repeats;
        (own, rest)
    }

    /// Records the owners whose initialization the statements from `first`
    /// on may change.
    fn scan_changes(&mut self, first: u32) {
        let mut chains = std::mem::take(&mut self.chains);
        for at in first.max(chains.scanned)..self.out.stmts.len() as u32 {
            let place = match self.out.stmts[at as usize].kind {
                StmtKind::Store { place, .. } | StmtKind::Drop { place, .. } => place,
                StmtKind::Live(local) | StmtKind::Dead(local) => Place::Local(local),
                StmtKind::Value(v) => {
                    let value = self.out.values[(self.base_value + v) as usize];
                    match value.rvalue {
                        super::Rvalue::Read(place) if self.may_move(value.ty) => place,
                        _ => continue,
                    }
                }
                _ => continue,
            };
            let owner = self.owner_of(place);
            // No scope destroys a static.
            if matches!(owner, Place::Static(_)) {
                continue;
            }
            chains.changed.insert(owner, at);
            self.open_owner(&mut chains, owner, place);
        }
        chains.scanned = self.out.stmts.len() as u32;
        self.chains = chains;
    }

    /// Counts the parts `owner` is destroyed in once `place`, in it, was
    /// moved: the other fields around it.
    fn open_owner(&self, chains: &mut Chains, owner: Place, mut place: Place) {
        while let Place::Projection(p) = place {
            place = self.out.projections[(self.base_projection + p) as usize].base;
            let ty = self.place_ty(place);
            if chains.opened.insert((owner, ty), ()).is_none() {
                let mut fields = Vec::new();
                crate::drops::fields_of(self.typed, ty, &mut fields);
                *chains.widths.entry(owner).or_default() += fields.len() as u32;
                chains.parts += fields.len() as u32;
            }
        }
    }

    /// The local, static or temporary `place` is in or behind.
    fn owner_of(&self, mut place: Place) -> Place {
        while let Place::Projection(p) = place {
            place = self.out.projections[(self.base_projection + p) as usize].base;
        }
        place
    }

    /// Whether reading a value of type `ty` may move it: of any but the
    /// simplest `Copy` types.
    fn may_move(&self, ty: TyId) -> bool {
        !matches!(
            self.typed.types.kind(ty),
            TyKind::Reference { mutable: false, .. }
                | TyKind::Pointer { .. }
                | TyKind::Function { .. }
                | TyKind::FnItem { .. }
        ) && !crate::types::ty::is_scalar_param(ty)
    }

    /// Records the places leaving every scope destroys, innermost first:
    /// an exited scope's kept result, the owning temporaries below
    /// `floor` by storage depth then evaluation order, each after the
    /// storage stacked after it, and the owning storage below `depth`.
    fn chain_of(&mut self, (depth, floor, kept): (u32, u32, u32)) {
        let (result, destination) = self.interrupted;
        if kept != NONE && !self.is_consumed(kept) && self.needs_drop(self.value_ty(kept)) {
            self.chains.places.push(super::superlet::owned_place(kept));
        }
        let mut temps = std::mem::take(&mut self.exit_temps);
        let floor = (floor as usize).min(self.owned.len());
        self.exit_order(0..floor, |v| v == kept || v == result, &mut temps);
        let mut pending = temps.len();
        let top = (depth as usize).min(self.s.stack.len());
        for at in (0..=top).rev() {
            while pending > 0 && temps[pending - 1].depth as usize >= at {
                pending -= 1;
                let place = super::superlet::owned_place(temps[pending].value);
                self.chains.places.push(place);
            }
            if at == 0 {
                break;
            }
            match self.entry_at(at - 1) {
                Entry::Local(local) if local != destination && self.owning_local(local) => {
                    self.chains.places.push(Place::Local(local));
                }
                Entry::Local(_) => {}
                Entry::Extended(entry) => self.chain_extended(entry),
                Entry::Mark => {
                    let at = at as u32 - 1;
                    let first = self.pending_from(at);
                    for i in (first..self.pending_from(at + 1)).rev() {
                        self.chain_extended(self.pending_ext[i].1);
                    }
                }
            }
        }
        self.exit_temps = temps;
    }

    fn chain_extended(&mut self, entry: u32) {
        if self.owns_extended(entry) {
            self.chains.places.push(super::ExtLink::root(entry));
        }
    }

    /// The end of a body returning `v`: its parameters' storage ends. In
    /// an unwinding session an owning result, which belongs to the
    /// caller, makes the parameters' scope followed by cleanup points as
    /// owning parameters do ([`Self::end_storage`]).
    pub(super) fn body_end(&mut self, v: u32, root: NodeId) {
        if self.cleans_up()
            && v != NONE
            && self.needs_drop(self.value_ty(v))
            && !self.owning_above(0)
        {
            self.consume(v);
            let floor = self.owned.len() as u32;
            self.cleanup_point(0, floor, NONE, root);
            self.end_storage(0, root);
            self.cleanup_point(0, floor, NONE, root);
        } else {
            self.end_storage(0, root);
        }
        self.terminate(Term::Return(v), root);
    }

    /// Builds the body's cleanup chains after its other blocks: a block for
    /// each run of places that only the one before leads to.
    pub(super) fn finish_chains(&mut self) {
        let mut edges = std::mem::take(&mut self.chains.edges);
        let mut links = std::mem::take(&mut self.chains.links);
        // The chains are numbered by their edges' blocks.
        edges.sort_unstable_by_key(|e| e.block);
        for e in &edges {
            let at = (self.base_block + e.block) as usize;
            let source = NodeId::from_index(self.out.blocks[at].source);
            let mut link = e.chain;
            let first = match links.get(link as usize) {
                None => self.resume,
                Some(known) if known.block != NONE => known.block,
                Some(_) => self.alloc_block(),
            };
            match &mut self.out.blocks[at].term {
                Term::Unwind { cleanup, .. } | Term::Cleanup { cleanup, .. } => *cleanup = first,
                _ => unreachable!("an unwind edge"),
            }
            let mut block = first;
            while link != NONE && links[link as usize].block == NONE {
                links[link as usize].block = block;
                self.s.reached[block as usize] = true;
                self.switch_to(block, source);
                block = loop {
                    let Link { place, next, .. } = links[link as usize];
                    let replace = false;
                    self.emit(StmtKind::Drop { place, replace }, source);
                    link = next;
                    match links.get(link as usize) {
                        None => break self.resume,
                        Some(next) if next.block != NONE => break next.block,
                        Some(next) if next.begins => break self.alloc_block(),
                        Some(_) => {}
                    }
                };
                self.jump(block, source);
            }
        }
        (self.chains.edges, self.chains.links) = (edges, links);
        self.chains.clear();
        self.resume = NONE;
    }
}
