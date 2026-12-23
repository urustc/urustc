//! Move paths of the initialization check: the places a body moves out of
//! (by-value reads of non-`Copy` values). Moving a whole local
//! uninitializes it, so the local's own initialization bit records it; any
//! other moved place is a path, one bit of a possibly-moved set that a
//! join unites. A store re-initializes the paths within its place, and a
//! temporary's definition its paths; a local's `live` or `dead` clears its
//! paths. A read of a place overlapping a possibly moved path (one selects
//! the other, or they share an element) may read a moved value.
//!
//! A place through a guard view is the place the view addresses, so a move
//! through a view moves the viewed place and the arm's commit at guard
//! completion reads it moved.
//!
//! Paths are collected per body before the analysis, so a body without
//! partial moves pays nothing beyond one statement scan, and they are
//! grouped by root, so a store or read visits only its root's paths.

use super::protect::{Protection, Resolved, Sel, conflicts};
use crate::bodies::{Place, ProjKind, Rvalue, StmtKind};
use crate::names::{FxMap, NONE};

/// Marks a statement's move of a whole local (the low bits).
const WHOLE: u32 = 1 << 31;

/// A move path: a root local or temporary and its selections
/// `first..end` of [`Moves::sels`].
#[derive(Clone, Copy, Debug)]
struct Path {
    root: u32,
    temp: bool,
    first: u32,
    end: u32,
}

/// One root's paths, `first..end` of [`Moves::order`]: those through
/// `keyed` select no field or constant elements first; the rest are
/// ordered by [`key`], and their first element selections span at most
/// `span` elements.
#[derive(Clone, Copy, Debug)]
struct Group {
    first: u32,
    keyed: u32,
    end: u32,
    span: u64,
}

/// The order of paths within a root: by their first selection, a field
/// or the first of constant elements (`(0, 0)` for any other).
fn key(sels: &[Sel]) -> (u8, u64) {
    match sels.first() {
        Some(&Sel::Field(at)) => (1, u64::from(at)),
        Some(&Sel::Elements(lo, _)) => (2, lo),
        _ => (0, 0),
    }
}

/// Whether `place` could be moved out of what owns it: it is no element an
/// index selects and no field of a type that implements `Drop`.
fn is_movable(res: &Protection<'_>, mut place: Place) -> bool {
    while let Place::Projection(p) = place {
        let proj = res.b.projections[res.projections + p as usize];
        match proj.kind {
            ProjKind::Index(_) | ProjKind::Range { .. } => return false,
            ProjKind::Field(_) if res.has_destructor(proj.base) => return false,
            _ => place = proj.base,
        }
    }
    true
}

/// What a by-value read moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Moved {
    Nothing,
    /// The whole local.
    Local(u32),
    Path(u32),
}

/// Reusable move-path state.
#[derive(Default)]
pub(super) struct Moves {
    paths: Vec<Path>,
    sels: Vec<Sel>,
    index: FxMap<(u32, bool, Vec<Sel>), u32>,
    /// The path ids grouped by root, each group ordered by [`key`].
    order: Vec<u32>,
    roots: FxMap<(u32, bool), Group>,
    /// Per body statement, the path a by-value read moves, a whole local
    /// marked [`WHOLE`], or [`NONE`].
    stmt_path: Vec<u32>,
    /// Words of one possibly-moved set.
    pub words: usize,
    /// Entry sets, `words` per block.
    moved: Vec<u64>,
    cur: Vec<u64>,
    buf: Resolved,
    other: Resolved,
    /// Per guard view local, the place its address views.
    views: FxMap<u32, Place>,
    rest: Vec<Sel>,
    /// The locals some read selects an empty subarray of, sorted.
    empty_reads: Vec<u32>,
}

impl Moves {
    /// Collects the move paths of the statements `first..end` and sizes
    /// the state for `blocks` blocks.
    pub fn collect(&mut self, res: &Protection<'_>, first: usize, end: usize, blocks: usize) {
        self.paths.clear();
        self.sels.clear();
        self.index.clear();
        self.order.clear();
        self.roots.clear();
        self.stmt_path.clear();
        self.stmt_path.resize(end - first, NONE);
        self.views.clear();
        for stmt in &res.b.stmts[first..end] {
            if let StmtKind::BindView(at) = stmt.kind {
                let bind = res.b.view_binds[at as usize];
                self.views.insert(bind.view, bind.place);
            }
        }
        let mut buf = std::mem::take(&mut self.buf);
        // A moved local's empty subarray still reads nothing, unlike an
        // uninitialized one's (fixture `guards/reject-empty-uninitialized-zero`),
        // so such a local's whole moves stay paths.
        self.empty_reads.clear();
        for stmt in &res.b.stmts[first..end] {
            let StmtKind::Value(v) = stmt.kind else {
                continue;
            };
            let (Rvalue::Read(place @ Place::Projection(_))
            | Rvalue::Borrow(place @ Place::Projection(_))) =
                res.b.values[res.values + v as usize].rvalue
            else {
                continue;
            };
            if self.resolve(res, place, false, &mut buf) && !buf.temp && is_empty(&buf.sels) {
                self.empty_reads.push(buf.root);
            }
        }
        self.empty_reads.sort_unstable();
        self.empty_reads.dedup();
        for at in first..end {
            let StmtKind::Value(v) = res.b.stmts[at].kind else {
                continue;
            };
            let value = res.b.values[res.values + v as usize];
            let Rvalue::Read(place) = value.rvalue else {
                continue;
            };
            if res.copy.is_copy(res.typed, value.ty) || !self.resolve(res, place, false, &mut buf) {
                continue;
            }
            // Only a pattern capture may move through a view; any other
            // move is rejected by the guard's protection (fixture
            // `guards/reject-contract-guard-move`).
            if self.through_view(res, place) && !res.is_capture(res.b.stmts[at].source) {
                continue;
            }
            // An empty subarray holds nothing to move, and what cannot be
            // moved is an error there, not at a later read.
            if is_empty(&buf.sels) || !is_movable(res, place) {
                continue;
            }
            // A union's move stays a path too: a store to one of its
            // fields after the move initializes it again.
            if !buf.temp
                && buf.sels.is_empty()
                && self.empty_reads.binary_search(&buf.root).is_err()
                && !res
                    .copy
                    .is_union(res.typed, res.b.locals[res.locals + buf.root as usize].ty)
            {
                self.stmt_path[at - first] = WHOLE | buf.root;
                continue;
            }
            let key = (buf.root, buf.temp, buf.sels.clone());
            let next = self.paths.len() as u32;
            let id = *self.index.entry(key).or_insert(next);
            if id == next {
                let first = self.sels.len() as u32;
                self.sels.extend_from_slice(&buf.sels);
                self.paths.push(Path {
                    root: buf.root,
                    temp: buf.temp,
                    first,
                    end: self.sels.len() as u32,
                });
            }
            self.stmt_path[at - first] = id;
        }
        self.buf = buf;
        self.index_roots();
        self.words = self.paths.len().div_ceil(64);
        self.moved.clear();
        self.moved.resize(blocks * self.words, 0);
        self.cur.clear();
        self.cur.resize(self.words, 0);
    }

    /// Groups the paths by root, each group ordered by [`key`].
    fn index_roots(&mut self) {
        self.order.extend(0..self.paths.len() as u32);
        let (paths, sels) = (&self.paths, &self.sels);
        let sels_of = |id: u32| {
            let p = paths[id as usize];
            &sels[p.first as usize..p.end as usize]
        };
        self.order.sort_unstable_by_key(|&id| {
            let p = paths[id as usize];
            (p.temp, p.root, key(sels_of(id)))
        });
        let mut at = 0;
        while at < self.order.len() {
            let p = paths[self.order[at] as usize];
            let mut group = Group {
                first: at as u32,
                keyed: at as u32,
                end: at as u32,
                span: 0,
            };
            while at < self.order.len() {
                let id = self.order[at];
                let q = paths[id as usize];
                if (q.root, q.temp) != (p.root, p.temp) {
                    break;
                }
                match sels_of(id).first() {
                    Some(&Sel::Elements(lo, hi)) => group.span = group.span.max(hi - lo),
                    Some(Sel::Field(_)) => {}
                    _ => group.keyed = at as u32 + 1,
                }
                at += 1;
            }
            group.end = at as u32;
            self.roots.insert((p.root, p.temp), group);
        }
    }

    /// The positions in [`Moves::order`] of root `(root, temp)`'s paths
    /// that may overlap a place selecting `sels`: the unkeyed ones and a
    /// window of the keyed ones.
    fn candidates(&self, root: u32, temp: bool, sels: &[Sel]) -> [std::ops::Range<usize>; 2] {
        let Some(&g) = self.roots.get(&(root, temp)) else {
            return [0..0, 0..0];
        };
        let (first, keyed, end) = (g.first as usize, g.keyed as usize, g.end as usize);
        let (lo, hi) = match sels.first() {
            Some(&Sel::Field(at)) => ((1, u64::from(at)), (1, u64::from(at) + 1)),
            // Elements starting within `span` before `lo` may reach it.
            Some(&Sel::Elements(lo, hi)) => ((2, (lo + 1).saturating_sub(g.span)), (2, hi)),
            _ => return [first..end, 0..0],
        };
        let window = &self.order[keyed..end];
        let key_at = |id: u32| {
            let p = self.paths[id as usize];
            key(&self.sels[p.first as usize..p.end as usize])
        };
        let from = keyed + window.partition_point(|&id| key_at(id) < lo);
        let to = keyed + window.partition_point(|&id| key_at(id) < hi);
        [first..keyed, from..to]
    }

    /// What statement `at` (body-relative) moves.
    /// The body's statement count ([`Moves::moving`]'s domain).
    pub fn statements(&self) -> usize {
        self.stmt_path.len()
    }

    pub fn moving(&self, at: usize) -> Moved {
        match self.stmt_path[at] {
            NONE => Moved::Nothing,
            id if id & WHOLE != 0 => Moved::Local(id & !WHOLE),
            id => Moved::Path(id),
        }
    }

    pub fn load(&mut self, block: u32) {
        let at = block as usize * self.words;
        self.cur.copy_from_slice(&self.moved[at..at + self.words]);
    }

    /// Unites the current set into `block`'s entry set (copies it when
    /// `first`); whether the entry set changed.
    pub fn merge(&mut self, block: u32, first: bool) -> bool {
        let at = block as usize * self.words;
        let entry = &mut self.moved[at..at + self.words];
        if first {
            entry.copy_from_slice(&self.cur);
            return true;
        }
        let mut changed = false;
        for (word, &cur) in entry.iter_mut().zip(&self.cur) {
            let next = *word | cur;
            changed |= next != *word;
            *word = next;
        }
        changed
    }

    pub fn set(&mut self, path: u32) {
        self.cur[path as usize / 64] |= 1u64 << (path % 64);
    }

    fn clear(&mut self, path: u32) {
        self.cur[path as usize / 64] &= !(1u64 << (path % 64));
    }

    fn is_set(&self, path: u32) -> bool {
        self.cur[path as usize / 64] & (1u64 << (path % 64)) != 0
    }

    /// Clears every path of local `root`.
    pub fn clear_local(&mut self, root: u32) {
        for range in self.candidates(root, false, &[]) {
            for at in range {
                self.clear(self.order[at]);
            }
        }
    }

    /// Defining temporary `value` (again, on a loop or a guard retry)
    /// re-initializes its paths.
    pub fn define(&mut self, value: u32) {
        if self.paths.is_empty() {
            return;
        }
        for range in self.candidates(value, true, &[]) {
            for at in range {
                self.clear(self.order[at]);
            }
        }
    }

    /// A store to `place` re-initializes the paths within it.
    pub fn store(&mut self, res: &Protection<'_>, place: Place) {
        if self.paths.is_empty() {
            return;
        }
        let mut buf = std::mem::take(&mut self.buf);
        if self.resolve(res, place, true, &mut buf) {
            for range in self.candidates(buf.root, buf.temp, &buf.sels) {
                for at in range {
                    let id = self.order[at];
                    let p = self.paths[id as usize];
                    let sels = &self.sels[p.first as usize..p.end as usize];
                    if sels.len() >= buf.sels.len() && conflicts(&buf.sels, sels, false) {
                        self.clear(id);
                    }
                }
            }
        }
        self.buf = buf;
    }

    /// Whether `place` is selected through a guard view.
    fn through_view(&mut self, res: &Protection<'_>, place: Place) -> bool {
        let mut other = std::mem::take(&mut self.other);
        let view = res.resolve(place, &mut other)
            && !other.temp
            && other.sels.first() == Some(&Sel::Deref)
            && self.views.contains_key(&other.root);
        self.other = other;
        view
    }

    /// Resolves `place` as a move path ([`Protection::resolve_move`];
    /// `store` for a store's place), through guard views to the places
    /// they view.
    pub fn resolve(
        &mut self,
        res: &Protection<'_>,
        place: Place,
        store: bool,
        out: &mut Resolved,
    ) -> bool {
        if !res.resolve_move(place, store, out) {
            return false;
        }
        // Each step reaches an earlier view; the bound only guards.
        let mut steps = self.views.len();
        while !out.temp && out.sels.first() == Some(&Sel::Deref) && steps > 0 {
            steps -= 1;
            let Some(&viewed) = self.views.get(&out.root) else {
                break;
            };
            self.rest.clear();
            self.rest.extend_from_slice(&out.sels[1..]);
            if !res.resolve_move(viewed, false, out) {
                return false;
            }
            out.sels.extend_from_slice(&self.rest);
        }
        true
    }

    /// Whether a possibly moved path contains `place`: selects it or a
    /// place containing it.
    pub fn contains_moved(&mut self, res: &Protection<'_>, place: Place) -> bool {
        if self.paths.is_empty() {
            return false;
        }
        let mut other = std::mem::take(&mut self.other);
        let mut moved = false;
        if self.resolve(res, place, false, &mut other) {
            let ranges = self.candidates(other.root, other.temp, &other.sels);
            moved = ranges.into_iter().flatten().any(|at| {
                let id = self.order[at];
                let p = self.paths[id as usize];
                self.is_set(id)
                    && conflicts(
                        &self.sels[p.first as usize..p.end as usize],
                        &other.sels,
                        false,
                    )
            });
        }
        self.other = other;
        moved
    }

    /// Whether reading `place` may read a moved path; an empty subarray
    /// reads nothing (fixture `guards/reject-empty-guard-whole-empty-move`).
    /// With `local`, also the local `place` resolves to (through views).
    pub fn is_moved(&mut self, res: &Protection<'_>, place: Place, local: &mut u32) -> bool {
        *local = NONE;
        if self.paths.is_empty() && self.views.is_empty() {
            return false;
        }
        let mut other = std::mem::take(&mut self.other);
        let mut moved = false;
        if self.resolve(res, place, false, &mut other) && !is_empty(&other.sels) {
            if !other.temp {
                *local = other.root;
            }
            let ranges = self.candidates(other.root, other.temp, &other.sels);
            moved = ranges.into_iter().flatten().any(|at| {
                let id = self.order[at];
                let p = self.paths[id as usize];
                self.is_set(id)
                    && conflicts(
                        &self.sels[p.first as usize..p.end as usize],
                        &other.sels,
                        true,
                    )
            });
        }
        self.other = other;
        moved
    }
}

/// Whether selections `sels` select within an empty subarray.
fn is_empty(sels: &[Sel]) -> bool {
    sels.iter()
        .any(|&sel| matches!(sel, Sel::Elements(lo, hi) if lo == hi))
}
