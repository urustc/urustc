//! Conformance of a trait impl's methods to its trait's, after the
//! shape checks of [`Cx::check_conformance`] (receiver presence, own
//! parameter arity, parameter count), in rustc's order:
//!
//! - own type and const parameters agree in kind and const value type;
//! - both declare as many early-bound lifetimes of their own;
//! - the trait's signature under the impl's application (the trait's
//!   parameters by the impl's arguments, the method's own type and const
//!   parameters by the impl method's, rigid) equals the impl's up to
//!   regions, safety included;
//! - once every predicate and impl is known, the impl method's own
//!   requirements follow from the impl's predicates and the trait
//!   method's (substituted), or from impls.
//!
//! Lifetime contracts are recorded here ([`MethodContract`]) and checked
//! by the region check ([`crate::regions`]). Scratch types roll back.

use super::adt::{CLONE, COPY};
use super::declregions::{RNode, chained, existential};
use super::elab::{Lower, Mode};
use super::generics::{ParamDecl, SIZED_BOUND};
use super::infer::T;
use super::traits::{ContractRegionMap, MethodContract, TraitRef};
use super::ty::{List, Region, Subst, TyId, TyKind};
use super::{Cx, Predicate, Subject, TResult};
use crate::names::NONE;
use crate::syntax::{ItemKind, Kind, NodeId};

const SUBSTITUTION: &str = "invalid or duplicate parameter substitution";
pub(super) const SIGNATURE: &str =
    "implementation method signature does not match its trait declaration";
const EARLY: &str = "implementation method early lifetime parameters disagree with trait";
pub(super) const STRONGER: &str = "implementation method imposes a stronger generic requirement";

/// Whether `ty` names a lifetime of its signature's binder past the first
/// `early`, the trait's own.
pub(super) fn names_late(types: &super::ty::Types, ty: TyId, early: u32) -> bool {
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        if !types.has_regions(t) {
            continue;
        }
        let late = |r: Region| r.as_bound().is_some_and(|(_, at)| at >= early);
        let named = match types.kind(t) {
            TyKind::Reference { region, .. } => late(region),
            TyKind::Adt { args, .. } | TyKind::Projection { args, .. } => {
                let mut regions = types.list(args).iter();
                regions.any(|&r| late(Region::from_raw(r)))
            }
            _ => false,
        };
        if named {
            return true;
        }
        types.parts(t, &mut stack);
    }
    false
}

impl Cx<'_> {
    /// The type and const parameters member function `def` declares
    /// itself.
    fn own_params(&self, def: u32) -> &[ParamDecl] {
        let all = self.params_of(def);
        &all[all.len() - self.own_param_count(def)..]
    }

    /// The number of early-bound lifetimes member function `def`
    /// declares itself (its owner's lifetimes come first).
    fn own_early(&self, def: u32) -> usize {
        let parent = match (
            self.out.traits.member_of.get(&def),
            self.out.traits.impl_member.get(&def),
        ) {
            (Some(&t), _) => self.out.traits.decls[t as usize].lifetimes,
            (_, Some(&i)) => self.out.traits.impls[i as usize].lifetimes,
            _ => 0,
        };
        self.out
            .generics_of(def)
            .0
            .iter()
            .skip(parent as usize)
            .filter(|p| p.early)
            .count()
    }

    /// The structural checks after the parameter count: own parameter
    /// kinds, early lifetimes, then the signature up to regions.
    pub(super) fn conform_signature(
        &mut self,
        declared: u32,
        own: u32,
        tref: TraitRef,
    ) -> TResult<()> {
        let (file, node, _) = self.item_of(own);
        let kinds = self
            .own_params(declared)
            .iter()
            .zip(self.own_params(own))
            .all(|(a, b)| a.ty == b.ty);
        if !kinds {
            return Err(self.error(file, node, SUBSTITUTION));
        }
        if self.own_early(declared) != self.own_early(own) {
            return Err(self.error(file, node, EARLY));
        }
        let args = self.trait_to_impl(own, tref);
        self.method_condition_rule(declared, own, tref, &args)?;
        let mark = self.out.types.mark();
        let (mut same, mut projected, mut binders) = self.same_signature(declared, own, tref, None);
        self.out.types.rollback(mark);
        // The readied impls' types stay (a mark after their readiness).
        if !same && projected && self.ready_later_selections(declared, own, tref)? {
            let mark = self.out.types.mark();
            (same, projected, binders) = self.same_signature(declared, own, tref, None);
            self.out.types.rollback(mark);
        }
        // An impl parameter only an associated equality fixes is bound
        // under the impl's and the trait member's predicates, as rustc
        // normalizes in the comparison's environment (core's `impl<'a, I, T: 'a>
        // DoubleEndedIterator for Cloned<I> where I:
        // DoubleEndedIterator<Item = &'a T>`: `Self::Item` selects
        // `Cloned`'s `Iterator` impl, whose `T` the equality binds). Then
        // with what the bounds of associated types say, too (ndarray's
        // `type Ptr: Offset<Stride = Self::Stride>`).
        for results in [false, true] {
            if same || !projected {
                break;
            }
            let self_def =
                self.out.traits.impls[self.out.traits.impl_member[&own] as usize].self_def;
            let env = self.promised_env(self_def, (declared, own), tref, &args, results);
            let mark = self.out.types.mark();
            (same, projected, binders) = self.same_signature(declared, own, tref, Some(&env));
            self.out.types.rollback(mark);
        }
        // A rigid projection's arguments are equal types: their pointer
        // binders bind the same positions, and as many
        // (`method-nested-capture`; the reference names either the
        // identity's).
        if binders.is_some() {
            return Err(self.error(file, node, super::body::BINDER_IDENTITY));
        }
        // A difference a rigid projection leaves (the trait's `T::Out`
        // under `impl<T: A>`, not normalizable) is the signature's own
        // mismatch (rustc E0053; `overrides/invalid-unused-signature`).
        if !same && projected && !self.implementation_normalizes(declared, own, tref) {
            return Err(self.error(file, node, SIGNATURE));
        }
        if !same {
            return Err(self.error(file, node, super::INCOMPATIBLE));
        }
        let args = self.trait_to_impl(own, tref);
        self.promised_trait_projections(declared, own, tref);
        self.intern_conformance_views(declared, own, tref, &args);
        self.record_trait_results(declared, own, tref);
        Ok(())
    }

    /// Whether an implementation normalizes a projection of the two
    /// methods' signatures as they are written, or one over a late bound
    /// lifetime of the trait's under the impl's application: their
    /// difference is then a mismatch of the types
    /// (`method-arguments/wrong`), where a projection substitution alone
    /// decides, or a family's, leaves the signature's own.
    fn implementation_normalizes(&mut self, declared: u32, own: u32, tref: TraitRef) -> bool {
        let mark = self.out.types.mark();
        let imp = self.out.traits.impl_member.get(&own).copied();
        let args = self.trait_to_impl(own, tref);
        let early = self.trait_lifetimes(tref.def);
        let mut normalizes = false;
        for (def, imp, applied) in [
            (own, imp, false),
            (declared, None, false),
            (declared, imp, true),
        ] {
            let TyKind::FnItem { sig, .. } = self.out.types.kind(self.out.def_ty[def as usize])
            else {
                continue;
            };
            let subst = Subst {
                regions: None,
                types: &args,
            };
            let sig = match applied {
                true => self.out.types.subst(sig, subst),
                false => sig,
            };
            let normal = self.normalize_in(sig, imp);
            let kept = self.plain_projections(normal);
            normalizes |= self
                .plain_projections(sig)
                .into_iter()
                .any(|p| !kept.contains(&p) && (!applied || names_late(&self.out.types, p, early)));
        }
        self.out.types.rollback(mark);
        normalizes
    }

    /// The projections in `ty` that are no family's.
    fn plain_projections(&self, ty: TyId) -> Vec<TyId> {
        let types = &self.out.types;
        let (mut found, mut stack) = (Vec::new(), vec![ty]);
        while let Some(t) = stack.pop() {
            if types.has_projections(t) {
                if matches!(types.kind(t), TyKind::Projection { .. })
                    && !self.is_family_projection(t)
                {
                    found.push(t);
                }
                types.parts(t, &mut stack);
            }
        }
        found
    }

    /// Makes ready the source impls checked after member `own`'s impl
    /// that the trait signature's closed projections under the impl's
    /// application may select (rustc normalizes on demand: `impl B0 for
    /// &F`'s `fn b(&self) -> F::Out` against `<&F as A0>::Out`, defined
    /// by the later `impl A0 for &F`; core's `impl Fn<A> for &F` before
    /// `impl FnOnce<A> for &F`), as an early evaluation readies them.
    /// Whether any was.
    fn ready_later_selections(&mut self, declared: u32, own: u32, tref: TraitRef) -> TResult<bool> {
        let (Some(&current), TyKind::FnItem { sig, .. }) = (
            self.out.traits.impl_member.get(&own),
            self.out.types.kind(self.out.def_ty[declared as usize]),
        ) else {
            return Ok(false);
        };
        let args = self.trait_to_impl(own, tref);
        let mut readied = false;
        // A definition the readied impls select may name further later
        // ones (core's `StepBy<Range<u8>>`'s inherited `Item = I::Item`
        // is `<Range<u8> as Iterator>::Item`, defined in a later file):
        // a few rounds, each reading the normal form under the impls
        // readied so far (scratch, rolled back before readying more).
        for round in 0..4 {
            let mark = self.out.types.mark();
            let mut theirs = self.out.types.subst(
                sig,
                Subst {
                    regions: None,
                    types: &args,
                },
            );
            if round > 0 {
                theirs = self.with_records(|out| out.normalize_with(theirs, None));
            }
            let owners = self.projection_owners(theirs);
            self.out.types.rollback(mark);
            let mut more = false;
            for owner in owners {
                for at in self.impls_naming(owner) {
                    if at <= current
                        || self.ready.impls.contains_key(&at)
                        || self.is_library_impl(at)
                    {
                        continue;
                    }
                    self.ready_impl(at, owner)?;
                    self.map_assoc(at, owner, false)?;
                    more = true;
                }
            }
            readied |= more;
            if !more && round > 0 {
                break;
            }
        }
        Ok(readied)
    }

    /// The trait's arguments under the impl's application, then the
    /// impl method's own type and const parameters.
    pub(super) fn trait_to_impl(&self, own: u32, tref: TraitRef) -> Vec<TyId> {
        let mut args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        args.extend(self.own_params(own).iter().map(|p| p.term));
        args
    }

    /// Whether the trait method's signature under the impl's application
    /// equals the impl method's up to regions, whether either names
    /// projections, and how the arguments of their rigid projections
    /// disagree on pointer binders.
    fn same_signature(
        &mut self,
        declared: u32,
        own: u32,
        tref: TraitRef,
        env: Option<&[TraitRef]>,
    ) -> (bool, bool, Option<super::infer::Mismatch>) {
        let sig = |cx: &Self, def: u32| match cx.out.types.kind(cx.out.def_ty[def as usize]) {
            TyKind::FnItem { sig, .. } => Some(sig),
            _ => None,
        };
        let (Some(theirs), Some(mine)) = (sig(self, declared), sig(self, own)) else {
            return (true, false, None);
        };
        let args = self.trait_to_impl(own, tref);
        let theirs = self.out.types.subst(
            theirs,
            Subst {
                regions: None,
                types: &args,
            },
        );
        // The trait's projections under the impl's application are the
        // impl's definitions.
        let imp = self.out.traits.impl_member.get(&own).copied();
        let theirs = self.normalize_in(theirs, imp);
        let mine = match self.out.types.has_projections(mine) {
            true => self.normalize_in(mine, imp),
            false => mine,
        };
        let (theirs, mine) = match env {
            Some(env) => (
                self.normalize_assuming(theirs, env),
                self.normalize_assuming(mine, env),
            ),
            None => (theirs, mine),
        };
        // A trait result is whatever the impl method's result has in its
        // place.
        let ids = self.trait_results(declared);
        let theirs = match ids.is_empty() {
            true => theirs,
            false => self.refine_trait_results(theirs, mine, &ids, &mut Vec::new(), 0),
        };
        let projected =
            self.out.types.has_projections(theirs) || self.out.types.has_projections(mine);
        let same = self.out.types.erase_regions(theirs) == self.out.types.erase_regions(mine);
        let binders = match same && projected {
            true => super::infer::projection_binders_differ(&self.out.types, theirs, mine),
            false => None,
        };
        (same, projected, binders)
    }

    /// Checks that each member of trait impl `at` requires no more than
    /// its trait member promises (every predicate and impl known).
    pub(super) fn check_member_requirements(&mut self, at: u32) -> TResult<()> {
        let imp = &self.out.traits.impls[at as usize];
        let (self_def, tref) = (imp.self_def, imp.tref);
        let members = imp.members.clone();
        let mut impl_preds: Option<Vec<Predicate>> = None;
        for (declared, own) in members {
            if own == NONE {
                continue;
            }
            let mark = self.out.types.mark();
            let waits = self.leaks.found.len();
            let kept = self.keeps_promise(self_def, declared, own, tref);
            self.out.types.rollback(mark);
            if let Some(broken) = kept? {
                let (file, node, _) = self.item_of(own);
                return Err(self.error(file, node, broken));
            }
            // An auto trait bound met through an implementation's hidden
            // type not yet known: checked again after the bodies.
            if self.leaks.found.len() > waits {
                self.leaks.found.truncate(waits);
                self.leaks.results.push((at, declared, own));
            }
            if self.semantics {
                let listed = self.assoc_wheres.listed.get(&declared);
                let subjects = listed.map_or_else(Vec::new, |l| l.iter().map(|p| p.0).collect());
                self.promised_projections(declared, own, tref, subjects);
                // A member with lifetimes has its predicates by now.
                self.promised_trait_projections(declared, own, tref);
                self.conformance_equality_types(self_def, declared, own, tref);
            }
            if self.excess_result_captures(declared, own, tref) {
                let (file, node, _) = self.item_of(own);
                return Err(self.error(file, node, super::rpitit::EXCESS_CAPTURE));
            }
            if !self.semantics {
                if impl_preds.is_none() {
                    impl_preds = Some(self.owner_outlives(self_def));
                }
                let from = self.out.types.len() as TyId;
                self.record_contract(
                    self_def,
                    (declared, own),
                    tref,
                    impl_preds.as_deref().unwrap_or(&[]),
                )?;
                // The reference's types view lists none of the
                // contract's own types, but where something else
                // interns them.
                if self.types_view {
                    for ty in from..self.out.types.len() as TyId {
                        // (Its liberated signature is listed.)
                        if !matches!(self.out.types.kind(ty), TyKind::Function { .. }) {
                            self.out.types.hide(ty);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Checks the impl method lifetime contracts the other pipelines
    /// recorded with their impls' checks before the deferred family
    /// needs and the bodies (the reference compares impl methods with
    /// the items: `dependent-quantifier`; a contract's failure precedes
    /// a body's type error). Checked contracts are forgotten.
    pub(super) fn check_contracts_early(&mut self) -> TResult<()> {
        if self.semantics || self.out.traits.contracts.is_empty() {
            return Ok(());
        }
        let fns: Vec<(u32, TyId)> = self
            .out
            .def_ty
            .iter()
            .enumerate()
            .filter(|&(_, &ty)| {
                ty != NONE
                    && ty != super::ALIAS_OPEN
                    && matches!(self.out.types.kind(ty), TyKind::FnItem { .. })
            })
            .map(|(def, &ty)| (def as u32, ty))
            .collect();
        let saved = std::mem::replace(&mut self.out.def_types, fns);
        self.out.swap_records();
        let checked = crate::regions::check_contracts(self.k, &self.out);
        self.out.swap_records();
        self.out.def_types = saved;
        checked?;
        self.out.traits.contracts.clear();
        Ok(())
    }

    /// Records every trait impl method's lifetime contract after the
    /// semantic views' records (the other pipelines record each with its
    /// impl's checks).
    pub(super) fn record_view_contracts(&mut self) {
        for at in 0..self.out.traits.impls.len() {
            if self.is_library_impl(at as u32) {
                continue;
            }
            let imp = &self.out.traits.impls[at];
            let (self_def, tref) = (imp.self_def, imp.tref);
            let members = imp.members.clone();
            let mut impl_preds: Option<Vec<Predicate>> = None;
            for (declared, own) in members {
                if own == NONE || self.signature_parts(own).is_none() {
                    continue;
                }
                let preds = impl_preds
                    .get_or_insert_with(|| self.owner_outlives(self_def))
                    .clone();
                let _ = self.record_contract(self_def, (declared, own), tref, &preds);
            }
        }
    }

    /// Builds trait method `declared`'s region mapping into impl method
    /// `own`'s contract universals in linear time using a reverse index over
    /// `declared`'s early lifetime parameters, diagnosing any missing
    /// correspondence at construction.
    pub(super) fn build_contract_map(
        &self,
        declared: u32,
        own: u32,
        tref: TraitRef,
    ) -> TResult<ContractRegionMap> {
        let trait_lifetimes = self
            .out
            .traits
            .member_of
            .get(&declared)
            .map_or(0, |&t| self.out.traits.decls[t as usize].lifetimes as usize);
        let count = self.out.generics_of(declared).0.len();
        let own_count = self.out.generics_of(own).0.len() as u32;
        let their_early = self.out.own_early(declared);
        let my_early = self.out.own_early(own);
        let impl_args = self.out.types.list(tref.args);
        if impl_args.len() < trait_lifetimes || their_early.len() != my_early.len() {
            let (file, node, _) = self.item_of(own);
            return Err(self.error(file, node, EARLY));
        }
        let mut early_to_own = vec![NONE; count];
        for (k, &at) in their_early.iter().enumerate() {
            let idx = at as usize;
            if idx < trait_lifetimes || idx >= count || early_to_own[idx] != NONE {
                let (file, node, _) = self.item_of(own);
                return Err(self.error(file, node, EARLY));
            }
            early_to_own[idx] = my_early[k];
        }
        let mut late = 0u32;
        let mut regions = Vec::with_capacity(count);
        for (i, &mapped_early) in early_to_own.iter().enumerate() {
            if i < trait_lifetimes {
                regions.push(Region::from_raw(impl_args[i]));
            } else if mapped_early != NONE {
                regions.push(Region::bound(0, mapped_early));
            } else {
                regions.push(Region::bound(0, own_count + late));
                late += 1;
            }
        }
        Ok(ContractRegionMap {
            declared,
            own,
            trait_lifetimes: trait_lifetimes as u32,
            own_lifetimes: own_count,
            late_range: (own_count, own_count + late),
            regions,
        })
    }

    /// Trait method `declared`'s regions in impl method `own`'s contract
    /// universals: the trait's lifetimes by the impl's application, its
    /// own early ones by the impl method's in order, its late ones
    /// liberated after the impl method's parameters; and the universal
    /// count.
    pub(super) fn contract_map(
        &self,
        declared: u32,
        own: u32,
        tref: TraitRef,
    ) -> (Vec<Region>, u32) {
        match self.build_contract_map(declared, own, tref) {
            Ok(map) => (map.regions, map.late_range.1),
            Err(_) => (Vec::new(), self.out.generics_of(own).0.len() as u32),
        }
    }

    /// Records impl method `own`'s lifetime contract against trait method
    /// `declared` (see [`MethodContract`]); `impl_preds` are the impl's
    /// outlives predicates. A contract without constraints is skipped.
    fn record_contract(
        &mut self,
        self_def: u32,
        (declared, own): (u32, u32),
        tref: TraitRef,
        impl_preds: &[Predicate],
    ) -> TResult<()> {
        let (Some((theirs, their_result, _)), Some((mine, my_result, _))) =
            (self.signature_parts(declared), self.signature_parts(own))
        else {
            return Ok(());
        };
        let region_map = self.build_contract_map(declared, own, tref)?;
        let mut universals = region_map.late_range.1;
        let args = self.trait_to_impl(own, tref);
        let region = |r: Region| match r.as_bound() {
            Some((0, i)) => region_map.regions.get(i as usize).copied().unwrap_or(r),
            _ => r,
        };
        let s = Subst {
            regions: Some(&region_map.regions),
            types: &args,
        };
        let params: Vec<TyId> = theirs.iter().map(|&t| self.out.types.subst(t, s)).collect();
        let result = self.out.types.subst(their_result, s);
        let trait_implied: Vec<TyId> = theirs
            .iter()
            .copied()
            .chain([their_result])
            .zip(params.iter().copied().chain([result]))
            .filter_map(|(decl_ty, subst_ty)| {
                self.out.types.has_projections(decl_ty).then_some(subst_ty)
            })
            .collect();
        // The trait's family applications under the impl's application are
        // the impl's definitions (`method-swapped-lifetimes`: `for<'a, 'b>
        // fn(&'a u8, &'b u8) -> Self::Out<'a, 'b>`), and so are its other
        // projections (`type Item = &'static u8` with `fn get(&self) -> &'a
        // u8` for `-> Self::Item`: rustc E0308, the reference's contract
        // error). A family application outside fn pointers stays written:
        // its where-clauses are the trait signature's implied bounds
        // (`local-family-contracts/explicit-static`).
        let normalizes = |cx: &Self, t: TyId| {
            let types = &cx.out.types;
            types.has_projections(t)
                && ((!cx.out.traits.families.is_empty() && binder_projections(types, t))
                    || !family_projections(types, t))
        };
        // Its own definition where the impl's application selects it: `T`
        // of `impl<P, T> Deref for Pin<P> where P: Deref<Target = T>`, not
        // the `P::Target` a selection infers for it.
        let imp = self.out.traits.impl_member.get(&own).copied();
        // One the impl assumes the trait of is no other impl's (core's
        // `impl<T, I, const N: usize> Index<I> for [T; N] where [T]:
        // Index<I>`, beside the impl for `[T]`).
        let mut env: Option<Vec<TraitRef>> = None;
        let mut kept = |cx: &mut Self, t: TyId| match normalizes(cx, t) {
            true => {
                let env = env.get_or_insert_with(|| {
                    let preds = cx.out.traits.preds_of(self_def).iter();
                    let assumed = preds.map(|p| p.tref).collect();
                    cx.close_supers(assumed)
                });
                cx.ready_projections(t);
                cx.map_selected(t);
                cx.out.normalize_kept_under(t, imp, env)
            }
            false => t,
        };
        let mut requirements: Vec<Predicate> = self.out.generics_of(own).1.to_vec();
        if !self.out.traits.families.is_empty() {
            let written: Vec<TyId> = params.iter().copied().chain([result]).collect();
            self.family_requirements(&written, &mut universals, &mut requirements);
        }
        {
            let written: Vec<TyId> = params.iter().copied().chain([result]).collect();
            self.condition_requirements(self_def, tref, &written, &mut requirements);
        }
        let params: Vec<TyId> = params.into_iter().map(|t| kept(self, t)).collect();
        let result = kept(self, result);
        // A family application kept written relates by its definition too
        // (rustc relates the normalized signatures, assuming both forms
        // well-formed: `fn f<'b>(x: &'b Self) -> &'b &'b u8` for `->
        // Self::Out<'b>` with `type Out<'a> = &'a &'p u8` needs `'b: 'p`).
        let written: Vec<TyId> = params.iter().copied().chain([result]).collect();
        let mut normal = written.clone();
        for t in normal.iter_mut() {
            if !self.out.traits.families.is_empty() && family_projections(&self.out.types, *t) {
                self.ready_projections(*t);
                self.map_selected(*t);
                *t = self.out.normalize_kept(*t, imp);
            }
        }
        if normal == written {
            normal.clear();
        }
        let own_written: Vec<TyId> = mine.iter().copied().chain([my_result]).collect();
        let mut own_normal: Vec<TyId> = own_written.iter().map(|&t| kept(self, t)).collect();
        if own_normal == own_written {
            own_normal.clear();
        }
        // An impl method's trait predicate follows from the trait method's
        // that equals it up to regions.
        let mut applications = Vec::new();
        for p in self.out.traits.preds_of(own).to_vec() {
            for q in self.out.traits.preds_of(declared).to_vec() {
                if q.tref.def == p.tref.def
                    && let Some(pair) = self.application_promise(own, p.tref, q.tref, s)
                {
                    applications.extend((pair.0 != pair.1).then_some(pair));
                    break;
                }
            }
        }
        // So does a callable bound.
        let callables = (self.implied_callables(declared, own, s)).unwrap_or_default();
        // Each implementation of a trait result outlives its declared
        // lifetimes (rustc's `compare_impl_method` of the synthesized
        // associated type's item bounds).
        requirements.extend(self.trait_result_outlives(declared, own, &region));
        let implementations = self.contract_implementations(declared, own, &region);
        if params == mine
            && result == my_result
            && requirements.is_empty()
            && applications.is_empty()
            && callables.is_empty()
            && implementations.is_empty()
        {
            return Ok(());
        }
        let mut assumptions = impl_preds.to_vec();
        for p in self.out.generics_of(declared).1.to_vec() {
            let subject = match p.subject {
                Subject::Region(r) => Subject::Region(region(r)),
                Subject::Type(t) => Subject::Type(self.out.types.subst(t, s)),
            };
            assumptions.push(Predicate {
                subject,
                bound: region(p.bound),
            });
        }
        let (file, node, _) = self.item_of(own);
        self.out.traits.contracts.push(MethodContract {
            own,
            source: (file, node.index()),
            universals,
            region_map,
            params,
            result,
            trait_implied,
            assumptions,
            requirements,
            applications,
            callables,
            implementations,
            normal,
            own_normal,
        });
        Ok(())
    }

    /// Trait application `mine`, a predicate of impl method `own`'s, and
    /// the trait method's `theirs` under `s` when they are equal up to
    /// regions, as written or as the impl defines the projections they
    /// name.
    fn application_promise(
        &mut self,
        own: u32,
        mine: TraitRef,
        theirs: TraitRef,
        s: Subst<'_>,
    ) -> Option<(TraitRef, TraitRef)> {
        let types = &mut self.out.types;
        let mut goal: Vec<TyId> = types.list(mine.targs).to_vec();
        let mut given: Vec<TyId> = types.list(theirs.targs).to_vec();
        for t in &mut given {
            *t = types.subst(*t, s);
        }
        if !self.same_erased(&goal, &given) {
            self.as_impl_defines(own, goal.iter_mut().chain(&mut given));
            if !self.same_erased(&goal, &given) {
                return None;
            }
        }
        let types = &mut self.out.types;
        let map = s.regions.unwrap_or_default();
        let mut args: Vec<u32> = types.list(theirs.args).to_vec();
        for raw in &mut args {
            if let Some((0, i)) = Region::from_raw(*raw).as_bound()
                && let Some(r) = map.get(i as usize)
            {
                *raw = r.raw();
            }
        }
        let applied = |types: &mut super::ty::Types, args: List, targs: &[TyId]| TraitRef {
            def: mine.def,
            args,
            targs: types.intern_list(targs),
        };
        let args = types.intern_list(&args);
        Some((
            applied(types, mine.args, &goal),
            applied(types, args, &given),
        ))
    }

    /// Whether types `a` and `b` are equal up to their regions.
    fn same_erased(&mut self, a: &[TyId], b: &[TyId]) -> bool {
        let types = &mut self.out.types;
        let mut same =
            |(&a, &b): (&TyId, &TyId)| a == b || types.erase_regions(a) == types.erase_regions(b);
        a.iter().zip(b).all(&mut same)
    }

    /// Replaces the projections `tys` name by impl member `own`'s impl's
    /// definitions, their lifetimes kept.
    pub(super) fn as_impl_defines<'t>(
        &mut self,
        own: u32,
        tys: impl Iterator<Item = &'t mut TyId>,
    ) {
        let imp = self.out.traits.impl_member.get(&own).copied();
        let mut env: Option<Vec<TraitRef>> = None;
        for t in tys {
            if self.out.types.has_projections(*t) {
                let env = env.get_or_insert_with(|| self.direct_assumptions(own));
                self.ready_projections(*t);
                self.map_selected(*t);
                *t = self.out.normalize_kept_under(*t, imp, env);
            }
        }
    }

    /// The lifetime needs of trait method signature `tys`'s projections
    /// on the impl's `Self` (a supertrait's `Self::Item`) that impl
    /// `self_def`'s environment proves through other impls' conditions:
    /// the impl method's contract requirements (the reference normalizes
    /// the trait signature by the selected impl, its conditions proved in
    /// the impl's environment: `cond-other-lifetime`'s `Opt<Self::Item>`
    /// needs `'a` and `'b` equal).
    fn condition_requirements(
        &mut self,
        self_def: u32,
        tref: TraitRef,
        tys: &[TyId],
        out: &mut Vec<Predicate>,
    ) {
        let Some(&self_ty) = self.out.types.list(tref.targs).first() else {
            return;
        };
        let mut found: Vec<(u32, super::ty::List, super::ty::List)> = Vec::new();
        let mut stack: Vec<TyId> = tys.to_vec();
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            if !types.has_projections(t) {
                continue;
            }
            match types.kind(t) {
                TyKind::Projection {
                    def,
                    owner,
                    args,
                    targs,
                } => {
                    if types.list(targs).first() == Some(&self_ty)
                        && !self.out.traits.families.contains_key(&def)
                        && !found.contains(&(owner, args, targs))
                    {
                        found.push((owner, args, targs));
                    }
                }
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(types.list(items).iter().copied())
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e)
                | TyKind::Array { elem: e, .. }
                | TyKind::ArrayN { elem: e, .. } => stack.push(e),
                _ => {}
            }
        }
        if found.is_empty() || !self.out.traits.impl_of.contains_key(&self_def) {
            return;
        }
        let env = self.assumptions(self_def);
        let d = self.k.defs[self_def as usize];
        let saved = (
            self.proofs.needs.replace(Vec::new()),
            self.proofs.env.replace((self_def, env.clone())),
            self.proofs.owner.replace(self_def),
        );
        for (trait_def, args, targs) in found {
            let goal: Vec<TyId> = self.out.types.list(targs).to_vec();
            let regions: Vec<Region> = self
                .out
                .types
                .list(args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            let _ = self.proves(
                &env,
                trait_def,
                &goal,
                &regions,
                0,
                d.file,
                crate::syntax::NodeId::from_index(d.node),
            );
        }
        let needs = std::mem::replace(&mut self.proofs.needs, saved.0).unwrap_or_default();
        self.proofs.env = saved.1;
        self.proofs.owner = saved.2;
        // A lifetime of the impl that only an equality names (`impl<'a, T:
        // Iterator<Item = &'a u8>> Source for W<T>`) is the proof's own: the
        // rest is required through it.
        for n in &*chained(&needs) {
            if existential(n.long) || existential(n.short) {
                continue;
            }
            match (n.long, n.short) {
                (RNode::Region(a), RNode::Region(b)) => out.push(Predicate {
                    subject: Subject::Region(a),
                    bound: b,
                }),
                (RNode::Param(t), RNode::Region(b)) => out.push(Predicate {
                    subject: Subject::Type(t),
                    bound: b,
                }),
                _ => {}
            }
        }
    }

    /// Checks impl `at`'s method lifetime contracts alone, recording them
    /// first: an impl's failing lifetime need yields to them (the
    /// reference: `cond-other-lifetime` reports `next_back`'s contract
    /// before the impl's supertrait need; a later owner's need does not
    /// precede the impl's).
    pub(super) fn impl_contracts_first(&mut self, at: u32) -> TResult<()> {
        let start = self.out.traits.contracts.len();
        let _ = self.check_member_requirements(at);
        let recorded = self.out.traits.contracts.split_off(start);
        let saved = std::mem::replace(&mut self.out.traits.contracts, recorded);
        let checked = self.check_contracts_early();
        self.out.traits.contracts = saved;
        checked
    }

    /// The contracts of the family applications of a trait method's
    /// signature `tys` under the impl's application, as the impl method
    /// contract's requirements (the reference; rustc normalizes the trait
    /// signature by the impl's definitions, whose where-clauses the
    /// hybrid environment proves: `dependent-quantifier`,
    /// `nested-local-no-permission`). A function pointer binder's region
    /// and a quantified clause's own region are fresh universals; a type
    /// clause naming a binder's region is dropped.
    fn family_requirements(
        &mut self,
        tys: &[TyId],
        universals: &mut u32,
        out: &mut Vec<Predicate>,
    ) {
        let mut stack: Vec<(TyId, u32)> = tys.iter().map(|&t| (t, 0)).collect();
        while let Some((t, depth)) = stack.pop() {
            if !self.out.types.has_projections(t) {
                continue;
            }
            match self.out.types.kind(t) {
                TyKind::Projection {
                    def, args, targs, ..
                } => {
                    let targs: Vec<TyId> = self.out.types.list(targs).to_vec();
                    stack.extend(targs.iter().map(|&x| (x, depth)));
                    let Some(f) = self
                        .out
                        .traits
                        .families
                        .get(&def)
                        .filter(|f| !f.outlives.is_empty())
                    else {
                        continue;
                    };
                    let preds = f.outlives.clone();
                    let regions: Vec<Region> = self
                        .out
                        .types
                        .list(args)
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let mut fresh: Vec<(Region, Region)> = Vec::new();
                    // The contract's region of `r` (a template's), and
                    // whether a binder's.
                    let mut place = |r: Region| {
                        let r = match r.as_bound() {
                            Some((0, k)) => {
                                regions.get(k as usize).copied().unwrap_or(Region::STATIC)
                            }
                            _ => r,
                        };
                        let binder = r.as_bound().is_some_and(|(e, _)| e < depth);
                        match r.as_bound() {
                            _ if binder || super::quantified::is_local(r) => {
                                let at =
                                    fresh.iter().position(|&(x, _)| x == r).unwrap_or_else(|| {
                                        fresh.push((r, Region::bound(0, *universals)));
                                        *universals += 1;
                                        fresh.len() - 1
                                    });
                                (fresh[at].1, binder)
                            }
                            Some((e, i)) => (Region::bound(e - depth, i), false),
                            None => (r, false),
                        }
                    };
                    for p in preds {
                        let (bound, binder) = place(p.bound);
                        let subject = match p.subject {
                            Subject::Region(r) => Subject::Region(place(r).0),
                            Subject::Type(_) if binder => continue,
                            Subject::Type(ty) => {
                                let s = Subst {
                                    regions: Some(&regions),
                                    types: &targs,
                                };
                                let ty = self.out.types.subst(ty, s);
                                if depth > 0
                                    && super::declproof::escapes_deep(&self.out.types, ty, depth)
                                {
                                    continue;
                                }
                                Subject::Type(if depth > 0 {
                                    super::declproof::shift_out(&mut self.out.types, ty, depth)
                                } else {
                                    ty
                                })
                            }
                        };
                        out.push(Predicate { subject, bound });
                    }
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend(self.out.types.list(params).iter().map(|&x| (x, depth + 1)));
                    stack.push((result, depth + 1));
                }
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(self.out.types.list(items).iter().map(|&x| (x, depth)))
                }
                TyKind::Array { elem: e, .. }
                | TyKind::ArrayN { elem: e, .. }
                | TyKind::Slice(e)
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Reference { referent: e, .. } => stack.push((e, depth)),
                _ => {}
            }
        }
    }

    /// Whether impl member `own`'s built-in bounds on its impl's
    /// parameters ([`super::adt::Adts::member_bounds`]) hold under the
    /// impl's bounds, trait predicates `env`, and the bounds the trait and
    /// member `declared` put on the trait parameter the impl applies to
    /// that parameter (trait member parameter `i` is `args[i]` in the
    /// impl), or on an associated type it defines as that parameter
    /// (`where Self::Len: Copy` for `type Len = N`).
    fn keeps_member_bounds(
        &mut self,
        declared: u32,
        own: u32,
        args: &[TyId],
        env: &[TraitRef],
    ) -> bool {
        if !self.out.records.member_bounds.contains_key(&own) {
            return true;
        }
        let defined = self.promised_subjects(declared, own, args);
        let extra = &self.out.records.member_bounds[&own];
        let promised = self.out.records.member_bounds.get(&declared);
        for &(pdef, flag) in extra {
            let Some(term) = self.out.param_terms.get(&pdef).copied() else {
                continue;
            };
            let mut has = self
                .out
                .records
                .param_bounds
                .get(&pdef)
                .copied()
                .unwrap_or(0);
            for (q, &arg) in self.params_of(declared).iter().zip(args) {
                if arg != term {
                    continue;
                }
                has |= self
                    .out
                    .records
                    .param_bounds
                    .get(&q.def)
                    .copied()
                    .unwrap_or(0);
                for &(d, f) in promised.into_iter().flatten() {
                    if d == q.def {
                        has |= f;
                    }
                }
            }
            for r in env {
                if self.out.types.list(r.targs).first() == Some(&term) {
                    has |= self.builtin_supers(r.def);
                }
            }
            let found = defined.iter().filter(|s| s.0 == term);
            has |= found.fold(0, |flags, s| flags | s.1);
            if has & COPY != 0 {
                has |= CLONE;
            }
            if flag & !has != 0 {
                return false;
            }
        }
        true
    }

    /// The environment an impl member is compared in (rustc's hybrid
    /// predicates): impl `self_def`'s predicates and trait member
    /// `declared`'s own under the impl's application `args`, normalized
    /// as the impl's (`F: FnMut(B, Self::Item)` under `impl Iterator for
    /// IndexRange` promises `F: FnMut<(B, usize)>`, as the impl writes
    /// it), with their supertraits and, with `results`, the bounds of their
    /// associated types.
    fn promised_env(
        &mut self,
        self_def: u32,
        (declared, own): (u32, u32),
        tref: TraitRef,
        args: &[TyId],
        results: bool,
    ) -> Vec<TraitRef> {
        let close = |cx: &mut Self, env: Vec<TraitRef>| {
            let env = cx.close_supers(env);
            match results {
                true => cx.close_results(env),
                false => env,
            }
        };
        let mut env: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let promised: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(declared)
            .iter()
            .map(|p| p.tref)
            .collect();
        let imp = self.out.traits.impl_of.get(&self_def).copied();
        let (map, _) = self.contract_map(declared, own, tref);
        // Under the impl's own assumptions where its application alone
        // does not decide (core's `Cloned<I>`'s `Self::Item`, whose `T`
        // the impl's `I: DoubleEndedIterator<Item = &'a T>` binds).
        // Regions are mapped into `own`'s frame and kept through
        // normalization so rigid projections with trait lifetimes
        // (`yoke`'s `Option<<T as Yokeable<'a>>::Output>`) keep `'a`
        // rather than turning into `'static`.
        let mut header: Option<Vec<TraitRef>> = None;
        for p in promised {
            let mut targs = self.instantiate_pred(p, args, Some(&map));
            let p_args: Vec<u32> = self
                .out
                .types
                .list(p.args)
                .iter()
                .map(|&raw| match Region::from_raw(raw).as_bound() {
                    Some((0, i)) => map.get(i as usize).map_or(raw, |r| r.raw()),
                    _ => raw,
                })
                .collect();
            let p_args = self.out.types.intern_list(&p_args);
            for t in &mut targs {
                if self.out.types.has_projections(*t) {
                    self.ready_projections(*t);
                    self.map_selected(*t);
                    *t = self.with_records(|out| out.normalize_kept(*t, imp));
                }
                if self.out.types.has_projections(*t) {
                    if header.is_none() {
                        header = Some(close(self, env.clone()));
                    }
                    *t = self.normalize_keeping(*t, header.as_deref().unwrap_or_default());
                }
            }
            env.push(TraitRef {
                def: p.def,
                args: p_args,
                targs: self.out.types.intern_list(&targs),
            });
        }
        close(self, env)
    }

    /// The subjects of trait member `declared`'s built-in bounds that name
    /// a projection, under `args` as impl member `own`'s impl defines them.
    fn promised_subjects(&mut self, declared: u32, own: u32, args: &[TyId]) -> Vec<(TyId, u8)> {
        let bounds = self.out.records.fn_bounds.get(&declared);
        let mut subjects = bounds.cloned().unwrap_or_default();
        subjects.retain(|s| self.out.types.has_projections(s.0));
        let imp = self.out.traits.impl_member.get(&own).copied();
        let regions = None;
        for (subject, _) in &mut subjects {
            let types = args;
            let t = self.out.types.subst(*subject, Subst { regions, types });
            *subject = self.normalize_in(t, imp);
        }
        subjects
    }

    /// What impl member `own` breaks of trait member `declared`'s promise:
    /// its built-in bounds on its own parameters and its trait predicates
    /// have to hold under the impl's predicates and `declared`'s (rustc's
    /// hybrid environment), and its signature to match there
    /// ([`Cx::own_projections_break`]).
    pub(super) fn keeps_promise(
        &mut self,
        self_def: u32,
        declared: u32,
        own: u32,
        tref: TraitRef,
    ) -> TResult<Option<&'static str>> {
        let args = self.trait_to_impl(own, tref);
        let env = self.promised_env(self_def, (declared, own), tref, &args, false);
        let pairs: Vec<(ParamDecl, ParamDecl)> = self
            .own_params(declared)
            .iter()
            .copied()
            .zip(self.own_params(own).iter().copied())
            .collect();
        for (theirs, mine) in pairs {
            if mine.ty != NONE {
                continue;
            }
            let mut has = self
                .out
                .records
                .param_bounds
                .get(&theirs.def)
                .copied()
                .unwrap_or(0);
            if !self.out.types.is_unsized_param(theirs.def) || self.sized_in(declared, theirs.term)
            {
                has |= SIZED_BOUND;
            }
            for r in &env {
                if self.out.types.list(r.targs).first() == Some(&mine.term) {
                    has |= self.builtin_supers(r.def);
                }
            }
            if has & COPY != 0 {
                has |= CLONE;
            }
            let mut needs = self
                .out
                .records
                .param_bounds
                .get(&mine.def)
                .copied()
                .unwrap_or(0)
                & super::adt::IMPL_BUILTINS;
            if !self.out.types.is_unsized_param(mine.def) {
                needs |= SIZED_BOUND;
            }
            if needs & !has != 0 {
                return Ok(Some(STRONGER));
            }
        }
        if !self.keeps_member_bounds(declared, own, &args, &env) {
            return Ok(Some(STRONGER));
        }
        let s = Subst {
            regions: None,
            types: &args,
        };
        if self.implied_callables(declared, own, s).is_none() {
            return Ok(Some(STRONGER));
        }
        let (file, node, _) = self.item_of(own);
        let required: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(own)
            .iter()
            .map(|p| p.tref)
            .collect();
        let imp = self.out.traits.impl_of.get(&self_def).copied();
        for p in required {
            let mut goal: Vec<TyId> = self.out.types.list(p.targs).to_vec();
            // Normalized as the promise is ([`Cx::promised_env`]): a
            // `Self::Item` the method's where-clauses keep rigid in its
            // body (`method_assumes_impl`) is the impl's definition here
            // ([`Cx::own_projections_break`] compares it rigid).
            for t in &mut goal {
                if self.out.types.has_projections(*t) {
                    self.ready_projections(*t);
                    self.map_selected(*t);
                    *t = self.with_records(|out| out.normalize_kept(*t, imp));
                }
            }
            if self.proves(&env, p.def, &goal, &[], 0, file, node)? {
                continue;
            }
            // An associated type's bound may say what the promise is about
            // ([`Cx::conform_signature`]).
            let env = self.promised_env(self_def, (declared, own), tref, &args, true);
            for t in &mut goal {
                *t = self.normalize_keeping(*t, &env);
            }
            if !self.proves(&env, p.def, &goal, &[], 0, file, node)? {
                return Ok(Some(STRONGER));
            }
        }
        match self.keeps_trait_results(self_def, declared, own, tref, &env)? {
            true => self.own_projections_break(self_def, declared, own, tref),
            false => Ok(Some(STRONGER)),
        }
    }

    /// What impl member `own` breaks of trait member `declared`'s promise
    /// where a `Self` bound of `declared`'s implies the impl's own trait
    /// (`Self: Mapped<T, U>` with `trait Mapped<T, U>: Sequence<T>`):
    /// rustc's where-clause candidate then shadows the impl, so its
    /// members are rigid projections in both. A signature that writes the
    /// definition in a member's place does not match
    /// (`member-requirements/selected-parameter`, E0053), and such a
    /// clause has no promise (`omitted-self-selected`, E0276). A global
    /// where-clause does not shadow (rustc discards it).
    fn own_projections_break(
        &mut self,
        self_def: u32,
        declared: u32,
        own: u32,
        tref: TraitRef,
    ) -> TResult<Option<&'static str>> {
        // Only a clause on `Self` itself (the trait's first parameter)
        // can imply the impl's trait: most methods have none.
        let types = &self.out.types;
        let bounded = |p: &super::traits::TraitPred| {
            matches!(
                types.kind(types.list(p.tref.targs)[0]),
                TyKind::Param { index: 0, .. }
            )
        };
        if !self.out.traits.preds_of(declared).iter().any(bounded)
            || types.is_global(tref.args, tref.targs)
        {
            return Ok(None);
        }
        let args = self.trait_to_impl(own, tref);
        let promised: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(declared)
            .iter()
            .map(|p| p.tref)
            .collect();
        let mut env: Vec<TraitRef> = Vec::with_capacity(promised.len());
        for p in promised {
            let targs = self.instantiate_pred(p, &args, None);
            env.push(TraitRef {
                def: p.def,
                args: p.args,
                targs: self.out.types.intern_list(&targs),
            });
        }
        env = self.close_supers(env);
        let types = &self.out.types;
        let implied = |r: &TraitRef| {
            let (promised, own) = (types.list(r.targs), types.list(tref.targs));
            r.def == tref.def
                && (promised.iter().zip(own)).all(|(&p, &q)| super::assoc::same_erased(types, p, q))
        };
        if !env.iter().any(implied) {
            return Ok(None);
        }
        env.extend(self.out.traits.preds_of(self_def).iter().map(|p| p.tref));
        let env = self.close_supers(env);
        let lifetimes: Vec<(u32, u32)> = (self.out.generics_of(own).0.iter())
            .enumerate()
            .filter(|(_, p)| p.def != NONE)
            .map(|(index, p)| (p.def, index as u32))
            .collect();
        if let Some(broken) = self.own_signature_break(declared, own, &args, &lifetimes, &env) {
            return Ok(Some(broken));
        }
        if self.out.traits.preds_of(own).is_empty() {
            return Ok(None);
        }
        let normal: Vec<TraitRef> = env
            .iter()
            .map(|&r| {
                let targs: Vec<TyId> = self.out.types.list(r.targs).to_vec();
                let targs: Vec<TyId> = targs
                    .into_iter()
                    .map(|t| self.normalize_assuming(t, &env))
                    .collect();
                TraitRef {
                    targs: self.out.types.intern_list(&targs),
                    ..r
                }
            })
            .collect();
        let (file, node, _) = self.item_of(own);
        let outer = std::mem::replace(&mut self.own_projections, true);
        let written = self.lower_header_predicates(own, &lifetimes);
        self.own_projections = outer;
        for p in written.bounds.into_iter().chain(written.eqs) {
            let goal: Vec<TyId> = self.out.types.list(p.targs).to_vec();
            if !self.proves(&normal, p.def, &goal, &[], 0, file, node)? {
                return Ok(Some(STRONGER));
            }
        }
        Ok(None)
    }

    /// How the inputs and result impl member `own` writes, lowered with
    /// the impl's own projections, differ under `env` from trait member
    /// `declared`'s under `args`: by a type another implementation gives
    /// one of them, or by the signature alone.
    fn own_signature_break(
        &mut self,
        declared: u32,
        own: u32,
        args: &[TyId],
        lifetimes: &[(u32, u32)],
        env: &[TraitRef],
    ) -> Option<&'static str> {
        let TyKind::FnItem { sig, .. } = self.out.types.kind(self.out.def_ty[declared as usize])
        else {
            return None;
        };
        let TyKind::Function { params, result, .. } = self.out.types.kind(sig) else {
            return None;
        };
        // (One the impl refines is the results' check's.)
        let refined = !self.trait_results(declared).is_empty();
        let theirs: Vec<TyId> = (self.out.types.list(params).iter().copied())
            .chain((!refined).then_some(result))
            .collect();
        let outer = std::mem::replace(&mut self.own_projections, true);
        let mine = self.written_inputs(own, lifetimes, !refined);
        self.own_projections = outer;
        let s = Subst {
            regions: None,
            types: args,
        };
        for (at, mine) in mine {
            let Some(&theirs) = theirs.get(at) else {
                continue;
            };
            let theirs = self.out.types.subst(theirs, s);
            let [a, b] = [theirs, mine].map(|t| self.normalize_assuming(t, env));
            if self.out.types.erase_regions(a) != self.out.types.erase_regions(b) {
                let selected = [(theirs, a), (mine, b)]
                    .into_iter()
                    .any(|(written, normal)| {
                        let kept = self.plain_projections(normal);
                        (self.plain_projections(written).iter()).any(|p| !kept.contains(p))
                    });
                return Some(match selected {
                    true => super::INCOMPATIBLE,
                    false => SIGNATURE,
                });
            }
        }
        None
    }

    /// The types function `def` writes for its inputs, by position, and
    /// for its `result` (after them), its lifetimes numbered by
    /// `lifetimes`. One that does not lower is its signature's to report.
    fn written_inputs(
        &mut self,
        def: u32,
        lifetimes: &[(u32, u32)],
        result: bool,
    ) -> Vec<(usize, TyId)> {
        let (file, _, item) = self.item_of(def);
        let ItemKind::Function(sig) = item.kind else {
            return Vec::new();
        };
        let ast = &self.k.files[file as usize].ast;
        let params = ast.list(sig.params).iter().enumerate();
        let mut written: Vec<(usize, NodeId)> = params
            .filter_map(|(at, &raw)| match ast.node(NodeId::from_index(raw)).kind {
                Kind::Parameter { ty, .. } => Some((at, ty?)),
                _ => None,
            })
            .collect();
        let count = ast.list(sig.params).len();
        written.extend(sig.result.filter(|_| result).map(|ty| (count, ty)));
        let mut nodes = Vec::new();
        let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
        lower.declare(lifetimes.to_vec());
        let mut types = Vec::with_capacity(written.len());
        for (at, node) in written {
            self.begin_param(&mut lower);
            let ty = self.lower(&mut lower, node).ok().and_then(T::as_canon);
            types.extend(ty.map(|ty| (at, ty)));
            self.end_param(&mut lower);
        }
        types
    }
}

/// Whether `ty` names a family projection (one with arguments of its
/// own).
fn family_projections(types: &super::ty::Types, ty: TyId) -> bool {
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        if !types.has_projections(t) {
            continue;
        }
        if let TyKind::Projection { def, .. } = types.kind(t)
            && types.family_counts(def) != (0, 0)
        {
            return true;
        }
        super::proofrows::type_children(types, t, &mut stack);
    }
    false
}

/// Whether `ty` names a projection inside a function pointer type (whose
/// binder the region check cannot normalize under).
fn binder_projections(types: &super::ty::Types, ty: TyId) -> bool {
    if !types.has_projections(ty) {
        return false;
    }
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        match types.kind(t) {
            TyKind::Function { params, result, .. } => {
                if types
                    .list(params)
                    .iter()
                    .chain([&result])
                    .any(|&p| types.has_projections(p))
                {
                    return true;
                }
            }
            TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                stack.extend(types.list(items).iter().copied())
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push(elem)
            }
            TyKind::Pointer { pointee: e, .. } | TyKind::Reference { referent: e, .. } => {
                stack.push(e)
            }
            _ => {}
        }
    }
    false
}
