//! The planner's dataflow: which paths may be initialized, and which may
//! not be, at each block's entry.

use super::{Planner, STATE_LIMIT, Sel};
use crate::bodies::{Block, Place, Role, Rvalue, StmtKind, Term};
use crate::lower::LResult;
use crate::names::NONE;

impl Planner<'_, '_> {
    pub(super) fn words(&self) -> usize {
        self.s.paths.len().div_ceil(64)
    }

    /// Sets the subtree `path..end` initialized or uninitialized in
    /// `state`, a word at a time.
    pub(super) fn set_subtree(state: &mut [u64], words: usize, path: u32, end: u32, init: bool) {
        let (lo, hi) = (path as usize, end as usize);
        let mut w = lo / 64;
        while w * 64 < hi {
            let from = lo.max(w * 64) - w * 64;
            let to = hi.min(w * 64 + 64) - w * 64;
            let mask = (u64::MAX >> (64 - (to - from))) << from;
            let (set, clear) = if init { (w, words + w) } else { (words + w, w) };
            state[set] |= mask;
            state[clear] &= !mask;
            w += 1;
        }
    }

    /// Sets the subtree of the path `place` names exactly, charging its
    /// words.
    fn apply(&mut self, state: &mut [u64], place: Place, init: bool) -> LResult<()> {
        if let Some((path, end)) = self.subtree_of(place) {
            self.charge(u64::from(end - path) / 64 + 1)?;
            Self::set_subtree(state, self.words(), path, end, init);
        }
        Ok(())
    }

    /// Applies statement `at` to `state`.
    pub(super) fn transfer(&mut self, at: usize, state: &mut [u64]) -> LResult<()> {
        let [locals, values, _, _, _] = self.ranges();
        let stmt = self.b.stmts[at];
        match stmt.kind {
            StmtKind::Live(local) => {
                let role = self.b.locals[locals.start + local as usize].role;
                let init = matches!(role, Role::Parameter(_));
                self.apply(state, Place::Local(local), init)?;
            }
            StmtKind::Dead(local) => self.apply(state, Place::Local(local), false)?,
            StmtKind::EndStorage { first, last } => {
                let mut local = last;
                loop {
                    self.apply(state, Place::Local(local), false)?;
                    if local == first {
                        break;
                    }
                    local = self.b.locals[locals.start + local as usize].parent;
                    if local == NONE {
                        break;
                    }
                }
            }
            StmtKind::Store { place, .. } => self.apply(state, place, true)?,
            StmtKind::Drop {
                place,
                replace: false,
            } => self.apply(state, place, false)?,
            StmtKind::Value(v) => {
                let value = self.b.values[values.start + v as usize];
                if let Rvalue::Read(place) = value.rvalue
                    && self.moves(place, value.ty)
                {
                    self.apply(state, place, false)?;
                }
                // rustc's flow for the precise live drops: a mutable or raw
                // borrow may initialize the place (rust-lang/rust#90752).
                if self.precise
                    && let Rvalue::Borrow(place) = value.rvalue
                    && matches!(
                        self.typed.types.kind(value.ty),
                        crate::types::ty::TyKind::Reference { mutable: true, .. }
                            | crate::types::ty::TyKind::Pointer { .. }
                    )
                {
                    self.apply(state, place, true)?;
                }
                // An owning temporary is initialized by its evaluation.
                let root = self.s.roots[locals.len() + v as usize];
                if root != NONE {
                    let end = self.s.paths[root as usize].end;
                    self.charge(u64::from(end - root) / 64 + 1)?;
                    Self::set_subtree(state, self.words(), root, end, true);
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn successors(term: Term) -> [u32; 2] {
        match term {
            Term::Jump(t) => [t, NONE],
            Term::FalseEdge { real, imaginary } => [real, imaginary],
            Term::Branch { then, els, .. } => [then, els],
            Term::Unwind { next, cleanup, .. } | Term::Cleanup { next, cleanup, .. } => {
                [next, cleanup]
            }
            Term::Suspend { next, cancel, .. } => [next, cancel],
            Term::Return(_) | Term::Unreachable | Term::Open | Term::Resume | Term::Cancelled => {
                [NONE, NONE]
            }
        }
    }

    /// The maybe-initialized and maybe-uninitialized paths at each
    /// reached block's entry.
    pub(super) fn flow(&mut self, count: usize) -> LResult<()> {
        let [_, _, _, blocks, _] = self.ranges();
        let words = self.words();
        let cells = 2 * words;
        // The entry states are body construction's 16-byte cells (a
        // block's two words per 64 paths), under the initialization
        // analysis's bound.
        if count as u64 * words as u64 > self.k.room(crate::ownership::MAX_CELLS) {
            return Err(self.limit_error(STATE_LIMIT));
        }
        self.s.entry.clear();
        self.s.entry.resize(count * cells, 0);
        self.s.reached.clear();
        self.s.reached.resize(count, false);
        self.s.queued.clear();
        self.s.queued.resize(count, false);
        self.s.queue.clear();
        // Everything is uninitialized at entry.
        for p in 0..self.s.paths.len() {
            self.s.entry[words + p / 64] |= 1u64 << (p % 64);
        }
        self.s.reached[0] = true;
        self.s.queued[0] = true;
        self.s.queue.push_back(0);
        let mut cur = std::mem::take(&mut self.s.cur);
        let mut edge = Vec::new();
        while let Some(block) = self.s.queue.pop_front() {
            self.s.queued[block as usize] = false;
            cur.clear();
            cur.extend_from_slice(
                &self.s.entry[block as usize * cells..(block as usize + 1) * cells],
            );
            let record = self.b.blocks[blocks.start + block as usize];
            self.charge(u64::from(record.end - record.first) + cells as u64)?;
            for at in record.first..record.end {
                self.transfer(at as usize, &mut cur)?;
            }
            let tested = if self.precise {
                self.tested_variant(record.term)
            } else if self.follows_tests {
                self.test_of(block)
            } else {
                None
            };
            let unmade = self.unmade_result(record);
            for (succ, then) in Self::successors(record.term).into_iter().zip([true, false]) {
                if succ == NONE {
                    continue;
                }
                if let (Some(root), false) = (unmade, then) {
                    let end = self.s.paths[root as usize].end;
                    Self::set_subtree(&mut cur, words, root, end, false);
                }
                let out = match tested {
                    Some((path, variant)) => {
                        edge.clone_from(&cur);
                        if self.precise {
                            self.exclude_variants(&mut edge, path, variant, then)?;
                        } else {
                            self.leave_variants(&mut edge, (path, variant), then)?;
                        }
                        &edge
                    }
                    None => &cur,
                };
                let base = succ as usize * cells;
                let target = &mut self.s.entry[base..base + cells];
                let first = !self.s.reached[succ as usize];
                let mut changed = first;
                for (t, &c) in target.iter_mut().zip(out.iter()) {
                    let joined = if first { c } else { *t | c };
                    changed |= joined != *t;
                    *t = joined;
                }
                self.s.reached[succ as usize] = true;
                if changed && !self.s.queued[succ as usize] {
                    self.s.queued[succ as usize] = true;
                    self.s.queue.push_back(succ);
                }
            }
        }
        self.s.cur = cur;
        Ok(())
    }

    /// The root path of the owning result of the call that ends `block`,
    /// which is not made when the call unwinds.
    fn unmade_result(&self, block: Block) -> Option<u32> {
        let (Term::Unwind { .. }, true) = (block.term, block.first < block.end) else {
            return None;
        };
        let StmtKind::Value(v) = self.b.stmts[block.end as usize - 1].kind else {
            return None;
        };
        let locals = self.ranges[0].len();
        Some(self.s.roots[locals + v as usize]).filter(|&root| root != NONE)
    }

    /// The tracked enum path and variant a branch's condition tests
    /// (rustc's discriminant switch), if any.
    fn tested_variant(&mut self, term: Term) -> Option<(u32, u32)> {
        let Term::Branch { cond, .. } = term else {
            return None;
        };
        let values = self.ranges()[1].start;
        let Rvalue::IsVariant { variant, place } = self.b.values[values + cond as usize].rvalue
        else {
            return None;
        };
        match self.path_of(place) {
            Some((path, true)) if self.s.paths[path as usize].end > path + 1 => {
                Some((path, variant))
            }
            _ => None,
        }
    }

    /// rustc's switch edge effect: uninitializes the children of enum
    /// path `path` that belong to the variants the edge excludes (all but
    /// `variant` on its `then` edge, `variant` on the other).
    fn exclude_variants(
        &mut self,
        state: &mut [u64],
        path: u32,
        variant: u32,
        then: bool,
    ) -> LResult<()> {
        let adts = &self.typed.adts;
        let Some(adt) = adts.of_ty(&self.typed.types, self.s.paths[path as usize].ty) else {
            return Ok(());
        };
        let a = adts.adts[adt as usize];
        if !a.is_enum || !(a.first..a.first + a.count).contains(&variant) {
            return Ok(());
        }
        let start = adts.variants[a.first as usize].first;
        let v = adts.variants[variant as usize];
        let active = v.first - start..v.first + v.count - start;
        let (words, end) = (self.words(), self.s.paths[path as usize].end);
        self.charge(u64::from(end - path))?;
        let mut next = path + 1;
        while next < end {
            let child = self.s.paths[next as usize];
            if let Sel::Field(index) = child.sel
                && active.contains(&index) != then
            {
                Self::set_subtree(state, words, next, child.end, false);
            }
            next = child.end;
        }
        Ok(())
    }
}
