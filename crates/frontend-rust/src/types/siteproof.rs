//! Proofs at a projection's normalization site (PA21): a projection a
//! path's instantiation brings is normalized in the semantic view under
//! a quantified proof at the path when its selected impl has lifetimes,
//! its header's where-clauses and goal regions recorded as the reference
//! prints them (split from `assoc.rs`, the normalization owner).

use super::assoc::template_pairs;
use super::body::Body;
use super::infer::{Projection, T, View};
use super::semantic::alias;
use super::traits::TraitRef;
use super::ty::{Region, Subst, TyId, TyKind};
use crate::names::{FxMap, NONE, node_key};
use crate::syntax::{Kind, NodeId};

/// The call-site proofs of a projection a reference argument decided
/// (PA26 loop 157, [`Body::quantified_proof`]).
#[derive(Default)]
pub(super) struct CallSite {
    /// The call whose argument is being checked and its callee's path
    /// ([`Body::call`]).
    pub arg_call: Option<(NodeId, u32)>,
    /// The calls whose callee still had inference variables before their
    /// arguments ([`Body::reborrow_now`]).
    pub open_calls: FxMap<u32, ()>,
    /// The open calls whose signature chose their type arguments
    /// ([`Body::open_call_item`]), with their callee's item, interned
    /// once the body is typed.
    pub chosen_calls: FxMap<u32, ()>,
    pub chosen_items: Vec<T>,
    /// Set while a reference argument's reborrow (or a borrowed
    /// receiver's call) normalizes the projections it decided: the call
    /// a quantified proof at the path proves its projection again at.
    pub proof: Option<(NodeId, u32)>,
    /// Set while a reified path's projections are proved: the proof is
    /// quantified again at the path ([`Body::reified_proofs`]).
    pub twice: bool,
    /// The paths such a proof proved at their call, and by callee node
    /// the callee whose declared result the call's signature writes back
    /// unnormalized first ([`Body::site_result`]).
    pub paths: FxMap<u32, ()>,
    pub results: FxMap<u32, T>,
}

impl Body<'_, '_> {
    /// Where and as what the lifetimes a path at `node` omits for the
    /// trait of its member `method` are made: a written trait's
    /// (`A::<u16>::f`, `<u8 as A>::f`) are its annotation's, there, or its
    /// item's when an input names a projection; `A::f` and a member with
    /// an opaque result leave them to the path's item.
    pub(super) fn trait_lifetimes_at(&self, node: NodeId, method: u32) -> (NodeId, &'static str) {
        let segment = match self.ast.node(node).kind {
            Kind::Qualified { trait_path, .. } => trait_path,
            _ => (self.cx.out.trait_segments)
                .get(&node_key(self.file, node.index()))
                .map(|&at| NodeId::from_index(at)),
        };
        let types = &self.cx.out.types;
        let ty = self.cx.out.def_ty[method as usize];
        let Some(segment) = segment.filter(|_| ty != NONE && !types.has_trait_results(ty)) else {
            return (node, "item-argument");
        };
        let projects = match types.kind(ty) {
            TyKind::FnItem { sig, .. } => match types.kind(sig) {
                TyKind::Function { params, .. } => {
                    (types.list(params).iter()).any(|&input| types.has_projections(input))
                }
                _ => false,
            },
            _ => false,
        };
        match projects {
            true => (segment, "item-argument"),
            false => (segment, "annotation"),
        }
    }

    /// Notes what call `node` of `callee` infers from its arguments: its
    /// inputs `params`, and, where no expectation gave them (`expected`),
    /// the callee.
    pub(super) fn note_inputs(
        &mut self,
        (node, callee): (NodeId, T),
        params: &[T],
        expected: &[Option<T>],
    ) {
        self.inferred_inputs(node, params);
        if expected.iter().all(Option::is_none) {
            self.note_open_call(node, callee);
        }
    }

    /// Notes call `node` when `callee` waits for its arguments' types: the
    /// semantic view then lists the callee's item as the body ends.
    fn note_open_call(&mut self, node: NodeId, callee: T) {
        if !self.cx.semantics || !self.has_vars(callee) {
            return;
        }
        // `T::f` and `<&u8 as A>::f` settle with their pending goal.
        let settles = match self.view(callee) {
            View::FnItem(def, _, targs) if self.cx.out.traits.member_of.contains_key(&def) => {
                let own = self.inf.child(targs, &self.cx.out.types, 0);
                matches!(self.view(own), View::Rigid | View::Reference(..))
            }
            _ => false,
        };
        if !settles {
            self.sem.site.open_calls.insert(node.index(), ());
        }
    }

    /// Whether the semantic view interns a reborrow at `node` between known
    /// types at once wherever it is: a field's, a statement's, or an
    /// argument's of a function without type parameters and predicates
    /// (`h(x)`, `R { c: x }`). A call's result, and an argument of another
    /// call, may follow its callee's item ([`Body::reborrow_now`]); a value
    /// whose type an inference variable stands for waits as well
    /// (`partial-projection-selection/caller-bound-matches`).
    pub(super) fn settled_reborrow(&self, node: NodeId) -> bool {
        let value = self.ungrouped(node);
        if matches!(
            self.ast.node(value).kind,
            Kind::Call { .. } | Kind::MethodCall(_) | Kind::GenericMethodCall { .. }
        ) || self.sem.argument.is_some_and(|a| !a.plain && !a.assigned)
        {
            return false;
        }
        // The block it is the tail of is typed by now.
        let block = |n: u32| {
            let kind = &self.ast.node(NodeId::from_index(n)).kind;
            matches!(kind, Kind::Block { tail: Some(tail), .. } if *tail == node)
        };
        let typed = (self.nodes.iter().rev())
            .find(|(n, _)| !block(*n))
            .filter(|(n, _)| *n == value.index());
        typed.is_some_and(|&(_, t)| t.as_canon().is_some() || !self.inf.is_var(t))
    }

    /// Whether the semantic view interns the reborrow at `node` between
    /// known types at once: an argument's or the result's of a call whose
    /// callee is still inferred (`A::<u16>::f(3u8, x)` lists `x`'s and the
    /// call's `&u16` before `f`'s item). Those of another call follow its
    /// callee, as the body ends, and so does one between references of the
    /// same lifetime of the body, `from` and `to`.
    pub(super) fn reborrow_now(
        &self,
        node: NodeId,
        from: Option<Region>,
        to: Option<Region>,
    ) -> bool {
        let open = &self.sem.site.open_calls;
        let named = |r: Option<Region>| r.map(|r| alias(&self.aliases, r));
        !open.is_empty()
            && named(from) != named(to)
            && (open.contains_key(&node.index()) || self.in_open_call(false))
    }

    /// Whether an argument of an open call is being typed
    /// ([`CallSite::open_calls`]), one whose signature `chose` its type
    /// arguments alone ([`CallSite::chosen_calls`]): between the types it
    /// chose, an argument's borrow and reborrow are known at once.
    pub(super) fn in_open_call(&self, chose: bool) -> bool {
        let open = match chose {
            true => &self.sem.site.chosen_calls,
            false => &self.sem.site.open_calls,
        };
        !open.is_empty()
            && (self.sem.site.arg_call).is_some_and(|(call, _)| open.contains_key(&call.index()))
    }

    /// Interns the callees whose signature chose their type arguments, the
    /// body typed.
    pub(super) fn intern_chosen(&mut self) {
        for item in std::mem::take(&mut self.sem.site.chosen_items) {
            let _ = self.complete(item);
        }
    }

    /// The semantic view's normal form of projection `p`, brought by a
    /// path's instantiation, whose selected impl `imp` (arguments `vars`)
    /// has lifetimes and defines it as `value`: the impl is selected in a
    /// quantified proof at the path, a `quantified-proof` region per impl
    /// lifetime, the impl's trait arguments and `value` interned under
    /// them, and the normal form is `value` with each impl lifetime the
    /// goal's region its header meets (`specialization/static-application`
    /// `&'2 u8`, then `free-function`'s `&'1 u8`). `None` otherwise.
    pub(super) fn quantified_proof(
        &mut self,
        p: &Projection,
        imp: u32,
        vars: &[T],
        value: TyId,
    ) -> Option<T> {
        if !self.cx.semantics
            || p.use_at == NONE
            || self.inf.probing()
            || self.cx.out.types.has_projections(value)
        {
            return None;
        }
        // A trait member's that its use does not prove maps the lifetimes.
        if self.projection_mapped(p) {
            let mapped = Projection {
                mapped: true,
                ..p.clone()
            };
            return self.mapped_proof(&mapped, imp, vars, value);
        }
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.cx.impl_lifetime_count(self_def);
        let goal: Vec<TyId> = p
            .targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<_>>()?;
        let node = NodeId::from_index(p.use_at);
        let nt = self.trait_part(p);
        // A blanket impl's selection proves its where-clauses' goals in
        // the proof, a region per lifetime their impls take ([`Body::probe_wheres`]).
        if count == 0 {
            self.probe_wheres(
                node,
                imp,
                &goal[..nt],
                &mut Vec::new(),
                Some("quantified-proof"),
                0,
            );
            return None;
        }
        self.open_escaping(node, p.binder, &goal[..nt]);
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "quantified-proof"))
            .collect();
        self.probe_headers(
            node,
            (tref.def, &goal[..nt]),
            &mut regions.clone(),
            None,
            (imp, 0),
        );
        let s = Subst {
            regions: Some(&regions),
            types: &[],
        };
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        // Known impl arguments: the header meets the goal under its own
        // type parameters (`W<'6, T>`, no `W<'6, u8>`) and the value is
        // instantiated in one substitution (`&'6 mut u8`, no `&'6 mut T`;
        // PA26 loop 157 reference probes `l157/g/g1.rs`, `g3.rs`).
        let canon = self.known_args(vars);
        for (t, &g) in items.into_iter().zip(&goal) {
            let t = self.cx.out.types.subst(t, s);
            if let Some(args) = canon.as_deref()
                && !self.cx.out.types.has_projections(t)
            {
                let mut found = Vec::new();
                super::semantic::region_pairs_under(&self.cx.out.types, g, t, args, &mut found);
                pairs.extend(found.into_iter().map(|(g, q)| (q, g)));
                continue;
            }
            let inst = self.inf.instantiate(&mut self.cx.out.types, t, vars);
            if let Some(i) = self.complete(inst) {
                super::semantic::region_pairs(&self.cx.out.types, i, g, &mut pairs);
            }
        }
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        pairs.extend(
            self.cx
                .instantiate_regions(tref.args, Some(&regions))
                .into_iter()
                .zip(given),
        );
        if self.proving() {
            for &(q, g) in &pairs {
                let g = self.opened(g);
                self.proof_relation(false, g, q);
            }
            // Then the impl's lifetime outlives predicates under them
            // (PA21 `higher-ranked-source/local-private-intersection`).
            let region = |r: Region| match r.as_bound() {
                Some((0, k)) => regions.get(k as usize).copied().unwrap_or(Region::STATIC),
                _ => r,
            };
            for p in self.cx.owner_outlives(self_def) {
                if let super::Subject::Region(r) = p.subject {
                    self.proof_relation(true, region(r), region(p.bound));
                }
            }
        }
        let under = match canon.as_deref() {
            Some(args) => self.cx.out.types.subst(
                value,
                Subst {
                    regions: Some(&regions),
                    types: args,
                },
            ),
            None => {
                let v = self.cx.out.types.subst(value, s);
                let inst = self.inf.instantiate(&mut self.cx.out.types, v, vars);
                self.complete(inst)?
            }
        };
        let mut from: Vec<Region> = Vec::with_capacity(count as usize);
        let mut to: Vec<Region> = Vec::with_capacity(count as usize);
        for (q, g) in pairs {
            if regions.contains(&q) && !from.contains(&q) {
                from.push(q);
                to.push(g);
            }
        }
        if let Some(entry) = self.sem.proof_sigs.get_mut(&p.use_at) {
            entry.2 = true;
        }
        let normal = T::canon(self.cx.out.types.map_vars(under, &from, &to));
        // A reference argument's reborrow that decided the projection
        // proves it again at its call ([`Body::reborrow`]).
        if let Some((call, path)) = self.sem.site.proof
            && path == p.use_at
        {
            if self.sem.site.twice {
                self.sem.site.proof = None;
                self.quantified_proof(p, imp, vars, value);
                self.sem.site.proof = Some((call, path));
            } else {
                self.site_proof_at(call, p, imp, vars, value, false);
                self.sem.site.paths.insert(path, ());
            }
        }
        Some(normal)
    }

    /// Opens the regions of a quantified proof's `goal` that name binders
    /// outside the signature its projection is `binder` binders under (a
    /// `for` loop over a parameter's declared type, [`Body::for_call`]):
    /// a fresh `quantified-proof` region each, before the impl's, and the
    /// opened goal interned (PA26 loop 160 fixture `mutable-slice`:
    /// `&'b1 mut [u8]` interns `&'2 mut [u8]`, then the impl's `IM<'3,
    /// u8>`).
    fn open_escaping(&mut self, node: NodeId, binder: u32, goal: &[TyId]) {
        let mut found: Vec<Region> = Vec::new();
        for &g in goal {
            super::semantic::regions_of(&self.cx.out.types, g, &mut found);
        }
        let mut from: Vec<Region> = Vec::new();
        for r in found {
            if r.as_bound().is_some_and(|(d, _)| d >= binder) && !from.contains(&r) {
                from.push(r);
            }
        }
        if from.is_empty() {
            return;
        }
        let to: Vec<Region> = from
            .iter()
            .map(|_| self.fresh_region(node, "quantified-proof"))
            .collect();
        for &g in goal {
            self.cx.out.types.map_free(g, &from, &to);
        }
    }

    /// The semantic view's normal form of projection `p` normalized at
    /// the proof site ([`Pending::proof_site`](super::semantic::Pending))
    /// through impl `imp` (arguments `vars`) with lifetimes, defined as
    /// `value`: the projection's own regions each equal to itself (its
    /// lifetime arguments, then its types'), a fresh `inference` region
    /// at the site per impl lifetime, the goal's regions equal to the
    /// impl header's (goal first), the impl's outlives predicates under
    /// them, and `value` under them; the normal form maps them to the
    /// goal's (`field-normalization/borrowed-result`: `&'2 u8`, then
    /// `&'1 u8`; `conditional-lifetimes`). `None` otherwise.
    pub(super) fn site_proof(
        &mut self,
        p: &Projection,
        imp: u32,
        vars: &[T],
        value: TyId,
        quantified: bool,
    ) -> Option<T> {
        let site = self.sem.proof_site?;
        if !self.cx.semantics || p.use_at != NONE || self.inf.probing() {
            return None;
        }
        if self.cx.out.types.has_projections(value) {
            if self.sem.annotation_site.is_some() && p.goal_at == NONE && p.binder == 0 {
                self.selection_key(imp, &p.targs, p.binder);
            }
            return self.annotation_proof(site, p, imp, vars, value);
        }
        if !quantified && let Some(normal) = self.annotation_proof(site, p, imp, vars, value) {
            return Some(normal);
        }
        // Under a function pointer's binder the proof is quantified: its
        // regions are `quantified-proof` and unrelated (`shorthand/alias-
        // callable`: `F<'_, u8>` for `type F<'a, T> = fn(T::Out) ->
        // T::Out`).
        self.site_proof_at(site, p, imp, vars, value, quantified || p.binder > 0)
    }

    /// The semantic view's normal form of a where-clause goal's subject
    /// projection `p` ([`Projection::goal_at`]) through impl `imp`
    /// (arguments `vars`) defined as `value`: the erased application
    /// (the selection key), a fresh `inference` region at the use per
    /// impl lifetime, the impl's header types and `value` under them;
    /// the goal's regions equal the header's once a goal over the
    /// projection is proved ([`Body::flush_goal_pairs`]; `loop103/m3`:
    /// `<u8 as A<'static>>::Out`, `&'3 u8`, then `N`'s `3 = 4`, then `1
    /// = 3`; `m6`: `'a` then `'c`, the `Self` pairs first).
    pub(super) fn goal_proof(
        &mut self,
        p: &Projection,
        imp: u32,
        vars: &[T],
        value: TyId,
    ) -> Option<T> {
        if p.goal_at == NONE
            || !self.cx.semantics
            || self.inf.probing()
            || self.cx.out.types.has_projections(value)
        {
            return None;
        }
        // An equality's application is interned first, its regions kept
        // (`callable-projections/equal-results-distinct-subjects`:
        // `<u8 as A<'1>>::Out`, `<u16 as A<'1>>::Out`, then the item),
        // unless an inner projection's normal form closed it
        // (`equations/redundant-explicit-binding`).
        if p.equality {
            let goal: Vec<TyId> = p
                .targs
                .iter()
                .map(|&t| self.complete(t))
                .collect::<Option<_>>()?;
            if !p.targs.iter().any(|&t| self.inf.is_own_projection_var(t)) {
                let targs = self.cx.out.types.intern_list(&goal);
                self.cx.out.types.intern(TyKind::Projection {
                    def: p.def,
                    owner: p.owner,
                    args: p.args,
                    targs,
                });
            }
            let t =
                self.site_proof_at(NodeId::from_index(p.goal_at), p, imp, vars, value, false)?;
            // An opaque bound's equality relates its normal form to the
            // declared value, region by region (PA21 reference probes:
            // `-> impl Get<Item = &u8>` over `First<'4>` records `4 =
            // 'b0` after the header's pairs).
            if self.sem.opaque_site
                && let (Some(normal), Some(declared)) = (self.complete(t), self.complete(p.var))
            {
                let mut pairs = Vec::new();
                super::semantic::region_pairs(&self.cx.out.types, normal, declared, &mut pairs);
                let body = (self.file, self.root.index());
                for (l, r) in pairs.into_iter().filter(|(l, r)| l != r) {
                    self.push_region(super::RegionRecord::Equal {
                        body,
                        left: l.raw(),
                        right: r.raw(),
                    });
                }
            }
            return Some(t);
        }
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let goal: Vec<TyId> = p
            .targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<_>>()?;
        let list = self.cx.out.types.intern_list(&goal);
        let key = self.cx.out.types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: p.args,
            targs: list,
        });
        self.cx.out.types.erase_regions(key);
        let count = self.cx.impl_lifetime_count(self_def);
        let node = NodeId::from_index(p.goal_at);
        let regions: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "inference"))
            .collect();
        let s = Subst {
            regions: Some(&regions),
            types: &[],
        };
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for (t, &g) in items.into_iter().zip(&goal) {
            let t = self.cx.out.types.subst(t, s);
            let inst = self.inf.instantiate(&mut self.cx.out.types, t, vars);
            if let Some(i) = self.complete(inst) {
                super::semantic::region_pairs(&self.cx.out.types, g, i, &mut pairs);
            }
        }
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        pairs.extend(
            given
                .into_iter()
                .zip(self.cx.instantiate_regions(tref.args, Some(&regions))),
        );
        let v = self.cx.out.types.subst(value, s);
        let inst = self.inf.instantiate(&mut self.cx.out.types, v, vars);
        let under = self.complete(inst)?;
        let kept: Vec<(Region, Region)> = pairs
            .into_iter()
            .filter(|&(g, i)| g != i && g.as_bound().is_none() && i.as_bound().is_none())
            .collect();
        if !kept.is_empty() {
            self.sem.goal_pairs.entry(p.var).or_default().extend(kept);
        }
        Some(T::canon(under))
    }

    /// The semantic view's proof of a projection over an opaque `Self`
    /// through its published equality over `goal`: each body region of
    /// the goal equal to itself, in region order (PA21 reference: `f.get()`
    /// for `f: opaque<'4>` of `-> impl Get<Item = &u8>` records `4 = 4`).
    pub(super) fn opaque_goal_regions(&mut self, goal: &[TyId]) {
        if !self.cx.semantics || self.inf.probing() {
            return;
        }
        let mut own = Vec::new();
        for &t in goal {
            super::semantic::regions_of(&self.cx.out.types, t, &mut own);
        }
        own.retain(|r| r.as_var().is_some());
        own.sort_by_key(|r| r.as_var());
        own.dedup();
        let body = (self.file, self.root.index());
        for r in own {
            self.push_region(super::RegionRecord::Equal {
                body,
                left: r.raw(),
                right: r.raw(),
            });
        }
    }

    /// Records the region pairs of the goal-subject projections
    /// ([`Body::goal_proof`]) that a proved goal over `targs` names.
    pub(super) fn flush_goal_pairs(&mut self, targs: &[T]) {
        let body = (self.file, self.root.index());
        for t in targs {
            for (g, i) in self.sem.goal_pairs.remove(t).unwrap_or_default() {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: g.raw(),
                    right: i.raw(),
                });
            }
        }
    }

    /// The semantic view's header contracts of projection `p` a path's
    /// quantified proof normalized to `normal` through impl `imp`: when
    /// its trait's where-clauses bound its subject, the projection is
    /// proved again at the path ([`Body::site_proof_at`]) and each
    /// outlives clause is a `type-outlives` requirement of the normal
    /// form (`result-contracts/header-second-lifetime`: `&'6 u8`, then
    /// `&'2 u8: '2`).
    pub(super) fn use_header_contracts(
        &mut self,
        p: &Projection,
        imp: u32,
        vars: &[T],
        value: TyId,
        normal: T,
    ) -> bool {
        if !self.cx.semantics
            || p.use_at == NONE
            || self.inf.probing()
            || self.cx.out.types.has_projections(value)
        {
            return false;
        }
        // A function other than a trait member proves its listed
        // predicates instead ([`Body::listed_proofs`]).
        if self.sem.plain_paths.contains_key(&p.use_at) {
            return false;
        }
        let own = self
            .cx
            .out
            .def_ty
            .get(p.def as usize)
            .copied()
            .unwrap_or(NONE);
        if own == NONE {
            return false;
        }
        let bounded: Vec<TraitRef> = self
            .cx
            .out
            .traits
            .preds_of(p.owner)
            .iter()
            .map(|q| q.tref)
            .filter(|q| self.cx.out.types.list(q.targs).first() == Some(&own))
            .collect();
        // A built-in where-clause bounds it too (`where Self::Out: Copy`,
        // `loop103/i3`).
        let builtin = self
            .cx
            .assoc_wheres(p.owner)
            .iter()
            .any(|&(_, subject, b)| {
                subject == own
                    && matches!(
                        b,
                        super::semantic::Bound::Copy
                            | super::semantic::Bound::Clone
                            | super::semantic::Bound::Sized
                    )
            });
        let traits = !bounded.is_empty() || builtin;
        let mut outlives: Vec<Region> = self
            .cx
            .owner_outlives(p.owner)
            .into_iter()
            .filter(|q| q.subject == super::Subject::Type(own))
            .map(|q| q.bound)
            .collect();
        // A trait bound's supertrait outlives bounds hold of the subject
        // too (`header-indirect-static`: `Self::Out: Need` with `trait
        // Need: 'static`).
        // Each bound once (`Self::Out: Need + 'static`: one row).
        for q in bounded {
            for r in self.cx.supertrait_outlives(q) {
                if !outlives.contains(&r) {
                    outlives.push(r);
                }
            }
        }
        if !traits && outlives.is_empty() {
            return false;
        }
        let site = NodeId::from_index(p.use_at);
        if self
            .site_proof_at(site, p, imp, vars, value, false)
            .is_none()
        {
            return false;
        }
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        for r in outlives {
            let shorter = match r.as_bound() {
                Some((0, k)) => given.get(k as usize).copied().unwrap_or(r),
                _ => r,
            };
            self.sem.outlives.push((site, normal, shorter));
        }
        true
    }

    /// The semantic view's second proof at trait member path
    /// `p.use_at` of projection `p` its quantified proof normalized
    /// through impl `imp` (arguments `vars`, defined as `value`), when
    /// the member's trait bounds it by a built-in where-clause
    /// ([`Body::member_where_proofs`]; `inherited-lifetime`: `A`'s `where
    /// Self::Out: Copy` on `B`'s `Out`), once.
    pub(super) fn member_where_again(&mut self, p: &Projection, imp: u32, vars: &[T], value: TyId) {
        if !self.sem.member_wheres.contains_key(&p.use_at) {
            return;
        }
        let Some(goal) = p
            .targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        let targs = self.cx.out.types.intern_list(&goal);
        let key = self.cx.out.types.intern(TyKind::Projection {
            def: p.def,
            owner: p.owner,
            args: p.args,
            targs,
        });
        let Some(list) = self.sem.member_wheres.get_mut(&p.use_at) else {
            return;
        };
        let Some(at) = list.iter().position(|&t| t == key) else {
            return;
        };
        list.remove(at);
        if list.is_empty() {
            self.sem.member_wheres.remove(&p.use_at);
        }
        self.site_proof_at(NodeId::from_index(p.use_at), p, imp, vars, value, false);
    }

    /// A call argument whose referent decided its callee path's deferred
    /// projections normalizes them before its reborrow region, each proved
    /// again at the call (PA26 loop 157 reference probes `l157/b/p1.rs`,
    /// `l157/c/c1.rs`: `Tr::nx(&mut i)` makes the path's
    /// `quantified-proof` region, `4 = 4` and the call's `inference`
    /// region before the reborrow's).
    pub(super) fn reborrow_site_proofs(&mut self) -> super::TResult<()> {
        if !self.cx.semantics || self.inf.probing() || !self.inf.has_projection_work() {
            return Ok(());
        }
        let Some(call) = self.sem.site.arg_call else {
            return Ok(());
        };
        self.sem.site.proof = Some(call);
        let normalized = self.normalize_projections();
        self.sem.site.proof = None;
        normalized.map(|_| ())
    }

    /// Meets item `from` (type arguments `targs`) reified to `to` through
    /// its signature `sig`. An item whose type arguments the target
    /// decides meets it under the universal aliases, proving its
    /// projections at the path (PA26 `reified-next`; none for `take` or
    /// `<S<'a> as Tr>::m`'s aliases, loop 160 probes `l160/rf/r4`, `r6`).
    pub(super) fn reify_item(
        &mut self,
        node: NodeId,
        (from, targs): (T, super::infer::Children),
        sig: T,
        to: T,
    ) -> super::TResult<()> {
        let inferred = self.cx.semantics && self.has_vars(from);
        let aliased = if inferred {
            self.aliased_target(node, to)
        } else {
            to
        };
        // A trait path's `Self` the target decides proves its projections
        // twice, a written one once (`r0`, `r6`).
        let twice = aliased != to && self.inf.child_count(targs, &self.cx.out.types) > 0 && {
            let first = self.inf.child(targs, &self.cx.out.types, 0);
            matches!(self.view(first), super::infer::View::Var(_))
        };
        self.unify(node, sig, aliased)?;
        if aliased != to {
            self.reified_proofs(node, twice)?;
        }
        Ok(())
    }

    /// Reification target `to` as the item's signature meets it: a
    /// target naming the function's lifetimes takes them through the
    /// universal aliases (PA26 `reified-next`: `for<'b> fn(&'b mut
    /// IterMut<'a, u8>)` infers `Self = IterMut<'2, u8>`, not the escaping
    /// `IterMut<'b1, u8>`).
    pub(super) fn aliased_target(&mut self, node: NodeId, to: T) -> T {
        if !self.cx.semantics || self.def == NONE {
            return to;
        }
        let Some(t) = to.as_canon() else {
            return to;
        };
        if !super::declproof::escapes(&self.cx.out.types, t, 1) {
            return to;
        }
        self.ensure_aliases(node);
        if self.aliases.is_empty() {
            return to;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let aliased = self.cx.out.types.substitute(t, &aliases);
        self.aliases = aliases;
        T::canon(aliased)
    }

    /// [`Body::alias_expectation`] of a call whose declared result
    /// `result` names its signature's late-bound lifetimes: an
    /// expectation naming the function's lifetimes is interned under the
    /// universal aliases already made.
    pub(super) fn alias_late_expectation(&mut self, result: TyId, expected: T) {
        if !self.cx.semantics || self.def == NONE || self.aliases.is_empty() {
            return;
        }
        let Some(e) = expected.as_canon() else {
            return;
        };
        let types = &self.cx.out.types;
        if !super::declproof::escapes(types, e, 1) || !super::declproof::escapes(types, result, 1) {
            return;
        }
        let aliases = std::mem::take(&mut self.aliases);
        let first = self.cx.out.types.len() as u32;
        self.cx.out.types.substitute(e, &aliases);
        self.note_view_only(first);
        self.aliases = aliases;
    }

    /// Normalizes the projections path `node` reified against a target
    /// naming the function's lifetimes: each quantified at the path before
    /// the call, `twice` when the target decided its `Self` (PA26
    /// `reified-next`: `IM<'5>`, `IM<'6>`, then the call's `'7`; loop 160
    /// probes `l160/rf`: once for `<S<'a> as Tr>::m`).
    pub(super) fn reified_proofs(&mut self, node: NodeId, twice: bool) -> super::TResult<()> {
        let site = twice.then_some((node, node.index()));
        let outer = std::mem::replace(&mut self.sem.site.proof, site);
        let twice = std::mem::replace(&mut self.sem.site.twice, twice);
        let normalized = self.normalize_projections();
        self.sem.site.proof = outer;
        self.sem.site.twice = twice;
        normalized.map(|_| ())
    }

    /// Normalizes method call `node`'s own projections (`own`, of
    /// `callee`) before its arguments: each under a quantified proof at
    /// the call, and again at the call when the receiver is `borrowed`
    /// (PA26 loop 157 reference probes `l157/b/p2.rs`: `i.nx()` makes
    /// `IM<'7>`, `4 = 4`, then `IM<'8>`; `l157/d/d1.rs`: `i.by()` only the
    /// first).
    pub(super) fn method_site_proofs(
        &mut self,
        node: NodeId,
        own: &[usize],
        borrowed: bool,
        callee: T,
    ) -> super::TResult<()> {
        for &at in own {
            let p = &mut self.inf.projections[at];
            if p.use_at == NONE && p.goal_at == NONE {
                p.use_at = node.index();
            }
        }
        let site = borrowed.then_some((node, node.index()));
        let outer = std::mem::replace(&mut self.sem.site.proof, site);
        let normalized = self.normalize_projections();
        self.sem.site.proof = outer;
        normalized?;
        if borrowed && self.sem.site.paths.remove(&node.index()).is_some() {
            self.sem.site.results.insert(node.index(), callee);
        }
        Ok(())
    }

    /// The call `node`'s declared result unnormalized ([`Body::site_result`])
    /// as its signature's fact is written back, when proved at the call.
    pub(super) fn site_result_at(&mut self, node: NodeId) {
        if let Some(&callee) = self.sem.site.results.get(&node.index()) {
            self.site_result(callee);
        }
    }

    /// Interns the declared result of the call's `callee` under its
    /// arguments, its projections unnormalized, as a call whose projection
    /// a reference argument decided writes its signature back (PA26 loop
    /// 157 reference probes `l157/c/c1.rs`, `l157/b/p2.rs`:
    /// `Option<<IM<'4> as Tr>::Item>` between the signature's input and
    /// the signature; none for a by-value argument, `c2.rs`, `d1.rs`).
    pub(super) fn site_result(&mut self, callee: T) {
        let super::infer::View::FnItem(def, _, targs) = self.view(callee) else {
            return;
        };
        let count = self.inf.child_count(targs, &self.cx.out.types);
        let mut args: Vec<TyId> = Vec::with_capacity(count);
        for at in 0..count {
            let t = self.inf.child(targs, &self.cx.out.types, at);
            match self.complete(t) {
                Some(c) => args.push(c),
                None => return,
            }
        }
        let item = self.cx.out.def_ty[def as usize];
        let TyKind::Function { result, .. } = self
            .cx
            .out
            .types
            .kind(super::elab::signature_of(&self.cx.out.types, item))
        else {
            return;
        };
        if self.cx.out.types.has_projections(result) && !self.cx.out.types.has_regions(result) {
            self.cx.out.types.subst(
                result,
                Subst {
                    regions: None,
                    types: &args,
                },
            );
        }
    }

    /// [`Body::site_proof`] at `site`.
    fn site_proof_at(
        &mut self,
        site: NodeId,
        p: &Projection,
        imp: u32,
        vars: &[T],
        value: TyId,
        quantified: bool,
    ) -> Option<T> {
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.cx.impl_lifetime_count(self_def);
        // An annotation's proof through an impl without lifetimes relates
        // the goal's regions alone, then keys the selection
        // ([`Body::selection_key`]; `loop106/k1`: `1 = 1`, then `&'static
        // u8`).
        let keyed = count == 0 && self.sem.annotation_site.is_some() && !quantified;
        if count == 0 && !keyed {
            return None;
        }
        let goal: Vec<TyId> = p
            .targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<_>>()?;
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let body = (self.file, self.root.index());
        // In region order (`member-explicit-outlives`: `<S<'1> as
        // A<'2>>::Out` and `conditional-lifetimes`: `<&'2 u8 as
        // A<'1>>::Out` both list `'1` first).
        // Opened lifetimes keep their order in the projection, its `Self`
        // first (`field-normalization/lifetime-only`: `<&'b u8 as
        // A<'a>>::Out` opens `'b`, then `'a`; `loop118/d1`–`d3`).
        let mut own: Vec<Region> = Vec::with_capacity(given.len() + goal.len());
        if let Some(&first) = goal.first() {
            super::semantic::regions_of(&self.cx.out.types, first, &mut own);
        }
        own.extend_from_slice(&given);
        for &g in goal.iter().skip(1) {
            super::semantic::regions_of(&self.cx.out.types, g, &mut own);
        }
        // The impl's where-clauses an assumption meets under the universal
        // aliases: each alias equal to itself among the goal's regions
        // (PA20 loop 110 `caller-bound-matches`: `1 = 1`, then `'a`
        // opened).
        let wheres: Vec<(u32, Region)> =
            match keyed || quantified || self.sem.alias_site.is_some() || self.aliases.is_empty() {
                true => Vec::new(),
                false => match vars
                    .iter()
                    .map(|&v| self.complete(v))
                    .collect::<Option<Vec<TyId>>>()
                {
                    Some(known) => self.where_aliases(self_def, &known),
                    None => Vec::new(),
                },
            };
        for &(_, a) in &wheres {
            if !own.contains(&a) {
                own.push(a);
            }
        }
        own.sort_by_key(|r| r.as_var().unwrap_or(u32::MAX));
        // Each goal region is the body's, opened where it is not
        // ([`Body::open_goal_regions`]).
        let opened = self.open_goal_regions(site, p, own, &goal, quantified);
        // The goal under its opened lifetimes, before the impl's header
        // (`field-normalization/lifetime-only`: `&'1 u8`, then `&'4 u8`).
        if !keyed && !opened.is_empty() {
            let (from, to): (Vec<Region>, Vec<Region>) = opened.iter().copied().unzip();
            for &g in &goal {
                self.cx.out.types.map_vars(g, &from, &to);
            }
        }
        if keyed {
            // The goal under its opened regions, then erased (`loop106/k6`:
            // `&'1 u8`, then `&'static u8`) when the selection is keyed
            // ([`Body::keys_selection`]).
            let (from, to): (Vec<Region>, Vec<Region>) = opened.iter().copied().unzip();
            let erase = self.keys_selection(self_def, p.binder);
            for &g in &goal {
                if !from.is_empty() {
                    self.cx.out.types.map_vars(g, &from, &to);
                }
                if erase {
                    self.cx.out.types.erase_regions(g);
                }
            }
            let types: Vec<TyId> = vars
                .iter()
                .map(|&v| self.complete(v))
                .collect::<Option<_>>()?;
            return Some(T::canon(self.cx.out.types.subst(
                value,
                Subst {
                    regions: None,
                    types: &types,
                },
            )));
        }
        let origin = if quantified {
            "quantified-proof"
        } else {
            "inference"
        };
        let regions: Vec<Region> = match self.sem.proof_regions.take() {
            Some(regions) => regions,
            None => (0..count)
                .map(|_| self.fresh_region(site, origin))
                .collect(),
        };
        let s = Subst {
            regions: Some(&regions),
            types: &[],
        };
        // The impl's types are known: its header and value are
        // instantiated in one substitution (no `&'2 T` before `&'2 u8`).
        let known: Option<Vec<TyId>> = vars.iter().map(|&v| self.complete(v)).collect();
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for (t, &g) in items.into_iter().zip(&goal) {
            let i = match &known {
                // The header meets the goal under its own type parameters
                // (PA26 loop 157 `l157/g/g1.rs`: `W<'7, T>` at the call).
                Some(types) if !self.cx.out.types.has_projections(t) => {
                    let t = self.cx.out.types.subst(t, s);
                    super::semantic::region_pairs_under(
                        &self.cx.out.types,
                        g,
                        t,
                        types,
                        &mut pairs,
                    );
                    continue;
                }
                Some(types) => Some(self.cx.out.types.subst(
                    t,
                    Subst {
                        regions: Some(&regions),
                        types,
                    },
                )),
                None => {
                    let t = self.cx.out.types.subst(t, s);
                    let inst = self.inf.instantiate(&mut self.cx.out.types, t, vars);
                    self.complete(inst)
                }
            };
            if let Some(i) = i {
                super::semantic::region_pairs(&self.cx.out.types, g, i, &mut pairs);
            }
        }
        pairs.extend(
            given
                .into_iter()
                .zip(self.cx.instantiate_regions(tref.args, Some(&regions))),
        );
        for &(g, i) in &pairs {
            let g = opened.iter().find(|&&(u, _)| u == g).map_or(g, |&(_, f)| f);
            if g != i && g.as_bound().is_none() && i.as_bound().is_none() && !quantified {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: g.raw(),
                    right: i.raw(),
                });
            }
        }
        // Then each where-clause lifetime equal to its assumption's alias
        // (`3 = 1`).
        for &(k, a) in &wheres {
            let q = regions[k as usize];
            if q != a {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: q.raw(),
                    right: a.raw(),
                });
            }
        }
        if !quantified {
            self.impl_outlives(site, self_def, &regions, vars);
        }
        let alias = self.sem.alias_site.is_some();
        let under = match &known {
            Some(types) if alias => {
                let goal_regions: Vec<Region> = regions
                    .iter()
                    .map(|&q| pairs.iter().find(|&&(_, i)| i == q).map_or(q, |&(g, _)| g))
                    .collect();
                return Some(T::canon(self.cx.out.types.subst(
                    value,
                    Subst {
                        regions: Some(&goal_regions),
                        types,
                    },
                )));
            }
            Some(types) => self.cx.out.types.subst(
                value,
                Subst {
                    regions: Some(&regions),
                    types,
                },
            ),
            None => {
                let v = self.cx.out.types.subst(value, s);
                let inst = self.inf.instantiate(&mut self.cx.out.types, v, vars);
                self.complete(inst)?
            }
        };
        let matched = self.sem.matched_regions.take().unwrap_or_default();
        let mut from: Vec<Region> = Vec::with_capacity(count as usize);
        let mut to: Vec<Region> = Vec::with_capacity(count as usize);
        for (g, q) in pairs {
            // A header match's own region is not the goal's.
            if regions.contains(&q) && !from.contains(&q) && !matched.contains(&g) {
                from.push(q);
                to.push(self.where_representative(g, q, &regions, &wheres));
            }
        }
        for &(k, _) in &wheres {
            let q = regions[k as usize];
            if !from.contains(&q) {
                from.push(q);
                to.push(self.where_representative(q, q, &regions, &wheres));
            }
        }
        let normal = self.cx.out.types.map_vars(under, &from, &to);
        if !matched.is_empty() {
            self.rebind_matched(p, (&matched, &regions), (&from, &to));
        }
        Some(T::canon(normal))
    }

    /// Opens the goal regions `own` of [`Body::site_proof_at`] at `site`, the
    /// opened `(goal, fresh)` pairs in order.
    ///
    /// Each goal region is the body's: a body region equal to itself,
    /// `'static` as is, a function lifetime or an alias's lifetime
    /// argument opened by a fresh `inference` region equal to it (`'a`
    /// in `let x: <S as A<'a>>::Out`: `1 = 'a`, then the header's `1 =
    /// 2`; `X<'static>`: `1 = 'static`).
    /// A goal with a fn pointer leaves its bound regions unrelated: the
    /// pointer's own and the function's (shifted under it) are not told
    /// apart (`loop106/n3`: `(&u8, for<'b> fn(&'b u8))`).
    fn open_goal_regions(
        &mut self,
        site: NodeId,
        p: &Projection,
        own: Vec<Region>,
        goal: &[TyId],
        quantified: bool,
    ) -> Vec<(Region, Region)> {
        let body = (self.file, self.root.index());
        let pointer = goal
            .iter()
            .any(|&g| super::prepass::has_fn_pointer(&self.cx.out.types, g));
        let mut opened: Vec<(Region, Region)> = Vec::new();
        // The proof's own regions a goal variable took at the header's
        // match are not the body's ([`Body::open_header_regions`]).
        let taken = self.sem.proof_regions.clone().unwrap_or_default();
        for r in own {
            if taken.contains(&r) {
                continue;
            }
            // A quantified proof opens the goal's pointer-bound regions
            // unrelated (PA20 loop 110 `ambient-reference-binder`: `'a` of
            // `for<'a> fn(<W<_> as A<'a>>::Out)`, then the impl's).
            if quantified
                && !pointer
                && r.as_bound().is_some_and(|(d, _)| d < p.pointers)
                && !opened.iter().any(|&(u, _)| u == r)
            {
                let f = self.fresh_region(site, "quantified-proof");
                opened.push((r, f));
                continue;
            }
            if quantified || (pointer && r.as_bound().is_some()) {
                continue;
            }
            let open = r.as_bound().is_some()
                || self.sem.alias_site.as_ref().is_some_and(|l| l.contains(&r));
            match open {
                false if r == Region::STATIC => {}
                false => self.push_region(super::RegionRecord::Equal {
                    body,
                    left: r.raw(),
                    right: r.raw(),
                }),
                true if !opened.iter().any(|&(u, _)| u == r) => {
                    let f = self.fresh_region(site, "inference");
                    self.push_region(super::RegionRecord::Equal {
                        body,
                        left: f.raw(),
                        right: r.raw(),
                    });
                    opened.push((r, f));
                }
                true => {}
            }
        }
        opened
    }

    /// Maps a header match's regions `matched` (one per impl lifetime, as
    /// the proof's `regions`) in projection `p`'s arguments to the goal
    /// regions the proof's value mapping (`from` to `to`) gives them,
    /// interning the goal under them, and rebinds the arguments'
    /// variables to its body-level form (PA20 loop 126 `captured-outer-
    /// input`: `W<&^1:0 u8>`, then `_` is `&^0:0 u8`).
    fn rebind_matched(
        &mut self,
        p: &Projection,
        (matched, regions): (&[Region], &[Region]),
        (from, to): (&[Region], &[Region]),
    ) {
        let goal_of: Vec<Region> = matched
            .iter()
            .zip(regions)
            .map(|(&m, q)| from.iter().position(|f| f == q).map_or(m, |k| to[k]))
            .collect();
        for &t in &p.targs {
            let Some(c) = self.complete(t) else {
                continue;
            };
            let mapped = self.cx.out.types.map_vars(c, matched, &goal_of);
            if mapped == c || self.cx.out.types.binds_within(mapped, p.binder) {
                continue;
            }
            let body = self.cx.out.types.unshift(mapped, p.binder);
            self.inf.rebind_regions(t, body, &self.cx.out.types);
        }
    }

    /// The region a site proof's normal form names for impl lifetime `q`
    /// its header meets at goal region `g`, given the aliases its
    /// where-clauses meet (`wheres`, by impl lifetime): the lowest body
    /// region among `g` and those aliases; a function lifetime `g` is the
    /// lowest alias, related to it as the body ends (PA20 loop 110
    /// `caller-bound-matches`: `&'1 u8` for `P<'a, _, U>`, then `'a =
    /// '1`; `loop94/v5`: `&'1 u8` for `P<'_, _, U>` over the alias `'2`).
    fn where_representative(
        &mut self,
        g: Region,
        q: Region,
        regions: &[Region],
        wheres: &[(u32, Region)],
    ) -> Region {
        let Some(k) = regions.iter().position(|&r| r == q) else {
            return g;
        };
        let lowest = wheres
            .iter()
            .filter(|&&(j, _)| j as usize == k)
            .map(|&(_, a)| a)
            .min_by_key(|a| a.as_var().unwrap_or(u32::MAX));
        let Some(a) = lowest else {
            return g;
        };
        match (g.as_var(), g.as_bound()) {
            (Some(v), _) if a.as_var().is_some_and(|w| w > v) => g,
            (Some(_), _) => a,
            (None, Some((0, _))) => {
                self.sem.alias_rows.push((g, a));
                a
            }
            (None, _) if g == q => a,
            _ => g,
        }
    }

    /// The pairs of impl `self_def`'s lifetimes (by index) with the
    /// universal aliases of the body assumptions its trait where-clauses
    /// meet, its type arguments `known`, in where-clause order (PA20 loop
    /// 110: `impl<'a, U: B<'a>>` under `U: B<'a>` pairs `'a` with `'a`'s
    /// alias). Interns nothing.
    fn where_aliases(&mut self, self_def: u32, known: &[TyId]) -> Vec<(u32, Region)> {
        let preds: Vec<TraitRef> = self
            .cx
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        if preds.is_empty() {
            return Vec::new();
        }
        let env = self.env();
        let mut out: Vec<(u32, Region)> = Vec::new();
        for pred in preds {
            if self.cx.out.traits.is_equality(pred.def) {
                continue;
            }
            let types = &self.cx.out.types;
            let (tmpl, targs) = (types.list(pred.targs), types.list(pred.args));
            for a in env.iter().filter(|a| a.def == pred.def) {
                let (items, args) = (types.list(a.targs), types.list(a.args));
                if items.len() != tmpl.len() || args.len() != targs.len() || items.is_empty() {
                    continue;
                }
                // `Self`, then the trait's lifetimes, then its types.
                let mut pairs: Vec<(u32, Region)> = Vec::new();
                if !template_pairs(types, tmpl[0], items[0], known, &mut pairs) {
                    continue;
                }
                for (&r, &s) in targs.iter().zip(args) {
                    if let Some((0, k)) = Region::from_raw(r).as_bound() {
                        pairs.push((k, Region::from_raw(s)));
                    }
                }
                if !tmpl[1..]
                    .iter()
                    .zip(&items[1..])
                    .all(|(&t, &x)| template_pairs(types, t, x, known, &mut pairs))
                {
                    continue;
                }
                for (k, s) in pairs {
                    let s = match s.as_bound() {
                        Some((0, j)) => self.aliases.get(j as usize).copied().unwrap_or(s),
                        _ => s,
                    };
                    if s.as_var().is_some() && !out.contains(&(k, s)) {
                        out.push((k, s));
                    }
                }
                break;
            }
        }
        out
    }

    /// The semantic view's normal form of a [`Projection::mapped`]
    /// projection `p` through impl `imp` (arguments `vars`) with
    /// lifetimes, defined as `value`: `value` with each impl lifetime the
    /// goal's region its header meets (`field-normalization/borrowed-
    /// result`'s `w.v`: `&'1 u8`). `None` otherwise.
    pub(super) fn mapped_proof(
        &mut self,
        p: &Projection,
        imp: u32,
        vars: &[T],
        value: TyId,
    ) -> Option<T> {
        if !p.mapped
            || !self.cx.semantics
            || self.inf.probing()
            || self.cx.out.types.has_projections(value)
        {
            return None;
        }
        let (self_def, tref) = {
            let i = &self.cx.out.traits.impls[imp as usize];
            (i.self_def, i.tref)
        };
        let count = self.cx.impl_lifetime_count(self_def);
        if count == 0 {
            return None;
        }
        let goal: Vec<TyId> = p
            .targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<_>>()?;
        let mut pairs: Vec<(Region, Region)> = Vec::new();
        let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
        for (t, &g) in items.into_iter().zip(&goal) {
            let inst = self.inf.instantiate(&mut self.cx.out.types, t, vars);
            if let Some(i) = self.complete(inst) {
                super::semantic::region_pairs(&self.cx.out.types, g, i, &mut pairs);
            }
        }
        let given = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&r| Region::from_raw(r));
        let header = self
            .cx
            .out
            .types
            .list(tref.args)
            .iter()
            .map(|&r| Region::from_raw(r));
        pairs.extend(given.zip(header));
        let regions: Vec<Region> = (0..count)
            .map(|k| {
                pairs
                    .iter()
                    .find(|&&(_, q)| q == Region::bound(0, k))
                    .map_or(Region::STATIC, |&(g, _)| g)
            })
            .collect();
        let v = self.cx.out.types.subst(
            value,
            Subst {
                regions: Some(&regions),
                types: &[],
            },
        );
        let inst = self.inf.instantiate(&mut self.cx.out.types, v, vars);
        self.complete(inst).map(T::canon)
    }

    /// Interns the instantiated signature of the path at `use_at` once a
    /// quantified proof normalized one of its projections and none is
    /// pending ([`Pending::proof_sigs`](super::semantic::Pending)).
    pub(super) fn proved_signature(&mut self, use_at: u32) {
        let Some(entry) = self.sem.proof_sigs.get_mut(&use_at) else {
            return;
        };
        entry.1 = entry.1.saturating_sub(1);
        if entry.1 > 0 {
            return;
        }
        let (sig, _, proved) = *entry;
        self.sem.proof_sigs.remove(&use_at);
        // After the callee's listed predicates ([`Body::listed_proofs`]).
        if proved && self.sem.listed_uses.contains_key(&use_at) {
            self.sem.listed_sigs.insert(use_at, sig);
        } else if proved {
            let _ = self.complete(sig);
        }
    }

    /// An impl's inferred arguments `vars` when all are known: types, and
    /// const parameters' lengths as their value terms (PA26 loop 159
    /// `mutable-array`: `impl<'a, T, const N: usize> IntoIterator for &'a
    /// mut [T; N]` keeps its header `&'2 mut [T; N]` and gives `IM<'2,
    /// u8>` at once).
    pub(super) fn known_args(&mut self, vars: &[T]) -> Option<Vec<TyId>> {
        let mut known = Vec::with_capacity(vars.len());
        for &v in vars {
            match self.inf.shallow(v).as_canon() {
                Some(c) => known.push(c),
                None => match self.view(v) {
                    super::infer::View::Len(len) => {
                        known.push(self.cx.out.types.as_value_term(len))
                    }
                    _ => return None,
                },
            }
        }
        Some(known)
    }

    /// Interns, under a selection's impl regions `pool`, the headers of
    /// the candidates the reference's selection for goal `goal` (trait
    /// `trait_def`, `Self` first) probes beside its selected impl `skip`:
    /// the trait's impls of `Self`'s outer shape (constructor and
    /// mutability, not its arguments), each header with its lifetimes the
    /// pool's by index and its type parameters its own, then the
    /// candidates of the where-clause goals each matching one meets
    /// ([`Body::probe_wheres`]). A `lazy` proof extends the pool with
    /// fresh regions of that origin at `node`; a fixed one skips a
    /// candidate with more lifetimes than it has. PA26 loop 159 reference
    /// fixtures (`student.tests/pa26/l159`): `mutable-array`'s `for`
    /// proves `&'1 mut [u8; 2]: IntoIterator` under `&'2 mut I` (through
    /// the blanket `IntoIterator for I`), `&'2 mut [T]` and `&'2 mut [T;
    /// N]`, and its implementation-use interns them under `'5`.
    pub(super) fn probe_headers(
        &mut self,
        node: NodeId,
        (trait_def, goal): (u32, &[TyId]),
        pool: &mut Vec<Region>,
        lazy: Option<&'static str>,
        (skip, depth): (u32, u32),
    ) {
        // [`super::traits::head_key`]'s array and slice heads.
        const ARRAY: u64 = 4;
        const SLICE: u64 = 5;
        let types = &self.cx.out.types;
        let Some(&self_ty) = goal.first() else {
            return;
        };
        let Some(key) = super::traits::head_key(types, self_ty) else {
            return;
        };
        // Narrowed by its first argument's head, which does not tell an
        // array from a slice (`&'2 mut [T]` for `&'1 mut [u8; 2]`,
        // `mutable-slice`'s `&'6 mut [T; N]` for `&'1 mut [u8]`; PA26 loop
        // 159 probes `l159/h/h1.rs`, `h2.rs`: no `&'3 S2` for `&'1 S1`).
        let sub = super::traits::first_child(types, self_ty)
            .and_then(|c| super::traits::head_key(types, c));
        let candidates = match sub {
            Some(ARRAY | SLICE) => {
                let mut all = self
                    .cx
                    .out
                    .traits
                    .candidates_by(trait_def, key, Some(ARRAY));
                all.extend(
                    self.cx
                        .out
                        .traits
                        .candidates_by(trait_def, key, Some(SLICE)),
                );
                all.sort_unstable();
                all.dedup();
                all
            }
            _ => self.cx.out.traits.candidates_by(trait_def, key, sub),
        };
        for imp in candidates {
            if imp == skip {
                continue;
            }
            let (self_def, tref) = {
                let i = &self.cx.out.traits.impls[imp as usize];
                (i.self_def, i.tref)
            };
            let types = &self.cx.out.types;
            let headers = types.list(tref.targs);
            if headers.len() != goal.len()
                || !headers
                    .iter()
                    .zip(goal)
                    .all(|(&h, &g)| may_match(types, h, g, 0))
            {
                continue;
            }
            let count = self.cx.impl_lifetime_count(self_def) as usize;
            if count > pool.len() {
                let Some(origin) = lazy else {
                    continue;
                };
                while pool.len() < count {
                    let r = self.fresh_region(node, origin);
                    pool.push(r);
                }
            }
            if count > 0 {
                let items: Vec<TyId> = self.cx.out.types.list(tref.targs).to_vec();
                for t in items {
                    self.cx.out.types.subst(
                        t,
                        Subst {
                            regions: Some(pool),
                            types: &[],
                        },
                    );
                }
            }
            self.probe_wheres(node, imp, goal, pool, lazy, depth);
        }
    }

    /// The where-clause goals impl `imp` meets once its header matches
    /// `goal`, each probed as [`Body::probe_headers`] under `pool`
    /// (`slice-iter-mut`'s `IntoIterator::into_iter` through `impl<I:
    /// Iterator> IntoIterator for I` proves `IM<'1, u8>: Iterator` under
    /// `IM<'3, T>`; PA26 loop 157 probe `l157/probes/f-f5`: `IM<'6>`).
    pub(super) fn probe_wheres(
        &mut self,
        node: NodeId,
        imp: u32,
        goal: &[TyId],
        pool: &mut Vec<Region>,
        lazy: Option<&'static str>,
        depth: u32,
    ) {
        const DEPTH: u32 = 4;
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        if depth >= DEPTH || self.cx.out.traits.preds_of(self_def).is_empty() {
            return;
        }
        let preds: Vec<TraitRef> = self
            .cx
            .out
            .traits
            .preds_of(self_def)
            .iter()
            .map(|p| p.tref)
            .collect();
        let targs: Vec<T> = goal.iter().map(|&g| T::canon(g)).collect();
        let mut nested: Vec<(u32, Vec<TyId>)> = Vec::new();
        self.inf.probe();
        if let Some(vars) = self.match_impl(imp, &targs) {
            for p in &preds {
                let items: Vec<TyId> = self.cx.out.types.list(p.targs).to_vec();
                let mut known = Vec::with_capacity(items.len());
                for t in items {
                    let inst = self.inf.instantiate(&mut self.cx.out.types, t, &vars);
                    match self.complete(inst) {
                        Some(c) => known.push(c),
                        None => break,
                    }
                }
                if known.len() == self.cx.out.types.list(p.targs).len() {
                    nested.push((p.def, known));
                }
            }
        }
        self.inf.rollback();
        for (def, known) in nested {
            self.probe_headers(node, (def, &known), pool, lazy, (NONE, depth + 1));
        }
    }
}

/// Whether impl header type `h` (its parameters and regions open) may meet
/// goal type `g` in the reference's candidate rejection: structurally, an
/// array and a slice alike, lengths and regions ignored (PA26 loop 159
/// probes `l159/h/h4.rs`: `&'a W<S2>` is no candidate for `&'1 W<S1>`;
/// fixture `mutable-array`: `&'a mut [T]` is one for `&'1 mut [u8; 2]`).
fn may_match(types: &super::ty::Types, h: TyId, g: TyId, depth: u32) -> bool {
    const DEPTH: u32 = 16;
    if depth > DEPTH || h == g {
        return true;
    }
    let all = |xs: super::ty::List, ys: super::ty::List| {
        let (xs, ys) = (types.list(xs), types.list(ys));
        xs.len() == ys.len()
            && xs
                .iter()
                .zip(ys)
                .all(|(&x, &y)| may_match(types, x, y, depth + 1))
    };
    match (types.kind(h), types.kind(g)) {
        (
            TyKind::Param { .. }
            | TyKind::ConstParam { .. }
            | TyKind::Projection { .. }
            | TyKind::Opaque { .. },
            _,
        ) => true,
        (_, TyKind::Param { .. } | TyKind::Projection { .. } | TyKind::Opaque { .. }) => true,
        (
            TyKind::Reference {
                mutable: a,
                referent: x,
                ..
            },
            TyKind::Reference {
                mutable: b,
                referent: y,
                ..
            },
        )
        | (
            TyKind::Pointer {
                mutable: a,
                pointee: x,
            },
            TyKind::Pointer {
                mutable: b,
                pointee: y,
            },
        ) => a == b && may_match(types, x, y, depth + 1),
        (
            TyKind::Array { elem: x, .. } | TyKind::ArrayN { elem: x, .. } | TyKind::Slice(x),
            TyKind::Array { elem: y, .. } | TyKind::ArrayN { elem: y, .. } | TyKind::Slice(y),
        ) => may_match(types, x, y, depth + 1),
        (
            TyKind::Adt {
                def: a, targs: xs, ..
            },
            TyKind::Adt {
                def: b, targs: ys, ..
            },
        ) => a == b && all(xs, ys),
        (TyKind::Tuple(xs), TyKind::Tuple(ys)) => all(xs, ys),
        _ => super::traits::head_key(types, h) == super::traits::head_key(types, g),
    }
}
