//! `Copy`, `Clone` and `Sized` a declaration's environment gives its
//! projections.
//!
//! With a source core the three are traits with predicates of their own.
//! The bits of a clause on a projection ([`super::assume`]) are read where
//! its item is lowered, which for a function with lifetimes, an aggregate
//! and a trait is before the predicates are recorded. And no clause states
//! what an associated item bound (`I: Source<Item: Copy>`), a supertrait
//! (`trait Reads: Source<Item: Copy>`) or the bound of another projection
//! gives. All of it is in the closed environment ([`Cx::assumptions`]), so
//! what that adds is assumed before a declaration's uses and body are
//! checked.

use super::adt::{CLONE, COPY};
use super::assume::Assumption;
use super::generics::SIZED_BOUND;
use super::traits::{Lang, TraitRef};
use super::ty::{List, Region, TyId, TyKind};
use super::{Cx, Predicate};
use crate::names::NONE;

/// What the place of a use adds to the built-in checks of its arguments.
#[derive(Clone, Copy, Default)]
pub(super) struct Given<'a> {
    /// The parameters its where-clauses size (`where Self: Sized`).
    pub sized: &'a [u32],
    /// The body's universal aliases (the semantic view's).
    pub aliases: &'a [Region],
    /// The environment that decides its projections. Empty for the first,
    /// cheap attempt: few arguments need it.
    pub env: &'a [TraitRef],
}

impl Cx<'_> {
    /// Whether `Copy` and `Clone` are a source core's traits, whose bounds
    /// are predicates.
    fn states_copies(&self) -> bool {
        let traits = &self.out.traits;
        traits.lang_trait(Lang::Copy).is_some() || traits.lang_trait(Lang::Clone).is_some()
    }

    /// The types with parameters that `env` gives `Copy`, `Clone` or, a
    /// parameter aside, `Sized` and the built-in rules, asked within `def`,
    /// do not.
    fn unmet_bounds(&self, def: u32, env: &[TraitRef]) -> Vec<(TyId, u8)> {
        let (traits, types) = (&self.out.traits, &self.out.types);
        let mut unmet = Vec::new();
        let outer = self.out.records.enter_within(def);
        for r in env {
            let flag = match traits.lang_of(r.def) {
                Some(Lang::Copy) => COPY | CLONE,
                Some(Lang::Clone) => CLONE,
                Some(Lang::Sized) => SIZED_BOUND,
                _ => continue,
            };
            let Some(&subject) = types.list(r.targs).first() else {
                continue;
            };
            let met = |flag: u8| match flag {
                SIZED_BOUND => {
                    matches!(types.kind(subject), TyKind::Param { .. })
                        || types.is_sized(subject) && !self.tail_may_unsize(subject)
                        || self.out.records.sizing_assumed(types, subject)
                }
                _ => self.out.records.implements(types, subject, flag),
            };
            let known = !types.has_params(subject)
                || traits.quantified_refs.contains_key(r)
                || super::quantified::ref_has_local(types, r)
                || unmet.contains(&(subject, flag))
                || met(flag);
            if !known {
                unmet.push((subject, flag));
            }
        }
        self.out.records.reenter(outer);
        unmet
    }

    /// The trait or impl whose member `def` is, with its environment as
    /// every member has it (a trait's `Self: Trait` first).
    fn owner_environment(&mut self, def: u32) -> Option<(u32, Vec<TraitRef>)> {
        let Some(&at) = self.out.traits.member_of.get(&def) else {
            let owner = self.impl_of_member(def)?;
            return Some((owner, self.assumptions(owner)));
        };
        let decl = &self.out.traits.decls[at as usize];
        let (owner, count) = (decl.def, decl.lifetimes);
        let terms: Vec<TyId> = self.params_of(owner).iter().map(|p| p.term).collect();
        let regions: Vec<u32> = (0..count).map(|i| Region::bound(0, i).raw()).collect();
        let own = TraitRef {
            def: owner,
            args: match count {
                0 => List::EMPTY,
                _ => self.out.types.intern_list(&regions),
            },
            targs: self.out.types.intern_list(&terms),
        };
        let mut env = vec![own];
        env.extend(self.out.traits.preds_of(owner).iter().map(|p| p.tref));
        let env = self.close_supers(env);
        Some((owner, self.close_results(env)))
    }

    /// Whether `ty` implements `flag` ([`COPY`] or [`CLONE`]), as it is or
    /// as what `given`'s environment makes of its projections:
    /// `<I::IntoIter as Iterator>::Item` is `I::Item` for an `I:
    /// IntoIterator`.
    pub(super) fn copies_given(&mut self, ty: TyId, flag: u8, given: Given<'_>) -> bool {
        self.note_copy_impls();
        let holds = |this: &Self, ty: TyId| {
            let (types, records) = (&this.out.types, &this.out.records);
            records.implements_aliased(types, ty, flag, given.aliases)
        };
        if holds(self, ty) {
            return true;
        }
        if given.env.is_empty() || !self.out.types.has_projections(ty) {
            return false;
        }
        let normal = match self.semantics {
            true => self.normalize_keeping(ty, given.env),
            false => self.normalize_assuming(ty, given.env),
        };
        normal != ty && holds(self, normal)
    }

    /// Whether a use's failed `Copy` or `Clone` over `targs` may still be
    /// met by the environment of its declaration, whose predicates are not
    /// all recorded yet.
    pub(super) fn awaits_environment(&self, targs: &[TyId]) -> bool {
        self.states_copies() && targs.iter().any(|&t| self.out.types.has_params(t))
    }

    /// Assumes what the environment of `def` says of `Copy`, `Clone` and
    /// `Sized` beyond its recorded assumptions. What its trait or impl says
    /// holds in each of its members and is recorded once.
    pub(super) fn assume_environment(&mut self, def: u32) {
        if self.semantics || self.params_of(def).is_empty() || !self.states_copies() {
            return;
        }
        let env = self.assumptions(def);
        let mut unmet = self.unmet_bounds(def, &env);
        if unmet.is_empty() {
            return;
        }
        if let Some((owner, shared)) = self.owner_environment(def) {
            let of_owner = self.unmet_bounds(owner, &shared);
            if !of_owner.is_empty() {
                self.assume_copies(owner, NONE, of_owner);
                unmet = self.unmet_bounds(def, &env);
            }
        }
        self.assume_copies(def, self.member_scope(def), unmet);
    }

    /// Records the bounds `given` of `def`, which hold in member `member`
    /// ([`NONE`]: wherever their parameters are).
    fn assume_copies(&mut self, def: u32, member: u32, given: Vec<(TyId, u8)>) {
        if given.is_empty() {
            return;
        }
        let predicates: Vec<Predicate> = self.out.generics_of(def).1.to_vec();
        let reps = super::assume::equal_regions(&self.out.types, &predicates, &[]);
        for (subject, flag) in given {
            if let TyKind::Param { def: param, .. } = self.out.types.kind(subject) {
                self.assume_param(def, (param, subject), flag);
                continue;
            }
            let assumption = Assumption {
                subject,
                flag,
                reps: reps.clone(),
                quantified: false,
                member,
            };
            self.out.records.assume(&self.out.types, assumption);
        }
    }

    /// Assumes `flag` of type parameter `param` (as a type, `term`) in
    /// `def`: everywhere if it is `def`'s own, else in that member alone.
    pub(super) fn assume_param(&mut self, def: u32, (param, term): (u32, TyId), flag: u8) {
        let params = self.params_of(def);
        let first = params.len() - self.own_param_count(def);
        match params[first..].iter().any(|p| p.term == term) {
            true => *self.out.records.param_bounds.entry(param).or_default() |= flag,
            false => {
                let member = self.out.records.member_bounds.entry(def).or_default();
                member.push((param, flag));
            }
        }
    }
}
