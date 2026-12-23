//! What a variant test says about a later destruction.
//!
//! Where a branch has found that an enum is, or is not, one of its
//! variants, the fields of the variants it is not hold nothing. A hosted
//! unit's flow clears both states of their paths on that edge: neither
//! initialized nor moved, so a join takes the other edge's state. A value
//! with a single part left is then destroyed by that part alone, and one
//! with none (`if let Err(e) = result { return Err(e); }`, past the
//! return) not at all.
//!
//! The variant may only change where the flow sees it. A test counts when
//! its place is reached through fields alone, no field of an `UnsafeCell`,
//! a union, a `ManuallyDrop` or a type with a destructor, and when the
//! body borrows nothing of the owner but by shared reference.
//!
//! The dropping fields of a tested enum are paths even when nothing moves
//! one out ([`Path::tested`]). Such a path is initialized with the owner
//! above it, whose flag is its own.

use super::arrays::Key;
use super::{LResult, Op, Part, Path, Planner, Recipes, Sel, Want};
use crate::bodies::{Place, ProjKind, Rvalue, StmtKind, Term};
use crate::names::{FxMap, NONE};
use crate::types::adt::Adt;
use crate::types::ty::{TyId, TyKind};
use std::ops::Range;

/// The most dropping fields of an enum that become paths for its tests.
const MAX_FIELDS: usize = 64;

/// A branch on whether the enum at `place` is `variant`, which ends block
/// `block` of the body.
#[derive(Clone, Copy, Debug)]
pub(super) struct Test {
    block: u32,
    place: Place,
    variant: u32,
    /// The enum's path once paths have numbers.
    path: u32,
}

impl Planner<'_, '_> {
    /// Collects the body's tests that count, and returns the keys of the
    /// enums they test and of their fields that are not in `moved`. Both
    /// are ascending.
    pub(super) fn note_tests(&mut self, moved: &[Key]) -> LResult<Vec<Key>> {
        let mut noted: Vec<Key> = Vec::new();
        let mut tests = std::mem::take(&mut self.s.tests);
        tests.clear();
        let [_, values, _, blocks, _] = self.ranges();
        for (block, at) in blocks.enumerate() {
            let record = self.b.blocks[at];
            if let Term::Branch { cond, .. } = record.term
                && let Rvalue::IsVariant { variant, place } =
                    self.b.values[values.start + cond as usize].rvalue
                && record.first < record.end
                && matches!(self.b.stmts[record.end as usize - 1].kind,
                    StmtKind::Value(v) if v == cond)
                && self.is_followed(place)
            {
                tests.push(Test {
                    block: block as u32,
                    place,
                    variant,
                    path: NONE,
                });
            }
        }
        if !tests.is_empty() {
            let exposed = self.exposed_roots();
            tests.retain(|test| {
                let key = self.place_key(test.place);
                key.is_some_and(|(root, _)| exposed.binary_search(&root).is_err())
            });
            let mut places: FxMap<Place, ()> = FxMap::default();
            for test in &tests {
                if places.insert(test.place, ()).is_none() {
                    self.note_fields(test.place, &mut noted)?;
                }
            }
            noted.sort_unstable();
            noted.dedup();
            noted.retain(|key| moved.binary_search(key).is_err());
        }
        self.s.tests = tests;
        Ok(noted)
    }

    /// Finds the paths of the tested enums.
    pub(super) fn number_tests(&mut self) {
        let mut tests = std::mem::take(&mut self.s.tests);
        tests.retain_mut(|test| match self.path_of(test.place) {
            Some((path, true)) if self.s.paths[path as usize].end > path + 1 => {
                test.path = path;
                true
            }
            _ => false,
        });
        self.s.tests = tests;
    }

    /// The enum path and variant the branch that ends block `block` tests.
    pub(super) fn test_of(&self, block: u32) -> Option<(u32, u32)> {
        let tests = &self.s.tests;
        let at = tests.binary_search_by_key(&block, |test| test.block);
        at.ok().map(|at| (tests[at].path, tests[at].variant))
    }

    /// Whether the variant of the enum at `place` changes only by stores
    /// to an owner's fields and by borrows.
    fn is_followed(&mut self, place: Place) -> bool {
        if self.open_enum(self.place_ty(place)).is_none() {
            return false;
        }
        let projections = self.ranges()[4].start;
        let mut at = place;
        while let Place::Projection(p) = at {
            let proj = self.b.projections[projections + p as usize];
            if !matches!(proj.kind, ProjKind::Field(_)) || self.hides_changes(proj.base) {
                return false;
            }
            at = proj.base;
        }
        matches!(self.place_key(place), Some((root, true)) if self.is_tracked(root))
    }

    /// Whether the fields of the aggregate at `place` may change, or be
    /// destroyed, by other means than the body's own statements.
    fn hides_changes(&self, place: Place) -> bool {
        let (adts, ty) = (&self.typed.adts, self.place_ty(place));
        let TyKind::Adt { def, .. } = self.typed.types.kind(ty) else {
            return false;
        };
        if def == adts.unsafe_cell || def == adts.manually_drop {
            return true;
        }
        adts.of_ty(&self.typed.types, ty).is_none_or(|adt| {
            let a = &adts.adts[adt as usize];
            a.is_union || a.drop != NONE
        })
    }

    /// The owners any part of which is borrowed mutably or by a raw
    /// pointer, ascending.
    fn exposed_roots(&mut self) -> Vec<u32> {
        let mut exposed = Vec::new();
        for at in self.ranges()[1].clone() {
            let value = self.b.values[at];
            if let Rvalue::Borrow(place) = value.rvalue
                && !matches!(
                    self.typed.types.kind(value.ty),
                    TyKind::Reference { mutable: false, .. }
                )
                && let Some((root, _)) = self.place_key(place)
            {
                exposed.push(root);
            }
        }
        exposed.sort_unstable();
        exposed.dedup();
        exposed
    }

    /// Notes the enum at `place`, what it is a part of and its dropping
    /// fields.
    fn note_fields(&mut self, place: Place, noted: &mut Vec<Key>) -> LResult<()> {
        let ty = self.place_ty(place);
        let Some(adt) = self.open_enum(ty) else {
            return Ok(());
        };
        let fields = self.dropping_fields(adt);
        self.charge(fields.len() as u64 + 1)?;
        if fields.len() > MAX_FIELDS {
            return Ok(());
        }
        let Some((root, true)) = self.place_key(place) else {
            return Ok(());
        };
        let mut sels = self.s.sels.clone();
        for len in 0..=sels.len() {
            noted.push((root, sels[..len].to_vec()));
        }
        for (_, index, _) in fields {
            sels.push(Sel::Field(index));
            noted.push((root, sels.clone()));
            sels.pop();
        }
        Ok(())
    }

    /// The variant, index and type of each field of enum `adt` whose
    /// destruction runs code.
    fn dropping_fields(&self, adt: u32) -> Vec<(u32, u32, TyId)> {
        let adts = &self.typed.adts;
        let Adt { first, count, .. } = adts.adts[adt as usize];
        let start = adts.variants[first as usize].first;
        let mut fields = Vec::new();
        for v in first..first + count {
            let variant = adts.variants[v as usize];
            for at in variant.first..variant.first + variant.count {
                let ty = adts.fields[at as usize].ty;
                if self.needs_drop(ty) {
                    fields.push((v, at - start, ty));
                }
            }
        }
        fields
    }

    /// On the edge of a test of enum path `path` for `variant` where the
    /// test holds (`then`) or fails: clears the paths of the variants the
    /// enum is not.
    pub(super) fn leave_variants(
        &mut self,
        state: &mut [u64],
        (path, variant): (u32, u32),
        then: bool,
    ) -> LResult<()> {
        let end = self.s.paths[path as usize].end;
        let active = self.variant_paths(path, variant);
        let words = self.words();
        self.charge(u64::from(end - path) / 64 + 1)?;
        if then {
            Self::clear_paths(state, words, path + 1..active.start);
            Self::clear_paths(state, words, active.end..end);
        } else {
            Self::clear_paths(state, words, active);
        }
        Ok(())
    }

    /// The paths below enum path `path` that are in the fields of
    /// `variant`: a path's children are numbered in field order.
    fn variant_paths(&self, path: u32, variant: u32) -> Range<u32> {
        let adts = &self.typed.adts;
        let variant = adts.variants[variant as usize];
        let start = adts.variants[adts.adts[variant.adt as usize].first as usize].first;
        let first = variant.first - start;
        let depth = self.s.keys[path as usize].1.len();
        let end = self.s.paths[path as usize].end;
        let below = &self.s.keys[path as usize + 1..end as usize];
        let before = |field: u32| {
            let at = below.partition_point(|(_, sels)| sels[depth] < Sel::Field(field));
            path + 1 + at as u32
        };
        before(first)..before(first + variant.count)
    }

    /// Clears both states of `paths`, which may be none.
    fn clear_paths(state: &mut [u64], words: usize, paths: Range<u32>) {
        if paths.is_empty() {
            return;
        }
        let (lo, hi) = (paths.start as usize, paths.end as usize);
        let mut w = lo / 64;
        while w * 64 < hi {
            let from = lo.max(w * 64) - w * 64;
            let to = hi.min(w * 64 + 64) - w * 64;
            let mask = (u64::MAX >> (64 - (to - from))) << from;
            state[w] &= !mask;
            state[words + w] &= !mask;
            w += 1;
        }
    }

    /// Whether path `path` has a path below it that the body moves out of
    /// or stores to.
    pub(super) fn is_divided(&self, path: u32) -> bool {
        let below = path as usize + 1..self.s.paths[path as usize].end as usize;
        self.s.paths[below].iter().any(|p| !p.tested)
    }

    /// The path whose flag says whether `path` is initialized.
    pub(super) fn flag_owner(&self, mut path: u32) -> u32 {
        while self.s.paths[path as usize].tested && self.s.paths[path as usize].parent != NONE {
            path = self.s.paths[path as usize].parent;
        }
        path
    }

    /// Whether a part of path `path`'s value is known not to be there.
    pub(super) fn lacks_part(&self, path: u32, state: &[u64]) -> bool {
        (path + 1..self.s.paths[path as usize].end).any(|p| {
            let ty = self.s.paths[p as usize].ty;
            !self.bit(state, p, 0) && ty != NONE && Recipes::destroys(self.typed, ty)
        })
    }

    /// The destruction of path `path`'s value, which is whole but for the
    /// parts that are not there, under `flag`: of its one part left, else
    /// of the value.
    pub(super) fn elaborate_rest(
        &mut self,
        path: u32,
        flag: u32,
        state: &[u64],
    ) -> LResult<Option<Op>> {
        let Path { ty, end, .. } = self.s.paths[path as usize];
        self.charge(u64::from(end - path))?;
        let whole = Want::Path(path);
        if !self.lacks_part(path, state) {
            let recipe = self.want(ty, whole);
            return Ok(Some(Op::Whole { recipe, flag }));
        }
        let mut fields = Vec::new();
        let is_enum = match self.open_enum(ty) {
            Some(adt) => {
                fields = self.dropping_fields(adt);
                true
            }
            None if self.is_open_type(ty) => {
                let mut parts = Vec::new();
                super::fields_of(self.typed, ty, &mut parts);
                fields.extend(parts.iter().map(|&(at, field, _)| (0, at, field)));
                false
            }
            None => {
                let recipe = self.want(ty, whole);
                return Ok(Some(Op::Whole { recipe, flag }));
            }
        };
        self.charge(fields.len() as u64)?;
        // An enum's flag is tested before its tag.
        let inner = if is_enum { NONE } else { flag };
        let mut next = path + 1;
        let mut left = None;
        for (variant, index, field) in fields {
            let sel = Sel::Field(index);
            let op = match self.child(&mut next, end, sel) {
                Some(child) if !self.bit(state, child, 0) => None,
                Some(child) => self.elaborate_rest(child, inner, state)?,
                None => Some(Op::Whole {
                    recipe: self.want(field, Want::Part(path, sel)),
                    flag: inner,
                }),
            };
            let Some(op) = op else {
                continue;
            };
            if left.is_some() {
                let recipe = self.want(ty, whole);
                return Ok(Some(Op::Whole { recipe, flag }));
            }
            let offset = self.typed.layouts.offset(ty, index);
            left = Some((variant, Part { offset, op }));
        }
        let Some((variant, part)) = left else {
            return Ok(None);
        };
        let op = self.push_part(part);
        if !is_enum {
            return Ok(Some(op));
        }
        let offset = u64::from(variant);
        let Op::Fields { first, end } = self.push_part(Part { offset, op }) else {
            unreachable!("a part's fields");
        };
        self.check_storage()?;
        Ok(Some(Op::Variants { first, end, flag }))
    }

    /// The open destruction of one part.
    fn push_part(&mut self, part: Part) -> Op {
        let first = self.s.parts.len() as u32;
        self.s.parts.push(part);
        Op::Fields {
            first,
            end: first + 1,
        }
    }
}
