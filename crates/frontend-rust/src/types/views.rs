//! Signature forms the semantic view's type table holds (PA19), interned
//! where the reference elaborates them (only for that view, so earlier
//! type tables keep their numbering, except where noted):
//!
//! - a function's or tuple constructor's early view, right after its
//!   signature: each early-bound lifetime as `bound(1, k)` (`k` its
//!   declaration ordinal among the early ones), each late-bound one as
//!   `bound(0, j)` (`j` its ordinal among the late ones), binding only
//!   the late ones;
//! - per trait impl method, after every signature: the trait method's
//!   signature under the impl's application with its late-bound
//!   lifetimes liberated, then the impl method's own with its late-bound
//!   lifetimes as fresh inference regions `region:1..` (rustc's
//!   `compare_method_predicate_entailment`);
//! - a trait impl's target with its regions erased, at its header (in
//!   every mode: trait impls are PA19's).

use super::foreign::Callable;
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind};
use super::{Cx, FxMap};

/// Lifetime `r` of a signature's own binder as `s` maps it.
fn applied_region(r: Region, s: Subst) -> Region {
    let mapped = r.as_bound().filter(|b| b.0 == 0);
    (mapped.zip(s.regions))
        .and_then(|((_, at), map)| map.get(at as usize).copied())
        .unwrap_or(r)
}

impl Cx<'_> {
    /// The region arguments of a function's or constructor's declared
    /// item type. The semantic view keeps it distinct from a use that
    /// instantiates the item at its own parameters (which prints its
    /// arguments, `dispatch-default-required`): a marker no use carries,
    /// a bound region no binder reaches (a use's lifetime arguments may
    /// be `[static]`, `specialization/static-application`).
    pub(super) fn declared_item_args(&mut self) -> List {
        if self.semantics {
            let marker = self
                .out
                .types
                .intern_list(&[Region::bound(0x3fff, 0xffff).raw()]);
            self.out.types.item_marker = marker;
            marker
        } else {
            List::EMPTY
        }
    }

    /// Interns the early view of function `def`'s signature; `declared`
    /// are its lifetimes (owner's first) in declaration order with their
    /// binder indices.
    pub(super) fn intern_early_view(
        &mut self,
        def: u32,
        declared: &[(u32, u32)],
        binders: u32,
        params: &[TyId],
        result: TyId,
        callable: Callable,
    ) {
        // A Drop impl's method keeps PA17's dedicated path (no view).
        if !(self.semantics || self.types_view) || self.drops.members.contains_key(&def) {
            return;
        }
        let early: Vec<bool> = self
            .out
            .generics_of(def)
            .0
            .iter()
            .map(|p| p.early)
            .collect();
        let mut map: Vec<Option<Region>> = vec![None; early.len()];
        let mut next = 0;
        for &(_, index) in declared {
            if let Some(slot) = map.get_mut(index as usize)
                && early[index as usize]
                && slot.is_none()
            {
                *slot = Some(Region::bound(1, next));
                next += 1;
            }
        }
        let mut late = 0;
        // A late lifetime only projections name is `'static` (PA21
        // `required/different-methods-intersect`: `fn g<'b>(x:
        // Self::Out<'b>)` views as `fn(Self::Out<'static>)`).
        let unconstrained = self.unconstrained_late.get(&def).copied().unwrap_or(0);
        let map: Vec<Region> = map
            .iter()
            .zip(&early)
            .enumerate()
            .map(|(i, (slot, &is_early))| match (slot, is_early) {
                (Some(r), _) => *r,
                (None, true) => {
                    next += 1;
                    Region::bound(1, next - 1)
                }
                (None, false) if i < 64 && unconstrained & (1 << i) != 0 => Region::STATIC,
                (None, false) => {
                    late += 1;
                    Region::bound(0, late - 1)
                }
            })
            .collect();
        // Only the signature's binder is bound: a late lifetime no
        // signature type names is not counted.
        let bound = early.iter().take(binders as usize).filter(|&&e| !e).count() as u32
            - unconstrained.count_ones();
        self.intern_view(bound, params, result, callable, &map, &[]);
    }

    /// Records which of function `def`'s first `binders` lifetimes are
    /// late and named only inside projections (`unused`: no input,
    /// output or bound names them), which constrain nothing (rustc's
    /// `ConstrainedCollector`); semantic views only.
    pub(super) fn record_unconstrained_late(
        &mut self,
        def: u32,
        binders: u32,
        unused: impl Fn(u32) -> bool,
    ) {
        if !(self.semantics || self.types_view) {
            return;
        }
        // Associated functions only: a free function's view keeps such a
        // lifetime bound (PA21 `gat-values/quantified-equality`; probes
        // `/tmp/l131/C/p/b.rs` free, `e.rs`, `f.rs`, `h.rs` methods).
        let traits = &self.out.traits;
        if !(traits.member_of.contains_key(&def)
            || traits.impl_member.contains_key(&def)
            || self.out.inherent.members.contains_key(&def))
        {
            return;
        }
        let unconstrained = (0..binders.min(64))
            .filter(|&i| unused(i))
            .fold(0u64, |m, i| m | 1 << i);
        if unconstrained != 0 {
            self.unconstrained_late.insert(def, unconstrained);
        }
    }

    /// Records free function `def`'s early lifetimes' declaration ranks
    /// in binder order when the two orders differ: its binder numbers
    /// lifetimes as its signature names them, and a path's lifetime
    /// arguments (written or fresh `item-argument` regions) follow the
    /// declaration (PA20 loop 124 `erased-input-lifetime`: `f<'a, 'b:
    /// 'a, ..>(x: <&'b T as P<'a>>::Value)` takes `'1` for `'a`, `'2`
    /// for `'b`; `b1`..`b4`). `declared` lists the lifetimes in
    /// declaration order with their binder indices.
    pub(super) fn record_early_order(&mut self, def: u32, declared: &[(u32, u32)]) {
        let traits = &self.out.traits;
        if traits.member_of.contains_key(&def)
            || traits.impl_member.contains_key(&def)
            || self.out.inherent.members.contains_key(&def)
        {
            return;
        }
        let early: Vec<bool> = self
            .out
            .generics_of(def)
            .0
            .iter()
            .map(|p| p.early)
            .collect();
        let decl: Vec<u32> = declared
            .iter()
            .map(|&(_, i)| i)
            .filter(|&i| early.get(i as usize) == Some(&true))
            .collect();
        if decl.windows(2).all(|w| w[0] < w[1]) {
            return;
        }
        let mut binder = decl.clone();
        binder.sort_unstable();
        let ranks: Vec<u32> = binder
            .iter()
            .filter_map(|b| decl.iter().position(|x| x == b))
            .map(|k| k as u32)
            .collect();
        self.early_decl.insert(def, ranks);
    }

    /// Function `def`'s early lifetime arguments `decl` (in declaration
    /// order) in its binder order ([`Cx::record_early_order`]).
    pub(super) fn early_in_binder_order(&self, def: u32, decl: Vec<Region>) -> Vec<Region> {
        match self.early_decl.get(&def) {
            Some(ranks) if ranks.len() == decl.len() => {
                ranks.iter().map(|&k| decl[k as usize]).collect()
            }
            _ => decl,
        }
    }

    /// Function `def`'s early lifetime arguments `binder` (in its binder
    /// order) in declaration order, as its item lists them.
    pub(super) fn early_in_declaration_order(&self, def: u32, binder: &[Region]) -> Vec<Region> {
        match self.early_decl.get(&def) {
            Some(ranks) if ranks.len() == binder.len() => {
                let mut decl = binder.to_vec();
                for (j, &k) in ranks.iter().enumerate() {
                    decl[k as usize] = binder[j];
                }
                decl
            }
            _ => binder.to_vec(),
        }
    }

    /// Interns a tuple constructor's early view: every aggregate
    /// lifetime is early bound.
    pub(super) fn intern_constructor_view(&mut self, count: u32, params: &[TyId], result: TyId) {
        if !(self.semantics || self.types_view) || count == 0 {
            return;
        }
        let map: Vec<Region> = (0..count).map(|i| Region::bound(1, i)).collect();
        let rust = Callable {
            c_abi: super::ty::Conv::Rust,
            is_unsafe: false,
        };
        self.intern_view(0, params, result, rust, &map, &[]);
    }

    /// Whether `parts` of trait method `declared`'s signature name one of
    /// the method's own late-bound lifetimes.
    fn names_own_late(&self, declared: u32, mut parts: impl Iterator<Item = TyId>) -> bool {
        let lifetimes = self.out.generics_of(declared).0;
        let early = lifetimes.iter().take_while(|p| p.early).count() as u32;
        lifetimes.len() as u32 > early
            && parts.any(|t| super::conform::names_late(&self.out.types, t, early))
    }

    /// Trait type `ty` applied by `s`, trait impl `imp`'s application,
    /// with the trait's own projections (no family's) as `imp`'s
    /// definitions, interning no form of theirs.
    fn applied_definitions(&mut self, ty: TyId, imp: u32, s: Subst) -> TyId {
        let types = &self.out.types;
        if !types.has_projections(ty) {
            return self.out.types.subst(ty, s);
        }
        let kind = match types.kind(ty) {
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let args = self.applied_regions(args, s);
                let targs = self.applied_list(targs, imp, s);
                let i = &self.out.traits.impls[imp as usize];
                if (owner, args, targs) == (i.tref.def, i.tref.args, i.tref.targs) {
                    let defined = i.assoc.iter().find(|m| m.0 == def);
                    if let Some(&t) = defined.and_then(|m| self.out.traits.assoc_ty.get(&m.1)) {
                        return t;
                    }
                }
                TyKind::Projection {
                    def,
                    owner,
                    args,
                    targs,
                }
            }
            TyKind::Tuple(items) => TyKind::Tuple(self.applied_list(items, imp, s)),
            TyKind::Adt { def, args, targs } => {
                let args = self.applied_regions(args, s);
                let targs = self.applied_list(targs, imp, s);
                TyKind::Adt { def, args, targs }
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region: applied_region(region, s),
                referent: self.applied_definitions(referent, imp, s),
            },
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.applied_definitions(elem, imp, s),
                len_lo,
                len_hi,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.applied_definitions(elem, imp, s)),
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.applied_definitions(pointee, imp, s),
            },
            TyKind::Function {
                binders: 0,
                is_unsafe,
                c_abi,
                params,
                result,
            } if !types.has_regions(ty) => TyKind::Function {
                binders: 0,
                is_unsafe,
                c_abi,
                params: self.applied_list(params, imp, s),
                result: self.applied_definitions(result, imp, s),
            },
            _ => return self.out.types.subst(ty, s),
        };
        self.out.types.intern(kind)
    }

    /// The lifetimes `args` as `s` maps them.
    fn applied_regions(&mut self, args: List, s: Subst) -> List {
        let args: Vec<u32> = (self.out.types.list(args).iter())
            .map(|&r| applied_region(Region::from_raw(r), s).raw())
            .collect();
        self.out.types.intern_list(&args)
    }

    /// [`Cx::applied_definitions`] of each of `items`, the last first as
    /// a substitution takes them.
    fn applied_list(&mut self, items: List, imp: u32, s: Subst) -> List {
        let mut items: Vec<TyId> = self.out.types.list(items).to_vec();
        for t in items.iter_mut().rev() {
            *t = self.applied_definitions(*t, imp, s);
        }
        self.out.types.intern_list(&items)
    }

    /// Interns `fn(params) -> result` under region map `regions` and type
    /// arguments `types`, binding `binders`.
    fn intern_view(
        &mut self,
        binders: u32,
        params: &[TyId],
        result: TyId,
        callable: Callable,
        regions: &[Region],
        types: &[TyId],
    ) -> TyId {
        let s = Subst {
            regions: Some(regions),
            types,
        };
        let params: Vec<TyId> = params.iter().map(|&t| self.out.types.subst(t, s)).collect();
        let result = self.out.types.subst(result, s);
        let Callable { c_abi, is_unsafe } = callable;
        self.out
            .types
            .function_abi(binders, &params, result, is_unsafe, c_abi)
    }

    /// The parameters, result, calling convention and safety of function
    /// `def`'s signature.
    pub(super) fn signature_parts(&self, def: u32) -> Option<(Vec<TyId>, TyId, Callable)> {
        self.item_signature_parts(self.out.def_ty[def as usize])
    }

    /// The parameters, result, calling convention and safety of function
    /// item type `item`'s signature.
    pub(super) fn item_signature_parts(&self, item: TyId) -> Option<(Vec<TyId>, TyId, Callable)> {
        let types = &self.out.types;
        let TyKind::FnItem { sig, .. } = types.kind(item) else {
            return None;
        };
        let TyKind::Function {
            params,
            result,
            is_unsafe,
            c_abi,
            ..
        } = types.kind(sig)
        else {
            return None;
        };
        Some((
            types.list(params).to_vec(),
            result,
            Callable { c_abi, is_unsafe },
        ))
    }

    /// The binder indices of member function `def`'s own early-bound
    /// lifetimes in declaration order.
    pub(super) fn own_early_indices(&self, def: u32) -> Vec<u32> {
        // An imported trait's method has its provider's flags, after its
        // trait's lifetimes (core's `Pattern::is_suffix_of<'a>`, whose
        // where-clause names `'a`); a stated library's has none (PA26).
        if self.k.defs[def as usize].file == crate::names::NONE {
            let traits = &self.out.traits;
            let Some(&t) = traits.member_of.get(&def) else {
                return Vec::new();
            };
            let parent = traits.decls[t as usize].lifetimes;
            return (0u32..)
                .zip(self.out.generics_of(def).0)
                .filter(|&(at, p)| at >= parent && p.early)
                .map(|(at, _)| at)
                .collect();
        }
        let (file, _, item) = self.item_of(def);
        let lifetimes = self.out.generics_of(def).0;
        self.lifetime_params(file, item.generics)
            .unwrap_or_default()
            .iter()
            .filter_map(|&(d, _)| lifetimes.iter().position(|p| p.def == d && p.early))
            .map(|at| at as u32)
            .collect()
    }

    /// The semantic view's [`Self::promised_projections`] of trait member
    /// `declared`'s trait predicates and equalities, before the member's
    /// conformance forms. (A quantified one's are
    /// [`Cx::conformance_equality_types`]'.)
    pub(super) fn promised_trait_projections(&mut self, declared: u32, own: u32, tref: TraitRef) {
        if !self.semantics {
            return;
        }
        let types = &self.out.types;
        let promised = self.out.traits.preds_of(declared).iter().map(|p| p.tref);
        let promised: Vec<TraitRef> = promised
            .filter(|p| !super::quantified::ref_has_local(types, p))
            .collect();
        let mut parts: Vec<TyId> = Vec::new();
        for p in promised {
            if self.out.traits.is_equality(p.def) {
                let (projection, value) = self.equality_parts(p);
                parts.extend([projection, value]);
            } else {
                parts.extend(self.out.types.list(p.targs));
            }
        }
        self.promised_projections(declared, own, tref, parts);
    }

    /// Interns the types among `parts`, of the predicates trait member
    /// `declared` promises impl member `own`, that name a projection:
    /// under the impl's application `tref`, then with its definitions,
    /// then in normal form (PA20 `member-requirements/written-selected`:
    /// `<Array<T, N> as Sequence<T>>::Len`, `N`). One the member's
    /// signature names takes its definition as the signature does.
    pub(super) fn promised_projections(
        &mut self,
        declared: u32,
        own: u32,
        tref: TraitRef,
        mut parts: Vec<TyId>,
    ) {
        parts.retain(|&t| self.out.types.has_projections(t));
        let Some(&imp) = self.out.traits.impl_member.get(&own) else {
            return;
        };
        if parts.is_empty() {
            return;
        }
        let signature = self
            .signature_parts(declared)
            .map(|(mut params, result, _)| {
                params.push(result);
                self.projections_in(params)
            });
        let applied = signature.unwrap_or_default();
        let map = self.view_region_map(declared, own, tref);
        // The member's own parameters stay the trait's.
        let args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let under = |regions, types| Subst { regions, types };
        for part in parts {
            let named = self.projections_in(vec![part]);
            let t = match named.keys().all(|p| applied.contains_key(p)) {
                true => self.applied_definitions(part, imp, under(Some(&map), &args)),
                false => {
                    let t = self.out.types.subst(part, under(Some(&map), &[]));
                    self.out.types.subst(t, under(None, &args))
                }
            };
            let t = self.own_definitions(t, imp);
            self.normalize_in(t, Some(imp));
        }
    }

    /// The projections `parts` name.
    pub(super) fn projections_in(&self, mut parts: Vec<TyId>) -> FxMap<TyId, ()> {
        let types = &self.out.types;
        let mut found: FxMap<TyId, ()> = FxMap::default();
        while let Some(t) = parts.pop() {
            if !types.has_projections(t) {
                continue;
            }
            if matches!(types.kind(t), TyKind::Projection { .. }) && found.insert(t, ()).is_some() {
                continue;
            }
            types.parts(t, &mut parts);
        }
        found
    }

    /// Interns the conformance forms of impl member `own` against trait
    /// member `declared` under the impl's application `tref` and type
    /// arguments `args`.
    pub(super) fn intern_conformance_views(
        &mut self,
        declared: u32,
        own: u32,
        tref: TraitRef,
        args: &[TyId],
    ) {
        if !(self.semantics || self.types_view) {
            return;
        }
        let (Some((theirs, their_result, their_unsafe)), Some((mine, my_result, my_unsafe))) =
            (self.signature_parts(declared), self.signature_parts(own))
        else {
            return;
        };
        let map = self.view_region_map(declared, own, tref);
        // The method's own type and const parameters stay the trait's.
        let args = &args[..args.len().min(self.out.types.list(tref.targs).len())];
        let imp = self.out.traits.impl_member.get(&own).copied();
        if let Some(imp) = imp {
            let parts = [&theirs[..], &[their_result]].concat();
            self.named_definition_wf(imp, parts);
        }
        // A trait signature takes the impl's definitions as it is
        // applied, so their projections are not listed (`fn c(self) ->
        // Self::K` for `P` is `fn(P) -> E`). PA21's view lists one
        // naming a late lifetime whose result is a projection as written
        // first (`fn d(&self) -> Self::K`, but not `-> G<Self::K>`), the
        // trait view a family's alone, and a source core's view each
        // (PA41 `source-field-autorefs`).
        let parts = [their_result].into_iter().chain(theirs.iter().copied());
        let bare = matches!(self.out.types.kind(their_result), TyKind::Projection { .. });
        let written = match self.semantics {
            true => {
                bare && (self.generic_semantics || self.is_family_projection(their_result))
                    && self.names_own_late(declared, parts)
            }
            false => self.source_core(),
        };
        let view = match imp.filter(|_| !written) {
            Some(imp) => {
                let s = Subst {
                    regions: Some(&map),
                    types: args,
                };
                let mut params = theirs.clone();
                for t in params.iter_mut().rev() {
                    *t = self.applied_definitions(*t, imp, s);
                }
                let result = self.applied_definitions(their_result, imp, s);
                let Callable { c_abi, is_unsafe } = their_unsafe;
                (self.out.types).function_abi(0, &params, result, is_unsafe, c_abi)
            }
            None => self.intern_view(0, &theirs, their_result, their_unsafe, &map, args),
        };
        // Without lifetimes the impl's signature is its own. Its written
        // signature is liberated first (early lifetimes as the view's
        // bound ones), its normal form after the view's (PA21
        // `method-noninjective`: `fn(&'1 X) -> <X as Lending>::Ref<'static>`,
        // then `fn(&'1 X) -> u32`; `erased-late-proven`, probes
        // `/tmp/l130/E/probes/e1*.rs`: `fn(<u8 as Q>::Out<'b0>)` for an
        // early `'a`). Only a family projection is listed as written
        // (`fn m(&self, i: Self::I)` is `fn(&'1 R<'a>, &'a u16)`;
        // `listing-rows/method.txt`).
        let my_flags: Vec<bool> = self
            .out
            .generics_of(own)
            .0
            .iter()
            .map(|p| p.early)
            .collect();
        let lifetimes = !my_flags.is_empty();
        let written = self
            .out
            .assoc
            .declared_fns
            .get(&own)
            .and_then(|&t| self.item_signature_parts(t))
            .filter(|(ps, r, _)| {
                !self.semantics || self.names_family_projection(ps.iter().chain([r]).copied())
            });
        let (normal_after, liberated) = match (&written, lifetimes) {
            (Some((ps, r, c)), true) => (
                true,
                Some(self.intern_liberated((declared, own), &my_flags, ps, *r, *c)),
            ),
            (_, true) => (
                false,
                Some(self.intern_liberated(
                    (declared, own),
                    &my_flags,
                    &mine,
                    my_result,
                    my_unsafe,
                )),
            ),
            _ => (false, None),
        };
        // Then the view normalized (PA21 probes `/tmp/l129/w/c*.rs`:
        // `fn(T) -> <u8 as Q>::Out` then `fn(T) -> u8`; `associated-value`:
        // `fn(&'b0 u8) -> u8` for `fn(&'b0 u8) -> <u8 as Get>::Item`): under
        // an impl without lifetimes its own projections as their
        // definitions, a family definition's own lifetimes first at fresh
        // regions after the liberated ones; else its normal form.
        let mut fresh = my_flags.iter().filter(|&&e| !e).count() as u32;
        if self.out.types.has_projections(view) {
            match imp {
                Some(imp) if self.out.traits.impls[imp as usize].lifetimes == 0 => {
                    let fresh = my_flags.iter().filter(|&&e| !e).count() as u32;
                    self.intern_family_definitions_at(view, fresh);
                    self.own_definitions(view, imp);
                }
                // An impl with lifetimes defines its own projections over
                // its header under them (reference probes: `impl<'a> Get
                // for First<'a> { type Item = &'a u8; .. }` views `fn(&'b1
                // First<'a>) -> &'a u8`).
                // A family's selection first ([`Cx::intern_header_definitions`]).
                Some(imp) if self.only_own_projections(view, imp) => {
                    self.intern_header_definitions(view, imp, &mut fresh);
                    self.own_definitions(view, imp);
                }
                _ => {
                    self.normalize_in(view, imp);
                }
            }
        } else if let (Some(w), Some(imp)) = (liberated, imp)
            && self.out.traits.impls[imp as usize].lifetimes == 0
            && self.out.types.has_projections(w)
        {
            // A view without projections leaves the liberated signature's
            // family definitions at fresh regions (probe `e13`: `&'2 u8`
            // for `fn(<u8 as Q>::Out<'b0>, &'1 u8)`).
            self.intern_family_definitions_at(w, my_flags.iter().filter(|&&e| !e).count() as u32);
        }
        // So is the liberated written signature's under an impl with
        // lifetimes (probes `c5`, `c7`: `W<'5>`, `W<'6>`, `&'6 u8`, then
        // `&'1 &'6 u8` for `<W<'b0> as Q>::Out<'1>`).
        if let (true, Some(w), Some(imp)) = (normal_after, liberated, imp)
            && self.out.traits.impls[imp as usize].lifetimes > 0
            && self.only_own_projections(w, imp)
        {
            self.intern_header_definitions(w, imp, &mut fresh);
        }
        if normal_after {
            self.intern_liberated((declared, own), &my_flags, &mine, my_result, my_unsafe);
        }
    }

    /// The plain types view's forms of trait impl `at`'s associated type
    /// equalities (`type B: Fu<O = Self::A>`), before its members': the
    /// bounded projection, the equality's over it, then the value, over
    /// the impl's header; an impl with lifetimes repeats them at fresh
    /// regions after `next`, each own projection selecting its header at
    /// the next ones (PA43 probes `h1n`..`h4n`, `h7`).
    pub(super) fn bound_equality_forms(&mut self, at: u32, mut next: u32) {
        let i = &self.out.traits.impls[at as usize];
        let (tref, count) = (i.tref, i.lifetimes);
        let Some(&t) = self.out.traits.of_def.get(&tref.def) else {
            return;
        };
        let declared = self.out.traits.decls[t as usize].assoc.clone();
        let equalities: Vec<TraitRef> = (declared.iter())
            .flat_map(|&d| self.out.traits.preds_of(d))
            .map(|p| p.tref)
            .filter(|p| self.out.traits.is_equality(p.def))
            .collect();
        let bound: Vec<Region> = (0..count).map(|k| Region::bound(0, k)).collect();
        for p in equalities {
            let projections = self.equality_forms(p, tref, &bound);
            if count == 0 {
                continue;
            }
            let mut fresh = || -> Vec<Region> {
                next += count;
                (next - count + 1..=next).map(Region::var).collect()
            };
            let opened = fresh();
            let headers: Vec<Vec<Region>> = (0..projections).map(|_| fresh()).collect();
            self.equality_forms(p, tref, &opened);
            let target = self.out.types.list(tref.targs)[0];
            for regions in headers {
                self.out.types.subst(
                    target,
                    Subst {
                        regions: Some(&regions),
                        types: &[],
                    },
                );
            }
        }
    }

    /// Interns associated equality `p` of header `tref`'s trait over the
    /// header at lifetimes `regions`: how many of its subject and value
    /// are the trait's own projections.
    fn equality_forms(&mut self, p: TraitRef, tref: TraitRef, regions: &[Region]) -> usize {
        let opened = Subst {
            regions: Some(regions),
            types: &[],
        };
        let items: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        let items: Vec<TyId> = (items.into_iter())
            .map(|t| self.out.types.subst(t, opened))
            .collect();
        let args: Vec<Region> = (self.out.types.list(tref.args).iter())
            .map(|&r| match Region::from_raw(r).as_bound() {
                Some((0, k)) => regions[k as usize],
                _ => Region::from_raw(r),
            })
            .collect();
        let header = Subst {
            regions: Some(&args),
            types: &items,
        };
        let parts: Vec<TyId> = self.out.types.list(p.targs).to_vec();
        let Some((&value, subject)) = parts.split_last() else {
            return 0;
        };
        let owner = self.out.traits.assoc_of[&p.def];
        let owner = self.out.traits.decls[owner as usize].def;
        let subject: Vec<TyId> = (subject.iter())
            .map(|&t| self.out.types.subst(t, header))
            .collect();
        let targs = self.out.types.intern_list(&subject);
        self.out.types.intern(TyKind::Projection {
            def: p.def,
            owner,
            args: p.args,
            targs,
        });
        let value = self.out.types.subst(value, header);
        let own = |t: TyId| matches!(self.out.types.kind(t), TyKind::Projection { owner, .. } if owner == tref.def);
        usize::from(subject.first().is_some_and(|&t| own(t))) + usize::from(own(value))
    }

    /// `ty` with trait impl `imp`'s own projections (over its target) as
    /// its definitions, their family arguments substituted (`imp` has no
    /// lifetimes of its own).
    fn own_definitions(&mut self, ty: TyId, imp: u32) -> TyId {
        if !self.out.types.has_projections(ty) {
            return ty;
        }
        let kind = self.out.types.kind(ty);
        let types = &self.out.types;
        let kind = match kind {
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let i = &self.out.traits.impls[imp as usize];
                let (ra, ta) = types.family_split(def, args, targs);
                let defined = i.assoc.iter().find(|m| m.0 == def).map(|m| m.1);
                // An impl with lifetimes: its header's trait lifetimes
                // ([`Cx::only_own_projections`]).
                let header = match i.lifetimes {
                    0 => ra == 0,
                    _ => types.list(args)[..ra] == *types.list(i.tref.args),
                };
                let mine = owner == i.tref.def
                    && types.list(targs)[..ta] == *types.list(i.tref.targs)
                    && header;
                let template = defined.and_then(|d| self.out.traits.assoc_ty.get(&d).copied());
                // A supertrait's projection under the same header, defined
                // by that trait's impl (`<Wrap as Deref>::Target` in
                // `impl DerefMut for Wrap`'s view is `Inner`; PA41
                // `source-field-autorefs`), both impls without lifetimes.
                if !mine && i.lifetimes == 0 && ra == 0 {
                    let header = &types.list(targs)[..ta];
                    let traits = &self.out.traits;
                    let other = (0..traits.impls.len() as u32).find(|&j| {
                        let o = &traits.impls[j as usize];
                        j != imp
                            && o.tref.def == owner
                            && o.lifetimes == 0
                            && *types.list(o.tref.targs) == *header
                            && o.assoc.iter().any(|m| m.0 == def)
                    });
                    if let Some(j) = other {
                        return self.own_definitions(ty, j);
                    }
                }
                match (mine, template) {
                    (true, Some(template)) => {
                        let regions: Vec<Region> = match i.lifetimes {
                            0 => types
                                .list(args)
                                .iter()
                                .map(|&r| Region::from_raw(r))
                                .collect(),
                            n => (0..n)
                                .map(|k| Region::bound(0, k))
                                .chain(types.list(args)[ra..].iter().map(|&r| Region::from_raw(r)))
                                .collect(),
                        };
                        let mut terms: Vec<TyId> =
                            self.params_of(i.self_def).iter().map(|p| p.term).collect();
                        terms.extend_from_slice(&types.list(targs)[ta..]);
                        return self.out.types.subst(
                            template,
                            Subst {
                                regions: Some(&regions),
                                types: &terms,
                            },
                        );
                    }
                    _ => return ty,
                }
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                let ps: Vec<TyId> = types.list(params).to_vec();
                let ps: Vec<TyId> = ps
                    .into_iter()
                    .map(|p| self.own_definitions(p, imp))
                    .collect();
                let result = self.own_definitions(result, imp);
                return self
                    .out
                    .types
                    .function_abi(binders as u32, &ps, result, is_unsafe, c_abi);
            }
            TyKind::Tuple(items) => {
                let items: Vec<TyId> = types.list(items).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.own_definitions(t, imp))
                    .collect();
                TyKind::Tuple(self.out.types.intern_list(&items))
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region,
                referent: self.own_definitions(referent, imp),
            },
            // An aggregate's type arguments (PA26 loop 157 `v/n`: `fn(&'b1
            // mut It<'b0, T>) -> Option<&'b0 T>` for `Option<Self::Item>`).
            TyKind::Adt { def, args, targs } => {
                let items: Vec<TyId> = types.list(targs).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|t| self.own_definitions(t, imp))
                    .collect();
                TyKind::Adt {
                    def,
                    args,
                    targs: self.out.types.intern_list(&items),
                }
            }
            _ => return ty,
        };
        self.out.types.intern(kind)
    }

    /// Whether every projection `ty` names is trait impl `imp`'s own:
    /// over its header (its trait lifetimes the header's, no family
    /// arguments), in parts [`Cx::own_definitions`] rewrites.
    fn only_own_projections(&self, ty: TyId, imp: u32) -> bool {
        let types = &self.out.types;
        let i = &self.out.traits.impls[imp as usize];
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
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
                    let (ra, ta) = types.family_split(def, args, targs);
                    let own = owner == i.tref.def
                        && types.list(targs).len() >= ta
                        && types.list(targs)[..ta] == *types.list(i.tref.targs)
                        && types.list(args)[..ra] == *types.list(i.tref.args)
                        && i.assoc.iter().any(|m| m.0 == def);
                    if !own {
                        return false;
                    }
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend_from_slice(types.list(items))
                }
                TyKind::Reference { referent, .. } => stack.push(referent),
                _ => return false,
            }
        }
        true
    }

    /// Interns impl `imp`'s selection (it has lifetimes) for each family
    /// projection `ty` names as the reference normalizes it, at fresh
    /// regions numbered after `fresh`: the impl's header at fresh
    /// lifetimes, the goal's trait arguments erased, then the definition,
    /// its own lifetimes the goal's (a bound one fresh) and the impl's
    /// fresh after them, its `Self` first (probes `/tmp/l130/E/probes/c*.rs`:
    /// `W<'2>`, `W<'4>`, `&'4 u8`, `&'3 &'4 u8` for `<W<'b0> as
    /// Q>::Out<'b1>` and `type Out<'a> = &'a &'p u8`).
    fn intern_header_definitions(&mut self, ty: TyId, imp: u32, fresh: &mut u32) {
        let (count, tref) = (
            self.out.traits.impls[imp as usize].lifetimes,
            self.out.traits.impls[imp as usize].tref,
        );
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Projection {
                    def, args, targs, ..
                } => {
                    let (ra, ta) = types.family_split(def, args, targs);
                    let given: Vec<Region> = types.list(args)[ra..]
                        .iter()
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let goal: Vec<TyId> = types.list(targs)[..ta].to_vec();
                    let defined = self.out.traits.impls[imp as usize]
                        .assoc
                        .iter()
                        .find(|m| m.0 == def)
                        .map(|m| m.1);
                    let Some(template) = defined
                        .and_then(|d| self.out.traits.assoc_ty.get(&d).copied())
                        .filter(|_| !given.is_empty())
                    else {
                        continue;
                    };
                    let mut next = |n: u32| -> Vec<Region> {
                        (0..n)
                            .map(|_| {
                                *fresh += 1;
                                Region::var(*fresh)
                            })
                            .collect()
                    };
                    let header = next(count);
                    let items: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
                    for &t in &items {
                        self.out.types.subst(
                            t,
                            Subst {
                                regions: Some(&header),
                                types: &[],
                            },
                        );
                    }
                    for &g in &goal {
                        self.out.types.static_regions(g);
                    }
                    let own: Vec<Region> = given
                        .iter()
                        .map(|&r| if r.as_var().is_some() { r } else { next(1)[0] })
                        .collect();
                    // The family's type arguments under its own lifetimes
                    // (`forwarding/method-nested`: `fn(&'b u8, &'3 u8)`).
                    let family: Vec<TyId> = self.out.types.list(targs)[ta..].to_vec();
                    let family: Vec<TyId> = family
                        .into_iter()
                        .map(|t| self.out.types.map_free(t, &given, &own))
                        .collect();
                    for &t in &family {
                        self.out.types.erase_regions(t);
                    }
                    let mut frame = next(count);
                    if let Some(&target) = items.first() {
                        self.out.types.subst(
                            target,
                            Subst {
                                regions: Some(&frame),
                                types: &[],
                            },
                        );
                    }
                    let opened: Vec<Region> = own
                        .iter()
                        .zip(&given)
                        .filter(|(_, g)| g.as_var().is_none())
                        .map(|(&o, _)| o)
                        .collect();
                    frame.extend(own);
                    let mut terms: Vec<TyId> = self
                        .params_of(self.out.traits.impls[imp as usize].self_def)
                        .iter()
                        .map(|p| p.term)
                        .collect();
                    terms.extend(family);
                    let value = self.out.types.subst(
                        template,
                        Subst {
                            regions: Some(&frame),
                            types: &terms,
                        },
                    );
                    // A family the value names is normalized in turn, a
                    // fresh region per own lifetime (probe `f1`: `'5` for
                    // `F::Ref<'3>`; `forwarding/method-distinct-preserved`),
                    // its type arguments under them where they were opened
                    // (`method-nested`: `fn(&'b u8, &'5 u8)`).
                    self.nested_family_inputs(value, &opened, fresh);
                }
                TyKind::Function { params, result, .. } => {
                    stack.push(result);
                    stack.extend(types.list(params).iter().rev());
                }
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(types.list(items).iter().rev())
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e) => stack.push(e),
                _ => {}
            }
        }
    }

    /// Opens the own lifetimes of the family projections `ty` names at
    /// fresh regions after `fresh`, their type arguments under them for
    /// the `opened` regions.
    fn nested_family_inputs(&mut self, ty: TyId, opened: &[Region], fresh: &mut u32) {
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            if !types.has_projections(t) {
                continue;
            }
            match types.kind(t) {
                TyKind::Projection {
                    def, args, targs, ..
                } => {
                    let (ra, ta) = types.family_split(def, args, targs);
                    let own = types.family_counts(def).0;
                    let given: Vec<Region> = types.list(args)[ra..]
                        .iter()
                        .take(own)
                        .map(|&r| Region::from_raw(r))
                        .collect();
                    let items: Vec<TyId> = types.list(targs).to_vec();
                    let (mut from, mut to) = (Vec::new(), Vec::new());
                    for k in 0..own {
                        *fresh += 1;
                        if let Some(&r) = given.get(k)
                            && opened.contains(&r)
                        {
                            from.push(r);
                            to.push(Region::var(*fresh));
                        }
                    }
                    if !from.is_empty() {
                        for &x in &items[ta.min(items.len())..] {
                            self.out.types.map_free(x, &from, &to);
                        }
                    }
                    stack.extend_from_slice(&items);
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(types.list(params));
                    stack.push(result);
                }
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend_from_slice(types.list(items))
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e) => stack.push(e),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                _ => {}
            }
        }
    }

    /// Interns the impl definitions of the family projections `ty` names
    /// with their own lifetimes as fresh regions numbered after `fresh`.
    fn intern_family_definitions_at(&mut self, ty: TyId, mut fresh: u32) {
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Projection { def, targs, .. } => {
                    let own = types.family_counts(def).0 as u32;
                    if own == 0 {
                        continue;
                    }
                    let Some(&s) = types.list(targs).first() else {
                        continue;
                    };
                    let Some(defined) = self.family_definition_for(def, s) else {
                        continue;
                    };
                    let parent = self
                        .out
                        .traits
                        .families
                        .get(&defined)
                        .map_or(0, |f| f.parent_regions);
                    let map: Vec<Region> = (0..parent)
                        .map(|_| Region::STATIC)
                        .chain((0..own).map(|_| {
                            fresh += 1;
                            Region::var(fresh)
                        }))
                        .collect();
                    if let Some(&template) = self.out.traits.assoc_ty.get(&defined) {
                        self.out.types.subst(
                            template,
                            Subst {
                                regions: Some(&map),
                                types: &[],
                            },
                        );
                    }
                }
                TyKind::Function { params, result, .. } => {
                    stack.push(result);
                    stack.extend(types.list(params).iter().rev());
                }
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend(types.list(items).iter().rev())
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e) => stack.push(e),
                _ => {}
            }
        }
    }

    /// The family definition of declaration `decl` for a
    /// `Self` type `s` (the impl whose target is `s`, its own parameters
    /// included: `captured-lending`'s `S<T>` interns `&'2 T`).
    fn family_definition_for(&self, decl: u32, s: TyId) -> Option<u32> {
        self.out.traits.impls.iter().find_map(|i| {
            let target = *self.out.types.list(i.tref.targs).first()?;
            if target != s {
                return None;
            }
            Some(i.assoc.iter().find(|m| m.0 == decl)?.1)
        })
    }

    /// Trait method `declared`'s lifetime slots in impl method `own`'s
    /// coordinates under trait application `tref`: the trait's by the
    /// impl's arguments, its own early ones by the impl method's, its
    /// late ones after the impl method's early ones.
    pub(super) fn view_region_map(&self, declared: u32, own: u32, tref: TraitRef) -> Vec<Region> {
        let trait_lifetimes = self
            .out
            .traits
            .member_of
            .get(&declared)
            .map_or(0, |&t| self.out.traits.decls[t as usize].lifetimes);
        let impl_args: Vec<u32> = self.out.types.list(tref.args).to_vec();
        let their_early = self.own_early_indices(declared);
        let my_early = self.own_early_indices(own);
        let flags: Vec<bool> = self
            .out
            .generics_of(declared)
            .0
            .iter()
            .map(|p| p.early)
            .collect();
        // A liberated late-bound lifetime is the impl method's own one at
        // its position after the impl's lifetimes.
        // The impl method's lifetimes are numbered early ones first (the
        // impl's, then its own), then its late ones, each in order
        // (`dispatch-early-method-lifetime`: `fn f<'a:'a>(&self, x: &'a
        // u8)` is `fn(&b1 u8, &b0 u8)`).
        let my_flags: Vec<bool> = self
            .out
            .generics_of(own)
            .0
            .iter()
            .map(|p| p.early)
            .collect();
        let my_early_count = my_flags.iter().filter(|&&e| e).count() as u32;
        let mut late = 0;
        let unconstrained = self.unconstrained_late.get(&declared).copied().unwrap_or(0);
        let mut map: Vec<Region> = (0..flags.len() as u32)
            .map(|i| match flags[i as usize] {
                false if i >= trait_lifetimes => {
                    late += 1;
                    match i < 64 && unconstrained & (1 << i) != 0 {
                        true => Region::STATIC,
                        false => Region::bound(0, my_early_count + late - 1),
                    }
                }
                _ => Region::bound(0, i),
            })
            .collect();
        for (i, slot) in map.iter_mut().enumerate().take(trait_lifetimes as usize) {
            *slot = impl_args
                .get(i)
                .map_or(Region::STATIC, |&raw| Region::from_raw(raw));
        }
        for (k, &at) in their_early.iter().enumerate() {
            if let (Some(slot), Some(&to)) = (map.get_mut(at as usize), my_early.get(k)) {
                *slot = Region::bound(0, early_rank(&my_flags, to));
            }
        }
        map
    }

    /// The impl method `own`'s signature `mine` with its late-bound
    /// lifetimes liberated as fresh regions, over trait method
    /// `declared`'s own type and const parameters.
    fn intern_liberated(
        &mut self,
        (declared, own): (u32, u32),
        my_flags: &[bool],
        mine: &[TyId],
        my_result: TyId,
        my_unsafe: Callable,
    ) -> TyId {
        let mut fresh = 0;
        let map: Vec<Region> = my_flags
            .iter()
            .enumerate()
            .map(|(i, &early)| {
                if early {
                    Region::bound(0, early_rank(my_flags, i as u32))
                } else {
                    fresh += 1;
                    Region::var(fresh)
                }
            })
            .collect();
        // Its own type and const parameters are the trait member's
        // (`bound-method-other-subject`).
        let theirs_params: Vec<TyId> = self.params_of(declared).iter().map(|p| p.term).collect();
        let mine_params: Vec<TyId> = self.params_of(own).iter().map(|p| p.term).collect();
        let trait_count = self.trait_param_count(declared);
        let own_count = theirs_params.len().saturating_sub(trait_count);
        let types: Vec<TyId> = match mine_params.len() >= own_count {
            true => {
                let impl_count = mine_params.len() - own_count;
                let mut types = mine_params[..impl_count].to_vec();
                types.extend_from_slice(&theirs_params[trait_count..]);
                types
            }
            false => Vec::new(),
        };
        self.intern_view(0, mine, my_result, my_unsafe, &map, &types)
    }

    /// Interns a trait impl target without type parameters with its
    /// regions (the impl's and its function binders') as `'static`, then
    /// its trait arguments likewise (PA21 `nested-callable`: `impl<'a>
    /// Read<fn(&'a u8)> for u8` interns `&'static u8`, `fn(&'static
    /// u8)`; reference probes `/tmp/l130/D/probes/z{3,5}`).
    pub(super) fn intern_erased_target(&mut self, targs: List) {
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        for t in items {
            if !self.out.types.has_params(t) {
                self.out.types.static_regions(t);
            }
        }
    }
}

/// The number of early lifetimes before position `at` of `flags` (each
/// lifetime's earliness, in order).
fn early_rank(flags: &[bool], at: u32) -> u32 {
    flags.iter().take(at as usize).filter(|&&e| e).count() as u32
}
