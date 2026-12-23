//! Unwind edges (PA40): in a body built for LowIR, a call that may unwind
//! ends its block with an edge to its cleanup ([`Term::Unwind`]), and in
//! an unwinding session the destruction at a scope's exit is followed by
//! a cleanup point ([`Term::Cleanup`]), as the reference's body IR has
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
//! In a hosted unit a chain destroys only what it has before the chain
//! of an edge that leads straight to its own, and goes on there
//! ([`Builder::share_chain`]): an array of `n` calls has `n` places to
//! destroy, not `n` lists of them.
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
use crate::names::NONE;
use crate::syntax::NodeId;
use crate::types::ty::{TyId, TyKind};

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

/// An unwind edge of the body being built: its block, its chain's own
/// places, `first..end` in [`Builder::chain_places`], the block of the
/// edge whose chain comes after them (or [`NONE`]), and the chain's block
/// once built.
#[derive(Clone, Copy, Debug)]
pub(super) struct Edge {
    block: u32,
    first: u32,
    end: u32,
    rest: u32,
    chain: u32,
}

/// The chain of the edge built last.
#[derive(Debug)]
pub(super) struct LastChain {
    /// What it destroys, last first, each place with the block of the
    /// edge whose chain begins with it (or [`NONE`]).
    places: Vec<(Place, u32)>,
    /// Where the edge goes without an unwind.
    next: u32,
}

impl Default for LastChain {
    fn default() -> LastChain {
        LastChain {
            places: Vec::new(),
            next: NONE,
        }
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
        let first = self.chain_places.len() as u32;
        self.chain_of(keep);
        let mut edge = Edge {
            block: self.cursor,
            first,
            end: self.chain_places.len() as u32,
            rest: NONE,
            chain: NONE,
        };
        if self.k.hosted && self.typed.layouts.source {
            self.share_chain(&mut edge, next);
        }
        self.edges_built.push(edge);
        let (cleanup, resume) = (resume, resume);
        let term = match split {
            false => Term::Unwind {
                next,
                cleanup,
                resume,
            },
            true => Term::Cleanup {
                next,
                cleanup,
                resume,
            },
        };
        self.terminate(term, source);
        self.switch_to(next, source);
    }

    /// Leaves `edge`, which returns to block `next`, the places its chain
    /// destroys before the longest chain of an earlier edge it can go on
    /// in: one that destroys the same places, none of them stored to,
    /// moved out of or destroyed since. The edge before must lead straight
    /// here, so that what is initialized at either is.
    fn share_chain(&mut self, edge: &mut Edge, next: u32) {
        let mut last = std::mem::take(&mut self.last_chain);
        let first = edge.first as usize;
        let mut kept = 0;
        if last.next == edge.block {
            let changed = self.changed_since(edge.block);
            let places = self.chain_places[first..].iter().rev();
            kept = (last.places.iter().zip(places))
                .take_while(|((a, _), b)| a == *b && !changed.contains(a))
                .count();
            while kept > 0 && last.places[kept - 1].1 == NONE {
                kept -= 1;
            }
        }
        last.places.truncate(kept);
        edge.rest = last.places.last().map_or(NONE, |place| place.1);
        self.chain_places.truncate(self.chain_places.len() - kept);
        edge.end = self.chain_places.len() as u32;
        let own = self.chain_places[first..].iter().rev();
        last.places.extend(own.map(|&place| (place, NONE)));
        if let Some(top) = last.places.last_mut().filter(|top| top.1 == NONE) {
            top.1 = edge.block;
        }
        last.next = next;
        self.last_chain = last;
    }

    /// The owners whose initialization the statements of `block`, the
    /// current one, may change.
    fn changed_since(&self, block: u32) -> Vec<Place> {
        let first = self.out.blocks[(self.base_block + block) as usize].first;
        let changed = self.out.stmts[first as usize..].iter().filter_map(|stmt| {
            let place = match stmt.kind {
                StmtKind::Store { place, .. } | StmtKind::Drop { place, .. } => place,
                StmtKind::Live(local) | StmtKind::Dead(local) => Place::Local(local),
                StmtKind::Value(v) => {
                    let value = self.out.values[(self.base_value + v) as usize];
                    match value.rvalue {
                        super::Rvalue::Read(place) if self.may_move(value.ty) => place,
                        _ => return None,
                    }
                }
                _ => return None,
            };
            Some(self.owner_of(place))
        });
        changed.collect()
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
            self.chain_places.push(super::superlet::owned_place(kept));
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
                self.chain_places.push(place);
            }
            if at == 0 {
                break;
            }
            match self.entry_at(at - 1) {
                Entry::Local(local) if local != destination && self.owning_local(local) => {
                    self.chain_places.push(Place::Local(local));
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
            self.chain_places.push(super::ExtLink::root(entry));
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

    /// Builds the body's cleanup chains after its other blocks: each
    /// edge's with places of its own becomes a block, which goes on in the
    /// chain it shares.
    pub(super) fn finish_chains(&mut self) {
        // The chains are numbered by their edges' blocks.
        let mut edges = std::mem::take(&mut self.edges_built);
        edges.sort_by_key(|e| e.block);
        for i in 0..edges.len() {
            let e = edges[i];
            // (An edge shares only the chain of one before it.)
            let rest = match edges[..i].binary_search_by_key(&e.rest, |e| e.block) {
                Ok(shared) => edges[shared].chain,
                Err(_) => self.resume,
            };
            let own = e.first < e.end;
            let chain = if own { self.alloc_block() } else { rest };
            edges[i].chain = chain;
            let at = (self.base_block + e.block) as usize;
            let source = NodeId::from_index(self.out.blocks[at].source);
            match &mut self.out.blocks[at].term {
                Term::Unwind { cleanup, .. } | Term::Cleanup { cleanup, .. } => *cleanup = chain,
                _ => unreachable!("an unwind edge"),
            }
            if !own {
                continue;
            }
            self.s.reached[chain as usize] = true;
            self.switch_to(chain, source);
            for i in e.first..e.end {
                let place = self.chain_places[i as usize];
                self.emit(
                    StmtKind::Drop {
                        place,
                        replace: false,
                    },
                    source,
                );
            }
            self.jump(rest, source);
        }
        self.edges_built = edges;
        self.edges_built.clear();
        self.chain_places.clear();
        self.last_chain.places.clear();
        self.last_chain.next = NONE;
        self.resume = NONE;
    }
}
