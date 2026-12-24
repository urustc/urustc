//! Imported declarations stated after typing (the on-demand loading): a
//! separate client decodes a provider's body when an instance demands it
//! ([`Typed::demand_body`]), so the declarations that body names are
//! stated once the crate's own items are typed. Typing derived its
//! records of the declarations it stated in passes over all of them
//! ([`super::check_crate`]); the ones stated here derive theirs as they
//! arrive ([`Cx::settle_late`]), before the demanding phase reads them.

use super::ty::TyKind;
use super::{Cx, TResult, Typed};
use crate::names::NONE;

/// How much of the typed crate's tables the derived records cover.
#[derive(Clone, Copy, Default)]
pub(crate) struct Marks {
    impls: usize,
    fields: usize,
    types: usize,
}

impl Marks {
    fn of(out: &Typed) -> Marks {
        Marks {
            impls: out.traits.impls.len(),
            fields: out.adts.fields.len(),
            types: out.types.len(),
        }
    }
}

impl Typed {
    /// Definition `def`'s type, if it has one: those typing stated
    /// ([`Typed::def_types`]), and an imported declaration's stated
    /// since.
    pub fn def_type(&self, def: u32) -> Option<super::TyId> {
        if let Ok(at) = self.def_types.binary_search_by_key(&def, |&(d, _)| d) {
            return Some(self.def_types[at].1);
        }
        let ty = *self.def_ty.get(def as usize)?;
        let imported = self.imports(def);
        (imported && ty != NONE && ty != super::ALIAS_OPEN).then_some(ty)
    }

    /// Typing is over: the declarations stated from here on derive
    /// their records as they arrive.
    pub(super) fn close_imports(&mut self) {
        self.decoding.late = true;
        self.decoding.settled = Marks::of(self);
    }

    /// Decodes imported `def`'s body template if its provider published
    /// one and no demand decoded it yet, with the declarations it names;
    /// whether [`Typed::imported_templates`] grew. A provider's record
    /// the client cannot state stops it.
    pub fn demand_body(&mut self, def: u32) -> bool {
        if self.template_of.contains_key(&def) || !self.decoding.late {
            return false;
        }
        let from = self.imported_templates.len();
        let stated = self.with_host(|host| {
            host.reset_proofs();
            host.import_body(def)?;
            host.settle_imports()?;
            host.settle_late()
        });
        if stated.is_err() {
            crate::metadata::refuse(crate::metadata::wire::Malformed(
                super::imported::BAD_IMPORT,
            ));
        }
        self.imported_templates.len() > from
    }

    /// Declares imported impl member `def` if its impl left it to its
    /// first use ([`Cx::state_impls`]), with the declarations its
    /// signature names; whether it did.
    pub fn demand_member(&mut self, def: u32) -> bool {
        let stated = self.def_ty.get(def as usize).is_some_and(|&ty| ty != NONE);
        if stated || !self.decoding.late || !self.imports(def) {
            return false;
        }
        let declared = self.with_host(|host| {
            host.reset_proofs();
            host.declare_import(def)?;
            host.settle_imports()?;
            host.settle_late()
        });
        if declared.is_err() {
            crate::metadata::refuse(crate::metadata::wire::Malformed(
                super::imported::BAD_IMPORT,
            ));
        }
        self.decoding.demanded_members += 1;
        true
    }

    /// Declares the methods that trait `def`'s objects have and that wait
    /// for a use ([`crate::metadata::MEMBER_PROVIDED`]).
    pub fn demand_members(&mut self, def: u32) {
        if !self.imports(def) {
            return;
        }
        let Some(&at) = self.traits.of_def.get(&def) else {
            return;
        };
        for i in 0..self.traits.decls[at as usize].members.len() {
            let member = self.traits.decls[at as usize].members[i];
            if !self.object_optouts.contains_key(&member) {
                self.demand_member(member);
            }
        }
    }
}

impl Cx<'_> {
    /// Forgets the proofs an earlier demand's declarations decided: a
    /// later one states more impls.
    fn reset_proofs(&mut self) {
        self.auto_frontiers = Default::default();
        self.proofs = Default::default();
    }

    /// Derives the records the phases after typing read of the
    /// declarations stated since the last demand: the impls' index
    /// entries and their aggregates' destructors and built-in bits, the
    /// aggregates' unsized tails and normalized fields, the closed
    /// signatures' normal forms.
    pub(super) fn settle_late(&mut self) -> TResult<()> {
        let from = self.out.decoding.settled;
        // The first tracked function an instance names declares the type
        // of its callers' locations.
        if self.out.callers.location == NONE && !self.out.callers.tracked.is_empty() {
            let role = (self.k.imported).source_role(crate::metadata::LANG_ROLE, "panic_location");
            if let Some(def) = role.filter(|def| self.out.records.of_def.contains_key(def)) {
                self.out.state_location(def);
            }
        }
        let traits = &self.out.traits;
        let (copy, clone) = (
            traits.lang_trait(super::traits::Lang::Copy),
            traits.lang_trait(super::traits::Lang::Clone),
        );
        let mut copies = false;
        for at in from.impls..self.out.traits.impls.len() {
            let trait_def = self.out.traits.impls[at].tref.def;
            copies |= Some(trait_def) == copy || Some(trait_def) == clone;
            self.index_impl(at as u32, trait_def);
        }
        if self.k.source_layout {
            let role = (self.k.imported).source_role(crate::metadata::LANG_ROLE, "drop");
            self.register_source_drops_of(role.unwrap_or(NONE), from.impls);
        }
        if copies {
            self.late_copy_impls(from.impls);
        }
        if self.out.records.fields.len() > from.fields {
            self.settle_tails();
            self.with_records(|out| out.normalize_fields(from.fields));
        }
        // A closed signature that writes projections is read as its
        // normal form ([`Typed::settle_signatures`]).
        for t in from.types..self.out.types.len() {
            let types = &self.out.types;
            if let TyKind::FnItem { sig, .. } = types.kind(t as u32)
                && types.has_projections(sig)
                && !types.has_params(sig)
            {
                let normal = self.with_records(|out| out.normalize(sig));
                self.out.settled_signatures.insert(sig, normal);
            }
        }
        self.out.decoding.settled = Marks {
            impls: self.out.traits.impls.len(),
            fields: self.out.records.fields.len(),
            types: self.out.types.len(),
        };
        Ok(())
    }
}
