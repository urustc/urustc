//! Imported functions' opaque results ([`crate::metadata::results`]).
//!
//! Each is stated as a declaration of the client's own
//! ([`super::opaque::Opaque`]): a use sees its bounds and captures, the
//! auto traits of its hidden type and, once hidden types are final, that
//! type. A trait method's is refined by its implementations and selects
//! them as a source trait's does ([`super::rpitit`]).

use super::imported::bad_import;
use super::opaque::Opaque;
use super::ty::Region;
use super::{Cx, TResult};
use crate::metadata::results::ResultRecord;
use crate::names::NONE;

impl Cx<'_> {
    /// Declares the opaque results of function `def` of crate `c`, its
    /// trait and its parameters declared.
    pub(super) fn import_results(
        &mut self,
        c: u32,
        def: u32,
        results: &[ResultRecord],
    ) -> TResult<()> {
        let parent = self.member_parent_params(def);
        let trait_result = self.member_trait(def).is_some();
        let first = self.out.opaques.decls.len() as u32;
        let ids = first..first + results.len() as u32;
        // All are named before any type is read: one's equality may name
        // another (`impl Iterator<Item = impl Display>`).
        for (id, result) in ids.clone().zip(results) {
            self.out
                .types
                .opaque_order
                .insert(id, (parent, trait_result));
            self.out.opaques.decls.push(Opaque {
                source: (NONE, NONE),
                app: NONE,
                refs: Vec::new(),
                outlives: result
                    .outlives
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect(),
                hidden: NONE,
                bound_hidden: NONE,
                view_hidden: NONE,
                owner: def,
                trait_result,
                bounds: Vec::new(),
                foralls: Vec::new(),
                quantified: result.quantified.clone(),
                elaborated: Vec::new(),
                const_traits: Vec::new(),
            });
            let bits = &mut self.out.records.opaque_bits;
            bits.resize(id as usize + 1, 0);
            bits[id as usize] = result.bits;
        }
        self.out.opaques.owned.insert(def, ids.clone().collect());
        for (id, result) in ids.clone().zip(results) {
            let app = self.import_type(c, result.app)?;
            self.out.opaques.decls[id as usize].app = app;
        }
        for (id, result) in ids.zip(results) {
            let trefs = self.import_trefs(c, &result.preds)?;
            for &(tref, _) in &trefs {
                self.out.traits.count_equality(tref.def);
            }
            if let Some(hidden) = result.hidden {
                let hidden = self.import_type(c, hidden)?;
                self.out.opaques.regional.insert(id, hidden);
                let erased = self.out.types.erase_regions(hidden);
                let decl = &mut self.out.opaques.decls[id as usize];
                (decl.hidden, decl.bound_hidden, decl.view_hidden) = (erased, erased, erased);
            }
            let decl = &mut self.out.opaques.decls[id as usize];
            decl.const_traits = (trefs.iter())
                .filter(|(_, constness)| *constness != crate::syntax::BOUND_PLAIN)
                .map(|(tref, _)| tref.def)
                .collect();
            decl.refs = trefs.into_iter().map(|(tref, _)| tref).collect();
        }
        Ok(())
    }

    /// The declaration of result `index` of the function `(krate,
    /// ordinal)` as crate `c` names it.
    pub(super) fn imported_result(
        &mut self,
        c: u32,
        (krate, ordinal): (u32, u32),
        index: u32,
    ) -> TResult<u32> {
        let def = self.k.imported.def_in(c, krate, ordinal);
        if !self.out.opaques.owned.contains_key(&def) {
            self.declare_import(def)?;
        }
        (self.out.opaques.owned.get(&def))
            .and_then(|owned| owned.get(index as usize))
            .copied()
            .ok_or_else(bad_import)
    }
}
