//! Signature normalization as a signature lowers (PA20, semantic view).
//!
//! The reference normalizes each projection node of a function signature
//! as it lowers it, before the types written after it, and a function
//! pointer type's normal form before the pointer itself
//! (`callable-projections/concrete-outlives`). Each signature, and each
//! function pointer type in it, counts fresh regions of its own. Per
//! projection node, in order:
//! - inside a function pointer, the environment shifted under the
//!   pointer's binders (`equal-results-distinct-subjects`: `&^1:0 u8`,
//!   `<U as A<^1:0>>::Out`);
//! - one placeholder per distinct region the node names, and the
//!   environment instantiated with them, each assumption's projection
//!   then its value (`header-projections/captured-result-*`:
//!   `<T as A<'1>>::Out` for `where Self::Out: Need`;
//!   `inherited-lifetime`: `'1`..`'3` for three nodes);
//! - a projection whose `Self` is a projection: that `Self` under the
//!   placeholders, then erased, then (once an assumption decides it) the
//!   goal and its value (`canonical-queries/result-equality`,
//!   `equations/lifetime-result`: `<T as A<'2>>::Out`, `<T as
//!   A<'static>>::Out`, `<<T as A<'2>>::Out as B<'2>>::Out`, `&'2 u8`);
//! - the normal form, a selected impl's value under the counter's next
//!   regions first (`&'2 u8`, then `&'4 u8` for the second node).
//!
//! A free function's bounds lower at its first projection node (the
//! environment's types follow it, `equal-results-distinct-subjects`).

use super::Cx;
use super::elab::Lower;
use super::traits::TraitRef;
use super::ty::{Region, TyId, TyKind};
use crate::syntax::Kind;
use crate::syntax::NodeId;

/// A free function's bound lowering, run at the signature's first
/// projection node or after it ([`Cx::early_fn_bounds`]).
#[derive(Clone)]
pub enum BoundStep {
    /// Its bounds record its predicates (no lifetimes).
    Record,
    /// Its bounds intern their types in this binder order; the
    /// predicates are recorded after every signature.
    Ordered(Vec<(u32, u32)>),
}

/// The environment's types and equalities a projection node's
/// placeholders instantiate: the header's [`super::implied::ProbeEnv`]
/// types, then its equalities, when it holds an equality or a built-in
/// bound on a projection (`open`).
#[derive(Default)]
struct Inst {
    types: Vec<TyId>,
    equalities: Vec<TraitRef>,
    open: bool,
}

/// One signature's probes while it lowers.
pub struct SigProbe {
    def: u32,
    /// The free function's bound lowering still to run.
    pub step: Option<BoundStep>,
    /// The bound lowering's error, reported after the signature.
    pub error: Option<super::TypeError>,
    /// The environment the placeholders instantiate (the elaborated
    /// header) and the one normalization reads, once the first
    /// projection node asks.
    env: Option<(Vec<TraitRef>, Vec<TraitRef>)>,
    /// What a projection node's placeholders instantiate, once the
    /// environment is computed ([`super::implied::ProbeEnv`]).
    inst: Inst,
    /// Fresh regions used per signature level: the item's, then each
    /// enclosing function pointer type's.
    counters: Vec<u32>,
    /// The normal forms of the nodes probed so far.
    normals: crate::names::FxMap<TyId, TyId>,
    /// The environment's direct applications whose result contracts join
    /// the normalization environment once a query names a projection
    /// ([`Cx::close_probe_env`]).
    unclosed: Option<Vec<TraitRef>>,
    /// The innermost projection node of the qualified type lowering with
    /// this probe held ([`Cx::hold_innermost`]), and the nodes probed as
    /// they lowered ([`Cx::probe_innermost`]).
    innermost: Option<NodeId>,
    early: Vec<NodeId>,
    /// A chain level's normal-first form by its lowered projection
    /// (`<T as A<'a>>::Out` for `<<&'b T as P<'a>>::Value as
    /// A<'a>>::Out`), probed in its place.
    firsts: crate::names::FxMap<TyId, TyId>,
    /// The environment's distinct item-level regions in its trait
    /// references' order, once computed ([`env_regions`]).
    env_regions: Option<Vec<Region>>,
    /// A type alias's declaration probe: each projection node counts
    /// fresh regions of its own (PA20 loop 126 `k2`..`k5`: a second
    /// node's placeholders and selection restart at `'1`).
    pub per_node: bool,
}

impl SigProbe {
    /// The normal form of projection node type `t`, once probed.
    pub fn normal_of(&self, t: TyId) -> Option<TyId> {
        self.normals.get(&t).copied()
    }

    /// Records the normal form of wrapper type `t` over probed nodes.
    pub fn set_normal(&mut self, t: TyId, normal: TyId) {
        self.normals.insert(t, normal);
    }

    pub fn new(def: u32, step: Option<BoundStep>) -> Box<SigProbe> {
        Box::new(SigProbe {
            def,
            step,
            error: None,
            env: None,
            inst: Inst::default(),
            counters: vec![0],
            normals: Default::default(),
            unclosed: None,
            innermost: None,
            early: Vec::new(),
            firsts: Default::default(),
            env_regions: None,
            per_node: false,
        })
    }
}

impl Cx<'_> {
    /// The normalization environment probe `p` computed, if any, its
    /// result contracts closed.
    pub(super) fn take_probe_env(&mut self, p: &mut SigProbe) -> Option<Vec<TraitRef>> {
        self.close_probe_env(p);
        p.env.take().map(|(_, norm)| norm)
    }

    /// Adds the result contracts of `p`'s direct applications, and their
    /// results' (PA21 `result-nested-result`: `<<T as Family>::Item as
    /// Second>::Value`'s quantified equality), to its normalization
    /// environment, once: a query whose inputs name no
    /// projection needs none, and the reference interns none for it
    /// (PA20 loop 124 `erased-input-lifetime`: no `<T as A<'^1>>::Out`
    /// before the innermost query's `&'1 T` for `T: A<'a>` with `type
    /// Out: A<'a>`).
    fn close_probe_env(&mut self, p: &mut SigProbe) {
        let Some(direct) = p.unclosed.take() else {
            return;
        };
        let closed = self.close_results_to(direct, 2);
        if let Some((_, norm)) = &mut p.env {
            for r in closed {
                if !norm.contains(&r) {
                    norm.push(r);
                }
            }
        }
    }

    /// Runs function `def`'s bound lowering `step` after its signature
    /// types: the semantic view's header elaboration waits for its
    /// function type (the reference interns `fn()`, then `<T as A>::Out`
    /// and `<<T as A>::Out as C>::Out` for `fn use_it<T: A>()` with
    /// `trait A where Self::Out: C<Out = u8>`, then the item).
    pub(super) fn run_bound_step(&mut self, def: u32, step: BoundStep) -> super::TResult<()> {
        self.bound_step(def, step, true).map(|_| ())
    }

    /// [`Cx::run_bound_step`], returning the applications and equalities
    /// its bounds lowered (a function with lifetimes records them after
    /// every signature); at a projection node (`defer` false) the
    /// header elaboration runs at once.
    fn bound_step(
        &mut self,
        def: u32,
        step: BoundStep,
        defer: bool,
    ) -> super::TResult<Vec<TraitRef>> {
        let (file, _, item) = self.item_of(def);
        let mut lowered = Vec::new();
        match step {
            BoundStep::Ordered(order) => {
                let owner = std::mem::replace(&mut self.out.bound_owner, def);
                let (_, (start, end)) = self.item_bounds(file, &item, &order);
                self.out.bound_owner = owner;
                lowered.extend(
                    self.out.traits.preds[start as usize..end as usize]
                        .iter()
                        .map(|p| p.tref),
                );
                self.drop_preds((start, end));
                if self.semantics {
                    match defer {
                        true => {
                            self.deferred_elaboration.insert(def, order);
                        }
                        false => self.header_elaboration(def, &order),
                    }
                }
            }
            BoundStep::Record => {
                // A member's bounds may name its owner's lifetimes (PA32:
                // `impl<'a> Request<'a> { fn provide<I>(..) where I:
                // Type<'a> }`), as [`Cx::collect_fn_bounds`] lowers them.
                let owner = (self.out.inherent.members.get(&def).copied())
                    .or_else(|| {
                        self.out
                            .traits
                            .impl_member
                            .get(&def)
                            .map(|&at| self.out.traits.impls[at as usize].self_def)
                    })
                    .or_else(|| {
                        self.out
                            .traits
                            .member_of
                            .get(&def)
                            .map(|&t| self.out.traits.decls[t as usize].self_def)
                    });
                let inherited: Vec<(u32, u32)> = owner
                    .and_then(|o| self.impl_frames.get(&o))
                    .map(|f| f.lifetimes.clone())
                    .unwrap_or_default();
                let (done, (start, end)) = self.item_bounds(file, &item, &inherited);
                done?;
                if end > start {
                    self.out.traits.pred_range.insert(def, (start, end));
                }
                self.early_bounds.insert(def, ());
                if self.semantics {
                    match defer {
                        true => {
                            self.deferred_elaboration.insert(def, Vec::new());
                        }
                        false => self.header_elaboration(def, &[]),
                    }
                }
            }
        }
        Ok(lowered)
    }

    /// Enters a function pointer type's own fresh region count.
    pub(super) fn probe_pointer_enter(&mut self, lower: &mut Lower<'_>) {
        if let Some(p) = lower.probe.as_mut() {
            p.counters.push(0);
        }
    }

    /// Leaves a function pointer type: its normal form `fn(params) ->
    /// result` is interned before the pointer when it differs.
    pub(super) fn probe_pointer_leave(
        &mut self,
        lower: &mut Lower<'_>,
        binders: u32,
        params: &[super::infer::T],
        result: super::infer::T,
        (is_unsafe, c_abi): (bool, super::ty::Conv),
    ) {
        let Some(mut p) = lower.probe.take() else {
            return;
        };
        p.counters.pop();
        let parts: Option<Vec<TyId>> = params
            .iter()
            .chain([&result])
            .map(|t| t.as_canon())
            .collect();
        if let Some(parts) = parts
            && parts.iter().any(|&t| self.out.types.has_projections(t))
        {
            let depth = lower.pointer_binders() + 1;
            let normal: Vec<TyId> = parts
                .iter()
                .map(|&t| self.probe_normal(&mut p, t, depth))
                .collect();
            if normal != parts {
                let (result, params) = normal.split_last().expect("the result");
                self.out
                    .types
                    .function_abi(binders, params, *result, is_unsafe, c_abi);
            }
        }
        lower.probe = Some(p);
    }

    /// A signature's tuple type over `items`: its normal form (each item
    /// its probed normal) is interned first when it differs (PA21
    /// `equality-independent-uses`: `(&'x u8, &'y u8)` before `(<T as
    /// A<'x>>::Out, <T as A<'y>>::Out)`; probes `/tmp/l130/C/probes/z1.rs`,
    /// `u1.rs`); an item projection an assumption decides normalizes
    /// here.
    pub(super) fn probe_tuple(&mut self, lower: &mut Lower<'_>, items: &[TyId]) {
        if lower.probe.is_none() || !items.iter().any(|&t| self.out.types.has_projections(t)) {
            return;
        }
        let Some(mut p) = lower.probe.take() else {
            return;
        };
        let depth = lower.pointer_binders();
        let mut normal: Option<Vec<TyId>> = Some(Vec::with_capacity(items.len()));
        for &t in items {
            let n = match (p.normal_of(t), self.out.types.kind(t)) {
                (Some(n), _) => Some(n),
                (None, TyKind::Projection { .. }) => Some(self.probe_normal(&mut p, t, depth)),
                (None, _) => (!self.out.types.has_projections(t)).then_some(t),
            };
            normal = normal.zip(n).map(|(mut v, n)| {
                v.push(n);
                v
            });
        }
        lower.probe = Some(p);
        if let Some(normal) = normal.filter(|n| n.as_slice() != items) {
            self.out.types.tuple(&normal);
        }
    }

    /// The normal form of a part `depth` function binders below the
    /// item, its fresh values already interned by its nodes' probes.
    fn probe_normal(&mut self, p: &mut SigProbe, t: TyId, depth: u32) -> TyId {
        if !self.out.types.has_projections(t) {
            return t;
        }
        if let Some(&n) = p.normals.get(&t) {
            return n;
        }
        self.close_probe_env(p);
        let env = self.probe_norm_env(p, depth);
        let quiet = std::mem::replace(&mut self.out.fresh_quiet, true);
        let signature = std::mem::replace(&mut self.ready.signature, true);
        // An alias's pointer part selects as its nodes do (thirteenth
        // audit `review128/b_m5`: `type P<T> = fn(W<<T as A>::Out>)` keeps
        // `impl<T: Copy> A for T` unselected once its definition is
        // elaborated).
        let unassumed = std::mem::replace(&mut self.out.unassumed, p.per_node);
        let n = self.normalize_keeping(t, &env);
        self.out.unassumed = unassumed;
        self.ready.signature = signature;
        self.out.fresh_quiet = quiet;
        p.normals.insert(t, n);
        n
    }

    /// The normalization environment shifted under `depth` binders.
    fn probe_norm_env(&mut self, p: &SigProbe, depth: u32) -> Vec<TraitRef> {
        let Some((_, norm)) = &p.env else {
            return Vec::new();
        };
        let norm = norm.clone();
        if depth == 0 {
            return norm;
        }
        norm.into_iter().map(|r| self.shift_ref(r, depth)).collect()
    }

    fn shift_ref(&mut self, r: TraitRef, depth: u32) -> TraitRef {
        self.map_ref(r, &Map::Shift(depth), false)
    }

    /// `t` under `map`.
    fn map_ty(&mut self, t: TyId, map: &Map) -> TyId {
        match map {
            Map::Shift(depth) => self.out.types.shift(t, *depth),
            Map::Vars(from, to) => self.out.types.map_vars(t, from, to),
        }
    }

    fn map_region(r: u32, map: &Map) -> u32 {
        let region = Region::from_raw(r);
        match map {
            Map::Shift(depth) => match region.as_bound() {
                Some((d, i)) => Region::bound(d + depth, i).raw(),
                None => r,
            },
            Map::Vars(from, to) => from
                .iter()
                .position(|&f| f == region)
                .map_or(r, |at| to[at].raw()),
        }
    }

    /// Assumption `r` under `map`; with `intern`, an equality interns
    /// its projection before its value (the reference's order).
    fn map_ref(&mut self, r: TraitRef, map: &Map, intern: bool) -> TraitRef {
        let args: Vec<u32> = self
            .out
            .types
            .list(r.args)
            .iter()
            .map(|&x| Self::map_region(x, map))
            .collect();
        let args = self.out.types.intern_list(&args);
        let items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
        let equality = self.out.traits.is_equality(r.def);
        let mut targs: Vec<TyId> = Vec::with_capacity(items.len());
        for (at, t) in items.iter().enumerate() {
            if intern && equality && at + 1 == items.len() {
                let owner = self
                    .out
                    .traits
                    .assoc_of
                    .get(&r.def)
                    .map(|&o| self.out.traits.decls[o as usize].def);
                if let Some(owner) = owner {
                    let list = self.out.types.intern_list(&targs);
                    self.out.types.intern(TyKind::Projection {
                        def: r.def,
                        owner,
                        args,
                        targs: list,
                    });
                }
            }
            targs.push(self.map_ty(*t, map));
        }
        TraitRef {
            def: r.def,
            args,
            targs: self.out.types.intern_list(&targs),
        }
    }

    /// The environment of the probed signature, computed at its first
    /// projection node (a free function's bounds lower then).
    fn probe_env(&mut self, p: &mut SigProbe) {
        if p.env.is_some() {
            return;
        }
        let mut header = Vec::new();
        if let Some(step) = p.step.take() {
            match self.bound_step(p.def, step, false) {
                Ok(lowered) => header = lowered,
                Err(e) => p.error = Some(e),
            }
        }
        // The written bounds first (their equalities), then the
        // elaborated header.
        for r in self.header_env(p.def) {
            if !header.contains(&r) {
                header.push(r);
            }
        }
        // Their applications' own result contracts (alias bounds of the
        // parameters' projections), not those of projected subjects:
        // `where <T as A<'a>>::Out: A<'a, Out = u8>` interns no
        // `<<<T as A<'a>>::Out as A<'a>>::Out as A<'a>>::Out`
        // (`canonical-queries/caller-equality`).
        let direct: Vec<TraitRef> = header
            .iter()
            .copied()
            .filter(|r| {
                let subject = self.out.types.list(r.targs).first().copied();
                !subject
                    .is_some_and(|s| matches!(self.out.types.kind(s), TyKind::Projection { .. }))
            })
            .collect();
        let mut norm = self.assumptions(p.def);
        for &r in &header {
            if !norm.contains(&r) {
                norm.push(r);
            }
        }
        p.unclosed = Some(direct);
        // Its concrete assumptions' traits are ready first, as the whole
        // signature's normalization readies them.
        let concrete: Vec<u32> = norm
            .iter()
            .filter(|r| self.out.traits.of_def.contains_key(&r.def))
            .filter(|r| {
                !self
                    .out
                    .types
                    .list(r.targs)
                    .iter()
                    .any(|&t| self.out.types.has_params(t))
            })
            .map(|r| r.def)
            .collect();
        let signature = std::mem::replace(&mut self.ready.signature, true);
        for d in concrete {
            let _ = self.ready_trait(d);
        }
        self.ready.signature = signature;
        let mut inst = Inst::default();
        for probe in self.header_probes(p.def) {
            inst.types.extend_from_slice(&probe.types);
            inst.open |= probe.open;
        }
        inst.equalities = header
            .iter()
            .copied()
            .filter(|r| self.out.traits.is_equality(r.def))
            .collect();
        inst.open |= !inst.equalities.is_empty();
        p.inst = inst;
        p.env = Some((header, norm));
        // The body's aliases of family equality lifetimes come first.
        if let Some(&n) = self.family_aliases.get(&p.def) {
            p.counters[0] += n;
        }
    }

    /// Instantiates `p`'s environment ([`Inst`]) under `map`, unless the
    /// node's projection `ty` over a non-projection `Self` is one an
    /// assumed equality decides (`T::Out` with `T: A<'a, Out = u8>` or
    /// `where T: A<'a, Out = u8>` instantiates nothing, `loop103/w1`,
    /// `w10`; `<<T as A<'a>>::Out as A<'a>>::Out` under `where <T as
    /// A<'a>>::Out: A<'a, Out = u8>` does, `canonical-queries/
    /// caller-equality`), at the item's level (`depth` 0): inside a
    /// function pointer it is instantiated (`callable-projections/
    /// equal-results-distinct-subjects`).
    fn instantiate_env(
        &mut self,
        p: &SigProbe,
        header: &[TraitRef],
        (ty, depth): (TyId, u32),
        map: &Map,
    ) {
        if !p.inst.open {
            return;
        }
        if depth == 0
            && let TyKind::Projection { def, targs, .. } = self.out.types.kind(ty)
            && !self
                .out
                .types
                .list(targs)
                .first()
                .is_some_and(|&s| matches!(self.out.types.kind(s), TyKind::Projection { .. }))
            && self.assumed_equality(header, def, targs)
        {
            if let Map::Vars(from, to) = map {
                self.quantified_env_instance(header, (def, targs), (from, to));
                // An equality whose family arguments the body aliases is
                // instantiated under the node's placeholders, projection
                // then value (PA21 `gat-values/lifetime-equality`: `<T as
                // F>::Out<'2>`, `&'2 u8` after the aliased `'1` pair;
                // probes `/tmp/l131/C/p/d*.rs`).
                if self.family_aliases.contains_key(&p.def) {
                    for r in &p.inst.equalities {
                        if r.def == def
                            && !super::quantified::ref_has_local(&self.out.types, r)
                            && self.family_regions_bound(r)
                        {
                            self.map_ref(*r, map, true);
                        }
                    }
                }
            }
            return;
        }
        for &t in &p.inst.types {
            self.map_ty(t, map);
        }
        for r in &p.inst.equalities {
            self.map_ref(*r, map, true);
        }
    }

    /// The quantified equalities of `env` deciding projection `def` over
    /// `targs`, under the node's placeholders `from` to `to` with their
    /// own lifetimes canonical: projection, then value, and its quantifier
    /// instance row (PA21
    /// `equality-captured-result`: `(&'^0 u8, &'2 u8)` for `for<'a> T:
    /// A<'a, Out = (&'a u8, &'x u8)>` before the normalization's fresh
    /// instance).
    fn quantified_env_instance(
        &mut self,
        env: &[TraitRef],
        (def, targs): (u32, super::ty::List),
        (from, to): (&[Region], &[Region]),
    ) {
        let n = self.out.types.list(targs).len();
        let deciding: Vec<TraitRef> = env
            .iter()
            .filter(|a| a.def == def && super::quantified::ref_has_local(&self.out.types, a))
            .copied()
            .collect();
        for a in &deciding {
            let (x, y) = (self.out.types.list(a.targs), self.out.types.list(targs));
            if x.len() != n + 1
                || !x
                    .iter()
                    .zip(y)
                    .all(|(&p, &q)| super::assoc::same_erased(&self.out.types, p, q))
            {
                continue;
            }
            let Some(&decl) = self.out.traits.assoc_of.get(&def) else {
                continue;
            };
            let owner = self.out.traits.decls[decl as usize].def;
            let canon = |r: Region, depth: u32| match (
                super::quantified::local_slot(r, depth),
                r.as_bound(),
            ) {
                (Some(i), _) => Region::bound(depth, i),
                (None, Some((d, j))) if d == depth => from
                    .iter()
                    .position(|&f| f == Region::bound(0, j))
                    .map_or(r, |k| to[k]),
                _ => r,
            };
            let items: Vec<TyId> = self.out.types.list(a.targs).to_vec();
            let mut memo = crate::names::FxMap::default();
            let mut mapped: Vec<TyId> = Vec::with_capacity(items.len());
            for &t in &items[..n] {
                mapped.push(super::declproof::map_outer::<true, true>(
                    &mut self.out.types,
                    t,
                    0,
                    &canon,
                    &mut memo,
                ));
            }
            let args: Vec<u32> = self
                .out
                .types
                .list(a.args)
                .iter()
                .map(|&r| canon(Region::from_raw(r), 0).raw())
                .collect();
            let (args, list) = (
                self.out.types.intern_list(&args),
                self.out.types.intern_list(&mapped),
            );
            let subject = self.out.types.intern(TyKind::Projection {
                def,
                owner,
                args,
                targs: list,
            });
            let value = super::declproof::map_outer::<true, true>(
                &mut self.out.types,
                items[n],
                0,
                &canon,
                &mut memo,
            );
            let count = self
                .out
                .traits
                .quantified_refs
                .get(a)
                .copied()
                .unwrap_or_else(|| super::quantified::local_count(&self.out.types, a));
            self.out.quantified_instances.push((
                count,
                subject,
                super::semantic::Bound::Equal(value),
            ));
        }
    }

    /// A projection node `ty` whose `Self` is a projection naming
    /// regions, decided by a quantified item-bound equality of `env`
    /// (not a written one of `header`): before it normalizes, that `Self`
    /// under the node's placeholders `from` to `to`, then erased, then
    /// the assumption's instance rows with its own lifetimes canonical,
    /// the trait bound's, then the equality's projection and value
    /// ([`Cx::quantified_env_instance`]). Whether it applied (PA21
    /// `result-captured-owner`: `<<T as Family<'x>>::Item as A<'y>>::Out`
    /// with `type Item: for<'a> A<'a, Out = (&'a u8, &'x u8)>` interns
    /// `<T as Family<'2>>::Item`, `<T as Family<'static>>::Item`, then
    /// `<<T as Family<'2>>::Item as A<'^0>>::Out` and `(&'^0 u8, &'2
    /// u8)`, and no goal under the placeholders).
    fn quantified_self_instance(
        &mut self,
        env: &[TraitRef],
        header: &[TraitRef],
        ty: TyId,
        (from, to): (&[Region], &[Region]),
    ) -> bool {
        let types = &self.out.types;
        let TyKind::Projection {
            def, owner, targs, ..
        } = types.kind(ty)
        else {
            return false;
        };
        let Some(&s) = types.list(targs).first() else {
            return false;
        };
        if !matches!(types.kind(s), TyKind::Projection { .. })
            || !types.has_regions(s)
            || self.assumed_equality(header, def, targs)
        {
            return false;
        }
        let n = types.list(targs).len();
        let deciding = |a: &TraitRef| {
            let x = types.list(a.targs);
            a.def == def
                && super::quantified::ref_has_local(types, a)
                && x.len() == n + 1
                && x.iter()
                    .zip(types.list(targs))
                    .all(|(&p, &q)| super::assoc::same_erased(types, p, q))
        };
        if !env.iter().any(deciding) {
            return false;
        }
        let bounds: Vec<TraitRef> = env
            .iter()
            .filter(|a| {
                a.def == owner
                    && super::quantified::ref_has_local(types, a)
                    && types
                        .list(a.targs)
                        .first()
                        .is_some_and(|&x| super::assoc::same_erased(types, x, s))
            })
            .copied()
            .collect();
        let placed = self.out.types.map_vars(s, from, to);
        self.out.types.static_regions(placed);
        for a in bounds {
            let count = self
                .out
                .traits
                .quantified_refs
                .get(&a)
                .copied()
                .unwrap_or_else(|| super::quantified::local_count(&self.out.types, &a));
            let mut items: Vec<TyId> = self.out.types.list(a.targs).to_vec();
            items[0] = placed;
            let r = TraitRef {
                targs: self.out.types.intern_list(&items),
                ..a
            };
            self.out
                .quantified_instances
                .push((count, placed, super::semantic::Bound::Trait(r)));
        }
        self.quantified_env_instance(env, (def, targs), (from, to));
        true
    }

    /// Whether equality `r`'s family arguments name a bound region.
    fn family_regions_bound(&self, r: &TraitRef) -> bool {
        let types = &self.out.types;
        let (ra, _) = types.family_split(r.def, r.args, super::ty::List::EMPTY);
        types.list(r.args)[ra..]
            .iter()
            .any(|&x| Region::from_raw(x).as_bound().is_some())
    }

    /// Whether `env` assumes an equality for projection `def` over
    /// `targs` (a written where-clause decides it, not an item bound:
    /// `canonical-queries/caller-equality` interns no erased `Self`).
    fn assumed_equality(&self, env: &[TraitRef], def: u32, targs: super::ty::List) -> bool {
        let y = self.out.types.list(targs);
        env.iter().filter(|a| a.def == def).any(|a| {
            let x = self.out.types.list(a.targs);
            x.len() == y.len() + 1
                && x.iter()
                    .zip(y)
                    .all(|(&p, &q)| super::assoc::same_erased(&self.out.types, p, q))
        })
    }

    /// Probes the `Self` nodes of qualified type `node`, innermost first,
    /// after the qualified type lowered (`canonical-queries/
    /// caller-equality`: the inner `<T as A<'a>>::Out`'s placeholders
    /// follow the outer projection).
    pub(super) fn probe_qualified_selfs(&mut self, lower: &mut Lower<'_>, node: NodeId) {
        let file = lower.file;
        let mut chain: Vec<NodeId> = Vec::new();
        let mut at = node;
        loop {
            let ast = &self.k.files[file as usize].ast;
            let Kind::Qualified { ty, .. } = ast.node(at).kind else {
                break;
            };
            let mut inner = ty;
            while let Kind::Group(g) = ast.node(inner).kind {
                inner = g;
            }
            chain.push(inner);
            at = inner;
        }
        for &n in chain.iter().rev() {
            if lower.probe.as_ref().is_some_and(|p| p.early.contains(&n)) {
                continue;
            }
            let found = lower
                .nodes
                .iter()
                .rev()
                .find(|(m, _)| *m == n.index())
                .map(|&(_, t)| t);
            if let Some(t) = found.and_then(|t| t.as_canon())
                && matches!(self.out.types.kind(t), TyKind::Projection { .. })
            {
                self.probe_projection(lower, n, t);
            }
        }
    }

    /// Records the innermost projection node of qualified type `node`
    /// (a chain of qualified `Self`s) while its probe is held.
    pub(super) fn hold_innermost(&mut self, lower: &mut Lower<'_>, node: NodeId) {
        let ast = &self.k.files[lower.file as usize].ast;
        let mut at = node;
        while let Kind::Qualified { ty, .. } = ast.node(at).kind {
            let mut inner = ty;
            while let Kind::Group(g) = ast.node(inner).kind {
                inner = g;
            }
            if !matches!(ast.node(inner).kind, Kind::Qualified { .. }) {
                break;
            }
            at = inner;
        }
        if let Some(p) = lower.held.as_mut() {
            p.innermost = (at != node).then_some(at);
        }
    }

    /// Probes a qualified chain's innermost projection `ty` (over a
    /// non-projection `Self`, naming regions, at the item's level) as it
    /// lowers, when the environment holds no equality or built-in bound
    /// on a projection: its query precedes the next level's lowering
    /// (PA20 loop 124 `erased-input-lifetime`: `&'1 T`, `&'static T`,
    /// `&'4 T` before `<T as A<'^1>>::Out`; `h1`). An open environment
    /// probes after the chain (`canonical-queries/caller-equality`,
    /// `g1`).
    pub(super) fn probe_innermost(&mut self, lower: &mut Lower<'_>, node: NodeId, ty: TyId) {
        if lower
            .held
            .as_ref()
            .is_none_or(|p| p.innermost != Some(node))
            || lower.pointer_binders() > 0
        {
            return;
        }
        let TyKind::Projection { targs, .. } = self.out.types.kind(ty) else {
            return;
        };
        if self
            .out
            .types
            .list(targs)
            .first()
            .is_none_or(|&s| matches!(self.out.types.kind(s), TyKind::Projection { .. }))
        {
            return;
        }
        let mut regions: Vec<Region> = Vec::new();
        node_regions(&self.out.types, ty, &mut regions);
        if !regions.iter().any(|r| r.as_bound().is_some()) {
            return;
        }
        let mut p = lower.held.take().expect("a held probe");
        self.probe_env(&mut p);
        if p.inst.open {
            lower.held = Some(p);
            return;
        }
        lower.probe = Some(p);
        self.probe_projection(lower, node, ty);
        let mut p = lower.probe.take().expect("the probe");
        p.early.push(node);
        lower.held = Some(p);
    }

    /// A chain level `<Self as Trait<..>>::Item` over `targs` (`Self`
    /// first) whose `Self` probed to another normal form interns its
    /// normal-first form first (`<T as A<'^1>>::Out` before `<<&'^0 T
    /// as P<'^1>>::Value as A<'^1>>::Out`, PA20 loop 124); the level is
    /// then probed as that form.
    pub(super) fn probe_normal_first(
        &mut self,
        lower: &mut Lower<'_>,
        (def, owner, args): (u32, u32, super::ty::List),
        targs: &[TyId],
    ) {
        let Some(p) = lower.held.as_mut() else {
            return;
        };
        let Some(&first) = targs.first() else {
            return;
        };
        let Some(&normal) = p.firsts.get(&first).or_else(|| p.normals.get(&first)) else {
            return;
        };
        if normal == first {
            return;
        }
        let mut items = targs.to_vec();
        items[0] = normal;
        let list = self.out.types.intern_list(&items);
        let n = self.out.types.intern(TyKind::Projection {
            def,
            owner,
            args,
            targs: list,
        });
        let lowered = self.out.types.intern_list(targs);
        let lowered = self.out.types.intern(TyKind::Projection {
            def,
            owner,
            args,
            targs: lowered,
        });
        p.firsts.insert(lowered, n);
    }

    /// Probes projection node `node` of type `ty` (see the module
    /// documentation).
    pub(super) fn probe_projection(&mut self, lower: &mut Lower<'_>, node: NodeId, ty: TyId) {
        let _ = node;
        let Some(mut p) = lower.probe.take() else {
            return;
        };
        let lowered = ty;
        let ty = p.firsts.get(&ty).copied().unwrap_or(ty);
        let depth = lower.pointer_binders();
        if p.per_node {
            *p.counters.last_mut().expect("a signature level") = 0;
        }
        // One placeholder per distinct region of the node, in its trait
        // reference's order: `Self`'s, the trait's lifetime arguments,
        // then its other type arguments' (`<&'b T as P<'a, &'c u8>>`
        // opens `'b`, `'a`, `'c`; PA20 loop 124 `v1`, `v2`).
        let mut regions: Vec<Region> = Vec::new();
        node_regions(&self.out.types, ty, &mut regions);
        let mut from: Vec<Region> = Vec::new();
        // A concrete projection an impl decides at an item lifetime, not a
        // family's nor inside a function pointer, takes its value
        // without a probe (`fn f<'a>(i: <R<'a> as A>::I)`, an impl's
        // `Self::I`; `<u8 as A<'static>>::Out` opens the impl's own
        // region, `inspection/pending`; `listing-rows/signature.txt`).
        let direct = depth == 0
            && !p.per_node
            && regions.iter().any(|r| r.as_bound().is_some())
            && !self.out.types.has_params(ty)
            && !self.is_family_projection(ty);
        for r in regions {
            if !direct && r.as_bound().is_some() && !from.contains(&r) {
                from.push(r);
            }
        }
        // A free function's node without regions at the item's level
        // asks for no environment (`equations/member-formed`: the bounds'
        // types follow the signature's); its normal form waits for it.
        // A concrete one normalizes without it (`inspection/pending`:
        // `&'1 u8` before `&'static u8`).
        let open = from.is_empty() && depth == 0 && p.env.is_none() && p.step.is_some();
        if open && self.out.types.has_params(ty) {
            lower.probe = Some(p);
            return;
        }
        if !open {
            self.probe_env(&mut p);
        }
        let header = p.env.as_ref().map(|e| e.0.clone()).unwrap_or_default();
        // At the item's level the environment's regions (its trait and
        // equality assumptions', not its outlives predicates) follow the
        // node's (PA20 loop 124: `fn f<'a, 'b, T: C<'a, 'b>>(_:
        // <u8 as A<'a>>::Out)` selects at `'3`; `e2`..`e13`, `k10`).
        // The list is the probe's, computed once: per node it was
        // nodes × assumptions (twelfth audit, `review125/scale_envregions`).
        if depth == 0 && p.env.is_some() {
            let own = from.len();
            for &r in env_regions(&self.out.types, &mut p) {
                if !from[..own].contains(&r) {
                    from.push(r);
                }
            }
        }
        // The environment under the pointer's binders.
        if depth > 0 {
            self.instantiate_env(&p, &header, (ty, depth), &Map::Shift(depth));
        }
        let counter = p.counters.last_mut().expect("a signature level");
        let unopened = *counter;
        let to: Vec<Region> = (0..from.len() as u32)
            .map(|i| Region::var(*counter + 1 + i))
            .collect();
        *counter += from.len() as u32;
        // The item's regions (seen `depth` binders down) map to theirs.
        let mut item = (Vec::new(), Vec::new());
        for (f, t) in from.iter().zip(&to) {
            if let Some((d, i)) = f.as_bound()
                && d == depth
            {
                item.0.push(Region::bound(0, i));
                item.1.push(*t);
            }
        }
        if !item.0.is_empty() {
            self.instantiate_env(&p, &header, (ty, depth), &Map::Vars(item.0, item.1));
        }
        // A projection over a non-projection `Self`: its query inputs
        // (`Self`, then the trait's type arguments) under the
        // placeholders, before normalization erases them (`&'1 T`,
        // `&'static T`, then the impl's `&'4 T` for `<&'b T as
        // P<'a>>::Value`, PA20 loop 124 `erased-input-lifetime`).
        if !from.is_empty()
            && let TyKind::Projection { targs, .. } = self.out.types.kind(ty)
            && self
                .out
                .types
                .list(targs)
                .first()
                .is_some_and(|&s| !matches!(self.out.types.kind(s), TyKind::Projection { .. }))
        {
            let inputs: Vec<TyId> = self.out.types.list(targs).to_vec();
            // An alias's input naming a projection is no query input: the
            // goal selects nothing ([`Typed::select_projection`]).
            for t in inputs {
                if self.out.types.has_regions(t)
                    && !(p.per_node && self.out.types.has_projections(t))
                {
                    self.out.types.map_free(t, &from, &to);
                }
            }
        }
        if let TyKind::Projection { targs, .. } = self.out.types.kind(ty)
            && self
                .out
                .types
                .list(targs)
                .iter()
                .any(|&t| self.out.types.has_projections(t))
        {
            self.close_probe_env(&mut p);
        }
        let env = self.probe_norm_env(&p, depth);
        let quantified = self.quantified_self_instance(&env, &header, ty, (&from, &to));
        let start = *p.counters.last().expect("a signature level");
        let base = self.out.fresh_base.replace(start);
        let family = std::mem::replace(
            &mut self.out.fresh_family,
            from.iter().copied().zip(to.iter().copied()).collect(),
        );
        let quiet = self.out.fresh_quiet;
        self.out.fresh_quiet |= direct;
        let signature = std::mem::replace(&mut self.ready.signature, true);
        let candidates = std::mem::replace(&mut self.out.open_candidates, true);
        let unassumed = std::mem::replace(&mut self.out.unassumed, p.per_node);
        let normal = match p.per_node {
            true => self.alias_normal(ty, &env, start),
            false => self.normalize_keeping(ty, &env),
        };
        self.out.unassumed = unassumed;
        self.out.fresh_quiet = quiet;
        self.out.open_candidates = candidates;
        self.ready.signature = signature;
        self.out.fresh_family = family;
        if let Some(used) = std::mem::replace(&mut self.out.fresh_base, base) {
            *p.counters.last_mut().expect("a signature level") = used;
        }
        // A rigid projection over a projection `Self` opens nothing
        // without an open environment (PA20 loop 124 `c2`, `c3`, `u3`:
        // `<<T as A<'a>>::Out as A<'a>>::Out` after `<T as A<'a>>::Out`).
        if normal == ty
            && !p.inst.open
            && let TyKind::Projection { targs, .. } = self.out.types.kind(ty)
            && self
                .out
                .types
                .list(targs)
                .first()
                .is_some_and(|&s| matches!(self.out.types.kind(s), TyKind::Projection { .. }))
        {
            *p.counters.last_mut().expect("a signature level") = unopened;
        }
        // A projection whose `Self` is a projection, decided by an
        // assumption (an item bound's equality): that `Self` under the
        // placeholders, then erased, then the goal and its value.
        if normal != ty
            && !quantified
            && let TyKind::Projection { def, targs, .. } = self.out.types.kind(ty)
            && let Some(&s) = self.out.types.list(targs).first()
            && matches!(self.out.types.kind(s), TyKind::Projection { .. })
            && self.out.types.has_regions(s)
            && !self.assumed_equality(&header, def, targs)
        {
            let s = self.out.types.map_vars(s, &from, &to);
            self.out.types.static_regions(s);
            self.out.types.map_vars(ty, &from, &to);
            self.out.types.map_vars(normal, &from, &to);
        }
        if normal != ty && !p.per_node {
            self.probe_value(&mut p, normal);
        }
        p.normals.insert(ty, normal);
        p.normals.insert(lowered, normal);
        lower.probe = Some(p);
    }

    /// A selection's projection value `normal` over a non-projection
    /// `Self` is a query of its own: its regions open under the next
    /// placeholders, then erase (PA21 `forwarding/method-nested`: `<&F
    /// as Lending>::Ref<'a, for<'b> fn(&'b u8, &'a u8)>` normalizes to
    /// `<F as Lending>::Ref<'a, ..>`, which interns `fn(&'b u8, &'4
    /// u8)`; probes /tmp/l132/B/p/w1.rs, w3.rs).
    fn probe_value(&mut self, p: &mut SigProbe, normal: TyId) {
        let TyKind::Projection { targs, .. } = self.out.types.kind(normal) else {
            return;
        };
        let inputs: Vec<TyId> = self.out.types.list(targs).to_vec();
        if inputs
            .first()
            .is_none_or(|&s| matches!(self.out.types.kind(s), TyKind::Projection { .. }))
        {
            return;
        }
        let mut regions: Vec<Region> = Vec::new();
        node_regions(&self.out.types, normal, &mut regions);
        let mut from: Vec<Region> = Vec::new();
        for r in regions {
            if r.as_bound().is_some() && !from.contains(&r) {
                from.push(r);
            }
        }
        if from.is_empty() {
            return;
        }
        let counter = p.counters.last_mut().expect("a signature level");
        let to: Vec<Region> = (0..from.len() as u32)
            .map(|i| Region::var(*counter + 1 + i))
            .collect();
        *counter += from.len() as u32;
        for t in inputs {
            if self.out.types.has_regions(t) && !self.out.types.has_projections(t) {
                self.out.types.map_free(t, &from, &to);
                self.out.types.erase_regions(t);
            }
        }
    }
}

impl Cx<'_> {
    /// A type alias's projection node `ty` normalized under `env`, its
    /// selections' fresh regions from `start`: its traits' impls are
    /// ready with their definitions deferred ([`Readiness::lazy_probe`]),
    /// and the definitions its selections take elaborate before it
    /// normalizes again (PA20 loop 126 `l2`: `<W<(u8, T)> as A>::Out`
    /// interns a later `impl<X> A for W<(u8, X)>`'s `fn(X)`, then
    /// `fn(T)`; a later `impl A for W<u16>`'s `fn(u16)` keeps its
    /// place).
    ///
    /// [`Readiness::lazy_probe`]: super::readiness::Readiness::lazy_probe
    fn alias_normal(&mut self, ty: TyId, env: &[TraitRef], start: u32) -> TyId {
        let lazy = std::mem::replace(&mut self.ready.lazy_probe, true);
        let outer = self.out.wanted.replace(Vec::new());
        let outer_traits = self.out.wanted_traits.replace(Vec::new());
        let mut normal = self.normalize_keeping(ty, env);
        // Each round elaborates at least one definition or readies one
        // where-clause trait (a bounded walk).
        loop {
            let wanted = self
                .out
                .wanted
                .as_mut()
                .map(std::mem::take)
                .unwrap_or_default();
            let traits = self
                .out
                .wanted_traits
                .as_mut()
                .map(std::mem::take)
                .unwrap_or_default();
            let mut elaborated = false;
            for t in traits {
                if !self.ready.trait_ready(t) {
                    self.ready.lazy_definitions = true;
                    let _ = self.ready_trait_for(t, None);
                    self.ready.lazy_definitions = false;
                    elaborated |= self.ready.trait_ready(t);
                }
            }
            for (imp, own) in wanted {
                if self.ready.definitions_open.contains_key(&own)
                    || self.out.def_ty[own as usize] != crate::names::NONE
                {
                    continue;
                }
                if self.impl_assoc_def(own).is_ok() && self.finish_lazy_impl(imp).is_ok() {
                    elaborated = true;
                }
            }
            if !elaborated {
                break;
            }
            self.out.fresh_base = Some(start);
            normal = self.normalize_keeping(ty, env);
        }
        self.out.wanted = outer;
        self.out.wanted_traits = outer_traits;
        self.ready.lazy_probe = lazy;
        normal
    }
}

/// The regions of projection node `ty` in its trait reference's order
/// (`Self`'s, the lifetime arguments, the other type arguments'); another
/// type's in [`super::semantic::regions_of`]'s.
fn node_regions(types: &super::ty::Types, ty: TyId, out: &mut Vec<Region>) {
    let TyKind::Projection { args, targs, .. } = types.kind(ty) else {
        return super::semantic::regions_of(types, ty, out);
    };
    // A function pointer argument's own regions are no node regions
    // (PA21 `forwarding/method-nested`: `for<'b> fn(&'b u8, &'a u8)`
    // names `'a` only).
    let items = types.list(targs);
    if let Some(&first) = items.first() {
        free_regions_of(types, first, out);
    }
    out.extend(types.list(args).iter().map(|&r| Region::from_raw(r)));
    for &t in items.iter().skip(1) {
        free_regions_of(types, t, out);
    }
}

/// Probe `p`'s environment's distinct item-level (depth 0) regions in
/// its trait references' order ([`tref_regions`]), computed once.
fn env_regions<'p>(types: &super::ty::Types, p: &'p mut SigProbe) -> &'p [Region] {
    if p.env_regions.is_none() {
        let mut all: Vec<Region> = Vec::new();
        let mut regions: Vec<Region> = Vec::new();
        for r in p.env.as_ref().map_or(&[][..], |e| &e.0[..]) {
            regions.clear();
            tref_regions(types, r, &mut regions);
            for &r in &regions {
                if r.as_bound().is_some_and(|(d, _)| d == 0) && !all.contains(&r) {
                    all.push(r);
                }
            }
        }
        p.env_regions = Some(all);
    }
    p.env_regions.as_deref().unwrap_or_default()
}

/// The regions of assumption `r` in its trait reference's order.
fn tref_regions(types: &super::ty::Types, r: &TraitRef, out: &mut Vec<Region>) {
    let items = types.list(r.targs);
    if let Some(&first) = items.first() {
        super::semantic::regions_of(types, first, out);
    }
    out.extend(types.list(r.args).iter().map(|&x| Region::from_raw(x)));
    for &t in items.iter().skip(1) {
        super::semantic::regions_of(types, t, out);
    }
}

/// How a probe maps an assumption: shifted under function pointer
/// binders, or regions replaced.
enum Map {
    Shift(u32),
    Vars(Vec<Region>, Vec<Region>),
}

/// [`super::semantic::regions_of`] without the regions a function binder inside `ty`
/// binds, an outer one as `ty`'s level sees it.
pub(super) fn free_regions_of(types: &super::ty::Types, ty: TyId, out: &mut Vec<Region>) {
    let mut stack = vec![(ty, 0u32)];
    let mut push = |r: Region, depth: u32| match r.as_bound() {
        Some((d, i)) if d >= depth => out.push(Region::bound(d - depth, i)),
        Some(_) => {}
        None => out.push(r),
    };
    while let Some((t, depth)) = stack.pop() {
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                push(region, depth);
                stack.push((referent, depth));
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. } => {
                for &raw in types.list(args) {
                    push(Region::from_raw(raw), depth);
                }
                stack.extend(types.list(targs).iter().rev().map(|&x| (x, depth)));
            }
            TyKind::Pointer { pointee: e, .. } | TyKind::Slice(e) => stack.push((e, depth)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push((elem, depth)),
            TyKind::Tuple(items) => {
                stack.extend(types.list(items).iter().rev().map(|&x| (x, depth)))
            }
            TyKind::Function { params, result, .. } => {
                stack.push((result, depth + 1));
                stack.extend(types.list(params).iter().rev().map(|&x| (x, depth + 1)));
            }
            _ => {}
        }
    }
}
