//! The planner's dataflow: which paths may be initialized, and which may
//! not be, at each block's entry.

use super::{Planner, STATE_LIMIT, Sel};
use crate::bodies::{Block, Place, Role, Rvalue, StmtKind, Term};
use crate::lower::LResult;
use crate::names::NONE;

/// What a statement does to the paths `path..end`.
#[derive(Clone, Copy)]
pub(super) struct Effect {
    /// The statement, by its global number.
    pub(super) stmt: u32,
    path: u32,
    end: u32,
    pub(super) act: Act,
}

#[derive(Clone, Copy)]
pub(super) enum Act {
    /// Initializes the paths.
    Make,
    /// Uninitializes the paths.
    Unmake,
    /// A `drop` statement of this place, decided in the state before it.
    /// What it uninitializes is an effect of its own.
    Drop(Place),
}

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

    /// Resolves the statements of `block` into what each does to the paths,
    /// in order. Every replay of the block reads the list.
    fn resolve_effects(&mut self, block: u32) -> LResult<()> {
        let record = self.b.blocks[self.ranges[3].start + block as usize];
        self.charge(u64::from(record.end - record.first))?;
        let first = self.s.effects.len() as u32;
        for at in record.first..record.end {
            self.resolve_effect(at);
        }
        self.s.spans[block as usize] = (first, self.s.effects.len() as u32);
        Ok(())
    }

    /// Notes that statement `stmt` initializes (`init`) or uninitializes
    /// the paths `place` names exactly, if any.
    fn note_effect(&mut self, stmt: u32, place: Place, init: bool) {
        let paths = match place {
            // Most statements name a local or temporary without paths.
            Place::Local(local) => self.whole_root(local),
            Place::Temporary(v) => self.whole_root(self.ranges[0].len() as u32 + v),
            _ => self.subtree_of(place),
        };
        if let Some((path, end)) = paths {
            let act = if init { Act::Make } else { Act::Unmake };
            self.s.effects.push(Effect {
                stmt,
                path,
                end,
                act,
            });
        }
    }

    /// The paths of root key `root`, if it has any.
    fn whole_root(&self, root: u32) -> Option<(u32, u32)> {
        let path = self.s.roots[root as usize];
        (path != NONE).then(|| (path, self.s.paths[path as usize].end))
    }

    fn resolve_effect(&mut self, at: u32) {
        let (locals, values) = (self.ranges[0].start, self.ranges[1].start);
        let stmt = self.b.stmts[at as usize];
        match stmt.kind {
            StmtKind::Live(local) => {
                let role = self.b.locals[locals + local as usize].role;
                let init = matches!(role, Role::Parameter(_));
                self.note_effect(at, Place::Local(local), init);
            }
            StmtKind::Dead(local) => self.note_effect(at, Place::Local(local), false),
            StmtKind::EndStorage { first, last } => {
                let mut local = last;
                loop {
                    self.note_effect(at, Place::Local(local), false);
                    if local == first {
                        break;
                    }
                    local = self.b.locals[locals + local as usize].parent;
                    if local == NONE {
                        break;
                    }
                }
            }
            StmtKind::Store { place, .. } => self.note_effect(at, place, true),
            StmtKind::Drop { place, replace } => {
                self.s.effects.push(Effect {
                    stmt: at,
                    path: NONE,
                    end: NONE,
                    act: Act::Drop(place),
                });
                if !replace {
                    self.note_effect(at, place, false);
                }
            }
            StmtKind::Value(v) => {
                let value = self.b.values[values + v as usize];
                if let Rvalue::Read(place) = value.rvalue
                    && self.moves(place, value.ty)
                {
                    self.note_effect(at, place, false);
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
                    self.note_effect(at, place, true);
                }
                // An owning temporary is initialized by its evaluation.
                self.note_effect(at, Place::Temporary(v), true);
            }
            _ => {}
        }
    }

    /// The effects of reached block `block`, as positions of the scratch.
    pub(super) fn effects_of(&self, block: usize) -> std::ops::Range<usize> {
        let (first, end) = self.s.spans[block];
        first as usize..end as usize
    }

    /// Applies `effect` to `state`. A destruction itself changes nothing.
    #[inline]
    pub(super) fn perform(&mut self, effect: Effect, state: &mut [u64]) -> LResult<()> {
        let init = match effect.act {
            Act::Make => true,
            Act::Unmake => false,
            Act::Drop(_) => return Ok(()),
        };
        self.charge(u64::from(effect.end - effect.path) / 64 + 1)?;
        Self::set_subtree(state, self.words(), effect.path, effect.end, init);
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

    /// Ranks the blocks reachable from the entry in reverse postorder of
    /// the flow's edges.
    fn rank_blocks(&mut self, count: usize) {
        let blocks = self.ranges[3].start;
        let s = &mut *self.s;
        s.rank.clear();
        s.rank.resize(count, NONE);
        s.ranked.clear();
        s.stack.clear();
        s.stack.push((0, 0));
        s.rank[0] = 0;
        while let Some((block, next)) = s.stack.last_mut() {
            let succ = Self::successors(self.b.blocks[blocks + *block as usize].term)
                .get(usize::from(*next))
                .copied();
            *next += 1;
            match succ {
                Some(succ) if succ != NONE && s.rank[succ as usize] == NONE => {
                    s.rank[succ as usize] = 0;
                    s.stack.push((succ, 0));
                }
                Some(_) => {}
                None => {
                    s.ranked.push(*block);
                    s.stack.pop();
                }
            }
        }
        s.ranked.reverse();
        for (rank, &block) in s.ranked.iter().enumerate() {
            s.rank[block as usize] = rank as u32;
        }
    }

    /// The maybe-initialized and maybe-uninitialized paths at each
    /// reached block's entry.
    ///
    /// The pending block of the lowest rank is next, so a block follows all
    /// its predecessors but those of back edges, and a loop settles before
    /// what follows it: a body without loops takes one visit of each block.
    pub(super) fn flow(&mut self, count: usize) -> LResult<()> {
        let blocks = self.ranges[3].start;
        let words = self.words();
        let cells = 2 * words;
        // The entry states are body construction's 16-byte cells (a
        // block's two words per 64 paths), under the initialization
        // analysis's bound.
        if count as u64 * words as u64 > self.k.room(crate::ownership::MAX_CELLS) {
            return Err(self.limit_error(STATE_LIMIT));
        }
        self.rank_blocks(count);
        self.s.entry.clear();
        self.s.entry.resize(count * cells, 0);
        self.s.reached.clear();
        self.s.reached.resize(count, false);
        self.s.effects.clear();
        self.s.spans.clear();
        self.s.spans.resize(count, (NONE, NONE));
        self.s.pending.clear();
        self.s.pending.resize(self.s.ranked.len().div_ceil(64), 0);
        // Everything is uninitialized at entry.
        for p in 0..self.s.paths.len() {
            self.s.entry[words + p / 64] |= 1u64 << (p % 64);
        }
        self.s.reached[0] = true;
        self.s.pending[0] = 1;
        let mut lowest = 0;
        let mut cur = std::mem::take(&mut self.s.cur);
        let mut edge = Vec::new();
        while let Some(&pending) = self.s.pending.get(lowest) {
            if pending == 0 {
                lowest += 1;
                continue;
            }
            self.s.pending[lowest] = pending & (pending - 1);
            let block = self.s.ranked[lowest * 64 + pending.trailing_zeros() as usize];
            if self.s.spans[block as usize].0 == NONE {
                self.resolve_effects(block)?;
            }
            cur.clear();
            cur.extend_from_slice(
                &self.s.entry[block as usize * cells..(block as usize + 1) * cells],
            );
            let effects = self.effects_of(block as usize);
            self.charge(effects.len() as u64 + cells as u64)?;
            for at in effects {
                self.perform(self.s.effects[at], &mut cur)?;
            }
            let record = self.b.blocks[blocks + block as usize];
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
                let mut changed = !std::mem::replace(&mut self.s.reached[succ as usize], true);
                // An entry not reached before holds nothing.
                for (t, &c) in target.iter_mut().zip(out.iter()) {
                    changed |= c & !*t != 0;
                    *t |= c;
                }
                if changed {
                    let rank = self.s.rank[succ as usize] as usize;
                    self.s.pending[rank / 64] |= 1 << (rank % 64);
                    lowest = lowest.min(rank / 64);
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
