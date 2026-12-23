//! Constant patterns of a source core's types (PA32): rustc lets a
//! constant be a pattern when the aggregates of its value implement
//! `StructuralPartialEq` (the `structural_peq` language item a `PartialEq`
//! derive implements) and its type implements `PartialEq`.
//!
//! The reference's rules (probes `student.tests/pa32/loop177/constpat/`):
//! the structural requirement comes first ("source constant pattern
//! requires StructuralPartialEq: ..."), through a struct's fields, tuples,
//! arrays and references (`S(T2(1))` owes `T2`'s); then a type other than
//! a primitive owes `PartialEq` itself ("source constant pattern requires
//! PartialEq: ..."; a tuple, array or reference too). Both walk the
//! constant's value, so an enum constant owes no impl for the fields of
//! its other variants, nor an empty slice one for its element. The
//! pattern is typed before the constant's evaluation, which requires what
//! every value of the type holds; what this value adds is its expansion's
//! to check ([`Cx::value_structural`]). A crate over
//! the course library keeps PA13's rule (the derive's flag,
//! [`super::constval::structural`]).

use super::body::Body;
use super::opcall::LANG_EQ;
use super::solve::Outcome;
use super::traits::Lang;
use super::ty::{TyId, TyKind};
use super::{Cx, TResult};
use crate::names::FxMap;
use crate::syntax::NodeId;

const NOT_STRUCTURAL: &str = "source constant pattern requires StructuralPartialEq: trait callable requires an unambiguous concrete implementation";
const NOT_PARTIAL_EQ: &str = "source constant pattern requires PartialEq: trait callable requires an unambiguous concrete implementation";

impl Body<'_, '_> {
    /// Checks that constant pattern `pat` of type `ty` may be matched
    /// structurally.
    pub(super) fn constant_structural(&mut self, pat: NodeId, ty: TyId) -> TResult<()> {
        if !self.cx.sourced() {
            return match super::constval::structural(self.cx, ty) && self.compares(ty)? {
                true => Ok(()),
                false => Err(self.error(pat, super::pattern::NOT_STRUCTURAL)),
            };
        }
        let marker = self.cx.out.traits.lang_trait(Lang::StructuralPeq);
        let mut stack = vec![ty];
        let mut seen = FxMap::default();
        while let Some(t) = stack.pop() {
            if seen.insert(t, ()).is_some() {
                continue;
            }
            let types = &self.cx.out.types;
            match types.kind(t) {
                TyKind::Tuple(items) => stack.extend(types.list(items).iter().copied()),
                TyKind::Array {
                    len_lo: 0,
                    len_hi: 0,
                    ..
                }
                | TyKind::Slice(_) => {}
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                TyKind::Reference { referent, .. } => stack.push(referent),
                TyKind::Adt { def, .. } => {
                    if !self.implements(marker, &[t])? {
                        return Err(self.error(pat, NOT_STRUCTURAL));
                    }
                    self.cx.ready_fields(def)?;
                    let adts = &self.cx.out.records;
                    let Some(at) = adts.template_of_ty(&self.cx.out.types, t) else {
                        continue;
                    };
                    let adt = &adts.adts[at as usize];
                    if adt.is_enum {
                        continue;
                    }
                    let count = adts.variants[adt.first as usize].count;
                    for i in 0..count {
                        stack.extend(self.cx.field_type(t, i));
                    }
                }
                _ => {}
            }
        }
        let eq = self
            .cx
            .out
            .traits
            .source_defs
            .get(&(LANG_EQ as u32))
            .copied();
        if !matches!(self.cx.out.types.kind(ty), TyKind::Prim(_))
            && !self.implements(eq, &[ty, ty])?
        {
            return Err(self.error(pat, NOT_PARTIAL_EQ));
        }
        Ok(())
    }

    /// Whether `ty` implements the course library's `PartialEq`: by its
    /// derives, or by the crate's implementation for a type argument.
    fn compares(&mut self, ty: TyId) -> TResult<bool> {
        let out = &self.cx.out;
        if out
            .records
            .implements(&out.types, ty, super::adt::PARTIAL_EQ)
        {
            return Ok(true);
        }
        let eq = self.cx.typed_cmp(crate::names::library::CMP_PARTIAL_EQ);
        self.implements(eq.map(|t| t.def), &[ty, ty])
    }

    /// Whether the goal `trait_def` of `targs` holds (no trait: no).
    fn implements(&mut self, trait_def: Option<u32>, targs: &[TyId]) -> TResult<bool> {
        let Some(def) = trait_def else {
            return Ok(false);
        };
        let targs: Vec<super::infer::T> =
            targs.iter().map(|&t| super::infer::T::canon(t)).collect();
        Ok(self.select_goal(def, &targs, 0, None)? == Outcome::Proved)
    }
}

impl Cx<'_> {
    /// Checks that aggregate type `ty` of a value a constant pattern at
    /// `node` of `file` holds may be matched structurally, each type once
    /// (`seen`).
    pub(super) fn value_structural(
        &mut self,
        (file, node): (u32, NodeId),
        ty: TyId,
        seen: &mut FxMap<TyId, ()>,
    ) -> TResult<()> {
        if seen.insert(ty, ()).is_some() {
            return Ok(());
        }
        if !self.sourced() {
            return match super::constval::structural(self, ty) {
                true => Ok(()),
                false => Err(self.error(file, node, super::pattern::NOT_STRUCTURAL)),
            };
        }
        let Some(marker) = self.out.traits.lang_trait(Lang::StructuralPeq) else {
            return Ok(());
        };
        match self.proves(&[], marker, &[ty], &[], 0, file, node)? {
            true => Ok(()),
            false => Err(self.error(file, node, NOT_STRUCTURAL)),
        }
    }
}
