//! rustc's precise live drops (`const_precise_live_drops`): the const
//! check of a body rustc checks after its `RemoveUninitDrops` pass
//! (`rustc_mir_transform/src/remove_uninit_drops.rs`, then
//! `check_consts/post_drop_elaboration.rs`) sees only the `drop`s that
//! may destroy something; a kept one is checked unchanged.
//!
//! The planner's move paths and maybe-initialized flow decide each `drop`
//! statement, with rustc's `MaybeInitializedPlaces` effects for this
//! pass: a variant test's edges uninitialize the paths of the variants
//! the edge excludes ([`Planner::exclude_variants`], the otherwise edge
//! included), and a mutable or raw borrow of a path initializes its
//! subtree. A `drop` of a path is kept when the path may be initialized
//! and its type needs destruction and, for an aggregate without a custom
//! destructor (a union and `ManuallyDrop` keep), some field keeps it: a
//! field with a path by that path's own decision, one without by its
//! type, an enum's variant no path selects from by its fields' types
//! (rustc's `is_needs_drop_and_init`). So a `match` that moves every
//! variant's payload out leaves nothing (core's `ControlFlow::break_ok`),
//! while `Continue(_) => ..` keeps the whole `drop`, as does a struct
//! with one field moved out and another left.
//!
//! The work is one planner flow and one replay of the body (the plan's
//! own bounds), only for a body with a `drop` statement; each decision
//! visits the dropped path's subtree and its type's fields once.

use super::{Plan, Planner, Scratch, Sel};
use crate::bodies::{Bodies, StmtKind};
use crate::lower::LResult;
use crate::names::{Crate, FxMap, NONE};
use crate::ownership::CopyTable;
use crate::regions::facts::Retained;
use crate::types::Typed;
use crate::types::ty::{List, TyId, TyKind};

/// Whether each `drop` statement of body `at` (the caller entered its
/// bounds) survives rustc's `RemoveUninitDrops`, by global statement.
pub(super) fn live_drops(
    k: &Crate,
    typed: &Typed,
    b: &Bodies,
    at: usize,
    copy: &CopyTable,
) -> LResult<FxMap<u32, bool>> {
    let mut retained = Retained::empty();
    let mut plan = Plan::default();
    let mut s = Scratch::default();
    let mut planner = Planner {
        template: true,
        k,
        typed,
        b,
        at,
        ranges: b.ranges(at),
        copy,
        s: &mut s,
        plan: &mut plan,
        work: 0,
        drops_start: 0,
        id: &mut retained.idents(),
        facts: NONE,
        args: List::EMPTY,
        precise: true,
        follows_tests: false,
        need_liveness: false,
    };
    planner.replay()
}

impl Planner<'_, '_> {
    /// Computes the flow, then replays the reached blocks and decides
    /// each `drop` statement.
    fn replay(&mut self) -> LResult<FxMap<u32, bool>> {
        let [locals, _, _, blocks, _] = self.ranges();
        let mut out = FxMap::default();
        self.collect_paths(locals.len())?;
        self.flow(blocks.len())?;
        let cells = 2 * self.words();
        let mut cur = std::mem::take(&mut self.s.cur);
        for block in 0..blocks.len() {
            if !self.s.reached[block] {
                continue;
            }
            cur.clear();
            cur.extend_from_slice(&self.s.entry[block * cells..(block + 1) * cells]);
            let record = self.b.blocks[blocks.start + block];
            self.charge(u64::from(record.end - record.first))?;
            for at in record.first..record.end {
                if let StmtKind::Drop { place, .. } = self.b.stmts[at as usize].kind {
                    // A place no path names exactly (behind a dereference
                    // or an index) is kept.
                    let kept = match self.path_of(place) {
                        Some((path, true)) => {
                            let end = self.s.paths[path as usize].end;
                            self.charge(u64::from(end - path))?;
                            self.keeps(path, &cur)
                        }
                        _ => true,
                    };
                    out.insert(at, kept);
                }
                self.transfer(at as usize, &mut cur)?;
            }
        }
        self.s.cur = cur;
        Ok(out)
    }

    /// rustc's `is_needs_drop_and_init` of path `path` in `state`.
    fn keeps(&self, path: u32, state: &[u64]) -> bool {
        let ty = self.s.paths[path as usize].ty;
        if !self.bit(state, path, 0) || !self.needs_drop(ty) {
            return false;
        }
        let types = &self.typed.types;
        let field = |index: u32, declared: TyId| match self.child_at(path, Sel::Field(index)) {
            Some(child) => self.keeps(child, state),
            None => self.needs_drop(declared),
        };
        match types.kind(ty) {
            TyKind::Adt { def, .. } => {
                let adts = &self.typed.adts;
                let Some(adt) = adts.of_ty(types, ty) else {
                    return true;
                };
                let a = adts.adts[adt as usize];
                if a.is_union || a.drop != NONE || def == adts.manually_drop {
                    return true;
                }
                let start = adts.variants[a.first as usize].first;
                (a.first..a.first + a.count).any(|v| {
                    let variant = adts.variants[v as usize];
                    let fields = variant.first..variant.first + variant.count;
                    let ty_of = |i: u32| self.field_ty(ty, adts.fields[i as usize].ty);
                    if a.is_enum
                        && !self.selects_variant(path, fields.start - start..fields.end - start)
                    {
                        return fields.clone().any(|i| self.needs_drop(ty_of(i)));
                    }
                    fields.clone().any(|i| field(i - start, ty_of(i)))
                })
            }
            TyKind::Tuple(list) => types
                .list(list)
                .iter()
                .enumerate()
                .any(|(i, &t)| field(i as u32, t)),
            _ => true,
        }
    }

    /// The type of a field (declared `field`) of a value of aggregate type
    /// `ty`: a template record's bare parameter stands for `ty`'s argument
    /// (a template body's `ControlFlow<R::Residual, ()>`'s `Continue`
    /// field is `()`: core's `array::try_from_fn`); an instance record's
    /// fields are its own.
    fn field_ty(&self, ty: TyId, field: TyId) -> TyId {
        let types = &self.typed.types;
        let (TyKind::Adt { def, targs, .. }, TyKind::Param { index, .. }) =
            (types.kind(ty), types.kind(field))
        else {
            return field;
        };
        let adts = &self.typed.adts;
        if adts.of_ty(types, ty) != adts.of_def.get(&def).copied() {
            return field;
        }
        types
            .list(targs)
            .get(index as usize)
            .copied()
            .unwrap_or(field)
    }

    /// The child path of `path` selecting `sel`.
    fn child_at(&self, path: u32, sel: Sel) -> Option<u32> {
        let mut next = path + 1;
        self.child(&mut next, self.s.paths[path as usize].end, sel)
    }

    /// Whether a child path of `path` selects a field ordinal in `fields`
    /// (rustc's downcast path of that variant).
    fn selects_variant(&self, path: u32, fields: std::ops::Range<u32>) -> bool {
        let end = self.s.paths[path as usize].end;
        let mut next = path + 1;
        while next < end {
            let child = self.s.paths[next as usize];
            if matches!(child.sel, Sel::Field(at) if fields.contains(&at)) {
                return true;
            }
            next = child.end;
        }
        false
    }
}
