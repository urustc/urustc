//! The generic-semantics view's proof of a quantified goal whose subject
//! is a projection naming the goal's binder (PA21 `contracts/conditions/
//! projected-impl-condition`: `impl<T> C for T where for<'a> T: A<'a>,
//! for<'a> <T as A<'a>>::Out: B<'a>` at `need::<u8>()`;
//! `projected-outlives-static`: `fn f<T>() where for<'a> <T as
//! A<'a>>::Out: 'a` at `f::<&'static u8>()`).
//!
//! The reference normalizes such a subject inside the goal's proof
//! (reference probes `/tmp/l131/G/p/a3`, `a8`, `a12`): an impl
//! condition first lists its instance (the projection unnormalized,
//! `<u8 as A<'^0>>::Out`); the binder is opened, then the opened
//! projection is interned, then with every region `'static`; the unique
//! impl takes a fresh `quantified-proof` region per lifetime and the
//! normal form is interned under them, its own block; the goal is then
//! selected on the normal form (its candidate block). The closing block
//! relates the goal's candidate first, then the normalization's header
//! and trait-argument pairs (goal first), then the openings; an outlives
//! bound owes the normal form. A use's own goal interns the projection
//! unnormalized after its proof (as its path's type resolves).

use super::body::Body;
use super::infer::T;
use super::solve::Goal;
use super::ty::{Region, Subst, TyId, TyKind};

/// Whether `t` is a projection whose own arguments name a quantified
/// predicate's binder.
pub(super) fn names_binder(types: &super::ty::Types, t: TyId) -> bool {
    match types.kind(t) {
        TyKind::Projection { args, .. } => types
            .list(args)
            .iter()
            .any(|&r| super::quantified::local_slot(Region::from_raw(r), 0).is_some()),
        _ => false,
    }
}

impl Body<'_, '_> {
    /// Records the arguments `goal` of a quantified goal that are
    /// projections from `first` on naming the binder's regions: the
    /// goal's proof normalizes them ([`Body::open_subject_proof`]).
    pub(super) fn note_quantified_subjects(&mut self, first: usize, goal: &[T]) {
        if !self.cx.semantics || self.inf.probing() {
            return;
        }
        for at in first..self.inf.projections.len() {
            let p = &self.inf.projections[at];
            let types = &self.cx.out.types;
            if goal.contains(&p.var)
                && types.family_counts(p.def).1 == 0
                && types
                    .list(p.args)
                    .iter()
                    .any(|&r| super::quantified::local_slot(Region::from_raw(r), 0).is_some())
            {
                self.sem.proofs.subjects.insert(p.var, at as u32);
            }
        }
    }

    /// Whether pending goal `read` is a quantified goal whose projection
    /// subjects its proof normalizes now: their inputs are closed and
    /// a unique impl's definition gives each. One over parameters or
    /// another candidate is left to the ordinary route.
    pub(super) fn subject_proof_ready(&mut self, read: usize) -> bool {
        if self.sem.proofs.subjects.is_empty()
            || self.goals[read].binder == 0
            || self.inf.probing()
            || self.sem.proofs.goal.is_some()
            || self.sem.value_wf
        {
            return false;
        }
        let targs = self.goals[read].targs.clone();
        let mut any = false;
        for t in targs {
            let Some(&at) = self.sem.proofs.subjects.get(&t) else {
                // Another argument naming the binder is the ordinary route's.
                match self.complete(t) {
                    Some(c) if !super::quantified::has_local(&self.cx.out.types, c) => continue,
                    _ => return false,
                }
            };
            let p = self.inf.projections[at as usize].clone();
            let inputs: Option<Vec<TyId>> = p.targs.iter().map(|&x| self.complete(x)).collect();
            let Some(inputs) = inputs else {
                return false;
            };
            let types = &self.cx.out.types;
            if p.done
                || inputs
                    .iter()
                    .any(|&x| types.has_params(x) || super::quantified::has_local(types, x))
                || self.subject_impl(&p, &inputs).is_none()
            {
                self.sem.proofs.subjects.remove(&t);
                return false;
            }
            any = true;
        }
        any
    }

    /// The unique impl normalizing projection `p` over closed `inputs`
    /// and its definition template (one without projections).
    fn subject_impl(
        &mut self,
        p: &super::infer::Projection,
        inputs: &[TyId],
    ) -> Option<(u32, TyId)> {
        let goal_t: Vec<T> = inputs.iter().map(|&t| T::canon(t)).collect();
        let first = *goal_t.first()?;
        let mut viable = Vec::new();
        for imp in self.goal_candidates(p.owner, Some(first)) {
            self.inf.probe();
            let matched = self.match_impl(imp, &goal_t).is_some();
            self.inf.rollback();
            if matched && self.impl_may_apply(imp, &goal_t, true) {
                viable.push(imp);
            }
        }
        let &[imp] = viable.as_slice() else {
            return None;
        };
        let member = self.cx.out.traits.impls[imp as usize]
            .assoc
            .iter()
            .find(|m| m.0 == p.def)?
            .1;
        let template = *self.cx.out.traits.assoc_ty.get(&member)?;
        (!self.cx.out.types.has_projections(template)).then_some((imp, template))
    }

    /// Opens quantified goal `goal`'s proof and normalizes its projection
    /// subjects inside it (see the module documentation); the selection
    /// that follows proves the goal in it ([`super::proofrows::
    /// BodyProofs::preopened`]).
    pub(super) fn open_subject_proof(&mut self, goal: &Goal) {
        let ats: Vec<u32> = goal
            .targs
            .iter()
            .filter_map(|t| self.sem.proofs.subjects.get(t).copied())
            .collect();
        let unnormalized: Vec<TyKind> = ats.iter().map(|&at| self.subject_canonical(at)).collect();
        if !goal.top() {
            self.subject_instance(goal, &ats, &unnormalized);
        }
        self.open_goal_proof(goal.node.index(), goal.binder, false);
        for &at in &ats {
            self.subject_candidate(at, goal.node);
        }
        self.split_goal_block();
        self.sem
            .goal_templates
            .remove(&(goal.node.index(), goal.def));
        self.sem.proofs.preopened = true;
        if goal.top() {
            self.sem
                .equality_tails
                .entry(goal.node.index())
                .or_default()
                .extend(unnormalized);
        }
    }

    /// Closes the proof [`Body::open_subject_proof`] opened when the
    /// selection left it open.
    pub(super) fn end_subject_proof(&mut self) {
        if std::mem::take(&mut self.sem.proofs.preopened) {
            self.close_goal_proof();
        }
    }

    /// Projection subject `at` unnormalized, its binder's regions
    /// `bound(0, _)` (its inputs closed).
    fn subject_canonical(&mut self, at: u32) -> TyKind {
        let p = self.inf.projections[at as usize].clone();
        let inputs: Vec<TyId> = p.targs.iter().filter_map(|&x| self.complete(x)).collect();
        let types = &mut self.cx.out.types;
        let raws: Vec<u32> = types
            .list(p.args)
            .iter()
            .map(
                |&r| match super::quantified::local_slot(Region::from_raw(r), 0) {
                    Some(i) => Region::bound(0, i).raw(),
                    None => r,
                },
            )
            .collect();
        TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: types.intern_list(&raws),
            targs: types.intern_list(&inputs),
        }
    }

    /// Lists impl condition `goal`'s instance with its projection subjects
    /// `ats` unnormalized (`unnormalized`).
    fn subject_instance(&mut self, goal: &Goal, ats: &[u32], unnormalized: &[TyKind]) {
        let mut items = Vec::with_capacity(goal.targs.len());
        for &t in &goal.targs {
            let subject = self
                .sem
                .proofs
                .subjects
                .get(&t)
                .and_then(|at| ats.iter().position(|a| a == at));
            match subject {
                Some(k) => items.push(self.cx.out.types.intern(unnormalized[k])),
                None => match self.complete(t) {
                    Some(c) => items.push(c),
                    None => return,
                },
            }
        }
        if goal.def == super::solve::QUANTIFIED_GOAL {
            return;
        }
        let types = &mut self.cx.out.types;
        let targs = types.intern_list(&items);
        let r = super::traits::TraitRef {
            def: goal.def,
            args: goal.regions.unwrap_or(super::ty::List::EMPTY),
            targs,
        };
        self.cx.out.quantified_instances.push((
            goal.binder,
            items[0],
            super::semantic::Bound::Trait(r),
        ));
    }

    /// Normalizes projection subject `at` inside the open goal proof at
    /// `node` (see the module documentation).
    fn subject_candidate(&mut self, at: u32, node: crate::syntax::NodeId) {
        let p = self.inf.projections[at as usize].clone();
        self.sem.proofs.subjects.remove(&p.var);
        let Some(inputs) = p
            .targs
            .iter()
            .map(|&x| self.complete(x))
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        let opened = self
            .sem
            .proofs
            .goal
            .as_ref()
            .map(|g| g.opened.clone())
            .unwrap_or_default();
        let open = |r: Region| match super::quantified::local_slot(r, 0) {
            Some(i) => opened.get(i as usize).copied().unwrap_or(r),
            None => r,
        };
        let types = &mut self.cx.out.types;
        let given: Vec<Region> = types
            .list(p.args)
            .iter()
            .map(|&r| open(Region::from_raw(r)))
            .collect();
        let raws: Vec<u32> = given.iter().map(|r| r.raw()).collect();
        let (args, list) = (types.intern_list(&raws), types.intern_list(&inputs));
        let projection = types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args,
            targs: list,
        });
        types.static_regions(projection);
        let Some((imp, template)) = self.subject_impl(&p, &inputs) else {
            return;
        };
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.cx.impl_lifetime_count(self_def);
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "quantified-proof"))
            .collect();
        let goal_t: Vec<T> = inputs.iter().map(|&t| T::canon(t)).collect();
        let Some(vars) = self.match_impl(imp, &goal_t) else {
            return;
        };
        let s = Subst {
            regions: Some(&regions),
            types: &[],
        };
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for (t, &g) in items.into_iter().zip(&inputs) {
            let t = self.cx.out.types.subst(t, s);
            let inst = self.inf.instantiate(&mut self.cx.out.types, t, &vars);
            if let Some(i) = self.complete(inst) {
                super::semantic::region_pairs(&self.cx.out.types, g, i, &mut pairs);
            }
        }
        pairs.extend(
            given
                .into_iter()
                .zip(self.cx.instantiate_regions(tref.args, Some(&regions))),
        );
        let value = self.cx.out.types.subst(template, s);
        let inst = self.inf.instantiate(&mut self.cx.out.types, value, &vars);
        let Some(normal) = self.complete(inst) else {
            return;
        };
        if let Some(proof) = &mut self.sem.proofs.goal {
            for pair in pairs {
                if pair.0 != pair.1
                    && pair.0.as_bound().is_none()
                    && pair.1.as_bound().is_none()
                    && !proof.nested.contains(&pair)
                {
                    proof.nested.push(pair);
                }
            }
        }
        self.inf.projections[at as usize].done = true;
        let _ = self.inf.unify(p.var, T::canon(normal), &self.cx.out.types);
        let _ = self.flush_deferred(at, &p);
    }

    /// Ends the open goal proof's candidate block where its regions end:
    /// the selection's candidate takes a block of its own.
    fn split_goal_block(&mut self) {
        let Some(&(at, _)) = self.sem.proofs.open.last() else {
            return;
        };
        let end = self.cx.next_region;
        let Some(last) = self.cx.out.proofs[at].blocks.last_mut() else {
            return;
        };
        if last.start == end {
            return;
        }
        last.end = end;
        let scope = last.scope;
        self.cx.out.proofs[at]
            .blocks
            .push(super::sharedproof::empty_block(scope, end));
    }
}
