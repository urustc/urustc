//! Callable bounds of aggregates and of traits' parameters in the library
//! model (PA45): `struct S<F: Fn(u8) -> u8>(F)`, `enum E<F> where F:
//! FnMut(&u8)`, `trait T<F: FnOnce()>`.
//!
//! [`Cx::collect_callable_bounds`] records them with the functions' and
//! impls', under the aggregate and each of its constructors, so that a
//! constructor's use proves them and gives a closure argument's
//! signature as a function's does. A written use in a declaration or a
//! body annotation (`G<fn(u8) -> u8>`), a bound's or an impl's trait
//! application and a `Drop` impl's target prove them here, from their
//! owner's assumptions. The hosted library's `Fn` family is source, and
//! so its bounds are ordinary predicates ([`super::declproof`]).

use super::callable::{Callable, callable_leaks};
use super::callsource::late_regions;
use super::traits::{TraitPred, TraitRef};
use super::ty::{List, Region, Subst, TyId, TyKind};
use super::{Cx, TResult};
use crate::names::DefKind;
use crate::syntax::NodeId;

impl Cx<'_> {
    /// Records aggregate `def`'s callable bounds for its constructors.
    pub(super) fn constructor_callables(&mut self) {
        let of = self.out.records.variant_of.keys().copied();
        let owners: Vec<(u32, u32)> = of
            .map(|ctor| (ctor, self.pred_owner(ctor)))
            .filter(|&(ctor, owner)| ctor != owner && self.callables.contains_key(&owner))
            .collect();
        for (ctor, owner) in owners {
            let bounds = self.callables[&owner].clone();
            self.out.fn_callables.insert(ctor, bounds.clone());
            self.callables.insert(ctor, bounds);
        }
    }

    /// Item `def`'s own predicates on the hosted library's callable
    /// traits and their `Output`, which a use owes before its closure
    /// arguments are checked.
    pub(super) fn source_callables(&self, def: u32) -> Vec<TraitRef> {
        let traits = &self.out.traits;
        let callable = |p: &&TraitPred| {
            let of = match traits.is_equality(p.tref.def) {
                true => self.assoc_of_trait(p.tref.def),
                false => p.tref.def,
            };
            traits.lang_of(of).is_some_and(|l| l.is_callable())
        };
        let own = traits.preds_of(def).iter();
        own.filter(callable).map(|p| p.tref).collect()
    }

    /// [`Self::source_callables`] of the trait of member `def`, on its
    /// parameters: a use's own predicates state only that the trait
    /// application holds (`1u8.c(|x| *x + 1)` of `trait C<F: Fn(&u8) ->
    /// u8> { fn c(&self, f: F) -> u8; }`).
    pub(super) fn trait_source_callables(&self, def: u32) -> Vec<TraitRef> {
        let traits = &self.out.traits;
        let Some(&at) = traits.member_of.get(&def).filter(|_| !self.semantics) else {
            return Vec::new();
        };
        let owner = traits.decls[at as usize].def;
        let mut own = self.source_callables(owner);
        let this = self.params_of(owner).first().map(|p| p.term);
        own.retain(|p| self.out.types.list(p.targs).first().copied() != this);
        own
    }

    /// Whether item `def` under type arguments `targs` and lifetime
    /// arguments `regions`, used in `owner`, has its own callable bounds
    /// met under `env`.
    pub(super) fn own_callables_hold(
        &mut self,
        env: &[TraitRef],
        owner: u32,
        def: u32,
        (targs, regions): (&[TyId], &[Region]),
    ) -> bool {
        let bounds = self.callables.get(&def).cloned().unwrap_or_default();
        bounds.iter().all(|c| {
            let s = Subst {
                regions: Some(regions),
                types: targs,
            };
            let subject = self.out.types.subst(c.subject, s);
            let sig = self.out.types.subst(c.sig, s);
            let c = Callable { subject, sig, ..*c };
            self.callable_holds(env, Some(owner), c)
        })
    }

    /// Whether callable bound `c` holds under `env`, and under the
    /// callable assumptions of `owner`.
    fn callable_holds(&mut self, env: &[TraitRef], owner: Option<u32>, c: Callable) -> bool {
        let subject = self.normalize_keeping(c.subject, env);
        let sig = self.normalize_keeping(c.sig, env);
        for actual in self.callable_given(env, owner, (c.kind, subject)) {
            let actual = self.normalize_keeping(actual, env);
            let types = &mut self.out.types;
            if types.erase_regions(actual) == types.erase_regions(sig)
                && !callable_leaks(types, sig, actual)
            {
                self.relate_callables(actual, sig);
                return true;
            }
        }
        false
    }

    /// Records, when a declaration's lifetime requirements are, that
    /// signature `actual` is `sig`'s: its own binder takes `sig`'s
    /// regions at their places among the inputs, and every other
    /// lifetime equals `sig`'s at its place, as rustc equates a callable
    /// trait's inputs and `Output`.
    fn relate_callables(&mut self, actual: TyId, sig: TyId) {
        let types = &mut self.out.types;
        let (
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            },
            TyKind::Function {
                binders: bound,
                params: wanted,
                ..
            },
        ) = (types.kind(actual), types.kind(sig))
        else {
            return;
        };
        if self.proofs.needs.is_none() || !types.has_regions(sig) && !types.has_regions(actual) {
            return;
        }
        let mut late: Vec<Option<Region>> = vec![None; usize::from(binders)];
        let inputs: Vec<(TyId, TyId)> = (types.list(params).iter().copied())
            .zip(types.list(wanted).iter().copied())
            .collect();
        for pair in inputs {
            late_regions(types, pair, 0, &mut late);
        }
        let late: Vec<Region> = (late.into_iter())
            .map(|r| r.unwrap_or(Region::STATIC))
            .collect();
        let params: Vec<TyId> = types.list(params).to_vec();
        let params: Vec<TyId> = (params.into_iter())
            .map(|p| types.substitute(p, &late))
            .collect();
        let params = types.intern_list(&params);
        let result = types.substitute(result, &late);
        let actual = types.intern(TyKind::Function {
            binders: bound,
            is_unsafe,
            c_abi,
            params,
            result,
        });
        self.relate(actual, sig, &[], &mut [], None);
    }

    /// The aggregates and traits with callable bounds.
    pub(super) fn callable_declarations(&self) -> impl Iterator<Item = u32> {
        let defs = &self.k.defs;
        let declared = |&def: &u32| {
            let kind = defs[def as usize].kind;
            matches!(kind, DefKind::Struct | DefKind::Enum | DefKind::Trait)
        };
        self.callables.keys().copied().filter(declared)
    }

    /// Rejects a callable bound of `owner` naming one parameter, whose
    /// default has no parameters, that fails under that default (`struct
    /// S<F: Fn(u8) -> u8 = u8>(F)`), as [`Cx::check_default_preds`] does
    /// a trait predicate.
    pub(super) fn check_default_callables(&mut self, owner: u32) -> TResult<()> {
        let bounds = self.callables.get(&owner).cloned().unwrap_or_default();
        if bounds.is_empty() {
            return Ok(());
        }
        let file = self.k.defs[owner as usize].file;
        let own: Vec<TraitPred> = (self.callable_goals(&bounds).into_iter())
            .map(|tref| TraitPred {
                tref,
                file,
                node: 0,
            })
            .collect();
        for (at, _, goal, pred) in self.default_obligations(owner, &own)? {
            let &[subject, sig] = goal.as_slice() else {
                continue;
            };
            let given = self.callable_given(&[], Some(owner), (bounds[pred].kind, subject));
            let types = &mut self.out.types;
            let sig = types.erase_regions(sig);
            if !given.into_iter().any(|g| types.erase_regions(g) == sig) {
                let node = NodeId::from_index(self.params_of(owner)[at].node);
                return Err(self.error(file, node, super::assume::DEFAULT_BOUND));
            }
        }
        Ok(())
    }

    /// Rejects a callable bound of `owner` on a type without parameters
    /// that does not hold (`where fn(u8) -> u8: Fn(u8) -> u16`).
    pub(super) fn check_closed_callables(&mut self, owner: u32) -> TResult<()> {
        let bounds = self.callables.get(&owner).cloned().unwrap_or_default();
        let file = self.k.defs[owner as usize].file;
        for c in bounds {
            let goal = [c.subject, c.sig];
            let node = NodeId::from_index(c.bound as u32);
            if self.is_closed(&goal, List::EMPTY) && !self.callable_holds(&[], None, c) {
                return Err(self.error(file, node, super::declpreds::CLOSED));
            }
        }
        Ok(())
    }

    /// Whether `Drop` impl `self_def` of aggregate `adt`, whose arguments
    /// are the impl's parameters `targs`, assumes no callable bound the
    /// aggregate lacks (`true`), and the aggregate's (`false`).
    pub(super) fn drop_callables_hold(
        &mut self,
        self_def: u32,
        adt: u32,
        targs: &[TyId],
        added: bool,
    ) -> bool {
        if !added {
            let env = self.assumptions(self_def);
            return self.own_callables_hold(&env, self_def, adt, (targs, &[]));
        }
        let own = self.callables.get(&self_def).cloned().unwrap_or_default();
        let given = self.callables.get(&adt).cloned().unwrap_or_default();
        own.iter().all(|c| {
            given.iter().any(|g| {
                let s = Subst {
                    regions: None,
                    types: targs,
                };
                let types = &mut self.out.types;
                let sig = types.subst(g.sig, s);
                types.subst(g.subject, s) == c.subject
                    && g.kind <= c.kind
                    && types.erase_regions(sig) == types.erase_regions(c.sig)
            })
        })
    }

    /// The signatures `subject` gives a callable bound of kind `kind`,
    /// also in item `owner`'s assumptions, as [`super::body::Body`]
    /// selects them.
    fn callable_given(
        &mut self,
        env: &[TraitRef],
        owner: Option<u32>,
        (mut kind, mut subject): (u8, TyId),
    ) -> Vec<TyId> {
        loop {
            let assumed = owner.map_or(Vec::new(), |owner| self.callable_env(owner));
            let mut given: Vec<(u8, TyId)> = (assumed.iter().filter(|c| c.subject == subject))
                .map(|c| (c.kind, c.sig))
                .collect();
            match self.out.types.kind(subject) {
                TyKind::Reference { mutable: true, .. } if kind == 0 => return Vec::new(),
                TyKind::Reference {
                    mutable, referent, ..
                } => {
                    kind = u8::from(mutable);
                    subject = self.normalize_keeping(referent, env);
                    continue;
                }
                TyKind::Function {
                    is_unsafe: false, ..
                } => given.push((0, subject)),
                TyKind::Dynamic { .. } => given.extend(self.object_callable(subject)),
                TyKind::Opaque { .. } => {
                    let refs = self.out.opaque_refs_for(subject, None);
                    given.extend(self.opaque_callables(subject, refs));
                }
                _ => {}
            }
            given.retain(|g| g.0 <= kind);
            return given.into_iter().map(|g| g.1).collect();
        }
    }
}
