//! A source core's union fields (PA32): rustc's `BikeshedGuaranteedNoDrop`
//! rule over the crate's own declarations. A `no_core` crate's union
//! field needs a `Copy` proof, or, when the crate declares the
//! `bikeshed_guaranteed_no_drop` language trait, its builtin cases: a
//! reference, the crate's `manually_drop` language struct, or a tuple or
//! array of such types (core's `mem::transmutability` union of
//! `ManuallyDrop<Src>` and `ManuallyDrop<Dst>`). The trait's declaration
//! must be exactly core's — empty, with `#[rustc_deny_explicit_impl]` and
//! `#[rustc_dyn_incompatible_trait]`, neither unsafe, auto nor bounded —
//! or the input is refused after the loan checks (the reference's
//! order, probes `loop177/typing2/probes/md_*`).

use super::Cx;
use super::ty::{TyId, TyKind};
use crate::names::{DefKind, NONE, node_key};
use crate::syntax::ItemKind;

const FIELD: &str = "source union field requires its actual NoDrop or Copy proof";
/// The reference's input error for an inexact trait declaration.
pub(super) const EXACT: &str = "source NoDrop requires its exact empty deny-impl declaration";

/// The crate's `bikeshed_guaranteed_no_drop` trait and `manually_drop`
/// struct, when it or its source core declares them.
#[derive(Clone, Copy, Default)]
pub(super) struct SourceNoDrop {
    trait_def: Option<u32>,
    manually_drop: Option<u32>,
}

impl Cx<'_> {
    /// The crate's source NoDrop declarations (a `no_core` crate's), with
    /// the input error an inexact trait declaration owes.
    pub(super) fn source_no_drop(&self) -> (SourceNoDrop, Option<&'static str>) {
        let k = self.k;
        let mut out = SourceNoDrop::default();
        if !k.no_core {
            return (out, None);
        }
        let named = |def: u32, name: &str| {
            self.item_lang_as(def, |s| (s == name).then_some(()))
                .is_some()
        };
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            let def = def as u32;
            if d.file == NONE || !matches!(d.kind, DefKind::Trait | DefKind::Struct) {
                continue;
            }
            let Some(&wrapper) = self.wrappers.get(&node_key(d.file, d.node)) else {
                continue;
            };
            let source = &k.files[d.file as usize];
            if !crate::sysroot::roles::mentions_lang(&source.ast, &source.text, wrapper) {
                continue;
            }
            match d.kind {
                DefKind::Trait
                    if out.trait_def.is_none() && named(def, "bikeshed_guaranteed_no_drop") =>
                {
                    out.trait_def = Some(def)
                }
                DefKind::Struct if out.manually_drop.is_none() && named(def, "manually_drop") => {
                    out.manually_drop = Some(def)
                }
                _ => {}
            }
        }
        let inexact = out.trait_def.is_some_and(|def| !self.exact_no_drop(def));
        // A client's are its source core's (PA46: std's `union Data<T, F>`
        // of two `ManuallyDrop`s).
        let role = |name| k.imported.source_role(crate::metadata::LANG_ROLE, name);
        out.trait_def = out
            .trait_def
            .or_else(|| role("bikeshed_guaranteed_no_drop"));
        out.manually_drop = out.manually_drop.or_else(|| role("manually_drop"));
        (out, inexact.then_some(EXACT))
    }

    /// Whether trait `def`'s declaration is core's `BikeshedGuaranteedNoDrop`.
    fn exact_no_drop(&self, def: u32) -> bool {
        let (_, _, item) = self.item_of(def);
        let ItemKind::Trait {
            is_const: false,
            is_unsafe: false,
            is_auto: false,
            is_alias: false,
            bounds,
            items,
        } = item.kind
        else {
            return false;
        };
        let d = self.k.defs[def as usize];
        let ast = &self.k.files[d.file as usize].ast;
        ast.list(bounds).is_empty()
            && ast.list(items).is_empty()
            && ast.list(item.where_clause).is_empty()
            && self.has_attr_word(def, "rustc_deny_explicit_impl")
            && self.has_attr_word(def, "rustc_dyn_incompatible_trait")
    }

    /// Why a source core's union cannot have a field of type `ty`: none for
    /// one that is `Copy` or, when the crate declares the trait, a NoDrop
    /// case.
    pub(super) fn source_union_field_error(
        &self,
        ty: TyId,
        nodrop: SourceNoDrop,
    ) -> Option<&'static str> {
        let types = &self.out.types;
        let structural = nodrop.trait_def.is_some();
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if self.out.records.is_copy(types, t) {
                continue;
            }
            match types.kind(t) {
                TyKind::Reference { .. } if structural => {}
                TyKind::Tuple(list) if structural => stack.extend_from_slice(types.list(list)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } if structural => {
                    stack.push(elem)
                }
                TyKind::Adt { def, .. } if structural && Some(def) == nodrop.manually_drop => {}
                _ => return Some(FIELD),
            }
        }
        None
    }
}
