//! Guard protection: while a match guard runs, the places the match's arms
//! test are protected shallowly (writing such a place or one containing it
//! is rejected) and the places its bindings' views address are protected
//! deeply (writing any overlapping place is rejected). A move of a
//! non-`Copy` value counts as a write. Protection follows future uses:
//! only statements on a path from the guard block that can still complete
//! the guard (reach its success or failure block) are checked, so a path
//! that returns or breaks out may write freely. The arm's own `ref mut`
//! captures come first: `(ref mut a, _) if g` may bind what another arm
//! tests. A temporary input is protected as a local is, for those captures
//! can write it.
//!
//! Through a view, an assignment or a mutable borrow is rejected, and so is
//! a by-value use of a non-`Copy` binding; a pattern capture through a view
//! reads the viewed place itself.
//!
//! Places are compared by their selections from a common root local:
//! distinct fields and disjoint constant element ranges are disjoint, a
//! dynamic index may be any element, and a dereference is the same place
//! as another of the same reference.

use crate::bodies::{Bodies, GuardRec, Place, ProjKind, Role, Rvalue, StmtKind, Term};
use crate::names::{Crate, FxMap, NONE};
use crate::syntax::{Kind, NodeId};
use crate::types::Typed;
use crate::types::ty::{TyId, TyKind};

const PROTECTED: &str = "cannot modify a place protected by a live match guard";
const BORROW_VIEW: &str = "cannot mutably borrow a guard binding";
const ASSIGN_VIEW: &str = "cannot assign through a guard binding";
const MOVE_VIEW: &str = "cannot move a non-Copy value out of a guard binding";
const PACKED_VIEW: &str = "guard binding would reference an unaligned packed field";

/// One selection of a resolved place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Sel {
    Field(u32),
    /// The elements `lo..hi`.
    Elements(u64, u64),
    /// Some element.
    Any,
    Deref,
}

/// A place resolved to its root local or temporary.
#[derive(Default)]
pub(super) struct Resolved {
    pub root: u32,
    /// Whether the root is a temporary value rather than a local.
    pub temp: bool,
    pub sels: Vec<Sel>,
}

/// One body's guards.
pub struct Protection<'a> {
    pub k: &'a Crate,
    pub typed: &'a Typed,
    pub b: &'a Bodies,
    pub at: usize,
    pub file: u32,
    pub locals: usize,
    pub values: usize,
    pub blocks: usize,
    pub projections: usize,
    pub block_count: usize,
    pub copy: &'a super::CopyTable,
}

/// Reusable storage for the guard checks of a crate's bodies.
#[derive(Default)]
pub(super) struct GuardScratch {
    /// The body's predecessors: block `b`'s are
    /// `preds[pred_start[b]..pred_start[b + 1]]`.
    pred_start: Vec<u32>,
    preds: Vec<u32>,
    /// Per block, the last guard search that reached it backward
    /// (`back`) and forward (`forward`).
    back: Vec<u32>,
    forward: Vec<u32>,
    search: u32,
    stack: Vec<u32>,
    /// The current guard's completing blocks, ascending.
    region: Vec<u32>,
    /// The body's uses of guard views: (view local, block, statement
    /// index), sorted.
    uses: Vec<(u32, u32, u32)>,
    /// Per block, the last search that found it can reach a use of the
    /// current guard's views (`reach`), and for a use block (marked in
    /// `last_mark`) its last use's index plus one (`last`).
    reach: Vec<u32>,
    last_mark: Vec<u32>,
    last: Vec<u32>,
    /// The blocks `reach` marked, and the blocks checked for a guard.
    reached: Vec<u32>,
    blocks: Vec<u32>,
    /// The resolved shallow places of the protection range `shallow_range`
    /// (the guards of one match share it).
    shallow_range: Option<(u32, u32)>,
    shallow: Vec<Resolved>,
    deep: Vec<Resolved>,
}

impl Protection<'_> {
    /// Whether the type of `place` itself implements `Drop`.
    pub fn has_destructor(&self, place: Place) -> bool {
        let ty = match place {
            Place::Local(local) => self.b.locals[self.locals + local as usize].ty,
            Place::Temporary(v) => self.b.values[self.values + v as usize].ty,
            Place::Projection(p) => self.b.projections[self.projections + p as usize].ty,
            Place::Static(_) => return false,
        };
        let adts = &self.typed.adts;
        adts.of_ty(&self.typed.types, ty)
            .is_some_and(|adt| adts.adts[adt as usize].drop != NONE)
    }

    /// Reports each violation's statement source and message.
    pub fn check(&self, s: &mut GuardScratch, report: &mut dyn FnMut(u32, &'static str)) {
        let guards = &self.b.guards;
        let first = guards.partition_point(|g| (g.body as usize) < self.at);
        let end = guards.partition_point(|g| (g.body as usize) <= self.at);
        if first == end {
            return;
        }
        self.predecessors(s);
        self.view_uses(s);
        s.shallow_range = None;
        for g in &guards[first..end] {
            self.check_guard(g, s, report);
        }
    }

    fn check_guard(
        &self,
        g: &GuardRec,
        s: &mut GuardScratch,
        report: &mut dyn FnMut(u32, &'static str),
    ) {
        for p in &self.b.protects[g.deep.0 as usize..g.deep.1 as usize] {
            if self.unaligned(p.base) {
                report(p.source, PACKED_VIEW);
            }
        }
        self.completing_region(g, s);
        let completing = s.search;
        let views = self.view_region(g, s);
        if s.region.is_empty() && s.reached.is_empty() {
            return;
        }
        if s.shallow_range != Some(g.shallow) {
            s.shallow_range = Some(g.shallow);
            self.protections(g.shallow, &mut s.shallow);
        }
        self.protections(g.deep, &mut s.deep);
        let mut blocks = std::mem::take(&mut s.blocks);
        blocks.clear();
        blocks.extend_from_slice(&s.region);
        blocks.extend(
            s.reached
                .iter()
                .filter(|&&b| s.forward[b as usize] != completing),
        );
        blocks.sort_unstable();
        let mut place = Resolved::default();
        for &block in &blocks {
            let completes = s.forward[block as usize] == completing;
            let record = self.b.blocks[self.blocks + block as usize];
            let stmts = &self.b.stmts[record.first as usize..record.end as usize];
            for (index, stmt) in stmts.iter().enumerate() {
                let Some((target, moved, borrow)) = self.modification(stmt.kind) else {
                    continue;
                };
                let bound = |v| (g.bound.0..g.bound.1).contains(&(self.values as u32 + v));
                if matches!(stmt.kind, StmtKind::Value(v) if bound(v))
                    || !self.resolve(target, &mut place)
                {
                    continue;
                }
                // A view's own misuse is pattern checking's, in the
                // completing region.
                if !place.temp
                    && self.b.locals[self.locals + place.root as usize].role == Role::View
                {
                    match (borrow, moved) {
                        _ if !completes => {}
                        (true, _) if self.reads_shared(target) => {}
                        (true, _) if self.whole_reference(g, &place) => {
                            report(stmt.source, BORROW_VIEW);
                        }
                        (true, _) => report(stmt.source, PROTECTED),
                        (false, false) => report(stmt.source, ASSIGN_VIEW),
                        (false, true) if self.is_capture(stmt.source) => {}
                        (false, true) => report(stmt.source, MOVE_VIEW),
                    }
                    continue;
                }
                let hits = |list: &[Resolved], deep: bool| {
                    list.iter().any(|p| {
                        (p.root, p.temp) == (place.root, place.temp)
                            && conflicts(&place.sels, &p.sels, deep)
                    })
                };
                let deep = completes || self.view_live(g, s, views, block, index as u32);
                if completes && hits(&s.shallow, false) || deep && hits(&s.deep, true) {
                    report(stmt.source, PROTECTED);
                }
            }
        }
        s.blocks = blocks;
    }

    /// The place statement `kind` modifies, whether it moves it, and
    /// whether it is a mutable borrow (`loans/guards-...-009`:
    /// `change(&mut p.0)` in a guard testing `p.0`), a `&raw mut` address
    /// too (`pointer-addresses/cases/guard-raw-mutable`).
    fn modification(&self, kind: StmtKind) -> Option<(Place, bool, bool)> {
        match kind {
            StmtKind::Store { place, .. } => Some((place, false, false)),
            StmtKind::Value(v) => {
                let value = self.b.values[self.values + v as usize];
                match value.rvalue {
                    Rvalue::Read(place) if !self.copy.is_copy(self.typed, value.ty) => {
                        Some((place, true, false))
                    }
                    Rvalue::Borrow(place)
                        if matches!(
                            self.typed.types.kind(value.ty),
                            TyKind::Reference { mutable: true, .. }
                                | TyKind::Pointer { mutable: true, .. }
                        ) =>
                    {
                        Some((place, false, true))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Whether `place` is all a view of guard `g` sees of a by-reference
    /// binding: the reference itself, which no protected place holds
    /// (`&mut item` of `ref mut item`; what another binding's view sees is
    /// the matched place, and what a reference reaches is protected).
    fn whole_reference(&self, g: &GuardRec, place: &Resolved) -> bool {
        let record = self.b.blocks[self.blocks + g.start as usize];
        let bound = &self.b.stmts[record.first as usize..record.end as usize];
        place.sels.len() == 1
            && bound.iter().any(|stmt| match stmt.kind {
                StmtKind::BindView(at) => {
                    let bound = self.b.view_binds[at as usize];
                    bound.view == place.root && bound.binding != NONE
                }
                _ => false,
            })
    }

    /// Whether `place` of a guard's view is behind a shared reference
    /// other than the view itself: no borrow makes it mutable.
    fn reads_shared(&self, place: Place) -> bool {
        let mut at = place;
        while let Place::Projection(p) = at {
            let proj = self.b.projections[self.projections + p as usize];
            let view = matches!(proj.base, Place::Local(_));
            if !view && matches!(proj.kind, ProjKind::Deref { mutable: false, .. }) {
                return true;
            }
            at = proj.base;
        }
        false
    }

    /// The body's uses of guard views, sorted into `s.uses`.
    fn view_uses(&self, s: &mut GuardScratch) {
        s.uses.clear();
        for block in 0..self.block_count as u32 {
            let record = self.b.blocks[self.blocks + block as usize];
            let stmts = &self.b.stmts[record.first as usize..record.end as usize];
            for (index, stmt) in stmts.iter().enumerate() {
                if let Some(view) = self.used_view(stmt.kind) {
                    s.uses.push((view, block, index as u32));
                }
            }
        }
        s.uses.sort_unstable();
    }

    /// The guard view whose place statement `kind` uses, if any.
    fn used_view(&self, kind: StmtKind) -> Option<u32> {
        let mut place = match kind {
            StmtKind::Value(v) => match self.b.values[self.values + v as usize].rvalue {
                Rvalue::Read(place) | Rvalue::Borrow(place) | Rvalue::Len(place) => place,
                Rvalue::IsVariant { place, .. } | Rvalue::TextEq { place, .. } => place,
                _ => return None,
            },
            StmtKind::Project(p) | StmtKind::Select { proj: p, .. } => {
                self.b.projections[self.projections + p as usize].base
            }
            StmtKind::Mention(place) => place,
            _ => return None,
        };
        loop {
            match place {
                Place::Local(local) => {
                    let role = self.b.locals[self.locals + local as usize].role;
                    return (role == Role::View).then_some(local);
                }
                Place::Projection(p) => {
                    place = self.b.projections[self.projections + p as usize].base;
                }
                Place::Temporary(_) | Place::Static(_) => return None,
            }
        }
    }

    /// Marks, under a fresh search returned, the blocks that can reach a
    /// use of guard `g`'s views (bound in its block) without re-entering
    /// that block, listing them in `s.reached`; each use block records its
    /// last use. A view's deep protection lasts while such a use may
    /// follow, even on a path that leaves the guard (rustc's guard
    /// bindings are borrows; `loans/guards-...-008`: `p.0 = 1; let x = r;
    /// return`).
    fn view_region(&self, g: &GuardRec, s: &mut GuardScratch) -> u32 {
        s.search += 1;
        let mark = s.search;
        s.reached.clear();
        s.stack.clear();
        let record = self.b.blocks[self.blocks + g.start as usize];
        for stmt in &self.b.stmts[record.first as usize..record.end as usize] {
            let StmtKind::BindView(i) = stmt.kind else {
                continue;
            };
            let view = self.b.view_binds[i as usize].view;
            let lo = s.uses.partition_point(|u| u.0 < view);
            let hi = s.uses.partition_point(|u| u.0 <= view);
            for k in lo..hi {
                let (_, block, index) = s.uses[k];
                let b = block as usize;
                if s.last_mark[b] != mark {
                    s.last_mark[b] = mark;
                    s.last[b] = 0;
                }
                s.last[b] = s.last[b].max(index + 1);
                if s.reach[b] != mark {
                    s.reach[b] = mark;
                    s.reached.push(block);
                    s.stack.push(block);
                }
            }
        }
        while let Some(block) = s.stack.pop() {
            if block == g.start {
                continue;
            }
            let (lo, hi) = (
                s.pred_start[block as usize],
                s.pred_start[block as usize + 1],
            );
            for at in lo..hi {
                let pred = s.preds[at as usize];
                if s.reach[pred as usize] != mark {
                    s.reach[pred as usize] = mark;
                    s.reached.push(pred);
                    s.stack.push(pred);
                }
            }
        }
        mark
    }

    /// Whether statement `index` of `block` may be followed by a use of
    /// guard `g`'s views ([`Self::view_region`] under `mark`).
    fn view_live(&self, g: &GuardRec, s: &GuardScratch, mark: u32, block: u32, index: u32) -> bool {
        let b = block as usize;
        if s.reach[b] != mark {
            return false;
        }
        if s.last_mark[b] == mark && index + 1 < s.last[b] {
            return true;
        }
        self.successors(block)
            .any(|t| t != g.start && t != g.then && t != g.els && s.reach[t as usize] == mark)
    }

    /// Whether `place` selects a field of a packed aggregate that needs
    /// more alignment than the aggregate has (even a zero-sized one).
    fn unaligned(&self, place: Place) -> bool {
        let mut at = place;
        while let Place::Projection(p) = at {
            let proj = self.b.projections[self.projections + p as usize];
            if let ProjKind::Field(_) = proj.kind {
                let base = self.place_ty(proj.base);
                let adts = &self.typed.adts;
                let packed = adts
                    .of_ty(&self.typed.types, base)
                    .is_some_and(|a| adts.adts[a as usize].repr.packed != 0);
                let layouts = &self.typed.layouts;
                if packed && layouts.get(proj.ty).align > layouts.get(base).align {
                    return true;
                }
            }
            at = proj.base;
        }
        false
    }

    /// Whether a read's source is a pattern binding's capture.
    pub(super) fn is_capture(&self, source: u32) -> bool {
        let ast = &self.k.files[self.file as usize].ast;
        matches!(
            ast.node(NodeId::from_index(source)).kind,
            Kind::Binding { .. }
        )
    }

    /// The body's predecessor lists, and per-block marks sized for it.
    fn predecessors(&self, s: &mut GuardScratch) {
        let n = self.block_count;
        s.pred_start.clear();
        s.pred_start.resize(n + 1, 0);
        for block in 0..n as u32 {
            for succ in self.successors(block) {
                s.pred_start[succ as usize + 1] += 1;
            }
        }
        for at in 0..n {
            s.pred_start[at + 1] += s.pred_start[at];
        }
        s.preds.clear();
        s.preds.resize(s.pred_start[n] as usize, 0);
        let mut fill = s.pred_start[..n].to_vec();
        for block in 0..n as u32 {
            for succ in self.successors(block) {
                s.preds[fill[succ as usize] as usize] = block;
                fill[succ as usize] += 1;
            }
        }
        if s.back.len() < n {
            s.back.resize(n, 0);
            s.forward.resize(n, 0);
            s.reach.resize(n, 0);
            s.last_mark.resize(n, 0);
            s.last.resize(n, 0);
        }
    }

    /// The blocks on a path from the guard block that can still complete
    /// the guard (reach its success or failure block), ascending, in
    /// `s.region`. Paths stop at the success and failure blocks and do not
    /// re-enter the guard block. The search runs backward from the two
    /// exits, which only the guard's own blocks reach, then forward from
    /// the guard block within those: a guard that continues an enclosing
    /// loop does not search the rest of its match.
    fn completing_region(&self, g: &GuardRec, s: &mut GuardScratch) {
        s.search += 1;
        let mark = s.search;
        s.region.clear();
        s.stack.clear();
        let exits = [g.then, g.els];
        for exit in exits.into_iter().filter(|&b| b != NONE) {
            s.stack.push(exit);
        }
        while let Some(block) = s.stack.pop() {
            if block == g.start {
                continue;
            }
            let (lo, hi) = (
                s.pred_start[block as usize],
                s.pred_start[block as usize + 1],
            );
            for at in lo..hi {
                let pred = s.preds[at as usize];
                if !exits.contains(&pred) && s.back[pred as usize] != mark {
                    s.back[pred as usize] = mark;
                    s.stack.push(pred);
                }
            }
        }
        if s.back[g.start as usize] != mark {
            return;
        }
        s.forward[g.start as usize] = mark;
        s.stack.push(g.start);
        while let Some(block) = s.stack.pop() {
            s.region.push(block);
            for succ in self.successors(block) {
                if exits.contains(&succ) || succ == g.start {
                    continue;
                }
                if s.back[succ as usize] == mark && s.forward[succ as usize] != mark {
                    s.forward[succ as usize] = mark;
                    s.stack.push(succ);
                }
            }
        }
        s.region.sort_unstable();
    }

    fn successors(&self, block: u32) -> impl Iterator<Item = u32> {
        let (a, b) = match self.b.blocks[self.blocks + block as usize].term {
            Term::Jump(target) => (target, NONE),
            Term::Branch { then, els, .. } => (then, els),
            Term::FalseEdge { real, imaginary } => (real, imaginary),
            Term::Unwind { next, cleanup, .. } | Term::Cleanup { next, cleanup, .. } => {
                (next, cleanup)
            }
            Term::Suspend { next, cancel, .. } => (next, cancel),
            Term::Return(_) | Term::Unreachable | Term::Open | Term::Resume | Term::Cancelled => {
                (NONE, NONE)
            }
        };
        [a, b].into_iter().filter(|&t| t != NONE)
    }

    /// The protected places of the `range` of `protects`, resolved into
    /// `out`.
    fn protections(&self, range: (u32, u32), out: &mut Vec<Resolved>) {
        out.clear();
        for p in &self.b.protects[range.0 as usize..range.1 as usize] {
            let mut place = Resolved::default();
            if !self.resolve(p.base, &mut place) {
                continue;
            }
            let mut ty = self.place_ty(p.base);
            for &(kind, selected) in &self.b.protect_steps[p.first as usize..p.end as usize] {
                place.sels.push(self.sel(kind, ty, selected));
                ty = selected;
            }
            out.push(place);
        }
    }

    /// Resolves `place` to its root local or temporary and selections;
    /// `false` for a static.
    pub(super) fn resolve(&self, place: Place, out: &mut Resolved) -> bool {
        out.sels.clear();
        let mut at = place;
        loop {
            match at {
                Place::Local(local) | Place::Temporary(local) => {
                    out.root = local;
                    out.temp = matches!(at, Place::Temporary(_));
                    out.sels.reverse();
                    return true;
                }
                Place::Projection(p) => {
                    let proj = self.b.projections[self.projections + p as usize];
                    let base_ty = self.place_ty(proj.base);
                    out.sels.push(self.sel(proj.kind, base_ty, proj.ty));
                    at = proj.base;
                }
                Place::Static(_) => return false,
            }
        }
    }

    /// Resolves `place` as a move path: a union's fields share its path
    /// (rustc's `MoveError::UnionMove`), so the selections stop at the
    /// union nearest the root. A store (`store`) to a union's field
    /// initializes the union (rustc's `gather_init`); a store inside a
    /// union field has no path (`false`).
    pub(super) fn resolve_move(&self, place: Place, store: bool, out: &mut Resolved) -> bool {
        if !self.copy.unions() {
            return self.resolve(place, out);
        }
        out.sels.clear();
        let (mut at, mut outermost) = (place, true);
        loop {
            match at {
                Place::Local(local) | Place::Temporary(local) => {
                    out.root = local;
                    out.temp = matches!(at, Place::Temporary(_));
                    out.sels.reverse();
                    return true;
                }
                Place::Projection(p) => {
                    let proj = self.b.projections[self.projections + p as usize];
                    let base_ty = self.place_ty(proj.base);
                    if matches!(proj.kind, ProjKind::Field(_))
                        && base_ty != NONE
                        && self.copy.is_union(self.typed, base_ty)
                    {
                        if store && !outermost {
                            return false;
                        }
                        out.sels.clear();
                    } else {
                        out.sels.push(self.sel(proj.kind, base_ty, proj.ty));
                    }
                    outermost = false;
                    at = proj.base;
                }
                Place::Static(_) => return false,
            }
        }
    }

    /// Whether the body's selected array partitions retain more than
    /// `limit` boundaries: per selected array place, the distinct ends of
    /// its constant element and subarray selections. A selection adds at
    /// most two, so only a body with more than `limit / 2` of them is
    /// counted exactly; an array is never enumerated from its length.
    pub(super) fn boundaries_exceed(&self, limit: u64) -> bool {
        let range = self.b.ranges(self.at)[4].clone();
        let projections = &self.b.projections[range];
        let selected = |p: &&crate::bodies::Projection| matches!(p.kind, ProjKind::Element(_));
        if 2 * projections.len() as u64 <= limit
            || 2 * projections.iter().filter(selected).count() as u64 <= limit
        {
            return false;
        }
        let mut arrays: FxMap<(u32, bool, Vec<Sel>), u32> = FxMap::default();
        let mut ends: FxMap<(u32, u64), ()> = FxMap::default();
        let mut place = Resolved::default();
        for p in projections.iter().filter(selected) {
            if !self.resolve(p.base, &mut place) {
                continue;
            }
            let Sel::Elements(lo, hi) = self.sel(p.kind, self.place_ty(p.base), p.ty) else {
                continue;
            };
            let next = arrays.len() as u32;
            let key = (place.root, place.temp, std::mem::take(&mut place.sels));
            let array = *arrays.entry(key).or_insert(next);
            ends.insert((array, lo), ());
            ends.insert((array, hi), ());
        }
        ends.len() as u64 > limit
    }

    fn place_ty(&self, place: Place) -> TyId {
        match place {
            Place::Local(local) => self.b.locals[self.locals + local as usize].ty,
            Place::Temporary(v) => self.b.values[self.values + v as usize].ty,
            Place::Projection(p) => self.b.projections[self.projections + p as usize].ty,
            Place::Static(_) => NONE,
        }
    }

    /// The selection `kind` makes from a place of type `base` into one of
    /// type `ty`: an element, or a subarray of `ty`'s length.
    fn sel(&self, kind: ProjKind, base: TyId, ty: TyId) -> Sel {
        match kind {
            ProjKind::Deref { .. } => Sel::Deref,
            ProjKind::Field(at) => Sel::Field(at),
            ProjKind::Index(_)
            | ProjKind::FromEnd { .. }
            | ProjKind::Subslice { .. }
            | ProjKind::Range { .. } => Sel::Any,
            ProjKind::Element(at) => {
                let types = &self.typed.types;
                // A static's projection has no base type here (its path
                // ends at the static, which no move path roots).
                if base == NONE {
                    return Sel::Any;
                }
                let elem = match types.kind(base) {
                    TyKind::Array { elem, .. } => elem,
                    _ => return Sel::Any,
                };
                let len = match types.kind(ty) {
                    TyKind::Array { len_lo, len_hi, .. } if ty != elem => {
                        u64::from(len_lo) | u64::from(len_hi) << 32
                    }
                    _ => 1,
                };
                Sel::Elements(u64::from(at), u64::from(at) + len)
            }
        }
    }
}

/// Whether writing `write` conflicts with protected `protected`: they
/// overlap at every common selection, and the write contains the
/// protected place (or, for a deep protection, lies within it).
pub(super) fn conflicts(write: &[Sel], protected: &[Sel], deep: bool) -> bool {
    for (&w, &p) in write.iter().zip(protected) {
        let overlap = match (w, p) {
            (Sel::Field(a), Sel::Field(b)) => a == b,
            (Sel::Elements(a, b), Sel::Elements(c, d)) => a < d && c < b,
            _ => true,
        };
        if !overlap {
            return false;
        }
    }
    write.len() <= protected.len() || deep
}
