//! The semantic view's selection keys (PA20 `selection/tuple-receiver`):
//! the types the reference interns with their regions erased as it
//! selects an implementation for a goal of a body.
//!
//! A selection alone lists none. Its goal's `Self` is a key when the
//! implementation is a function pointer's or the language `Deref`'s for a
//! reference, or, for a use's own goal, when it requires a bound of its
//! own trait (the selection can come back to it); a goal under a binder
//! lists its types when its trait's arguments name lifetimes, none of them
//! the binder's. The requirements of the implementation that are not goals
//! list theirs as they are proved: `Copy` and `Clone` of a parameter, then
//! of a composite, then each `T: 'a`, after the goals it requires.

use super::adt::{CLONE, COPY};
use super::body::Body;
use super::infer::T;
use super::traits::{Lang, TraitRef};
use super::ty::{Region, Subst, TyId, TyKind};
use super::{Predicate, Subject};
use crate::names::NONE;

/// An implementation's requirements whose keys wait for the goals it also
/// requires, or for an unknown type.
#[derive(Clone)]
pub struct LateKeys {
    self_def: u32,
    regions: Vec<Region>,
    vars: Vec<T>,
    /// A use's own goal, not a requirement's.
    root: bool,
}

impl Body<'_, '_> {
    /// Interns the keys of goal `goal` (`targs` as it is written) that
    /// implementation `imp` meets.
    pub(super) fn goal_keys(&mut self, imp: u32, targs: &[T], goal: &[Option<TyId>]) {
        let tref = self.cx.out.traits.impls[imp as usize].tref;
        let Some(&header) = self.cx.out.types.list(tref.targs).first() else {
            return;
        };
        let bound = self.sem.proofs.goal.is_some() && self.names_free_lifetimes(&targs[1..]);
        let pointer = matches!(self.cx.out.types.kind(header), TyKind::Function { .. });
        let keyed = match bound {
            true => goal.len(),
            false => usize::from(pointer),
        };
        for &g in goal.iter().take(keyed).flatten() {
            self.cx.out.types.list_erased(g);
        }
    }

    /// Interns the key of a goal of the language `Deref` over a reference,
    /// before the implementation's header: the language dereferences it
    /// first.
    pub(super) fn deref_key(&mut self, trait_def: u32, targs: &[T]) {
        if self.cx.out.traits.lang_trait(Lang::Deref) == Some(trait_def)
            && let Some(subject) = targs.first().and_then(|&t| self.complete(t))
            && matches!(self.cx.out.types.kind(subject), TyKind::Reference { .. })
        {
            self.cx.out.types.list_erased(subject);
        }
    }

    /// Interns the key of a use's own goal over `subject` that an
    /// implementation (`self_def`, its trait) requiring its own trait
    /// meets, after its header.
    pub(super) fn recursion_key(
        &mut self,
        (self_def, trait_def): (u32, u32),
        subject: Option<TyId>,
    ) {
        let preds = self.cx.out.traits.preds_of(self_def);
        if self.autos.group == 0
            && let Some(subject) = subject
            && preds.iter().any(|p| p.tref.def == trait_def)
        {
            self.cx.out.types.list_erased(subject);
        }
    }

    /// Whether the types `targs` name lifetimes, none of an enclosing
    /// binder.
    fn names_free_lifetimes(&mut self, targs: &[T]) -> bool {
        let mut regions = Vec::new();
        for &t in targs {
            if let Some(t) = self.inf.resolved_ty(t) {
                super::semantic::regions_of(&self.cx.out.types, t, &mut regions);
            }
        }
        !regions.is_empty() && regions.iter().all(|r| r.as_bound().is_none())
    }

    /// Interns the keys of implementation `self_def`'s own requirements
    /// under its `regions` and arguments `vars`, or leaves them to
    /// [`Body::late_keys`] when it also requires goals.
    pub(super) fn requirement_keys(&mut self, self_def: u32, regions: &[Region], vars: &[T]) {
        if self.inf.probing() || vars.is_empty() {
            return;
        }
        let keys = LateKeys {
            self_def,
            regions: regions.to_vec(),
            vars: vars.to_vec(),
            root: self.autos.group == 0,
        };
        if !self.cx.out.traits.preds_of(self_def).is_empty() || !self.intern_keys(&keys) {
            self.sem.late_keys.push(keys);
        }
    }

    /// The keys left by [`Body::requirement_keys`], a use's goals in their
    /// order and each requirement's before those of the goal it is of;
    /// those over types still unknown wait for the body's end.
    pub(super) fn late_keys(&mut self) {
        if self.sem.late_keys.is_empty() || self.inf.probing() {
            return;
        }
        let late = std::mem::take(&mut self.sem.late_keys);
        for of_use in late.chunk_by(|_, next| !next.root) {
            for keys in of_use.iter().rev() {
                if !self.intern_keys(keys) {
                    self.sem.open_keys.push(keys.clone());
                }
            }
        }
    }

    /// The keys over types the body decided last.
    pub(super) fn open_keys(&mut self) {
        for keys in std::mem::take(&mut self.sem.open_keys) {
            let _ = self.intern_keys(&keys);
        }
    }

    /// Interns `keys`' types; `false` when one is still unknown.
    fn intern_keys(&mut self, keys: &LateKeys) -> bool {
        const KEYED: u8 = COPY | CLONE;
        let mut subjects: Vec<TyId> = Vec::new();
        let bounds = &self.cx.out.records.param_bounds;
        for p in self.cx.out.params_of(keys.self_def) {
            if bounds.get(&p.def).is_some_and(|b| b & KEYED != 0) {
                subjects.push(p.term);
            }
        }
        for (subject, traits) in self.cx.impl_wheres(keys.self_def) {
            if traits & KEYED != 0 {
                subjects.push(subject);
            }
        }
        for Predicate { subject, .. } in self.cx.owner_outlives(keys.self_def) {
            if let Subject::Type(t) = subject {
                subjects.push(t);
            }
        }
        for t in subjects {
            let types = &mut self.cx.out.types;
            let regions = Some(&keys.regions[..]);
            let t = types.subst(
                t,
                Subst {
                    regions,
                    types: &[],
                },
            );
            let t = self.inf.instantiate(types, t, &keys.vars);
            let Some(t) = self.complete(t) else {
                return false;
            };
            self.cx.out.types.list_erased(t);
        }
        true
    }

    /// The equalities of projection `s` a goal took item bound
    /// `assumption` of, once per body ([`Cx::projection_equalities`]:
    /// `n(u.d())` with `fn d(self) -> Self::II` lists what `type II:
    /// It<Item = Self::Item>` says at `n`'s `T: It`). A where-clause's
    /// lists none.
    pub(super) fn item_bound_equalities(&mut self, s: TyId, assumption: TraitRef) {
        let env = self.env();
        let written = self.cx.env_direct.get(&self.def).copied().unwrap_or(0);
        if !env[..written.min(env.len())].contains(&assumption) {
            self.subject_equalities(Some(&s));
        }
    }

    /// Forgets the body's equality uses whose types a rollback took.
    pub(super) fn settle_equality_uses(&mut self) {
        let rollbacks = self.cx.out.types.rollbacks();
        if self.sem.equality_rollbacks != rollbacks {
            self.sem.equality_uses.clear();
            self.sem.equality_families.clear();
            self.sem.equality_rollbacks = rollbacks;
        }
    }

    /// The equalities of `subject`, a projection whose own member the
    /// body normalizes or whose item bound it takes, once per body.
    pub(super) fn subject_equalities(&mut self, subject: Option<&TyId>) {
        let Some(&s) = subject else {
            return;
        };
        if !matches!(self.cx.out.types.kind(s), TyKind::Projection { .. }) {
            return;
        }
        self.settle_equality_uses();
        if self.sem.equality_uses.insert((NONE, vec![s]), ()).is_none() {
            let families = &mut self.sem.equality_families;
            self.cx.projection_equalities(s, families);
        }
    }
}
