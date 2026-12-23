//! Borrowed scalar temporaries read where their operand is not known to
//! be available (PA17 `order/guard-temporaries`).
//!
//! A scalar temporary has no storage of its own: its operand serves its
//! reads, and each borrow stores it in the temporary's slot
//! ([`Lower::address`]; a guard's view of an rvalue scrutinee). The
//! operand serves a read only where the temporary's definition is known
//! to reach it: the definition's own block, or a block the entry reaches
//! along an edge a branch on a literal `bool` can take. A block reached
//! only through an untaken edge (a guard chain's success after `&&
//! false`) is still lowered, but a borrowed temporary it reads is stored
//! once at its definition instead: its borrows address that slot and its
//! reads there load it. An unborrowed temporary has no slot, so its
//! operand serves every read (PA11 `control/nested-side-effects`).
//!
//! A pattern input that a by-reference capture borrows
//! (`Bodies::placed`) is stored at its definition too, once it is
//! evaluated: the decision's tests and by-value captures read that slot
//! and its borrows address it (PA13, the reference's order;
//! `student.tests/pa13/borrowed-scalar-input.rs`).
//!
//! Lowering's existing pre-pass loops collect the candidates. A body
//! with one walks its blocks once; only a body that also has an unknown
//! block scans its executable statements for the candidates' definitions
//! and the unknown blocks for their operands.

use super::Lower;
use super::aggr::Repr;
use super::func::Frame;
use crate::bodies::{Rvalue, StmtKind, Term};
use crate::lowir::{Inst, Operand};
use crate::names::NONE;
use crate::types::Scalar;

/// A candidate whose definition block is not yet found.
const PENDING: u32 = u32::MAX - 1;

impl Lower<'_> {
    /// Whether temporary `t` of the current body is a scalar.
    pub(super) fn scalar_temporary(&self, frame: Frame, t: u32) -> bool {
        let ty = self.b.values[frame.values + t as usize].ty;
        matches!(self.repr(ty), Some(Repr::Scalar(_)))
    }

    /// Marks the borrowed scalar temporaries of the current body
    /// (`f.temp_borrows`) that are pattern inputs a capture borrows or
    /// that a block of unknown reachability reads (`f.stored`), and the
    /// blocks of unknown reachability (`f.unknown`).
    pub(super) fn mark_stored_temporaries(&mut self, frame: Frame, values: usize, blocks: usize) {
        self.f.any_stored = false;
        if self.f.temp_borrows.is_empty() {
            return;
        }
        let unknown = self.unknown_blocks(frame, blocks);
        let any_unknown = unknown.contains(&true);
        if !any_unknown && self.f.temp_refs.is_empty() {
            self.f.unknown = unknown;
            return;
        }
        // Each candidate's definition block.
        let mut def = std::mem::take(&mut self.f.temp_defs);
        def.clear();
        def.resize(values, NONE);
        for &t in &self.f.temp_borrows {
            def[t as usize] = PENDING;
        }
        for &block in &self.f.order {
            let b = self.b.blocks[frame.blocks + block as usize];
            for stmt in &self.b.stmts[b.first as usize..b.end as usize] {
                if let StmtKind::Value(v) = stmt.kind
                    && def[v as usize] == PENDING
                {
                    def[v as usize] = block;
                }
            }
        }
        let mut stored = std::mem::take(&mut self.f.stored);
        stored.clear();
        stored.resize(values, false);
        // A pattern input a capture borrows, once its definition runs.
        for &t in &self.f.temp_refs {
            if !matches!(def[t as usize], NONE | PENDING) {
                stored[t as usize] = true;
                self.f.any_stored = true;
            }
        }
        let mut uses = std::mem::take(&mut self.f.use_scratch);
        for &block in &self.f.order {
            if !unknown[block as usize] {
                continue;
            }
            let b = self.b.blocks[frame.blocks + block as usize];
            uses.clear();
            for stmt in &self.b.stmts[b.first as usize..b.end as usize] {
                self.operand_uses(frame, stmt.kind, &mut uses);
            }
            self.term_uses(b.term, &mut uses);
            for &u in &uses {
                let at = def[u as usize];
                if at != NONE && at != block {
                    stored[u as usize] = true;
                    self.f.any_stored = true;
                }
            }
        }
        self.f.use_scratch = uses;
        self.f.stored = stored;
        self.f.unknown = unknown;
        self.f.temp_defs = def;
    }

    /// The executable blocks the entry reaches only through an edge a
    /// branch on a literal `bool` cannot take.
    fn unknown_blocks(&mut self, frame: Frame, blocks: usize) -> Vec<bool> {
        let mut known = std::mem::take(&mut self.f.unknown);
        known.clear();
        known.resize(blocks, false);
        let mut stack = std::mem::take(&mut self.f.stack);
        stack.clear();
        known[0] = true;
        stack.push((0, 0));
        while let Some((block, _)) = stack.pop() {
            let b = self.b.blocks[frame.blocks + block as usize];
            let (first, second) = match b.term {
                Term::Jump(target) | Term::FalseEdge { real: target, .. } => (target, NONE),
                Term::Branch { cond, then, els } => match self.literal_bool(frame, cond) {
                    Some(true) => (then, NONE),
                    Some(false) => (els, NONE),
                    None => (then, els),
                },
                Term::Unwind { next, cleanup, .. } | Term::Cleanup { next, cleanup, .. } => {
                    (next, cleanup)
                }
                Term::Suspend { next, .. } => (next, NONE),
                Term::Return(_)
                | Term::Unreachable
                | Term::Open
                | Term::Resume
                | Term::Cancelled => (NONE, NONE),
            };
            for target in [first, second] {
                if target != NONE && !known[target as usize] {
                    known[target as usize] = true;
                    stack.push((target, 0));
                }
            }
        }
        self.f.stack = stack;
        // Invert within the executable blocks.
        for (block, k) in known.iter_mut().enumerate() {
            *k = !*k && self.f.visited[block];
        }
        known
    }

    /// The value of `v` when it is a `bool` literal.
    fn literal_bool(&self, frame: Frame, v: u32) -> Option<bool> {
        match self.b.values[frame.values + v as usize].rvalue {
            Rvalue::Scalar(at) => match self.b.scalars[at as usize] {
                Scalar::Bool(value) => Some(value),
                _ => None,
            },
            _ => None,
        }
    }

    /// Pushes the values statement `kind` reads as operands.
    fn operand_uses(&self, frame: Frame, kind: StmtKind, out: &mut Vec<u32>) {
        match kind {
            StmtKind::Store { value, .. } => out.push(value),
            StmtKind::Project(p) => {
                for i in self.b.projections[frame.projections + p as usize]
                    .kind
                    .operands()
                {
                    out.push(i);
                }
            }
            StmtKind::Select { proj, steps } => {
                let mut chain = Vec::new();
                self.b
                    .select_chain(frame.projections, proj, steps, &mut chain);
                for p in chain {
                    for i in self.b.projections[frame.projections + p as usize]
                        .kind
                        .operands()
                    {
                        out.push(i);
                    }
                }
            }
            StmtKind::Value(v) => match self.b.values[frame.values + v as usize].rvalue {
                Rvalue::Constrain(v)
                | Rvalue::Reify(v)
                | Rvalue::Repeat(v)
                | Rvalue::Unary { operand: v, .. }
                | Rvalue::Cast { value: v, .. } => out.push(v),
                Rvalue::Binary { left, right, .. } => out.extend([left, right]),
                Rvalue::Aggregate { args, .. } => out.extend_from_slice(self.args_of(args)),
                Rvalue::Call { callee, args, .. } => {
                    out.push(callee);
                    out.extend_from_slice(self.args_of(args));
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn term_uses(&self, term: Term, out: &mut Vec<u32>) {
        match term {
            Term::Branch { cond: v, .. } | Term::Return(v) => out.push(v),
            Term::Suspend { value: v, .. } if v != NONE => out.push(v),
            _ => {}
        }
    }

    pub(super) fn args_of(&self, args: u32) -> &[u32] {
        let count = self.b.args[args as usize] as usize;
        &self.b.args[args as usize + 1..args as usize + 1 + count]
    }

    /// Whether value `v` of the current body is stored at its definition.
    pub(super) fn stored_temporary(&self, v: u32) -> bool {
        self.f.any_stored && self.f.stored[v as usize]
    }

    /// Stores temporary `v`'s operand in a slot of its own at its
    /// definition.
    pub(super) fn store_temporary(&mut self, frame: Frame, v: u32, operand: Option<Operand>) {
        let ty = self.b.values[frame.values + v as usize].ty;
        if let (Some(Repr::Scalar(native)), Some(value)) = (self.repr(ty), operand) {
            let slot = match self.saved_slot(v) {
                Some(slot) => slot,
                None => self.slot(native),
            };
            self.f.val_slots[v as usize] = slot;
            self.emit(Inst::Store {
                ty: native,
                value,
                slot,
            });
        }
    }

    /// Before a statement (or, with `None`, the terminator) of an
    /// unknown block, loads each stored temporary it reads from another
    /// block into a fresh operand; returns the replaced operands for
    /// [`Lower::restore_stored`].
    #[inline]
    pub(super) fn load_stored(
        &mut self,
        frame: Frame,
        block: u32,
        kind: Option<StmtKind>,
        term: Term,
    ) -> Vec<(u32, Option<Operand>)> {
        if !self.f.any_stored || !self.f.unknown[block as usize] {
            return Vec::new();
        }
        self.load_stored_in(frame, block, kind, term)
    }

    #[cold]
    fn load_stored_in(
        &mut self,
        frame: Frame,
        block: u32,
        kind: Option<StmtKind>,
        term: Term,
    ) -> Vec<(u32, Option<Operand>)> {
        let mut saved = Vec::new();
        let mut uses = std::mem::take(&mut self.f.use_scratch);
        uses.clear();
        match kind {
            Some(kind) => {
                self.operand_uses(frame, kind, &mut uses);
                self.stale_uses(frame, block, kind, &mut uses);
            }
            None => self.term_uses(term, &mut uses),
        }
        for &u in &uses {
            if !self.f.stored[u as usize]
                || self.f.temp_defs[u as usize] == block
                || saved.iter().any(|&(s, _)| s == u)
            {
                continue;
            }
            let ty = self.b.values[frame.values + u as usize].ty;
            let Some(Repr::Scalar(native)) = self.repr(ty) else {
                continue;
            };
            let (dst, slot) = (self.temp(), self.f.val_slots[u as usize]);
            self.emit(Inst::Load {
                dst,
                ty: native,
                slot,
            });
            saved.push((u, self.f.vals[u as usize]));
            self.f.vals[u as usize] = Some(Operand::Temp(dst));
        }
        self.f.use_scratch = uses;
        saved
    }

    /// Restores the operands [`Lower::load_stored`] replaced.
    #[inline]
    pub(super) fn restore_stored(&mut self, saved: Vec<(u32, Option<Operand>)>) {
        for (u, operand) in saved {
            self.f.vals[u as usize] = operand;
        }
    }
}
