//! Dispatchable receivers (PA44): the pointer types a method called
//! through an object may take `self` by.
//!
//! rustc's `receiver_is_dispatchable`: for a type `U` that `Self`
//! unsizes to, the receiver `R` implements `DispatchFromDyn<R[Self :=
//! U]>`. A reference to `Self` does, and a struct does by a source
//! core's impls of the `dispatch_from_dyn` language trait: alloc's for
//! `Box`, `Rc` and `Arc` over `T: Unsize<U>`, core's for `Pin<Ptr>`
//! over `Ptr: DispatchFromDyn<U>`. So the impl whose header the
//! receiver matches decides: what it unsizes is `Self` itself, what it
//! dispatches is dispatchable in turn, and its other clauses hold.
//!
//! Objects are checked as signatures lower, before most impls have
//! their predicates: such an impl's clauses are the bounds written on
//! its parameters ([`Cx::param_bounds`]).
//!
//! Such a struct is its pointer, every other field of it having no size
//! (rustc's E0378): the call's shim reads the wide one out of it, and
//! passes the method the same struct over the data address alone
//! ([`crate::lower`]'s `object`).

use super::Cx;
use super::receiver::{Bound, Proofs};
use super::traits::{Lang, head_key};
use super::ty::{Region, TyId, TyKind};
use crate::names::NONE;

/// How many pointers deep a receiver dispatches (`Pin<Pin<..>>`).
const DEPTH: u32 = 32;

impl Cx<'_> {
    /// Whether a method of an object may take its receiver as `ty`, a
    /// pointer to `own`, its trait's `Self`.
    pub(super) fn dispatches(&mut self, ty: TyId, own: TyId) -> bool {
        match self.out.types.kind(ty) {
            TyKind::Reference { referent, .. } => return referent == own,
            TyKind::Adt { .. } => {
                self.demand_lang_trait(Lang::DispatchFromDyn, "dispatch_from_dyn");
            }
            _ => return false,
        }
        let mark = self.out.types.mark();
        let held = self.dispatches_at(ty, own, DEPTH);
        self.out.types.rollback(mark);
        held
    }

    fn dispatches_at(&mut self, ty: TyId, own: TyId, depth: u32) -> bool {
        let dispatch = self.out.traits.lang_trait(Lang::DispatchFromDyn);
        match (self.out.types.kind(ty), dispatch) {
            (TyKind::Reference { referent, .. }, _) => referent == own,
            (TyKind::Adt { .. }, Some(dispatch)) if depth > 0 => {
                let head = head_key(&self.out.types, ty);
                for at in 0..self.out.traits.impls.len() {
                    let i = &self.out.traits.impls[at];
                    let found = i.tref.def == dispatch
                        && !self.out.traits.negative.contains_key(&(at as u32))
                        && head_key(&self.out.types, self.out.types.list(i.tref.targs)[0]) == head;
                    if found && let Some(held) = self.impl_dispatches(at, ty, own, depth) {
                        return held;
                    }
                }
                false
            }
            _ => false,
        }
    }

    /// Whether impl `at` of the `dispatch_from_dyn` trait dispatches
    /// `ty`; `None` when its header is another type's.
    fn impl_dispatches(&mut self, at: usize, ty: TyId, own: TyId, depth: u32) -> Option<bool> {
        let i = &self.out.traits.impls[at];
        let (self_def, lifetimes) = (i.self_def, i.lifetimes);
        let header = self.out.types.list(i.tref.targs)[0];
        let params: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
        // Its lifetimes decide nothing.
        let mut bound = Bound {
            params: &params,
            fresh: &[],
            regions: vec![Region::STATIC; lifetimes as usize],
            terms: vec![NONE; params.len()],
        };
        if !bound.matches(&self.out.types, header, ty) {
            return None;
        }
        let terms = bound.terms;
        for (at, def) in self.param_clauses(self_def, &params) {
            let term = terms[at];
            // (`U`, the object, is met by no header.)
            if term == NONE {
                continue;
            }
            let held = match self.out.traits.lang_of(def) {
                Some(Lang::Unsize) => term == own,
                Some(Lang::DispatchFromDyn) => self.dispatches_at(term, own, depth - 1),
                Some(Lang::Sized | Lang::Unsized) => true,
                // `Pin`'s `Ptr: PinCoerceUnsized`.
                _ => (self.prove_receiver(def, term, &mut Proofs::default())).is_some(),
            };
            if !held {
                return Some(false);
            }
        }
        Some(true)
    }

    /// The trait bounds of an impl's `params`: each the parameter's
    /// index and the trait, as its predicates state them or, before it
    /// has any, as they are written.
    fn param_clauses(&mut self, self_def: u32, params: &[u32]) -> Vec<(usize, u32)> {
        if self.out.traits.pred_range.contains_key(&self_def) {
            return (self.out.traits.preds_of(self_def).iter())
                .filter_map(|p| {
                    let subject = *self.out.types.list(p.tref.targs).first()?;
                    let TyKind::Param { def, .. } = self.out.types.kind(subject) else {
                        return None;
                    };
                    Some((params.iter().position(|&p| p == def)?, p.tref.def))
                })
                .collect();
        }
        if self.param_bounds.is_none() {
            self.index_param_bounds();
        }
        // (A callable bound is no predicate either.)
        let written = self.param_bounds.as_ref();
        (params.iter().enumerate())
            .filter_map(|(at, p)| Some((at, written?.get(p)?)))
            .flat_map(|(at, bounds)| bounds.iter().map(move |b| (at, b.0)))
            .filter(|&(_, def)| self.k.callable_kind(def).is_none())
            .collect()
    }
}
