//! The built-in `Pointee` trait of a source core (PA31): every type
//! meets it (the solver's language rule), and its one associated type,
//! the `metadata_type` a pointer to the type carries, is rustc's
//! built-in projection candidate (`assemble_candidates_for_pointee`):
//! `()` for a sized or an extern type, `usize` for a slice or `str`, the
//! source core's `DynMetadata` for an object, a struct's unsized tail's
//! metadata; a parameter or projection not known to be sized keeps the
//! application rigid (`metadata<T: PointeeSized>`'s `<T as
//! Pointee>::Metadata`), a struct over such a tail the tail's, and an
//! object without that struct its own.
//!
//! The built-in `DiscriminantKind` (PA32) is met by every type too; its
//! `discriminant_type` is rustc's `Ty::discriminant_ty` ([`discriminant`]).
//! Its declaration keeps core's `#[rustc_deny_explicit_impl]` and
//! `#[rustc_dyn_incompatible_trait]` markers, or the input is refused
//! after the loan checks, as the reference does (probes
//! `student.tests/pa32/loop177/typing2/probes/dk_*`).

use super::adt::Adts;
use super::ty::{self, Region, Subst, TyId, TyKind, Types};
use crate::names::NONE;

/// The metadata of a pointer.
pub(super) enum Metadata {
    Known(TyId),
    /// The rigid application over this type.
    Rigid(TyId),
}

/// The metadata a pointer to `self_ty` carries.
pub(super) fn metadata(types: &mut Types, adts: &Adts, self_ty: TyId) -> Metadata {
    let mut t = self_ty;
    // A struct's tail chain is bounded by its nesting.
    for _ in 0..64 {
        if types.is_sized(t) {
            return Metadata::Known(ty::UNIT);
        }
        let tail = match types.kind(t) {
            TyKind::Slice(_) => return Metadata::Known(ty::USIZE),
            _ if t == ty::STR => return Metadata::Known(ty::USIZE),
            TyKind::Foreign { .. } => return Metadata::Known(ty::UNIT),
            TyKind::Dynamic { .. } if adts.dyn_metadata != NONE => {
                let targs = types.intern_list(&[t]);
                return Metadata::Known(types.intern(TyKind::Adt {
                    def: adts.dyn_metadata,
                    args: ty::List::EMPTY,
                    targs,
                }));
            }
            TyKind::Tuple(list) => types.list(list).last().copied(),
            TyKind::Adt { def, args, targs } => match types.tail_param(def) {
                Some(at) => types.list(targs).get(at as usize).copied(),
                None => types
                    .fixed_tail(def)
                    .map(|tail| instantiated(types, tail, (args, targs))),
            },
            _ => None,
        };
        match tail {
            Some(tail) => t = tail,
            None => break,
        }
    }
    Metadata::Rigid(t)
}

/// A declaration's type `t` over its instance's arguments.
fn instantiated(types: &mut Types, t: TyId, (args, targs): (ty::List, ty::List)) -> TyId {
    let regions: Vec<Region> = types
        .list(args)
        .iter()
        .map(|&r| Region::from_raw(r))
        .collect();
    let items = types.list(targs).to_vec();
    types.subst(
        t,
        Subst {
            regions: Some(&regions),
            types: &items,
        },
    )
}

/// Whether projection owner `owner` is the source `Pointee` trait.
pub(super) fn is_pointee(traits: &super::traits::Traits, owner: u32) -> bool {
    traits.lang_trait(super::traits::Lang::Pointee) == Some(owner)
}

/// The reference's input error for a `DiscriminantKind` declaration
/// without core's markers.
const DISCRIMINANT_EXACT: &str =
    "source DiscriminantKind changed its exact marker or member contract";

impl super::Cx<'_> {
    /// The late input error a source `DiscriminantKind` without both of
    /// core's markers owes ([`super::Typed::late_input`]).
    pub(super) fn discriminant_kind_inexact(&self) -> Option<&'static str> {
        let def = self
            .out
            .traits
            .lang_trait(super::traits::Lang::DiscriminantKind)?;
        if self.k.imported.contains(def) {
            return None;
        }
        let exact = self.has_attr_word(def, "rustc_deny_explicit_impl")
            && self.has_attr_word(def, "rustc_dyn_incompatible_trait");
        (!exact).then_some(DISCRIMINANT_EXACT)
    }
}

/// Whether projection owner `owner` is the source `DiscriminantKind`.
pub(super) fn is_discriminant_kind(traits: &super::traits::Traits, owner: u32) -> bool {
    traits.lang_trait(super::traits::Lang::DiscriminantKind) == Some(owner)
}

/// The built-in `DiscriminantKind` projection of `self_ty` (rustc's
/// `Ty::discriminant_ty`): an enum's discriminant integer type, a
/// pattern type's base's, `u8` for any other type; `None` (rigid) for a
/// parameter, projection or opaque, or an aggregate whose record is not
/// at hand.
pub(super) fn discriminant(types: &Types, adts: &super::adt::Adts, self_ty: TyId) -> Option<TyId> {
    let mut t = self_ty;
    while let TyKind::Pattern { base, .. } = types.kind(t) {
        t = base;
    }
    match types.kind(t) {
        TyKind::Param { .. }
        | TyKind::Projection { .. }
        | TyKind::Opaque { .. }
        | TyKind::ConstParam { .. }
        | TyKind::ConstValue { .. } => None,
        TyKind::Adt { def, .. } => {
            let &adt = adts.of_def.get(&def)?;
            Some(match adts.adts[adt as usize].is_enum {
                true => ty::int_ty(adts.discr_ty(adt)),
                false => ty::U8,
            })
        }
        _ => Some(ty::U8),
    }
}

impl super::body::Body<'_, '_> {
    /// The built-in `Pointee` projection `p` of its known `Self`: its
    /// metadata, a slice's whatever its element; else the rigid
    /// application once its arguments are complete.
    pub(super) fn pointee_projection(
        &mut self,
        p: &super::infer::Projection,
        self_ty: super::infer::T,
    ) -> Option<super::infer::T> {
        use super::infer::{T, View};
        if matches!(self.view(self_ty), View::Slice(_)) {
            return Some(T::canon(ty::USIZE));
        }
        let known = self.complete(self_ty)?;
        let out = &mut self.cx.out;
        let rigid = match metadata(&mut out.types, &out.records, known) {
            Metadata::Known(value) => return Some(T::canon(value)),
            Metadata::Rigid(t) => t,
        };
        let targs = self.cx.out.types.intern_list(&[rigid]);
        Some(T::canon(self.cx.out.types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: p.args,
            targs,
        })))
    }

    /// The built-in `DiscriminantKind` projection `p` of its known
    /// `Self` ([`discriminant`]), else the rigid application.
    pub(super) fn discriminant_projection(
        &mut self,
        p: &super::infer::Projection,
        self_ty: super::infer::T,
    ) -> Option<super::infer::T> {
        use super::infer::T;
        let known = self.complete(self_ty)?;
        if let Some(value) = discriminant(&self.cx.out.types, &self.cx.out.records, known) {
            return Some(T::canon(value));
        }
        let mut items = Vec::with_capacity(p.targs.len());
        for &t in &p.targs {
            items.push(self.complete(t)?);
        }
        let targs = self.cx.out.types.intern_list(&items);
        Some(T::canon(self.cx.out.types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: p.args,
            targs,
        })))
    }
}
