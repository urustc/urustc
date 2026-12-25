//! Coherence of trait impls: two impls of one trait whose headers unify
//! overlap unless a where-clause of one cannot hold under the
//! unification ([`Cx::where_disjoint`], rustc's intercrate negative
//! reasoning). Header matching that may succeed ([`may_match_impl`],
//! [`impl_binds`], [`may_unify`]) treats unbound parameters and
//! projections as wildcards and never decides on regions.

use super::conv::Conv;
use super::features::Feature;
use super::quantified::local_slot;
use super::traits::{Lang, OVERLAP, TraitRef, Traits, head_key};
use super::ty::{List, Region, TyId, TyKind, Types};
use super::{Cx, TResult};
use crate::names::{FxMap, NONE};
use crate::short::Short;

impl Cx<'_> {
    /// Rejects two impls of one trait whose headers unify.
    pub(super) fn check_impl_overlap(&mut self, at: u32) -> TResult<()> {
        if self.out.traits.reserved.contains_key(&at) {
            return Ok(());
        }
        let imp = &self.out.traits.impls[at as usize];
        let (self_def, tref) = (imp.self_def, imp.tref);
        let Some(all) = self.out.traits.by_trait.get(&tref.def) else {
            return Ok(());
        };
        // Only an impl sharing this one's `Self` head, or a blanket one,
        // can overlap it.
        let self_ty = self.out.types.list(tref.targs)[0];
        let key = head_key(&self.out.types, self_ty);
        let mut others = match key {
            Some(_) => self
                .out
                .traits
                .candidates(&self.out.types, tref.def, self_ty),
            None => crate::short::Short::of(all, 0),
        };
        // An earlier negative impl overlaps a positive one too (rustc
        // E0751; the reverse order meets the positive among `all`).
        let negative = self.out.traits.negative.contains_key(&at);
        if !negative && !self.out.traits.negative.is_empty() {
            let before = others.len();
            others.extend(self.out.traits.negatives(tref.def, key).filter(|&n| n < at));
            if others.len() > before {
                others.sort_unstable();
            }
        }
        let library = self.k.defs[self_def as usize].file == NONE;
        let types = &self.out.types;
        let mut heads = Short::<_, 8>::new(None);
        heads.extend(types.list(tref.targs).iter().map(|&t| head_key(types, t)));
        let mut mine = Short::<u32, 8>::new(0);
        mine.extend(self.params_of(self_def).iter().map(|p| p.def));
        let mut subst = FxMap::default();
        for &other in others.iter().take_while(|&&o| o < at) {
            let o = self.out.traits.impls[other as usize].tref;
            let other_def = self.out.traits.impls[other as usize].self_def;
            // The library's impls are coherent among themselves
            // (`IntoIterator for &'a [T]` beside the blanket `impl<I:
            // Iterator>`, which the library knows `&[T]` never meets).
            if library && self.k.defs[other_def as usize].file == NONE {
                self.library_overlap_view(at, other);
                continue;
            }
            // Arguments of two constructors never meet (`From<A> for E`
            // beside `From<B> for E`, for each error type of a crate).
            let types = &self.out.types;
            if (heads.iter().zip(types.list(o.targs)))
                .any(|(&x, &t)| x.is_some() && head_key(types, t).is_some_and(|y| x != Some(y)))
            {
                continue;
            }
            let mut theirs = Short::<u32, 8>::new(0);
            theirs.extend(self.params_of(other_def).iter().map(|p| p.def));
            let bindable = |d: u32| mine.contains(&d) || theirs.contains(&d);
            subst.clear();
            // The comparison's scratch types are not the crate's.
            let mark = self.out.types.mark();
            let [a, b] =
                [tref.targs, o.targs].map(|list| Short::<_, 8>::of(self.out.types.list(list), 0));
            let pair = [self_def, other_def];
            let unified = self.unify_headers(&a, &b, &mut subst, &bindable)
                && !self.where_disjoint(pair, &subst);
            // A sized-disjointness proof's region premises hold under the
            // impl whose header type it reads (`tail-overlap`).
            let sized = match unified {
                true => self
                    .sized_disjoint(pair, &subst)
                    .map(|(i, arg)| (pair[1 - i], self.tail_premises(arg))),
                false => None,
            };
            self.out.types.rollback(mark);
            match sized {
                Some((env, needs)) if !self.pairs_hold(env, &[], &needs) => {
                    let (file, node, _) = self.item_of(self_def);
                    return Err(self.error(file, node, super::quantified::REQUIRED));
                }
                None if unified => {
                    // Under specialization, two source impls one of
                    // whose headers is an instance of the other's are
                    // ordered ([`super::specialize`]).
                    let source = !library && self.k.defs[other_def as usize].file != NONE;
                    let ordered = !negative && !self.out.traits.negative.contains_key(&other);
                    if source && ordered && self.specialization_of(self_def) != 0 {
                        let Err(message) = self.order_overlap(at, other) else {
                            continue;
                        };
                        let (file, node, _) = self.item_of(self_def);
                        return Err(self.error(file, node, message));
                    }
                    // A library impl overlaps at the source one
                    // (`iteration/overlap-iterator-last`).
                    let site = if self.k.defs[self_def as usize].file == NONE {
                        other_def
                    } else {
                        self_def
                    };
                    let (file, node, _) = self.item_of(site);
                    return Err(self.error(file, node, OVERLAP));
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether two impl headers `a` and `b` may denote the same types: they
    /// unify ([`Cx::unify_templates`]), a projection in one compared once
    /// the rest binds what it projects (`projected-arguments`:
    /// `Emit<T::Part> for Bag<T>` meets `Emit<u8> for Bag<Row>` where
    /// `Row`'s `Part` is `u8`). One the headers leave open may be anything.
    pub(super) fn unify_headers(
        &mut self,
        a: &[TyId],
        b: &[TyId],
        subst: &mut FxMap<u32, TyId>,
        bindable: &dyn Fn(u32) -> bool,
    ) -> bool {
        let mut open = Some(Vec::new());
        if !self.unify_leaving(a, b, subst, bindable, &mut open) {
            return false;
        }
        loop {
            let pairs = open.replace(Vec::new()).unwrap_or_default();
            let mut settled = false;
            for (a, b) in pairs {
                let [x, y] = [a, b].map(|t| {
                    let t = self.resolve_deep(t, subst, 0);
                    self.out.normalize(t)
                });
                let types = &self.out.types;
                if [x, y]
                    .iter()
                    .any(|&t| matches!(types.kind(t), TyKind::Projection { .. }))
                {
                    if x != y
                        && let Some(open) = &mut open
                    {
                        open.push((a, b));
                    }
                    continue;
                }
                settled = true;
                if !self.unify_leaving(&[x], &[y], subst, bindable, &mut open) {
                    return false;
                }
            }
            if !settled {
                return true;
            }
        }
    }

    /// Whether a user-trait where-clause of impl `impls[0]` or `impls[1]`
    /// cannot hold under their headers' unification `subst`: no impl of
    /// its trait may match it, or each that may has a where-clause that
    /// cannot hold in turn (rustc's intercrate negative reasoning; the
    /// crate's traits are local; core's `impl TryFrom<NonZero<usize>> for
    /// Alignment` beside `impl<T, U: Into<T>> TryFrom<U> for T`, `ov_*`).
    /// A parameter left unbound and a projection match anything.
    pub(super) fn where_disjoint(&mut self, impls: [u32; 2], subst: &FxMap<u32, TyId>) -> bool {
        impls
            .into_iter()
            .any(|self_def| self.preds_refuted(self_def, subst, 0))
    }

    /// Whether a where-clause of item `self_def` cannot hold under
    /// `subst`, `depth` impls deep.
    fn preds_refuted(&mut self, self_def: u32, subst: &FxMap<u32, TyId>, depth: u32) -> bool {
        let Some(&(start, end)) = self.out.traits.pred_range.get(&self_def) else {
            return false;
        };
        let preds: Vec<TraitRef> = (self.out.traits.preds[start as usize..end as usize].iter())
            .map(|p| p.tref)
            .collect();
        let traits = &self.out.traits;
        let (equal, goals): (Vec<TraitRef>, Vec<TraitRef>) =
            preds.into_iter().partition(|p| traits.is_equality(p.def));
        let Some(bound) = self.equalities_bind(equal, subst) else {
            return true;
        };
        let subst = bound.as_ref().unwrap_or(subst);
        let callables = self.callables.get(&self_def).cloned().unwrap_or_default();
        callables
            .iter()
            .any(|c| self.callable_refuted((c.kind, c.subject), c.sig, subst))
            || goals
                .into_iter()
                .any(|p| self.goal_refuted(p, subst, depth))
    }

    /// Whether callable goal `subject: K(sig)` cannot hold under `subst`:
    /// the call traits are core's `#[fundamental]` ones, which no crate
    /// implements, so only a function pointer or callable object whose
    /// signature may meet `sig`, a reference to a callable (`&F` by `F:
    /// Fn`, `&mut F` by `F: FnMut`) and an open type may be callable
    /// (`callable-coherence`).
    fn callable_refuted(
        &mut self,
        (mut kind, mut subject): (u8, TyId),
        sig: TyId,
        subst: &FxMap<u32, TyId>,
    ) -> bool {
        loop {
            subject = self.resolve_param(subject, subst);
            if let TyKind::Projection { .. } = self.out.types.kind(subject) {
                let Some(known) = self.closed_normal(subject, subst) else {
                    return false;
                };
                subject = known;
            }
            let own = match self.out.types.kind(subject) {
                TyKind::Reference {
                    mutable: false,
                    referent,
                    ..
                } => {
                    (kind, subject) = (0, referent);
                    continue;
                }
                TyKind::Reference {
                    mutable: true,
                    referent,
                    ..
                } if kind > 0 => {
                    (kind, subject) = (1, referent);
                    continue;
                }
                TyKind::Function { .. } => subject,
                TyKind::Dynamic { .. } => match self.object_callable(subject) {
                    Some((given, own)) if given <= kind => own,
                    _ => return true,
                },
                TyKind::Param { .. }
                | TyKind::ConstParam { .. }
                | TyKind::Opaque { .. }
                | TyKind::Closure { .. }
                | TyKind::FnItem { .. } => return false,
                _ => return true,
            };
            return !self.signatures_meet(own, sig, subst);
        }
    }

    /// Whether signature `own` of a callable value may meet callable
    /// bound signature `sig` under `subst`: a safe Rust function of as
    /// many inputs, each of which and whose result may unify. An open
    /// projection meets anything.
    fn signatures_meet(&mut self, own: TyId, sig: TyId, subst: &FxMap<u32, TyId>) -> bool {
        let types = &self.out.types;
        let (
            TyKind::Function {
                is_unsafe,
                c_abi,
                params: given,
                result,
                ..
            },
            TyKind::Function {
                is_unsafe: safety,
                c_abi: abi,
                params: wanted,
                result: output,
                ..
            },
        ) = (types.kind(own), types.kind(sig))
        else {
            return true;
        };
        let (mut given, mut wanted) = (types.list(given).to_vec(), types.list(wanted).to_vec());
        if is_unsafe != safety || c_abi != abi || given.len() != wanted.len() {
            return false;
        }
        given.push(result);
        wanted.push(output);
        self.inputs_meet(&given, &wanted, subst)
    }

    /// Whether types `given` may each unify with `wanted`'s under one
    /// extension of `subst`, a projection it leaves open meeting anything.
    fn inputs_meet(&mut self, given: &[TyId], wanted: &[TyId], subst: &FxMap<u32, TyId>) -> bool {
        let mut subst = subst.clone();
        given.iter().zip(wanted).all(|(&a, &b)| {
            let [a, b] = [a, b].map(|t| match self.out.types.has_projections(t) {
                true => self.closed_normal(t, &subst).unwrap_or(t),
                false => t,
            });
            let types = &self.out.types;
            match types.has_projections(a) || types.has_projections(b) {
                true => may_unify(types, a, b, &|t| self.resolve_param(t, &subst)),
                false => self.unify_templates(a, b, &mut subst, &|_| true),
            }
        })
    }

    /// `subst` with the parameters associated equalities `equal` fix once
    /// what they project is known (`V: Mirror<Image = L>` binds `L`), or
    /// `None` where one cannot hold; `Some(None)` binds nothing.
    fn equalities_bind(
        &mut self,
        mut equal: Vec<TraitRef>,
        subst: &FxMap<u32, TyId>,
    ) -> Option<Option<FxMap<u32, TyId>>> {
        let mut bound: Option<FxMap<u32, TyId>> = None;
        equal.retain(|p| self.out.traits.assoc_of.contains_key(&p.def));
        let mut settled = true;
        while settled && !equal.is_empty() {
            settled = false;
            let mut open = Vec::with_capacity(equal.len());
            for p in equal {
                let now = bound.as_ref().unwrap_or(subst);
                let Some((&value, args)) = self.out.types.list(p.targs).split_last() else {
                    continue;
                };
                let args = args.to_vec();
                let traits = &self.out.traits;
                let owner = traits.decls[traits.assoc_of[&p.def] as usize].def;
                let projection = TyKind::Projection {
                    def: p.def,
                    owner,
                    args: p.args,
                    targs: self.out.types.intern_list(&args),
                };
                let projection = self.out.types.intern(projection);
                let Some(known) = self.closed_normal(projection, now) else {
                    // What is open may show already that the two differ.
                    let [a, b] = [projection, value].map(|t| self.open_normal(t, now));
                    if !may_unify(&self.out.types, a, b, &|t| self.resolve_param(t, now)) {
                        return None;
                    }
                    open.push(p);
                    continue;
                };
                // A projection in the value matches anything.
                if self.out.types.has_projections(value) {
                    continue;
                }
                let mut next = now.clone();
                if !self.unify_templates(known, value, &mut next, &|_| true) {
                    return None;
                }
                if next.len() > now.len() {
                    (bound, settled) = (Some(next), true);
                }
            }
            equal = open;
        }
        Some(bound)
    }

    /// The normal form of `t` under `subst` when that leaves neither a
    /// parameter nor a projection in it.
    fn closed_normal(&mut self, t: TyId, subst: &FxMap<u32, TyId>) -> Option<TyId> {
        let t = self.resolve_deep(t, subst, 0);
        if self.out.types.has_params(t) {
            return None;
        }
        let t = self.out.normalize(t);
        (!self.out.types.has_projections(t)).then_some(t)
    }

    /// Replaces each of `list` that names projections by its
    /// [`Self::closed_normal`], if it has one.
    fn close_projections(&mut self, list: &mut [TyId], subst: &FxMap<u32, TyId>) {
        for t in list {
            if self.out.types.has_projections(*t) {
                *t = self.closed_normal(*t, subst).unwrap_or(*t);
            }
        }
    }

    /// What `t` is under `subst`, as far as it is a projection that
    /// [`Self::sole_definition`] knows, another perhaps in turn.
    fn open_normal(&mut self, mut t: TyId, subst: &FxMap<u32, TyId>) -> TyId {
        for _ in 0..REFUTE_DEPTH {
            t = self.resolve_param(t, subst);
            match self.sole_definition(t, subst) {
                Some(known) => t = known,
                None => break,
            }
        }
        t
    }

    /// What projection `t`, open under `subst`, stands for: the definition in
    /// the one impl that may match its application, whatever that impl's
    /// where-clauses ask, as only the crate itself could add another. What the
    /// match leaves open stays a parameter of that impl.
    fn sole_definition(&mut self, t: TyId, subst: &FxMap<u32, TyId>) -> Option<TyId> {
        let TyKind::Projection {
            def, owner, targs, ..
        } = self.out.types.kind(t)
        else {
            return None;
        };
        let mut goal = self.out.types.list(targs).to_vec();
        self.close_projections(&mut goal, subst);
        if self.out.traits.families.contains_key(&def) || !self.goal_known(owner, &goal, subst) {
            return None;
        }
        let mut matching = self.matching_impls(owner, &goal, subst).into_iter();
        let (Some((at, binds)), None) = (matching.next(), matching.next()) else {
            return None;
        };
        let imp = &self.out.traits.impls[at as usize];
        let own = imp.assoc.iter().find(|m| m.0 == def)?.1;
        if super::specialize::is_default(self.k, own) {
            return None;
        }
        let template = self.out.defined_template(at, own)?;
        let binds = self.closed_binds(binds, subst)?;
        // `subst` may bind the impl's parameters, for another use of it.
        let mut named = FxMap::default();
        self.params_in(template, &mut named);
        if (named.keys()).any(|d| subst.contains_key(d) && !binds.contains_key(d)) {
            return None;
        }
        Some(self.resolve_deep(template, &binds, 0))
    }

    /// Whether no other crate may implement goal `goal` of trait `def`
    /// (rustc's `trait_ref_is_knowable`): one that a downstream crate could
    /// (an unresolved parameter in an input, through references) and one of
    /// a remote trait are ambiguous, never refuted. A library trait's goal
    /// is knowable when the crate alone may implement it
    /// (`iteration/explicit-into-iterator`'s `Seq: Iterator`; alloc's `&str:
    /// From<&ByteString>`). A `#[fundamental]` trait's impls are its crate's
    /// to add as a breaking change alone.
    fn goal_known(&self, def: u32, goal: &[TyId], subst: &FxMap<u32, TyId>) -> bool {
        let resolve = |t: TyId| self.resolve_param(t, subst);
        let library = self.k.defs[def as usize].file == NONE && !self.k.imported.fundamental(def);
        (!library || self.local_header(goal.iter().map(|&t| resolve(t))))
            && knowable(&self.out.types, goal, &resolve)
    }

    /// The impls of trait `def` whose header may match `goal`, a known one
    /// ([`Self::goal_known`]), with what each binds. Its `Self` resolves to a
    /// constructor, whose head indexes them.
    fn matching_impls(
        &self,
        def: u32,
        goal: &[TyId],
        subst: &FxMap<u32, TyId>,
    ) -> Vec<(u32, FxMap<u32, TyId>)> {
        let Some(&first) = goal.first() else {
            return Vec::new();
        };
        let resolve = |t: TyId| self.resolve_param(t, subst);
        let (types, traits) = (&self.out.types, &self.out.traits);
        let candidates = traits.candidates(types, def, resolve(first));
        let reserved = traits.reserved_of.get(&def);
        (candidates.iter().chain(reserved.into_iter().flatten()))
            .filter_map(|&c| Some((c, impl_binds(traits, types, c, goal, &resolve)?)))
            .collect()
    }

    /// What a match bound the parameters of its impl to, closed under
    /// `subst`: a map of their own, so an impl met again deeper (the blanket
    /// `Into` of syn's `From<T: Into<PathSegment>> for Path` beside `impl<T>
    /// From<T> for T`, through `PathSegment: From<T: Into<Ident>>`) binds its
    /// parameters afresh. `None` if they name the impl's own parameters,
    /// which would cycle.
    fn closed_binds(
        &mut self,
        binds: FxMap<u32, TyId>,
        subst: &FxMap<u32, TyId>,
    ) -> Option<FxMap<u32, TyId>> {
        let mut inner = FxMap::default();
        let mut named = FxMap::default();
        for (d, t) in binds {
            let t = self.resolve_deep(t, subst, 0);
            inner.insert(d, t);
            self.params_in(t, &mut named);
        }
        (!inner.keys().any(|d| named.contains_key(d))).then_some(inner)
    }

    /// Whether trait goal `p` cannot hold under `subst`.
    fn goal_refuted(&mut self, p: TraitRef, subst: &FxMap<u32, TyId>, depth: u32) -> bool {
        let mut goal: Vec<TyId> = self.out.types.list(p.targs).to_vec();
        self.close_projections(&mut goal, subst);
        if let Some(refuted) = self.declared_call_refuted(p.def, &goal, subst) {
            return refuted;
        }
        if self.object_supplies((p.def, p.args), &goal, subst) {
            return false;
        }
        let resolve = |t: TyId| self.resolve_param(t, subst);
        // A function pointer meets `FnPtr`; under negative coherence a
        // rigid other type does not (rustc's built-in negative candidate:
        // `&A: !FnPtr`).
        if self.out.traits.lang_of(p.def) == Some(Lang::FnPtr)
            && let Some(&s) = goal.first()
        {
            let kind = self.out.types.kind(resolve(s));
            if matches!(kind, TyKind::Function { .. }) {
                return false;
            }
            let rigid = !matches!(
                kind,
                TyKind::Param { .. }
                    | TyKind::ConstParam { .. }
                    | TyKind::Projection { .. }
                    | TyKind::Opaque { .. }
            );
            if rigid && self.features.any(Feature::WithNegativeCoherence) {
                return true;
            }
        }
        if !self.goal_known(p.def, &goal, subst) {
            return self.features.any(Feature::WithNegativeCoherence)
                && self.goal_negated(p.def, &goal, subst);
        }
        let matching = self.matching_impls(p.def, &goal, subst);
        !matching.into_iter().any(|(c, binds)| {
            // A matching impl whose own where-clause cannot hold does not
            // apply (bounded: past the depth it may).
            let nested = self.out.traits.impls[c as usize].self_def;
            if depth >= REFUTE_DEPTH || self.out.traits.reserved.contains_key(&c) {
                return true;
            }
            // A `Sized` parameter meets no unsized type (alloc's `impl<E:
            // Error> Error for Box<E>` is none of `Box<dyn Error>`'s).
            let types = &self.out.types;
            let is_unsized = |t: TyId| {
                t == super::ty::STR
                    || matches!(types.kind(t), TyKind::Slice(_) | TyKind::Dynamic { .. })
            };
            if (binds.iter()).any(|(&d, &t)| is_unsized(t) && !types.is_unsized_param(d)) {
                return false;
            }
            let Some(inner) = self.closed_binds(binds, subst) else {
                return true;
            };
            !self.preds_refuted(nested, &inner, depth + 1)
        })
    }

    /// Whether the `Self` of `goal` is an object that implements trait
    /// `def` without a written impl: its principal or a supertrait at
    /// arguments that may be the goal's (one lifetime is never every
    /// lifetime `for<'a>` asks), or an auto trait it names
    /// (`members/object-coherence/`).
    fn object_supplies(
        &mut self,
        (def, asked): (u32, List),
        goal: &[TyId],
        subst: &FxMap<u32, TyId>,
    ) -> bool {
        let Some((&subject, wanted)) = goal.split_first() else {
            return false;
        };
        let subject = self.resolve_param(subject, subst);
        let TyKind::Dynamic { shape, .. } = self.out.types.kind(subject) else {
            return false;
        };
        if self.out.traits.is_auto(def) {
            return self.out.object_meets_auto(def, subject);
        }
        let principal = self.out.types.dyn_shape(shape).principal;
        if principal == NONE
            || !(self.object_closure(principal).apps.iter()).any(|app| app.def == def)
        {
            return false;
        }
        let apps = self.out.object_refs_in(subject, true);
        let resolve = |t: TyId| self.resolve_param(t, subst);
        let types = &self.out.types;
        let every = |&raw: &u32| local_slot(Region::from_raw(raw), 0).is_some();
        apps.iter().filter(|app| app.def == def).any(|app| {
            (types.list(app.args).iter().zip(types.list(asked)))
                .all(|(given, want)| every(given) || !every(want))
                && (types.list(app.targs)[1..].iter().zip(wanted))
                    .all(|(&given, &want)| may_unify(types, given, want, &resolve))
        })
    }

    /// Whether goal `goal` of a source core's call trait `def` cannot
    /// hold where no written impl decides it: a safe Rust function pointer
    /// implements each with its own inputs, and an object those its
    /// principal's closure names. `None` for another trait or `Self`.
    fn declared_call_refuted(
        &mut self,
        def: u32,
        goal: &[TyId],
        subst: &FxMap<u32, TyId>,
    ) -> Option<bool> {
        let &[subject, inputs] = goal else {
            return None;
        };
        if !self.out.traits.lang_of(def)?.is_callable() {
            return None;
        }
        match self.out.types.kind(self.resolve_param(subject, subst)) {
            TyKind::Function {
                is_unsafe,
                c_abi,
                params,
                ..
            } => {
                if is_unsafe || c_abi != Conv::Rust {
                    return Some(true);
                }
                let inputs = self.resolve_param(inputs, subst);
                let TyKind::Tuple(inputs) = self.out.types.kind(inputs) else {
                    return Some(false);
                };
                let [given, wanted] = [params, inputs].map(|l| self.out.types.list(l).to_vec());
                Some(given.len() != wanted.len() || !self.inputs_meet(&given, &wanted, subst))
            }
            TyKind::Dynamic { shape, .. } => {
                let principal = self.out.types.dyn_shape(shape).principal;
                let named = principal != NONE
                    && (self.object_closure(principal).apps.iter()).any(|a| a.def == def);
                named.then_some(false)
            }
            _ => None,
        }
    }

    /// Whether a negative impl of trait `def` without where-clauses
    /// covers `goal` whatever its parameters are: rustc's negative
    /// coherence refutes the goal by it (alloc's `impl !Iterator for
    /// Box<[I]>` beside `Box<I: Iterator>`, by core's `impl !Iterator for
    /// [T]`).
    fn goal_negated(&mut self, def: u32, goal: &[TyId], subst: &FxMap<u32, TyId>) -> bool {
        let goal: Vec<TyId> = goal
            .iter()
            .map(|&t| self.resolve_deep(t, subst, 0))
            .collect();
        let negatives: Vec<u32> = self.out.traits.negatives(def, None).collect();
        let mark = self.out.types.mark();
        let goal = self.out.types.tuple(&goal);
        let covered = negatives.into_iter().any(|at| {
            let (self_def, tref) = {
                let i = &self.out.traits.impls[at as usize];
                (i.self_def, i.tref)
            };
            let (start, end) = (self.out.traits.pred_range.get(&self_def)).map_or((0, 0), |&r| r);
            let own: Vec<u32> = self.params_of(self_def).iter().map(|p| p.def).collect();
            let header: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
            let header = self.out.types.tuple(&header);
            start == end
                && self.unify_templates(header, goal, &mut FxMap::default(), &|d| own.contains(&d))
        });
        self.out.types.rollback(mark);
        covered
    }
}

/// How many matching impls deep [`Cx::where_disjoint`] refutes a
/// where-clause through their own where-clauses.
const REFUTE_DEPTH: u32 = 4;

/// Whether no input of `goal` (through references) is an unresolved type
/// parameter or a projection: no downstream crate could implement it. A
/// const parameter ranges over values, never downstream local types.
fn knowable(types: &Types, goal: &[TyId], resolve: &dyn Fn(TyId) -> TyId) -> bool {
    goal.iter().all(|&t| {
        let mut t = resolve(t);
        while let TyKind::Reference { referent, .. } = types.kind(t) {
            t = resolve(referent);
        }
        !matches!(
            types.kind(t),
            TyKind::Param { .. } | TyKind::Projection { .. }
        )
    })
}

/// Whether impl `imp`'s application may match `goal`, its parameters
/// resolved by `resolve` (parameters left and projections are
/// wildcards; regions never decide).
pub(super) fn may_match_impl(
    traits: &Traits,
    types: &Types,
    imp: u32,
    goal: &[TyId],
    resolve: &dyn Fn(TyId) -> TyId,
) -> bool {
    impl_binds(traits, types, imp, goal, resolve).is_some()
}

/// [`may_match_impl`]'s parameter bindings (for each template parameter
/// that unifies with a goal-side type), when impl `imp`'s header may match
/// `goal`.
///
/// Unifies template (side `false`) and goal (side `true`) in disjoint
/// namespaces with a rigid-constructor occurs check over both parameters
/// and alias atoms (projections/opaques), so infinite types such as
/// `L = Option<L>` or `L::Item = Option<L::Item>` are refuted while
/// `L = Option<L::Item>` (where `L` appears only inside a projection's
/// inputs) stays allowed.
pub(super) fn impl_binds(
    traits: &Traits,
    types: &Types,
    imp: u32,
    goal: &[TyId],
    resolve: &dyn Fn(TyId) -> TyId,
) -> Option<FxMap<u32, TyId>> {
    let template: Vec<TyId> = types.list(traits.impls[imp as usize].tref.targs).to_vec();
    if template.len() != goal.len() {
        return None;
    }
    let mut env: FxMap<Atom, (bool, TyId)> = FxMap::default();
    let mut pairs: Vec<((bool, TyId), (bool, TyId))> = template
        .into_iter()
        .zip(goal.iter().copied())
        .map(|(t, g)| ((false, t), (true, g)))
        .collect();
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    let mut steps = 0usize;
    while let Some((lhs, rhs)) = pairs.pop() {
        steps += 1;
        if steps > UNIFY_WORK {
            break;
        }
        let (sa, a) = resolve_tagged(types, lhs, &env, resolve);
        let (sb, b) = resolve_tagged(types, rhs, &env, resolve);
        if sa == sb && a == b {
            continue;
        }
        let (ka, kb) = (types.kind(a), types.kind(b));
        if sa == sb
            && matches!(ka, TyKind::Projection { .. } | TyKind::Opaque { .. })
            && matches!(kb, TyKind::Projection { .. } | TyKind::Opaque { .. })
            && super::assoc::same_erased(types, a, b)
        {
            continue;
        }
        let bind = match (ka, kb) {
            (TyKind::Param { def, .. } | TyKind::ConstParam { def, .. }, _) => {
                Some((Atom::Param(sa, def), (sb, b)))
            }
            (_, TyKind::Param { def, .. } | TyKind::ConstParam { def, .. }) => {
                Some((Atom::Param(sb, def), (sa, a)))
            }
            (TyKind::Projection { .. } | TyKind::Opaque { .. }, _) => {
                Some((Atom::Alias(sa, a), (sb, b)))
            }
            (_, TyKind::Projection { .. } | TyKind::Opaque { .. }) => {
                Some((Atom::Alias(sb, b), (sa, a)))
            }
            _ => None,
        };
        if let Some((key, target)) = bind {
            if occurs_tagged(types, key, target, &env, resolve) {
                return None;
            }
            env.insert(key, target);
            continue;
        }
        match same_head(types, a, b) {
            Some(false) => return None,
            None => {
                if let Some((ea, eb)) = open_array_elements(types, a, b) {
                    pairs.push(((sa, ea), (sb, eb)));
                }
                continue;
            }
            Some(true) => {}
        }
        xs.clear();
        ys.clear();
        ty_children(types, a, &mut xs);
        ty_children(types, b, &mut ys);
        pairs.extend(
            xs.iter()
                .copied()
                .zip(ys.iter().copied())
                .map(|(x, y)| ((sa, x), (sb, y))),
        );
    }
    let mut binds: FxMap<u32, TyId> = FxMap::default();
    for (&key, &bound) in &env {
        if let Atom::Param(false, def) = key {
            let (tside, ty) = resolve_tagged(types, bound, &env, resolve);
            if tside {
                binds.insert(def, ty);
            }
        }
    }
    Some(binds)
}

/// A bindable unknown in tagged header unification: a parameter or an
/// unnormalized projection/opaque atom on side `false` (template) or
/// `true` (goal).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Atom {
    Param(bool, u32),
    Alias(bool, TyId),
}

/// Work bound for tagged header unification and its occurs check.
const UNIFY_WORK: usize = 4096;

/// Follows parameter and alias bindings for `(side, ty)` through
/// `resolve` (for goal-side types) and `env`.
fn resolve_tagged(
    types: &Types,
    (mut side, mut ty): (bool, TyId),
    env: &FxMap<Atom, (bool, TyId)>,
    resolve: &dyn Fn(TyId) -> TyId,
) -> (bool, TyId) {
    for _ in 0..64 {
        if side {
            ty = resolve(ty);
        }
        let key = match types.kind(ty) {
            TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } => Atom::Param(side, def),
            TyKind::Projection { .. } | TyKind::Opaque { .. } => Atom::Alias(side, ty),
            _ => break,
        };
        let Some(&next) = env.get(&key) else {
            break;
        };
        (side, ty) = next;
    }
    (side, ty)
}

/// Whether atom `needle` occurs strictly inside `target` through rigid
/// constructors alone (never through a projection's or opaque's own
/// input arguments, which may normalize to a smaller type). Visits each
/// `(side, TyId)` once.
fn occurs_tagged(
    types: &Types,
    needle: Atom,
    target: (bool, TyId),
    env: &FxMap<Atom, (bool, TyId)>,
    resolve: &dyn Fn(TyId) -> TyId,
) -> bool {
    let mut seen: FxMap<(bool, TyId), ()> = FxMap::default();
    let mut stack = Short::<_, 16>::of(&[target], target);
    let mut kids = Vec::new();
    let mut steps = 0usize;
    while let Some(item) = stack.pop() {
        steps += 1;
        if steps > UNIFY_WORK {
            return false;
        }
        let (side, ty) = resolve_tagged(types, item, env, resolve);
        if seen.insert((side, ty), ()).is_some() {
            continue;
        }
        match types.kind(ty) {
            TyKind::Param { def, .. } | TyKind::ConstParam { def, .. } => {
                if Atom::Param(side, def) == needle {
                    return true;
                }
            }
            TyKind::Projection { .. } | TyKind::Opaque { .. } => {
                if let Atom::Alias(nside, nty) = needle
                    && side == nside
                    && (ty == nty || super::assoc::same_erased(types, ty, nty))
                {
                    return true;
                }
            }
            _ => {
                kids.clear();
                ty_children(types, ty, &mut kids);
                for &k in &kids {
                    stack.push((side, k));
                }
            }
        }
    }
    false
}

/// Whether `a` and `b` may unify: their constructors agree wherever
/// both have one (parameters, under `resolve`, and projections match
/// anything).
fn may_unify(types: &Types, a: TyId, b: TyId, resolve: &dyn Fn(TyId) -> TyId) -> bool {
    let wild = |t: TyId| {
        matches!(
            types.kind(t),
            TyKind::Param { .. }
                | TyKind::ConstParam { .. }
                | TyKind::Projection { .. }
                | TyKind::Opaque { .. }
        )
    };
    let mut pairs = Short::<_, 16>::of(&[(a, b)], (a, b));
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    while let Some((a, b)) = pairs.pop() {
        let (a, b) = (resolve(a), resolve(b));
        if a == b || wild(a) || wild(b) {
            continue;
        }
        match same_head(types, a, b) {
            Some(false) => return false,
            None => {
                pairs.extend(open_array_elements(types, a, b));
                continue;
            }
            Some(true) => {}
        }
        xs.clear();
        ys.clear();
        ty_children(types, a, &mut xs);
        ty_children(types, b, &mut ys);
        pairs.extend(xs.iter().copied().zip(ys.iter().copied()));
    }
    true
}

/// The type children of `t` (no regions).
/// Whether template `t` names a parameter `args` leaves unbound
/// ([`NONE`]), or a type whose parameters [`ty_children`] does not reach.
pub(super) fn names_unbound(types: &Types, t: TyId, args: &[TyId]) -> bool {
    let mut stack = vec![t];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Param { index, .. } | TyKind::ConstParam { index, .. } => {
                if args.get(index as usize).is_none_or(|&a| a == NONE) {
                    return true;
                }
            }
            TyKind::Dynamic { .. } | TyKind::Opaque { .. } | TyKind::Closure { .. } => return true,
            _ => ty_children(types, t, &mut stack),
        }
    }
    false
}

fn ty_children(types: &Types, t: TyId, out: &mut Vec<TyId>) {
    match types.kind(t) {
        TyKind::Adt { targs: list, .. }
        | TyKind::Projection { targs: list, .. }
        | TyKind::Tuple(list)
        | TyKind::FnItem { targs: list, .. } => {
            out.extend_from_slice(types.list(list));
        }
        TyKind::ArrayN { elem, len } => out.extend([elem, len]),
        TyKind::Array { elem, .. } | TyKind::Slice(elem) | TyKind::Pattern { base: elem, .. } => {
            out.push(elem)
        }
        TyKind::Pointer { pointee: inner, .. }
        | TyKind::Reference {
            referent: inner, ..
        } => out.push(inner),
        TyKind::Function { params, result, .. } => {
            out.extend_from_slice(types.list(params));
            out.push(result);
        }
        _ => {}
    }
}

/// The element types of two arrays that may be one type if these are:
/// the length of at least one is open.
fn open_array_elements(types: &Types, a: TyId, b: TyId) -> Option<(TyId, TyId)> {
    let element = |t| match types.kind(t) {
        TyKind::ArrayN { elem, .. } | TyKind::Array { elem, .. } => Some(elem),
        _ => None,
    };
    Some((element(a)?, element(b)?))
}

/// Whether two types share their outermost constructor (`None`: two arrays
/// that may, [`open_array_elements`]).
fn same_head(types: &Types, a: TyId, b: TyId) -> Option<bool> {
    Some(match (types.kind(a), types.kind(b)) {
        (TyKind::Adt { def: d, .. }, TyKind::Adt { def: e, .. })
        | (TyKind::FnItem { def: d, .. }, TyKind::FnItem { def: e, .. }) => d == e,
        (TyKind::Tuple(x), TyKind::Tuple(y)) => types.list(x).len() == types.list(y).len(),
        (TyKind::Reference { mutable: m, .. }, TyKind::Reference { mutable: n, .. })
        | (TyKind::Pointer { mutable: m, .. }, TyKind::Pointer { mutable: n, .. }) => m == n,
        (TyKind::Slice(_), TyKind::Slice(_)) | (TyKind::Never, TyKind::Never) => true,
        (TyKind::Pattern { pat: p, .. }, TyKind::Pattern { pat: q, .. }) => p == q,
        (
            TyKind::Array {
                len_lo: l,
                len_hi: h,
                ..
            },
            TyKind::Array {
                len_lo: m,
                len_hi: i,
                ..
            },
        ) => (l, h) == (m, i),
        (
            TyKind::ArrayN { .. } | TyKind::Array { .. },
            TyKind::ArrayN { .. } | TyKind::Array { .. },
        ) => return None,
        (
            TyKind::Function {
                is_unsafe: u,
                c_abi: a,
                params: p,
                ..
            },
            TyKind::Function {
                is_unsafe: v,
                c_abi: b,
                params: q,
                ..
            },
        ) => u == v && a == b && types.list(p).len() == types.list(q).len(),
        (TyKind::Prim(p), TyKind::Prim(q)) => p == q,
        (TyKind::ConstValue { .. }, TyKind::ConstValue { .. }) => a == b,
        (TyKind::Dynamic { shape: s, .. }, TyKind::Dynamic { shape: t, .. }) => s == t,
        _ => false,
    })
}
