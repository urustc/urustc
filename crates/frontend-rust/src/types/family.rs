//! Generic associated type families.
//!
//! An associated type declaration or impl definition with its own
//! generics or where-clauses is a family. Its type and const parameters
//! follow its parent's (the trait's, `Self` first, or the impl's), whose
//! indices they continue, as a member function's do; its lifetimes follow
//! the parent's lifetimes in one early-bound frame. A projection of a
//! family carries the trait application's arguments, then the family's
//! own ([`super::ty::Types::family_split`]), so substituting a
//! definition's template with the selected impl's arguments followed by
//! the projection's family arguments gives its normal form.
//!
//! The family's where-clauses and inline parameter bounds are its
//! contract ([`Family`]): a use proves them for its arguments, and an
//! impl definition must state the same contract (rustc's
//! `compare_impl_item` and `check_type_bounds`).

use super::declregions::{RNode, assumed_pairs, components};
use super::elab::{Lower, Mode};
use super::generics::ParamDecl;
use super::infer::{Projection, T};
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind};
use super::{Cx, Predicate, Subject, TResult};
use crate::syntax::{Kind, ListId, NodeId};

pub const ARITY: &str = "associated family generic parameter arity mismatch";
pub const KIND: &str = "associated family generic parameter kind mismatch";
pub const CONST_TYPE: &str = "associated family const parameter type mismatch";
pub const CONTRACT: &str = "associated family definition does not satisfy the declared contract";
pub const METHOD_CONTRACT: &str = "implementation method lifetime contract does not satisfy trait: required lifetime does not outlive its target";
pub const LIFETIME_CONTRACT: &str = "associated family lifetime contract is not satisfied: required lifetime does not outlive its target";

/// One family: a generic associated type declaration or definition.
#[derive(Clone, Debug, Default)]
pub struct Family {
    /// The parent's (trait's or impl's) lifetime count.
    pub parent_regions: u32,
    /// The parent's type and const parameter count (a trait's `Self`
    /// included).
    pub parent_params: u32,
    /// The family's lifetime frame: the parent's lifetimes, then its own
    /// (definition, index) pairs.
    pub frame: Vec<(u32, u32)>,
    /// Its own lifetime count.
    pub regions: u32,
    /// Its own type and const parameter count.
    pub params: u32,
    /// Its where-clauses' and inline bounds' user-trait predicates: a
    /// range of [`super::traits::Traits::preds`].
    pub preds: (u32, u32),
    /// Its outlives predicates over the frame.
    pub outlives: Vec<Predicate>,
}

impl Family {
    /// The trait applications of its contract.
    /// The frame's lifetime count: the parent's, then the family's own.
    pub fn frame_regions(&self) -> u32 {
        self.parent_regions + self.regions
    }

    pub fn trefs(&self, preds: &[super::traits::TraitPred]) -> Vec<TraitRef> {
        preds[self.preds.0 as usize..self.preds.1 as usize]
            .iter()
            .map(|p| p.tref)
            .collect()
    }
}

impl Cx<'_> {
    /// Whether associated type item `item` is a family (own generics or
    /// where-clauses).
    pub(super) fn is_family_item(item: &crate::syntax::Item) -> bool {
        item.generics != ListId::EMPTY || item.where_clause != ListId::EMPTY
    }

    /// Declares family `def`'s parameters after those of `parent` (whose
    /// named lifetimes are `parent_frame` among its `parent_regions`,
    /// an impl header's elided ones included) and lowers its contract;
    /// its lifetime frame.
    pub(super) fn declare_family(
        &mut self,
        def: u32,
        parent: u32,
        (parent_frame, parent_regions): (&[(u32, u32)], u32),
    ) -> TResult<Vec<(u32, u32)>> {
        if let Some(f) = self.out.traits.families.get(&def) {
            return Ok(f.frame.clone());
        }
        let (file, _, item) = self.item_of(def);
        let prefix: Vec<ParamDecl> = self.params_of(parent).to_vec();
        self.declare_family_params(def, parent)?;
        let own = self.declared_lifetimes(file, &item);
        let mut frame = parent_frame.to_vec();
        frame.extend(own.iter().map(|&(d, i)| (d, parent_regions + i)));
        let params = self.params_of(def).len().saturating_sub(prefix.len()) as u32;
        let family = Family {
            parent_regions,
            parent_params: prefix.len() as u32,
            frame: frame.clone(),
            regions: own.len() as u32,
            params,
            ..Family::default()
        };
        self.out.traits.families.insert(def, family);
        // The semantic view lowers an impl definition's contract after
        // every item signature (the reference's type order:
        // `independent-composite`,: its where-clause's `(u8, T)` after
        // `main`'s signature, before the constructors' types).
        if let Some(deferred) = &mut self.deferred_contracts
            && self.out.traits.impl_assoc.contains_key(&def)
        {
            deferred.push(def);
            return Ok(frame);
        }
        self.lower_family_contract(def)?;
        Ok(frame)
    }

    /// Lowers family `def`'s contract (its where-clauses and inline
    /// bounds) over its declared frame.
    fn lower_family_contract(&mut self, def: u32) -> TResult<()> {
        let (file, _, item) = self.item_of(def);
        let frame = self.out.traits.families[&def].frame.clone();
        let (done, preds) = self.item_bounds(file, &item, &frame);
        if let Err(e) = done {
            self.drop_preds(preds);
            self.out.traits.families.remove(&def);
            self.out.traits.withdrawn += 1;
            return Err(e);
        }
        let outlives = {
            let mut nodes = Vec::new();
            let mut lower = Lower::new(file, Mode::Signature, None, &mut nodes);
            lower.declare(frame);
            self.item_predicates(&mut lower, &item)
        };
        let Ok(outlives) = outlives else {
            self.out.traits.families.remove(&def);
            self.out.traits.withdrawn += 1;
            return outlives.map(|_| ());
        };
        let f = self
            .out
            .traits
            .families
            .get_mut(&def)
            .expect("a declared family");
        f.preds = preds;
        f.outlives = outlives;
        Ok(())
    }

    /// Lowers the impl family contracts deferred while the item
    /// signatures lowered, in definition order.
    pub(super) fn lower_deferred_contracts(&mut self) -> TResult<()> {
        for def in self.deferred_contracts.take().unwrap_or_default() {
            self.lower_family_contract(def)?;
        }
        Ok(())
    }

    /// Declares family `def`'s type and const parameters after those of
    /// `parent`, once.
    pub(super) fn declare_family_params(&mut self, def: u32, parent: u32) -> TResult<()> {
        if self.family_params.insert(def, ()).is_some() {
            return Ok(());
        }
        let prefix: Vec<ParamDecl> = self.params_of(parent).to_vec();
        self.declare_params_after(def, &prefix)?;
        // Its shape is known before its contract lowers: a header's
        // constraint may apply it (`trait A: F<Out<u8> = u8>`).
        let regions = super::generics::declared_lifetimes(self.k, def);
        let own = self.params_of(def).len().saturating_sub(prefix.len()) as u32;
        self.out.types.set_family(def, regions, own);
        self.family_parents.insert(def, prefix.len() as u32);
        Ok(())
    }

    /// Family `def`'s own lifetime count and its parent's parameter
    /// count, once its parameters are declared.
    fn family_shape(&self, def: u32) -> Option<(usize, usize)> {
        if let Some(f) = self.out.traits.families.get(&def) {
            return Some((f.regions as usize, f.parent_params as usize));
        }
        let &parent = self.family_parents.get(&def)?;
        Some((self.out.types.family_counts(def).0, parent as usize))
    }

    /// Declares every trait's family declarations' parameters, in trait
    /// then member order (the reference's type order: after every
    /// trait's parameters, before any impl header).
    pub(super) fn declare_trait_family_params(&mut self) -> TResult<()> {
        for at in 0..self.out.traits.decls.len() {
            let (def, members) = {
                let t = &self.out.traits.decls[at];
                (t.def, t.assoc.clone())
            };
            for member in members {
                if self.k.defs[member as usize].file != super::NONE
                    && Self::is_family_item(&self.item_of(member).2)
                {
                    self.declare_family_params(member, def)?;
                }
            }
        }
        Ok(())
    }

    /// Declares every impl family definition's parameters in definition
    /// order, after every impl header.
    pub(super) fn declare_impl_family_params(&mut self) -> TResult<()> {
        for def in self.k.own_defs() {
            let Some(&at) = self.out.traits.impl_assoc.get(&def) else {
                continue;
            };
            if self.k.defs[def as usize].file == super::NONE
                || !Self::is_family_item(&self.item_of(def).2)
            {
                continue;
            }
            let self_def = self.out.traits.impls[at as usize].self_def;
            if self.impl_frames.contains_key(&self_def) {
                self.declare_family_params(def, self_def)?;
            }
        }
        Ok(())
    }

    /// Checks impl definition `own`'s generics against declaration
    /// `decl`'s (rustc's E0195/E0049 arity, E0053 kinds): the same number
    /// of lifetimes and of type and const parameters, kinds and const
    /// types position by position. Reported at the definition.
    pub(super) fn check_family_signature(&mut self, decl: u32, own: u32) -> TResult<()> {
        let (file, node, _) = self.item_of(own);
        let counts = |cx: &Self, def: u32| {
            cx.out
                .traits
                .families
                .get(&def)
                .map_or((0, 0), |f| (f.regions, f.params))
        };
        let (dr, dp) = counts(self, decl);
        let (ir, ip) = counts(self, own);
        if dr != ir || dp != ip {
            return Err(self.error(file, node, ARITY));
        }
        if dp == 0 {
            return Ok(());
        }
        let skip_d = self.out.traits.families[&decl].parent_params as usize;
        let skip_i = self.out.traits.families[&own].parent_params as usize;
        let d: Vec<ParamDecl> = self.params_of(decl)[skip_d..].to_vec();
        let i: Vec<ParamDecl> = self.params_of(own)[skip_i..].to_vec();
        for (a, b) in d.iter().zip(&i) {
            if a.is_const() != b.is_const() {
                return Err(self.error(file, node, KIND));
            }
        }
        for (a, b) in d.iter().zip(&i) {
            if a.is_const() && a.ty != b.ty {
                return Err(self.error(file, node, CONST_TYPE));
            }
        }
        Ok(())
    }
}

impl Cx<'_> {
    /// The trait declaration that impl definition `own` defines.
    pub(super) fn declaration_of(&self, own: u32) -> Option<u32> {
        let at = *self.out.traits.impl_assoc.get(&own)?;
        let trait_def = self.out.traits.impls[at as usize].tref.def;
        let name = self.k.defs[own as usize].name;
        self.out
            .traits
            .assoc_named
            .get(&(trait_def, name.0))
            .copied()
    }
}

impl Cx<'_> {
    /// Family declaration `decl`'s substitution into impl `at`'s family
    /// definition `own`'s frame: the impl's trait arguments then the
    /// definition's own parameters, and the impl's trait lifetime
    /// arguments then the definition's own lifetimes.
    fn family_instance(&mut self, at: u32, own: u32) -> (Vec<TyId>, Vec<Region>) {
        let tref = self.out.traits.impls[at as usize].tref;
        let mut args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let mut regions = self.instantiate_regions(tref.args, None);
        if let Some(f) = self.out.traits.families.get(&own) {
            let (skip, base, n) = (f.parent_params as usize, f.parent_regions, f.regions);
            args.extend(self.params_of(own)[skip..].iter().map(|p| p.term));
            regions.extend((0..n).map(|j| Region::bound(0, base + j)));
        }
        (args, regions)
    }

    /// `p` under `(args, regions)`.
    fn instantiate_ref(&mut self, p: TraitRef, args: &[TyId], regions: &[Region]) -> TraitRef {
        let targs = self.instantiate_pred(p, args, Some(regions));
        let raws: Vec<u32> = self
            .instantiate_regions(p.args, Some(regions))
            .iter()
            .map(|r| r.raw())
            .collect();
        TraitRef {
            def: p.def,
            args: self.out.types.intern_list(&raws),
            targs: self.out.types.intern_list(&targs),
        }
    }

    /// The built-in capabilities a family parameter declares: Copy
    /// implies Clone, Clone implies Sized.
    fn family_param_bits(&self, term: TyId, pdef: u32) -> u8 {
        let mut bits = self
            .out
            .records
            .param_bounds
            .get(&pdef)
            .copied()
            .unwrap_or(0)
            & (super::adt::COPY | super::adt::CLONE);
        if bits & super::adt::COPY != 0 {
            bits |= super::adt::CLONE;
        }
        if bits & super::adt::CLONE != 0 || self.out.types.is_sized(term) {
            bits |= super::generics::SIZED_BOUND;
        }
        bits
    }

    /// Whether the trait goals `goals` hold under the assumptions `env`
    /// (closed under supertraits and result contracts), their scratch
    /// types rolled back: the message of the failure, if any. With
    /// `regions`, the region relations the proofs need must follow from
    /// owner `regions.0`'s environment and the outlives pairs `regions.1`
    /// (a definition's or declaration's own clauses): a quantified goal's
    /// own region is a placeholder no other region equals.
    fn family_goals_fail(
        &mut self,
        env: Vec<TraitRef>,
        goals: &[TraitRef],
        regions: Option<(u32, &[(RNode, RNode)])>,
        file: u32,
        node: NodeId,
    ) -> TResult<Option<&'static str>> {
        if goals.is_empty() {
            return Ok(None);
        }
        let mark = self.out.types.mark();
        let env = self.close_supers(env);
        let closed = self.close_results(env);
        let saved = std::mem::replace(&mut self.proofs.needs, regions.map(|_| Vec::new()));
        let mut held = Ok(true);
        for g in goals {
            let targs: Vec<TyId> = self.out.types.list(g.targs).to_vec();
            let args: Vec<Region> = self
                .out
                .types
                .list(g.args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            match self.proves(&closed, g.def, &targs, &args, 0, file, node) {
                Ok(true) => {}
                other => {
                    held = other;
                    break;
                }
            }
        }
        let needs = std::mem::replace(&mut self.proofs.needs, saved).unwrap_or_default();
        let failed = match (held, regions) {
            (Err(e), _) => {
                self.out.types.rollback(mark);
                return Err(e);
            }
            (Ok(false), _) => Some(CONTRACT),
            (Ok(true), Some((owner, assumed))) => {
                let pairs: Vec<(RNode, RNode)> = needs.iter().map(|n| (n.long, n.short)).collect();
                (!self.pairs_hold(owner, assumed, &pairs)).then_some(LIFETIME_CONTRACT)
            }
            (Ok(true), None) => None,
        };
        self.out.types.rollback(mark);
        Ok(failed)
    }

    /// Checks impl `at`'s family definition `own` of declaration `decl`
    /// against the declared contract (rustc's `compare_impl_item` and
    /// `check_type_bounds`): the definition states the same parameter
    /// capabilities and where-clauses, neither weaker nor stronger, its
    /// type meets the declaration's result bounds and is well formed
    /// under its own contract.
    pub(super) fn check_family_contract(&mut self, at: u32, decl: u32, own: u32) -> TResult<()> {
        let Some(&defined) = self.out.traits.assoc_ty.get(&own) else {
            return Ok(());
        };
        let self_def = self.out.traits.impls[at as usize].self_def;
        let (file, node, _) = self.item_of(own);
        let (args, regions) = self.family_instance(at, own);
        let empty = Family::default();
        let d = self
            .out
            .traits
            .families
            .get(&decl)
            .cloned()
            .unwrap_or_default();
        let o = self.out.traits.families.get(&own).cloned().unwrap_or(empty);
        // Parameter capabilities, position by position.
        let dp: Vec<ParamDecl> = self
            .params_of(decl)
            .get(d.parent_params as usize..)
            .unwrap_or_default()
            .to_vec();
        let op: Vec<ParamDecl> = self
            .params_of(own)
            .get(o.parent_params as usize..)
            .unwrap_or_default()
            .to_vec();
        for (a, b) in dp.iter().zip(&op) {
            if !a.is_const()
                && self.family_param_bits(a.term, a.def) != self.family_param_bits(b.term, b.def)
            {
                return Err(self.error(file, node, CONTRACT));
            }
        }
        // User-trait where-clauses, both ways.
        let header = self.direct_assumptions(self_def);
        let declared: Vec<TraitRef> = d.trefs(&self.out.traits.preds);
        let declared: Vec<TraitRef> = declared
            .into_iter()
            .map(|p| self.instantiate_ref(p, &args, &regions))
            .collect();
        let written: Vec<TraitRef> = o.trefs(&self.out.traits.preds);
        let sides = self.family_outlives_sides((&d, &o), (&args, &regions));
        let under_own: Vec<TraitRef> = header.iter().chain(&written).copied().collect();
        if let Some(m) = self.family_goals_fail(
            under_own.clone(),
            &declared,
            Some((self_def, &sides.written_assumed)),
            file,
            node,
        )? {
            return Err(self.error(file, node, m));
        }
        let under_decl: Vec<TraitRef> = header.iter().chain(&declared).copied().collect();
        if let Some(m) = self.family_goals_fail(
            under_decl,
            &written,
            Some((self_def, &sides.declared_assumed)),
            file,
            node,
        )? {
            return Err(self.error(file, node, m));
        }
        self.out.records.enter_body(own);
        let mut formed = self.definition_formed(own, defined);
        if !formed && self.out.types.has_projections(defined) {
            for def in [self_def, own] {
                self.assume_sized_wheres(def);
                self.assume_environment(def);
            }
            formed = self.definition_formed(own, defined);
        }
        self.out.records.enter_body(super::NONE);
        if !formed {
            return Err(self.error(file, node, super::assoc::ILL_FORMED));
        }
        // The result bounds, under the definition's contract.
        let bits = self
            .out
            .records
            .assoc_bits
            .get(&decl)
            .copied()
            .unwrap_or(super::generics::SIZED_BOUND);
        if !self.meets_builtin_in(self_def, defined, bits)
            && !self.meets_builtin_in(own, defined, bits)
        {
            return Err(self.error(file, node, CONTRACT));
        }
        let own_projection = self.out.def_ty[decl as usize];
        let results: Vec<TraitRef> = self
            .out
            .traits
            .preds_of(decl)
            .iter()
            .map(|p| p.tref)
            .collect();
        let mut goals = Vec::with_capacity(results.len());
        for mut p in results {
            // A result bound's subject is the definition (its projection
            // under the impl's arguments is never interned).
            let subject = self.out.types.list(p.targs).first() == Some(&own_projection);
            if subject {
                let rest: Vec<TyId> = self.out.types.list(p.targs)[1..].to_vec();
                p.targs = self.out.types.intern_list(&rest);
            }
            let mut r = self.instantiate_ref(p, &args, &regions);
            if subject {
                let mut targs: Vec<TyId> = vec![defined];
                targs.extend_from_slice(self.out.types.list(r.targs));
                r.targs = self.out.types.intern_list(&targs);
            }
            goals.push(r);
        }
        let env = match self.semantics {
            true => under_own.clone(),
            false => Vec::new(),
        };
        if let Some(m) = self.family_goals_fail(under_own, &goals, None, file, node)? {
            return Err(self.error(file, node, m));
        }
        if self.semantics {
            self.definition_equalities(own, &goals, &env);
        }
        self.check_family_regions(self_def, decl, sides, defined, &regions, (file, node))
    }

    /// The semantic view's types of definition `own` meeting its
    /// declaration's equalities `goals` under `env`: each one's projection
    /// of the definition, its value and what they normalize through, listed
    /// before its impl's method contracts (`<P<T> as Iter>::Item` for `type
    /// G<T>: Iter<Item = T>` defined as `P<T>`).
    pub(super) fn definition_equalities(&mut self, own: u32, goals: &[TraitRef], env: &[TraitRef]) {
        let Some(&extent) = self.ready.bound_extents.get(&own) else {
            return;
        };
        for g in goals {
            if !self.out.traits.is_equality(g.def) {
                continue;
            }
            let mut inputs: Vec<TyId> = self.out.types.list(g.targs).to_vec();
            let Some(value) = inputs.pop() else {
                continue;
            };
            let from = self.out.types.len() as TyId;
            let kind = TyKind::Projection {
                def: g.def,
                owner: self.assoc_of_trait(g.def),
                args: g.args,
                targs: self.out.types.intern_list(&inputs),
            };
            let projection = self.out.types.intern(kind);
            self.out.types.list_earlier(extent, projection);
            self.out.types.list_earlier(extent, value);
            self.normalize_keeping(projection, env);
            self.normalize_keeping(value, env);
            let mut given = Vec::new();
            for ty in [projection, value] {
                super::semantic::regions_of(&self.out.types, ty, &mut given);
            }
            for ty in from..self.out.types.len() as TyId {
                // The normalization's own forms name a lifetime the goal
                // does not: an erased one's `'static` or a fresh one.
                let mut named = Vec::new();
                super::semantic::regions_of(&self.out.types, ty, &mut named);
                let own = |r: &Region| r.as_bound().is_none() && !given.contains(r);
                match named.iter().any(own) {
                    true => self.out.types.hide(ty),
                    false => self.out.types.list_earlier(extent, ty),
                }
            }
        }
    }

    /// The declared outlives contract `d` (under the impl's family
    /// instance `(args, regions)`) and the definition's `o`, each as
    /// goals (their components) and as assumptions ([`assumed_pairs`]: a
    /// quantified clause assumes less than it demands).
    fn family_outlives_sides(
        &mut self,
        (d, o): (&Family, &Family),
        (args, regions): (&[TyId], &[Region]),
    ) -> OutlivesSides {
        let map = |r: Region| match r.as_bound() {
            Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        let mut sides = OutlivesSides::default();
        for p in &d.outlives {
            let subject = match p.subject {
                Subject::Region(r) => Subject::Region(map(r)),
                Subject::Type(t) => Subject::Type(self.out.types.subst(
                    t,
                    Subst {
                        regions: Some(regions),
                        types: args,
                    },
                )),
            };
            let bound = map(p.bound);
            goal_pairs(&self.out.types, subject, bound, &mut sides.declared);
            assumed_pairs(&self.out.types, subject, bound, &mut sides.declared_assumed);
        }
        for p in &o.outlives {
            goal_pairs(&self.out.types, p.subject, p.bound, &mut sides.written);
            assumed_pairs(
                &self.out.types,
                p.subject,
                p.bound,
                &mut sides.written_assumed,
            );
        }
        sides
    }

    /// The lifetime half of [`Cx::check_family_contract`]: the declared
    /// outlives contract holds under the definition's and the
    /// definition's under the declared one, and the definition is well
    /// formed and meets the declaration's outlives bounds under its own.
    fn check_family_regions(
        &mut self,
        self_def: u32,
        decl: u32,
        sides: OutlivesSides,
        defined: TyId,
        regions: &[Region],
        (file, node): (u32, NodeId),
    ) -> TResult<()> {
        let map = |r: Region| match r.as_bound() {
            Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
            _ => r,
        };
        let mut needs = sides.declared;
        self.wf_pairs(defined, 0, &mut needs);
        let bounds: Vec<Region> = self
            .out
            .traits
            .assoc_outlives
            .get(&decl)
            .cloned()
            .unwrap_or_default();
        for r in bounds {
            components(
                &self.out.types,
                defined,
                0,
                RNode::Region(map(r)),
                &mut needs,
            );
        }
        if !self.pairs_hold(self_def, &sides.written_assumed, &needs)
            || !self.pairs_hold(self_def, &sides.declared_assumed, &sides.written)
        {
            return Err(self.error(file, node, LIFETIME_CONTRACT));
        }
        Ok(())
    }
}

/// A family definition's and its declaration's outlives clauses as
/// goals and as assumptions ([`Cx::family_outlives_sides`]).
#[derive(Default)]
struct OutlivesSides {
    declared: Vec<(RNode, RNode)>,
    declared_assumed: Vec<(RNode, RNode)>,
    written: Vec<(RNode, RNode)>,
    written_assumed: Vec<(RNode, RNode)>,
}

impl Cx<'_> {
    /// The application of family member `def` (of trait `owner`) whose
    /// trait application is `(args, targs)` (a declaration's identity
    /// carries its formal family arguments, which are dropped) with the
    /// family arguments member segment `segment` writes: its lifetimes,
    /// then its type and const arguments. A non-family member takes
    /// none.
    pub(super) fn family_application(
        &mut self,
        lower: &mut Lower<'_>,
        segment: NodeId,
        (def, owner): (u32, u32),
        args: List,
        mut targs: Vec<T>,
    ) -> TResult<(List, Vec<T>)> {
        let file = lower.file;
        let written: Vec<NodeId> = match self.k.files[file as usize].ast.node(segment).kind {
            Kind::Applied { args, .. } => self.k.files[file as usize]
                .ast
                .list(args)
                .iter()
                .map(|&r| NodeId::from_index(r))
                .collect(),
            _ => Vec::new(),
        };
        let Some((regions, parent)) = self.family_shape(def) else {
            if !written.is_empty() {
                return Err(self.error(file, segment, super::assoc::MEMBER_ARGS));
            }
            return Ok((args, targs));
        };
        // Too many type arguments are reported before an elided lifetime
        // (the reference: `Out<u8>` for `type Out<'a>`).
        let typed = self.positional_args(file, &written).len();
        if typed > self.params_of(def).len().saturating_sub(parent) {
            return Err(self.error(file, segment, super::generics::EXTRA));
        }
        let trait_regions = self.trait_lifetimes(owner) as usize;
        let mut raws: Vec<u32> = self.out.types.list(args).to_vec();
        raws.truncate(trait_regions);
        targs.truncate(parent);
        let own = self.family_lifetimes(lower, segment, regions, written.clone())?;
        raws.extend(own.iter().map(|r| r.raw()));
        let targs = self.type_args_with(
            lower,
            segment,
            &written,
            def,
            super::generics::Omitted::Default,
            &targs,
        )?;
        Ok((self.out.types.intern_list(&raws), targs))
    }
}

impl Cx<'_> {
    /// Associated constraint target `target`'s application `app` of
    /// declaration `decl` with the family arguments it writes (`Out<'a,
    /// U> = X`); a non-family target writes none.
    pub(super) fn constraint_family(
        &mut self,
        lower: &mut Lower<'_>,
        target: NodeId,
        decl: u32,
        app: TraitRef,
    ) -> TResult<TraitRef> {
        let Some((_, segment)) = self.constraint_member(lower.file, target) else {
            return Ok(app);
        };
        let applied = matches!(
            self.k.files[lower.file as usize].ast.node(segment).kind,
            Kind::Applied { .. }
        );
        if !applied && self.family_shape(decl).is_none() {
            return Ok(app);
        }
        let target = segment;
        let targs: Vec<T> = self
            .out
            .types
            .list(app.targs)
            .iter()
            .map(|&t| T::canon(t))
            .collect();
        let (args, targs) =
            self.family_application(lower, target, (decl, app.def), app.args, targs)?;
        let Some(items) = targs
            .iter()
            .map(|t| t.as_canon())
            .collect::<Option<Vec<TyId>>>()
        else {
            return Err(self.error(lower.file, target, super::UNSUPPORTED));
        };
        Ok(TraitRef {
            def: app.def,
            args,
            targs: self.out.types.intern_list(&items),
        })
    }
}

impl Cx<'_> {
    /// The member name and segment of associated constraint target
    /// `target`: `Out`, or a family's `Out<'a, U>` (a one-segment path
    /// whose segment writes arguments).
    pub(super) fn constraint_member(&self, file: u32, target: NodeId) -> Option<(NodeId, NodeId)> {
        let ast = &self.k.files[file as usize].ast;
        let segment = match ast.node(target).kind {
            Kind::Name => return Some((target, target)),
            Kind::Path {
                absolute: false,
                segments,
            } if ast.list(segments).len() == 1 => NodeId::from_index(ast.list(segments)[0]),
            Kind::Applied { .. } => target,
            _ => return None,
        };
        match ast.node(segment).kind {
            Kind::Name => Some((segment, segment)),
            Kind::Applied {
                base, paren: false, ..
            } if matches!(ast.node(base).kind, Kind::Name) => Some((base, segment)),
            _ => None,
        }
    }
}

/// Pushes what outlives predicate `subject: bound` demands: its
/// components.
fn goal_pairs(
    types: &super::ty::Types,
    subject: Subject,
    bound: Region,
    out: &mut Vec<(RNode, RNode)>,
) {
    match subject {
        Subject::Region(r) => out.push((RNode::Region(r), RNode::Region(bound))),
        Subject::Type(t) => components(types, t, 0, RNode::Region(bound), out),
    }
}

/// A selected family definition's lifetimes at a use: the impl's from
/// the goal, the family's own the projection's.
impl super::body::Body<'_, '_> {
    /// The goal's regions for impl `imp`'s lifetimes selected for
    /// projection `p` ([`Typed::header_regions`](super::Typed)). `None`
    /// without impl lifetimes or while the goal is incomplete. A lifetime
    /// the goal does not give (its aggregate typed without region
    /// arguments: `w.ix()` for `let w = W { r: &a }`) is an erased region
    /// the region check makes fresh, not `'static`: a later use's type
    /// arguments keep a `'static` (`take(w.ix())`).
    pub(super) fn goal_regions(&mut self, p: &Projection, imp: u32) -> Option<Vec<Region>> {
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let count = self.cx.impl_lifetime_count(self_def);
        let (own, _) = self.cx.out.types.family_counts(p.def);
        if count == 0 && own == 0 {
            return None;
        }
        let nt = self.trait_part(p);
        let goal: Vec<TyId> = match p.targs[..nt]
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<_>>()
        {
            Some(goal) => goal,
            None => self.open_completion(&p.targs[..nt])?,
        };
        let args: Vec<Region> = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let split = args.len().saturating_sub(own);
        // A family's own lifetimes follow the impl's.
        let mut regions = match count {
            0 => Vec::new(),
            _ => {
                let bound =
                    self.cx
                        .out
                        .header_bound_regions(imp, count, (&args[..split], &goal), false);
                bound
                    .into_iter()
                    .map(|r| r.unwrap_or(Region::AUTOREF))
                    .collect()
            }
        };
        regions.extend_from_slice(&args[split..]);
        Some(regions)
    }

    /// Goal arguments `targs` with their open variables completed in a
    /// probe: numeric ones under their defaults, general ones as `!`
    /// stand-ins. Where the header's lifetimes fall outside the open
    /// variables does not depend on them; one inside a stand-in binds
    /// nothing ([`Cx::header_bound_regions`] skips shapes that differ)
    /// and stays an erased region the region check makes fresh.
    /// (`<Keys<'_, u32, {integer}> as Iterator>::Item` keeps the
    /// borrow's region rather than an erased `'static`: tinyvec's `<&'_
    /// [<A as Array>::Item] as IntoIterator>::IntoIter` while the
    /// element is pending.)
    ///
    /// [`Cx::header_bound_regions`]: super::Cx
    fn open_completion(&mut self, targs: &[T]) -> Option<Vec<TyId>> {
        let mut vars = Vec::new();
        for &t in targs {
            self.unbound_vars(t, &mut vars);
        }
        if vars.is_empty() {
            return None;
        }
        let woken = (self.inf.woken.len(), self.inf.opaque_woken.len());
        self.inf.probe();
        for &v in &vars {
            self.inf.stand_in_var(v, super::ty::NEVER);
        }
        let goal = targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<Vec<TyId>>>();
        self.inf.rollback();
        self.inf.woken.truncate(woken.0);
        self.inf.opaque_woken.truncate(woken.1);
        goal
    }

    /// Identifies the own arguments of pending family application `p`,
    /// its parent known, with those of the rigid application of that
    /// parent it meets (`M::keep(x)` for `x: M::Value<E>` and a formal
    /// `M::Value<?T>`, `rigid-inputs`): whether it did. Another rigid
    /// application never is an application of an assumed parent.
    pub(super) fn rigid_family_inputs(&mut self, p: &Projection) -> TResult<bool> {
        let (_, own) = self.cx.out.types.family_counts(p.def);
        if own == 0 {
            return Ok(false);
        }
        let Some(value) = self.inf.shallow(p.var).as_canon() else {
            return Ok(false);
        };
        let TyKind::Projection { def, targs, .. } = self.cx.out.types.kind(value) else {
            return Ok(false);
        };
        let nt = p.targs.len() - own;
        let mut parent = Vec::with_capacity(nt);
        for &t in &p.targs[..nt] {
            match self.complete(t) {
                Some(t) => parent.push(t),
                None => return Ok(false),
            }
        }
        let items: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
        let types = &self.cx.out.types;
        let same = def == p.def
            && (parent.iter().zip(&items)).all(|(&x, &y)| super::assoc::same_erased(types, x, y));
        if !same {
            return match self.assumed_parent(p.owner, &parent) {
                true => Err(self.equality_mismatch(p)),
                false => Ok(false),
            };
        }
        let open = p.targs[nt..].iter().any(|&t| self.has_vars(t));
        for (&t, &item) in p.targs[nt..].iter().zip(&items[nt..]) {
            if (self.inf)
                .unify(t, T::canon(item), &self.cx.out.types)
                .is_err()
            {
                return Err(self.equality_mismatch(p));
            }
        }
        Ok(open)
    }

    /// Identifies the own arguments of pending family applications `a` and
    /// `b`, whose variables merged, when both are rigid applications of one
    /// assumed parent (rustc relates such aliases by their arguments:
    /// `M::combine(M::generate(Vec::new), ..)` for a formal `M::Value<?T>`
    /// gives `?T` the generated `Vec<_>`).
    pub(super) fn meet_families(&mut self, a: usize, b: usize) -> TResult<()> {
        let of = |at: usize| (self.inf.projections.get(at)).filter(|p| !p.done);
        let (Some(p), Some(q)) = (of(a), of(b)) else {
            return Ok(());
        };
        let (_, own) = self.cx.out.types.family_counts(p.def);
        if own == 0 || p.def != q.def || p.targs.len() != q.targs.len() {
            return Ok(());
        }
        let (p, q) = (p.clone(), q.clone());
        if self.inf.var_root(p.var) != self.inf.var_root(q.var) {
            return Ok(());
        }
        let nt = p.targs.len() - own;
        let mut parent = Vec::with_capacity(nt);
        for (&s, &t) in p.targs[..nt].iter().zip(&q.targs) {
            match (self.complete(s), self.complete(t)) {
                (Some(s), Some(t)) if super::assoc::same_erased(&self.cx.out.types, s, t) => {
                    parent.push(s);
                }
                _ => return Ok(()),
            }
        }
        // (An assumed equality gives different applications one value.)
        if !self.assumed_parent(p.owner, &parent) || self.env().iter().any(|e| e.def == p.def) {
            return Ok(());
        }
        for (&s, &t) in p.targs[nt..].iter().zip(&q.targs[nt..]) {
            if self.inf.unify(s, t, &self.cx.out.types).is_err() {
                return Err(self.equality_mismatch(&q));
            }
        }
        Ok(())
    }

    /// Whether an assumption of trait `owner` meets `parent`: its
    /// associated types stay rigid.
    fn assumed_parent(&mut self, owner: u32, parent: &[TyId]) -> bool {
        let env = self.env();
        let types = &self.cx.out.types;
        env.iter().any(|a| {
            let x = types.list(a.targs);
            a.def == owner
                && x.len() == parent.len()
                && (x.iter().zip(parent)).all(|(&p, &q)| super::assoc::same_erased(types, p, q))
        })
    }

    /// The semantic view's rows of a use's family equality goal `p`
    /// selected through an impl: each body region of its family
    /// arguments equal to itself, in region order
    /// (`gat-values/lifetime-equality`: `get::<S>(&v)` for `T:
    /// F<Out<'a> = &'a u8>` records `1 = 1`;, a value without regions
    /// too).
    pub(super) fn equality_family_rows(&mut self, p: &Projection) {
        if !p.equality
            || p.bound == crate::names::NONE
            || p.use_at != crate::names::NONE
            || self.inf.probing()
        {
            return;
        }
        let (own, _) = self.cx.out.types.family_counts(p.def);
        let given = self.cx.out.types.list(p.args);
        if own == 0 || given.len() < own {
            return;
        }
        let mut regions: Vec<Region> = given[given.len() - own..]
            .iter()
            .map(|&r| Region::from_raw(r))
            .filter(|r| r.as_var().is_some())
            .collect();
        regions.sort_by_key(|r| r.as_var());
        regions.dedup();
        let body = (self.file, self.root.index());
        for r in regions {
            self.push_region(super::RegionRecord::Equal {
                body,
                left: r.raw(),
                right: r.raw(),
            });
        }
    }

    /// The semantic view's definition `template` of projection `p`
    /// through impl `imp`: the impl's lifetimes erased, a family's own
    /// lifetimes the projection's own arguments (`mutation`: `type
    /// Out<'a> = &'a mut u8` at `S::make` is `&'a mut u8`, not `&'static
    /// mut u8`).
    pub(super) fn family_regions(
        &mut self,
        p: &Projection,
        imp: u32,
        template: TyId,
        vars: &[T],
    ) -> TyId {
        let (own, _) = self.cx.out.types.family_counts(p.def);
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        if own == 0 || given.len() < own {
            return self.cx.out.types.erase_regions(template);
        }
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let count = self.cx.impl_lifetime_count(self_def) as usize;
        let mut regions = vec![Region::STATIC; count];
        regions.extend_from_slice(&given[given.len() - own..]);
        // A use's proof over its callee's binder meets the definition
        // under its `quantified-proof` regions first (`lending`: `&'3
        // u8`, then `&'b0 u8` for `<S as L>::Out<'b0>`), the impl's
        // types its goal's (`captured-lending`: `&'3 u8` for `&'a T`).
        let openings = self.proof_openings();
        if !openings.is_empty() && !self.inf.probing() {
            let opened: Vec<Region> = regions
                .iter()
                .map(|&r| openings.iter().find(|o| o.0 == r).map_or(r, |o| o.1))
                .collect();
            let closed: Option<Vec<TyId>> = vars.iter().map(|&v| self.complete(v)).collect();
            if let Some(closed) = closed.filter(|_| opened != regions) {
                self.cx.out.types.subst(
                    template,
                    Subst {
                        regions: Some(&opened),
                        types: &closed,
                    },
                );
            }
        }
        self.cx.out.types.subst(
            template,
            Subst {
                regions: Some(&regions),
                types: &[],
            },
        )
    }
}
