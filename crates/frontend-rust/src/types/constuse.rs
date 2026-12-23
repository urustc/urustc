//! The semantic view of a trait constant's use at its path (PA20): its
//! declared type under the use's lifetimes, then its types, its
//! projections proved at the path, and only then its trait goal
//! (`definition-readiness/paid-early-other-first`: `<Self as
//! A<'static>>::Out`, `<S<'static> as A<'static>>::Out`, the proof's
//! `S<'1>`, then the goal's `S<'2>`). The rule comes from reduced probes
//! diffed against the reference compiler (`student.tests/pa20/loop114/`).

use super::TResult;
use super::body::Body;
use super::infer::{Projection, T};
use super::storage::Storage;
use super::ty::{List, Region, Subst, TyId};
use crate::names::{DefKind, NONE};
use crate::syntax::NodeId;

/// The trait goal a member path's resolution leaves for its use
/// ([`Body::push_member_goal`]'s arguments).
pub(super) type MemberGoal = (NodeId, u32, Vec<T>, Option<List>);

impl Body<'_, '_> {
    /// The member goal of the path at `node` naming `def`, pushed now
    /// unless `def` is a trait constant of the semantic view, whose goal
    /// waits for its type's proofs ([`Body::const_use_proofs`]).
    pub(super) fn member_goal_for(&mut self, def: u32) -> Option<MemberGoal> {
        let (at, trait_def, targs, regions) = self.sem.member_goal.take()?;
        let constant = self.cx.k.defs[def as usize].kind == crate::names::DefKind::Const;
        if self.cx.semantics && constant {
            return Some((at, trait_def, targs, regions));
        }
        self.push_member_goal(at, trait_def, targs, regions);
        None
    }

    /// Proves the projections a trait constant's use at `node` brought
    /// (`brought..`) at the path, each selection a proof there
    /// ([`Pending::const_site`](super::semantic::Pending): `inference`
    /// regions and the header's equalities, or `quantified-proof` ones
    /// when the selection declared the impl's header), those their
    /// definitions bring after them, then pushes the use's trait `goal`.
    pub(super) fn const_use_proofs(
        &mut self,
        node: NodeId,
        brought: usize,
        goal: MemberGoal,
    ) -> TResult<()> {
        if self.inf.projections.len() > brought && !self.inf.probing() {
            let outer = self.sem.proof_site.replace(node);
            self.sem.const_site = true;
            let from = self.cx.out.regions.len() as u32;
            let mut settled = Ok(false);
            let mut at = brought;
            while at < self.inf.projections.len() && settled.is_ok() {
                settled = self.settle_projection(at as u32, true);
                at += 1;
            }
            let to = self.cx.out.regions.len() as u32;
            if to > from {
                self.proof_rows.push((from, to));
            }
            self.sem.const_site = false;
            self.sem.proof_site = outer;
            settled?;
        }
        let (at, trait_def, targs, regions) = goal;
        self.push_member_goal(at, trait_def, targs, regions);
        Ok(())
    }

    /// The header of impl `imp` (arguments `vars`) selected for projection
    /// `p` of a trait constant's type proof whose definition the proof
    /// elaborates first: the proof is quantified, its `quantified-proof`
    /// regions at the path and the header under them interned before the
    /// definition (`paid-early-other-first`: `S<'1>`, then the definition's
    /// `R<'1>`, `R<'2>`, `V<'a, 1>`), kept for the site proof
    /// ([`Pending::proof_regions`](super::semantic::Pending)). Nothing
    /// elsewhere, or while the impl's types are open.
    pub(super) fn const_proof_header(&mut self, p: &Projection, imp: u32, vars: &[T]) {
        let Some(site) = self
            .sem
            .proof_site
            .filter(|_| self.sem.const_site && !self.inf.probing())
        else {
            return;
        };
        if p.use_at != crate::names::NONE || p.goal_at != crate::names::NONE {
            return;
        }
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.cx.impl_lifetime_count(self_def);
        let known: Option<Vec<TyId>> = vars.iter().map(|&v| self.complete(v)).collect();
        let (Some(types), true) = (known, count > 0) else {
            return;
        };
        // Regions the header's match took ([`Body::open_header_regions`]).
        let regions: Vec<Region> = match self.sem.proof_regions.take() {
            Some(regions) => regions,
            None => (0..count)
                .map(|_| self.fresh_region(site, "quantified-proof"))
                .collect(),
        };
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for t in items {
            self.cx.out.types.subst(
                t,
                Subst {
                    regions: Some(&regions),
                    types: &types,
                },
            );
        }
        self.sem.proof_regions = Some(regions);
    }

    /// Lays out the storage of the trait constant values an early body
    /// read (`reads`, [`Pending::early_reads`](super::semantic::Pending)), in read
    /// order, once its selections committed and its types are written
    /// back, as the reference evaluates the read (`paid-early-other-
    /// first`: `V<'static, 1>`'s `[u8; 1]` after the goal's `S<'2>`, before
    /// the evaluation's `S<'3>`; `loop114/m1`: after the body's tuple).
    pub(super) fn early_read_storage(&mut self, reads: Vec<T>) -> TResult<()> {
        for t in reads {
            if let Some(ty) = self.resolve(t) {
                self.cx.ready_storage(ty, false)?;
            }
        }
        Ok(())
    }

    /// The semantic view's layout of the values an ordinary body made
    /// (its own as a constant's or static's initializer) and read
    /// (`values`, [`Pending::value_reads`](super::semantic::Pending)), in
    /// that order, after its writeback, each type once: the aggregates
    /// with type arguments it holds by value have their fields
    /// instantiated ([`Storage::Value`]), as the reference evaluates the
    /// value (`mixed-variance-still-infers-local-lifetime`: `<u8 as
    /// Q>::C`'s `W<'static, u8>` interns `&'static u8` after `main`, before
    /// the impl constant's initializer is checked; `loop116/h*`, `k*`).
    pub(super) fn value_layouts(&mut self, values: Vec<T>) {
        if !self.cx.semantics || self.cx.anon.depth > 0 {
            return;
        }
        let own = match self.cx.k.defs[self.def as usize].kind {
            DefKind::Const | DefKind::Static => Some(self.cx.out.def_ty[self.def as usize]),
            _ => None,
        };
        let read: Vec<TyId> = values.into_iter().filter_map(|t| self.resolve(t)).collect();
        for ty in own.into_iter().chain(read) {
            self.value_layout(ty);
        }
    }

    /// [`Body::value_layouts`]'s layout of value type `ty`, once; a
    /// static's at its use (`loop116/k5`: before `&D`'s borrow).
    pub(super) fn value_layout(&mut self, ty: TyId) {
        if ty == NONE
            || self.cx.out.types.has_params(ty)
            || self.cx.laid_out.insert(ty, ()).is_some()
        {
            return;
        }
        let mut held: Vec<TyId> = Vec::new();
        super::storage::held_instances(&self.cx.out.types, ty, &mut held);
        self.storage_fields(&held, Storage::Value);
    }
}
