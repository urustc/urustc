//! The semantic view's declaration well-formedness (PA19/PA20): the
//! aggregates' declaration goals after every field type is known
//! ([`Cx::declaration_wf`]), and a trait impl's requirement goals and
//! where-clause subjects ([`Cx::impl_requirement_goals`]). Moved from
//! [`super::semantic`] at the fourth PA20 audit (loop 92).

use super::Cx;
use super::body::Body;
use super::semantic::Requirement;
use super::traits::TraitRef;
use super::ty::{TyId, TyKind};

impl Cx<'_> {
    /// The semantic view's declaration well-formedness of the aggregates
    /// `declared` (with their field types, when they lower), in
    /// definition order after every aggregate's field types and before
    /// any constructor's type ([`Body::declaration_goals`]). The
    /// aggregates' and trait impls' predicates and the impl index are
    /// built here and dropped again ([`Cx::collect_fn_bounds`] and
    /// [`Cx::check_trait_impls`] build them) only when that interns no
    /// type; otherwise nothing is proved.
    pub(super) fn declaration_wf(&mut self, declared: &[(u32, Option<Vec<TyId>>)]) {
        let outer = std::mem::replace(&mut self.declaration_dry, true);
        self.dry_declaration_wf(declared);
        self.declaration_dry = outer;
    }

    /// [`Cx::declaration_wf`] with [`Cx::declaration_dry`] set.
    fn dry_declaration_wf(&mut self, declared: &[(u32, Option<Vec<TyId>>)]) {
        let start = self.out.traits.preds.len();
        let early = self.early_adts.len();
        let before = self.out.types.len();
        let mark = self.out.types.mark();
        let mut ranged = Vec::new();
        let mut lowered = true;
        let mut owners: Vec<(u32, Vec<(u32, u32)>)> = Vec::with_capacity(declared.len());
        for &(def, _) in declared {
            let (file, _, item) = self.item_of(def);
            owners.push((def, self.declared_lifetimes(file, &item)));
        }
        let impls = self.out.traits.impls.len();
        for at in 0..impls {
            let self_def = self.out.traits.impls[at].self_def;
            if let Some(frame) = self.impl_frames.get(&self_def) {
                owners.push((self_def, frame.lifetimes.clone()));
            }
        }
        for (def, lifetimes) in owners {
            let (file, _, item) = self.item_of(def);
            let (done, (first, end)) = self.item_bounds(file, &item, &lifetimes);
            if done.is_err() {
                lowered = false;
                break;
            }
            if end > first && !self.out.traits.pred_range.contains_key(&def) {
                self.out.traits.pred_range.insert(def, (first, end));
                ranged.push(def);
            }
        }
        let indexed = self.index_impls_early(impls);
        // An early readiness that recorded predicates here keeps the types
        // they name (eighth audit: `R<T: Q<{<S as A<u8>>::C}>>` readied
        // `impl<T: P<T>> A<T> for S`, whose predicates outlived the
        // rollback).
        let recorded = self
            .out
            .traits
            .pred_range
            .values()
            .any(|&(a, _)| a as usize >= start);
        if !lowered || self.out.types.len() != before {
            if !recorded {
                self.out.types.rollback(mark);
            }
        } else if !ranged.is_empty() {
            let mut scratch = super::body::Scratch::default();
            for (def, fields) in declared {
                let Some(fields) = fields else {
                    continue;
                };
                let own: Vec<super::traits::TraitPred> = self.out.traits.preds_of(*def).to_vec();
                let here = self.out.types.len();
                let mark = self.out.types.mark();
                // Only obligations over interned types; the scratch
                // substitutions roll back.
                let defaults: Vec<(u32, Vec<TyId>)> = self
                    .default_obligations(*def, &own)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|(_, _, goal, _)| goal.iter().all(|&t| (t as usize) < here))
                    .map(|(_, trait_def, goal, _)| (trait_def, goal))
                    .collect();
                self.out.types.rollback(mark);
                super::body::declaration_goals(self, &mut scratch, *def, (fields, &defaults, &[]));
            }
        }
        for def in ranged {
            self.out.traits.pred_range.remove(&def);
        }
        // An aggregate whose predicates a bound's early evaluation
        // recorded here is recorded again by the collection (the dry
        // run's types may be rolled back).
        for def in self.early_adts.split_off(early) {
            self.early_bounds.remove(&def);
            self.out.traits.pred_range.remove(&def);
        }
        // Scratch predicates go unless an early readiness recorded a
        // range after them.
        if !self
            .out
            .traits
            .pred_range
            .values()
            .any(|&(a, _)| a as usize >= start)
        {
            self.out.traits.preds.truncate(start);
        }
        if indexed {
            self.out.traits.by_trait.clear();
            self.out.traits.by_head.clear();
            self.out.traits.by_arg.clear();
            self.out.traits.open_head.clear();
            self.out.traits.blanket.clear();
            self.out.traits.negative_head.clear();
            self.out.traits.negative_blanket.clear();
        }
    }

    /// The semantic view of trait impl `at`'s requirements: its trait's
    /// predicates but the trait's own, under the impl's arguments, proved
    /// once its declaration proofs hold in an unfinished body of the impl
    /// ([`Body::declaration_goals`]) under universal aliases of its
    /// lifetimes in declaration order, created at first use
    /// (`declaration-super-lifetime-given`: `&'b u8: B<'a>` interns
    /// `&'2 u8`).
    pub(super) fn impl_requirement_goals(&mut self, scratch: &mut super::body::Scratch, at: u32) {
        let (self_def, tref) = {
            let i = &self.out.traits.impls[at as usize];
            (i.self_def, i.tref)
        };
        let args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let regions = self.instantiate_regions(tref.args, None);
        let self_term = self
            .out
            .traits
            .of_def
            .get(&tref.def)
            .map(|&t| self.out.traits.decls[t as usize].self_term);
        let preds: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(tref.def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let mut goals: Vec<Requirement> = Vec::new();
        for p in preds {
            let subject = self.out.types.list(p.targs).first().copied();
            if p.def == tref.def && subject.is_some() && subject == self_term {
                continue;
            }
            // An equality's projection is interned, before its value; its
            // goal is its bound's (`direct-header-binding`,
            // `equations/header-formed`).
            if self.out.traits.is_equality(p.def) {
                // A quantified one's are canonical (PA21 `result-inherited-
                // result`: `<u8 as A<'^0>>::Out`, `<u8 as A<'1>>::Out`,
                // `<u8 as A<'static>>::Out` for `impl Mid for u8`).
                match self.semantics && super::quantified::ref_has_local(&self.out.types, &p) {
                    true => self.quantified_requirement_types(p, &args, &regions),
                    false => {
                        self.intern_equality_instance(p, &args, Some(&regions));
                    }
                }
                continue;
            }
            let goal = self.instantiate_pred(p, &args, Some(&regions));
            // A trait bound on the trait's own member over `Self` is its
            // conformance's ([`Cx::header_conformance`]): instantiated, not
            // proved under the aliases (`loop122/nest_n1`: `<u8 as
            // A<'^0>>::Out`, no `<u8 as A<'1>>::Out`).
            if subject.is_some_and(|s| !self.where_subject_proved(tref.def, self_term, s)) {
                continue;
            }
            let goal_regions = self.instantiate_regions(p.args, Some(&regions));
            goals.push((p.def, goal, goal_regions));
        }
        self.header_conformance(at);
        // So are its outlives where-clauses' subjects but `Self`
        // (`header-nested-static`: `<u16 as B>::Out`), after the trait
        // probes and the function contracts (`header-same-lifetime`: `<u8
        // as A<'^0>>::Out` after `<Self as A<'1>>::Out`;
        // `header-second-lifetime`: after `<T as A<'1, '2>>::Out`).
        self.impl_outlives_subjects(at);
        // The trait's built-in where-clauses on other subjects are
        // instantiated too (`header-projections/parameter-bound`), each
        // subject once, all before any is proved (`loop122/h33`).
        // A projected one is proved of its normal form
        // (`inherited-mixed-arguments`: `<u8 as B<T, N>>::Out` is `[T; N]`).
        let mut subjects: Vec<(TyId, TyId)> = Vec::new();
        for (subject, _) in self.composite_wheres(tref.def).unwrap_or_default() {
            if Some(subject) != self_term {
                let s = super::ty::Subst {
                    regions: Some(&regions),
                    types: &args,
                };
                let t = self.out.types.subst(subject, s);
                if self.out.types.has_projections(t) && !subjects.iter().any(|&(_, u)| u == t) {
                    subjects.push((subject, t));
                }
            }
        }
        if !subjects.is_empty() {
            let proved: Vec<Option<TyId>> = subjects
                .iter()
                .map(|&(subject, t)| {
                    self.where_subject_proved(tref.def, self_term, subject)
                        .then_some(t)
                })
                .collect();
            let mut body = super::body::declaration_body(self, scratch, self_def);
            for (&(_, t), proved) in subjects.iter().zip(proved) {
                if let Some(t) = proved {
                    body.where_subject_proof(t);
                }
                // Under the impl's own regions, quietly: no impl value
                // under fresh regions, no erased one (`loop103/i3`: `where
                // Self::Out: Copy` with `type Out = &'a u8` interns
                // neither `&'1 u8` nor `&'static u8`).
                let quiet = std::mem::replace(&mut body.cx.out.fresh_quiet, true);
                body.cx.normalize_keeping(t, &[]);
                body.cx.out.fresh_quiet = quiet;
            }
        }
        if goals.is_empty() {
            return;
        }
        super::body::declaration_goals(self, scratch, self_def, (&[], &[], &goals));
    }

    /// Whether trait `trait_def`'s built-in where-clause subject `subject`
    /// (over its `Self`, `self_term`) is proved at an impl's requirements
    /// ([`Body::where_subject_proof`]): any but a projection of the
    /// trait's own member on `Self`, a result bound its conformance
    /// proves (`loop122/h1`: a supertrait's `Self::Out: Copy`; `h4`: its
    /// own, nothing).
    fn where_subject_proved(&self, trait_def: u32, self_term: Option<TyId>, subject: TyId) -> bool {
        let types = &self.out.types;
        match types.kind(subject) {
            TyKind::Projection { owner, targs, .. } => {
                owner != trait_def || types.list(targs).first().copied() != self_term
            }
            _ => true,
        }
    }

    /// Indexes the first `impls` trait impls by trait and head, as
    /// [`Cx::check_trait_impls`] does later, when none is yet; whether
    /// any was indexed.
    fn index_impls_early(&mut self, impls: usize) -> bool {
        let traits = &mut self.out.traits;
        if !traits.by_trait.is_empty() {
            return false;
        }
        for at in 0..impls {
            let tref = traits.impls[at].tref;
            if !traits.negative.contains_key(&(at as u32)) {
                traits.by_trait.entry(tref.def).or_default().push(at as u32);
            }
            let self_ty = self.out.types.list(tref.targs)[0];
            traits.index_head(&self.out.types, tref.def, at as u32, self_ty);
        }
        impls > 0
    }
}

impl Body<'_, '_> {
    /// The semantic view's proof of a trait impl's built-in where-clause
    /// subject `subject` (under its header's arguments) in its
    /// declaration body: put under the impl's universal aliases (created
    /// at first use), its projections normalized at the item as an
    /// annotation's (each through its impl's fresh `inference` regions,
    /// the value under them, then under the goal's), then the normal
    /// form (`loop122/h1`: `<u8 as B<'1>>::Out`, `&'2 u8`, `&'1 u8`;
    /// `h11` without impl lifetimes: `&'1 u8`, `&'static u8`; `h22`:
    /// `(&'1 u8, u8)`).
    pub(super) fn where_subject_proof(&mut self, subject: TyId) {
        let node = self.root;
        let mut regions: Vec<super::Region> = Vec::new();
        super::semantic::regions_of(&self.cx.out.types, subject, &mut regions);
        if regions.iter().any(|r| r.as_bound().is_some()) {
            self.ensure_aliases(node);
        }
        let aliases = std::mem::take(&mut self.aliases);
        let aliased = match aliases.is_empty() {
            true => subject,
            false => self.cx.out.types.substitute(subject, &aliases),
        };
        self.aliases = aliases;
        let t = self.inf.instantiate(&mut self.cx.out.types, aliased, &[]);
        if self.inf.has_projection_work() {
            let outer = self.sem.proof_site.replace(node);
            let _ = self.normalize_projections();
            self.sem.proof_site = outer;
        }
        let _ = self.complete(t);
    }
}
