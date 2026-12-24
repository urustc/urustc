//! Return-position `impl Trait` in trait methods.
//!
//! A trait method's `impl Bounds` result is an opaque declaration of its
//! own (a trait result, [`super::opaque::Opaque::trait_result`]) over the
//! method's parameters, `Self` first. Each impl method refines it: the
//! part of the impl method's result at the opaque's place (its own
//! opaque result, or any type) is the impl's implementation of it
//! ([`Implementation`]), which must meet the declaration's bounds under
//! the impl method's environment (rustc's `compare_impl_method` for the
//! synthesized associated type, E0277 reported as the stronger
//! requirement). A use whose `Self` selects an impl reads that
//! implementation.

use super::body::Body;
use super::infer::T;
use super::opaque::Implementation;
use super::traits::TraitRef;
use super::ty::{List, Subst, TyId, TyKind};
use super::variance::push_children;
use super::{Cx, TResult, Typed};
use crate::names::{FxMap, NONE};

/// An impl method's own opaque result capturing a method lifetime its
/// trait result excludes (`use<Self>`).
pub(super) const EXCESS_CAPTURE: &str =
    "implementation result captures a lifetime excluded by the trait";

/// The deepest type structure the refinement walk follows.
const DEPTH: u32 = 64;

impl Cx<'_> {
    /// The trait-result opaque declarations of trait method `declared`.
    pub(super) fn trait_results(&self, declared: u32) -> Vec<u32> {
        let decls = &self.out.opaques.decls;
        self.owned_opaques(declared)
            .into_iter()
            .filter(|&id| decls[id as usize].trait_result)
            .collect()
    }

    /// `theirs` with each application of a trait result in `ids` replaced
    /// by the part of `mine` in its place, each pair pushed to `found`.
    /// Interns (the caller rolls back).
    pub(super) fn refine_trait_results(
        &mut self,
        theirs: TyId,
        mine: TyId,
        ids: &[u32],
        found: &mut Vec<(u32, TyId)>,
        depth: u32,
    ) -> TyId {
        if depth > DEPTH || !self.out.types.has_opaques(theirs) {
            return theirs;
        }
        let types = &self.out.types;
        let kind =
            match (types.kind(theirs), types.kind(mine)) {
                (TyKind::Opaque { id, .. }, _) if ids.contains(&id) => {
                    found.push((id, mine));
                    return mine;
                }
                (
                    TyKind::Function {
                        binders,
                        is_unsafe,
                        c_abi,
                        params,
                        result,
                    },
                    TyKind::Function {
                        params: q,
                        result: r,
                        ..
                    },
                ) => {
                    let Some(params) = self.refine_lists(params, q, ids, found, depth) else {
                        return theirs;
                    };
                    let params = self.out.types.list(params).to_vec();
                    let result = self.refine_trait_results(result, r, ids, found, depth + 1);
                    let binders = u32::from(binders);
                    let types = &mut self.out.types;
                    return types.function_abi(binders, &params, result, is_unsafe, c_abi);
                }
                (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                    (self.refine_lists(x, y, ids, found, depth)).map(TyKind::Tuple)
                }
                (
                    TyKind::Adt { def, args, targs },
                    TyKind::Adt {
                        def: d, targs: y, ..
                    },
                ) if def == d => (self.refine_lists(targs, y, ids, found, depth))
                    .map(|targs| TyKind::Adt { def, args, targs }),
                (
                    TyKind::Dynamic {
                        shape,
                        args,
                        targs,
                        region,
                    },
                    TyKind::Dynamic {
                        shape: s, targs: y, ..
                    },
                ) if shape == s => {
                    (self.refine_lists(targs, y, ids, found, depth)).map(|targs| TyKind::Dynamic {
                        shape,
                        args,
                        targs,
                        region,
                    })
                }
                (
                    TyKind::Reference {
                        mutable,
                        region,
                        referent,
                    },
                    TyKind::Reference {
                        mutable: m,
                        referent: r,
                        ..
                    },
                ) if mutable == m => Some(TyKind::Reference {
                    mutable,
                    region,
                    referent: self.refine_trait_results(referent, r, ids, found, depth + 1),
                }),
                (
                    TyKind::Pointer { mutable, pointee },
                    TyKind::Pointer {
                        mutable: m,
                        pointee: p,
                    },
                ) if mutable == m => Some(TyKind::Pointer {
                    mutable,
                    pointee: self.refine_trait_results(pointee, p, ids, found, depth + 1),
                }),
                (TyKind::Slice(x), TyKind::Slice(y)) => Some(TyKind::Slice(
                    self.refine_trait_results(x, y, ids, found, depth + 1),
                )),
                (
                    TyKind::Array {
                        elem,
                        len_lo,
                        len_hi,
                    },
                    TyKind::Array { elem: y, .. } | TyKind::ArrayN { elem: y, .. },
                ) => Some(TyKind::Array {
                    elem: self.refine_trait_results(elem, y, ids, found, depth + 1),
                    len_lo,
                    len_hi,
                }),
                (
                    TyKind::ArrayN { elem, len },
                    TyKind::Array { elem: y, .. } | TyKind::ArrayN { elem: y, .. },
                ) => Some(TyKind::ArrayN {
                    elem: self.refine_trait_results(elem, y, ids, found, depth + 1),
                    len,
                }),
                _ => None,
            };
        kind.map_or(theirs, |kind| self.out.types.intern(kind))
    }

    /// [`Self::refine_trait_results`] of each type of `theirs` by the one of
    /// `mine` in its place, `None` when they are not as many.
    fn refine_lists(
        &mut self,
        theirs: List,
        mine: List,
        ids: &[u32],
        found: &mut Vec<(u32, TyId)>,
        depth: u32,
    ) -> Option<List> {
        let types = &self.out.types;
        let (x, y) = (types.list(theirs).to_vec(), types.list(mine).to_vec());
        (x.len() == y.len()).then(|| {
            let items = (x.into_iter().zip(y))
                .map(|(a, b)| self.refine_trait_results(a, b, ids, found, depth + 1));
            let items: Vec<TyId> = items.collect();
            self.out.types.intern_list(&items)
        })
    }

    /// Records impl method `own`'s implementations of trait method
    /// `declared`'s trait results (its signature matched), under trait
    /// application `tref`.
    pub(super) fn record_trait_results(&mut self, declared: u32, own: u32, tref: TraitRef) {
        let ids = self.trait_results(declared);
        if ids.is_empty() {
            return;
        }
        let sig = |cx: &Self, def: u32| match cx.out.types.kind(cx.out.def_ty[def as usize]) {
            TyKind::FnItem { sig, .. } => Some(sig),
            _ => None,
        };
        let (Some(theirs), Some(mine)) = (sig(self, declared), sig(self, own)) else {
            return;
        };
        let mark = self.out.types.mark();
        let args = self.trait_args_for(own, tref);
        let theirs = self.out.types.subst(
            theirs,
            Subst {
                regions: None,
                types: &args,
            },
        );
        let mut found = Vec::new();
        self.refine_trait_results(theirs, mine, &ids, &mut found, 0);
        self.out.types.rollback(mark);
        let at = self.out.traits.impl_member[&own];
        self.refine_nested_results(&args, at, &mut found);
        // The trait's lifetimes are the implementation's parent regions
        // (`impl-parent-lifetime`: none for `impl<'a> Make for S<'a>`).
        let self_def = self.out.traits.impls[at as usize].self_def;
        let parent_regions = self
            .out
            .traits
            .member_of
            .get(&declared)
            .map_or(0, |&d| self.out.traits.decls[d as usize].lifetimes);
        // The semantic view's template is the impl method's signature
        // over the trait method's own parameters.
        let printed = |cx: &mut Self, t: TyId| {
            if !cx.semantics {
                return t;
            }
            let mut terms: Vec<TyId> = cx.params_of(self_def).iter().map(|p| p.term).collect();
            let own_terms: Vec<TyId> = cx.member_own_terms(declared);
            terms.extend(own_terms);
            // In order (`shared-method-input`: `(opaque2<..>, opaque3<..>)`
            // interns `opaque2` first).
            cx.out.types.subst_in_order(
                t,
                Subst {
                    regions: None,
                    types: &terms,
                },
            )
        };
        // The impl method's signature over them binds nothing, as the
        // other views (`input-output-wf`: `fn(&'a T) -> &'a T`).
        if self.semantics
            && let Some((params, result, callable)) = self.signature_parts(own)
        {
            let params: Vec<TyId> = params.into_iter().map(|t| printed(self, t)).collect();
            let result = printed(self, result);
            self.out
                .types
                .function_abi(0, &params, result, callable.is_unsafe, callable.c_abi);
        }
        let regions = self.view_region_map(declared, own, tref);
        let mut quantified = Vec::new();
        for (id, part) in found {
            if self.out.opaques.implementation(self_def, id).is_some() {
                continue;
            }
            let ty = printed(self, part);
            self.out.opaques.implement(Implementation {
                owner: self_def,
                id,
                ty,
                template: part,
                parent_regions,
                regions: regions.clone(),
            });
            quantified.push((id, ty));
        }
        if self.semantics {
            self.conformance_instances(&quantified, tref, &regions);
        }
    }

    /// Adds to `found` the implementations of the trait results nested in
    /// the bounds of those there: for `impl Iterator<Item = impl Debug>`
    /// implemented by `Iter<'_, u8>` the inner one's is that iterator's
    /// `Item`. `args` are impl `at`'s types for the trait method's.
    fn refine_nested_results(&mut self, args: &[TyId], at: u32, found: &mut Vec<(u32, TyId)>) {
        let mut next = 0;
        while let Some(&(id, part)) = found.get(next) {
            next += 1;
            let nested = self.out.nested_opaques(id);
            if nested.is_empty() {
                continue;
            }
            let decl = &self.out.opaques.decls[id as usize];
            let (app, refs) = (decl.app, decl.refs.clone());
            let app = self.out.types.subst(
                app,
                Subst {
                    regions: None,
                    types: args,
                },
            );
            for r in refs {
                let Some((projection, value)) =
                    self.equality_instance_types(r, (args, app, part), &[])
                else {
                    continue;
                };
                if self.out.types.has_opaques(value) {
                    self.ready_projections(projection);
                    self.map_selected(projection);
                    let mine = self.with_records(|out| out.normalize_kept(projection, Some(at)));
                    self.refine_trait_results(value, mine, &nested, found, 0);
                }
            }
        }
    }

    /// Goal type `ty` of a trait result's bound with the trait results it
    /// names (an associated type's value) as impl `self_def` implements
    /// them.
    fn implemented_values(&mut self, self_def: u32, ty: TyId) -> TyId {
        if !self.out.types.has_trait_results(ty) {
            return ty;
        }
        let opaques = &self.out.opaques;
        let f = |_: &mut super::ty::Types, id: u32, _: TyId, _: &[TyId]| {
            opaques.implementation(self_def, id).map(|m| m.template)
        };
        self.out.types.map_opaques(ty, &f, 1)
    }

    /// The semantic view's quantifier instances of the trait results'
    /// quantified bounds an impl method's conformance proves: each over
    /// the trait result under the impl's application (the conformance
    /// view's), then over its implementation (`implemented`:
    /// declaration, printed type).
    fn conformance_instances(
        &mut self,
        implemented: &[(u32, TyId)],
        tref: TraitRef,
        regions: &[super::ty::Region],
    ) {
        let mut rows = Vec::new();
        for &(id, ty) in implemented {
            let decl = &self.out.opaques.decls[id as usize];
            if decl.quantified.is_empty() {
                continue;
            }
            let app = decl.app;
            let bounds = quantified_bounds(decl);
            let targs: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
            let s = Subst {
                regions: Some(regions),
                types: &targs,
            };
            let subject = self.out.types.subst(app, s);
            // An equality's row is its projection over the subject, its
            // binder's regions kept (`gat-result`: `<opaque<u16> as
            // Get>::V<'^0> == &'^0 u8`).
            let kept = Subst {
                regions: None,
                types: &targs,
            };
            for &(count, projection, b) in &bounds {
                let row = match (projection, b) {
                    (Some(x), super::semantic::Bound::Equal(v)) => (
                        count,
                        self.out.types.subst(x, kept),
                        super::semantic::Bound::Equal(self.out.types.subst(v, kept)),
                    ),
                    _ => (count, subject, b),
                };
                rows.push(row);
            }
            for &(count, projection, b) in &bounds {
                let row = match projection {
                    Some(x) => (count, self.self_replaced(x, app, ty), b),
                    None => (count, ty, b),
                };
                rows.push(row);
            }
        }
        self.out.quantified_instances.extend(rows);
    }

    /// Projection `x` with its `Self` `app` replaced by `ty`.
    fn self_replaced(&mut self, x: TyId, app: TyId, ty: TyId) -> TyId {
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.out.types.kind(x)
        else {
            return x;
        };
        let mut items: Vec<TyId> = self.out.types.list(targs).to_vec();
        if items.first() == Some(&app) {
            items[0] = ty;
        }
        let targs = self.out.types.intern_list(&items);
        self.out.types.intern(TyKind::Projection {
            def,
            owner,
            args,
            targs,
        })
    }

    /// The semantic view's types of an impl method's opaque implementation
    /// proving its trait results' quantified equalities from its own
    /// bounds (the reference's conformance, which keeps them): per
    /// quantified bound of `c` own lifetimes, opened at regions `1..=c`,
    /// each part's candidate takes `c` regions (an equality's trait part
    /// first, `c` more); an equality interns its opened projection and
    /// value, both `'static`, then the candidate's projection and value
    /// (`for<'a> Get<'a, A = &'a u8, B = &'a u16>` interns `<opaque as
    /// Get<'1>>::A`, `&'1 u8`, `'static` forms, `<opaque as Get<'4>>::A`,
    /// `&'4 u8`, then `B`'s at `'1` and `'6`).
    pub(super) fn conformance_equality_types(
        &mut self,
        self_def: u32,
        declared: u32,
        own: u32,
        tref: TraitRef,
    ) {
        // Only a quantified bound's (a scratch type is no type of the view).
        let ids: Vec<u32> = self
            .trait_results(declared)
            .into_iter()
            .filter(|&id| !self.out.opaques.decls[id as usize].quantified.is_empty())
            .collect();
        if ids.is_empty() {
            return;
        }
        let args = self.trait_args_for(own, tref);
        for id in ids {
            let Some(template) = self
                .out
                .opaques
                .implementation(self_def, id)
                .map(|m| m.template)
            else {
                continue;
            };
            if !matches!(self.out.types.kind(template), TyKind::Opaque { .. }) {
                continue;
            }
            let d = &self.out.opaques.decls[id as usize];
            let (app, refs, groups) = (d.app, d.refs.clone(), d.quantified.clone());
            let quantified = groups
                .iter()
                .flat_map(|g| &refs[g.1 as usize..g.2 as usize]);
            if !quantified
                .into_iter()
                .any(|r| self.out.traits.is_equality(r.def))
            {
                continue;
            }
            let app = self.out.types.subst(
                app,
                Subst {
                    regions: None,
                    types: &args,
                },
            );
            for (c, from, to) in groups {
                let mut next = 1 + c;
                for r in &refs[from as usize..to as usize] {
                    next += c;
                    if !self.out.traits.is_equality(r.def) {
                        continue;
                    }
                    let inst: Vec<super::ty::Region> =
                        (next..next + c).map(super::ty::Region::var).collect();
                    next += c;
                    let opened: Vec<super::ty::Region> =
                        (1..=c).map(super::ty::Region::var).collect();
                    let open = self.equality_instance_types(*r, (&args, app, template), &opened);
                    if let Some((projection, value)) = open {
                        self.out.types.static_regions(projection);
                        self.out.types.static_regions(value);
                    }
                    self.equality_instance_types(*r, (&args, app, template), &inst);
                }
            }
        }
    }

    /// Equality `r` (environment form, over `args`, `Self` `app` read as
    /// `ty`) with its own regions `regions`: its projection, then its
    /// value, interned.
    fn equality_instance_types(
        &mut self,
        r: TraitRef,
        (args, app, ty): (&[TyId], TyId, TyId),
        regions: &[super::ty::Region],
    ) -> Option<(TyId, TyId)> {
        let decl = *self.out.traits.assoc_of.get(&r.def)?;
        let owner = self.out.traits.decls[decl as usize].def;
        let open = |x: super::ty::Region, depth: u32| match super::quantified::local_slot(x, depth)
        {
            Some(i) => regions.get(i as usize).copied().unwrap_or(x),
            None => x,
        };
        let types = &mut self.out.types;
        let items: Vec<TyId> = types.list(r.targs).to_vec();
        let (&value, inputs) = items.split_last()?;
        let mut memo = FxMap::default();
        let inputs: Vec<TyId> = inputs
            .iter()
            .map(|&t| {
                let t = types.subst(
                    t,
                    Subst {
                        regions: None,
                        types: args,
                    },
                );
                match t == app {
                    true => ty,
                    false => {
                        super::declproof::map_outer::<true, true>(types, t, 0, &open, &mut memo)
                    }
                }
            })
            .collect();
        let raws: Vec<u32> = types
            .list(r.args)
            .iter()
            .map(|&a| open(super::ty::Region::from_raw(a), 0).raw())
            .collect();
        let (raws, targs) = (types.intern_list(&raws), types.intern_list(&inputs));
        let projection = types.intern(TyKind::Projection {
            def: r.def,
            owner,
            args: raws,
            targs,
        });
        let value = types.subst(
            value,
            Subst {
                regions: None,
                types: args,
            },
        );
        let value = super::declproof::map_outer::<true, true>(types, value, 0, &open, &mut memo);
        Some((projection, value))
    }

    /// Whether impl method `own`'s opaque implementation of one of trait
    /// method `declared`'s trait results captures one of its own
    /// lifetimes that the trait result does not (the impl's lifetimes
    /// come with `Self`). rustc equates the two signatures with the impl
    /// method's late-bound lifetimes as inference variables, so one the
    /// trait's inputs give `'static` or a captured lifetime at each of
    /// its positions is that lifetime (`fn f<'a>(x: &'a u8) -> impl Copy`
    /// for `fn f<'a>(x: &'static u8) -> impl Copy + use<Self>`).
    pub(super) fn excess_result_captures(
        &mut self,
        declared: u32,
        own: u32,
        tref: TraitRef,
    ) -> bool {
        let ids = self.trait_results(declared);
        if ids.is_empty() {
            return false;
        }
        let Some(&at) = self.out.traits.impl_member.get(&own) else {
            return false;
        };
        let (self_def, parent) = {
            let i = &self.out.traits.impls[at as usize];
            (i.self_def, i.lifetimes)
        };
        let map = self.view_region_map(declared, own, tref);
        for id in ids {
            let types = &self.out.types;
            let Some(m) = self.out.opaques.implementation(self_def, id) else {
                continue;
            };
            let TyKind::Opaque { args: mine, .. } = types.kind(m.template) else {
                continue;
            };
            let TyKind::Opaque { args: theirs, .. } =
                types.kind(self.out.opaques.decls[id as usize].app)
            else {
                continue;
            };
            let allowed: Vec<super::ty::Region> = types
                .list(theirs)
                .iter()
                .filter_map(|&raw| super::ty::Region::from_raw(raw).as_bound())
                .filter_map(|(_, i)| map.get(i as usize).copied())
                .collect();
            let excess: Vec<u32> = types
                .list(mine)
                .iter()
                .map(|&raw| super::ty::Region::from_raw(raw))
                .filter(|r| !allowed.contains(r))
                .filter_map(|r| r.as_bound())
                .filter(|&(_, j)| j >= parent)
                .map(|(_, j)| j)
                .collect();
            if excess.is_empty() {
                continue;
            }
            let mark = self.out.types.mark();
            let equated = self.late_equated((declared, own, at), tref, theirs, &excess);
            self.out.types.rollback(mark);
            if !equated {
                return true;
            }
        }
        false
    }

    /// Whether each late-bound lifetime of impl method `own` in `js`
    /// (signature numbering) stands, at every position of its inputs,
    /// where trait method `declared`'s inputs under application `tref`
    /// of impl `at` name `'static`, a lifetime among `captured` (the
    /// trait result's, in the trait's numbering) or one of the impl's,
    /// which come with `Self` and the trait's arguments (`r: &str` for
    /// `r: Req` in `impl Service<&str> for Echo`), and at one at least.
    fn late_equated(
        &mut self,
        (declared, own, at): (u32, u32, u32),
        tref: TraitRef,
        captured: super::ty::List,
        js: &[u32],
    ) -> bool {
        use super::ty::Region;
        let generics = self.out.generics_of(own).0;
        let early = generics.iter().filter(|p| p.early).count() as u32;
        let (Some((theirs, _, _)), Some((mine, _, _))) =
            (self.signature_parts(declared), self.signature_parts(own))
        else {
            return false;
        };
        if js.iter().any(|&j| j < early) || theirs.len() != mine.len() {
            return false;
        }
        let (map, _) = self.contract_map(declared, own, tref);
        let parent = self.out.traits.impls[at as usize].lifetimes;
        let allowed: Vec<Region> = self
            .out
            .types
            .list(captured)
            .iter()
            .filter_map(|&raw| Region::from_raw(raw).as_bound())
            .filter_map(|(_, i)| map.get(i as usize).copied())
            .chain([Region::STATIC])
            .collect();
        let args = self.trait_to_impl(own, tref);
        let s = Subst {
            regions: Some(&map),
            types: &args,
        };
        let mut stack: Vec<(TyId, TyId, u32)> = Vec::with_capacity(mine.len());
        for (a, b) in theirs.into_iter().zip(mine) {
            let [a, b] = [self.out.types.subst(a, s), b].map(|t| {
                self.ready_projections(t);
                self.map_selected(t);
                self.with_records(|out| out.normalize_kept(t, Some(at)))
            });
            stack.push((a, b, 0));
        }
        let types = &self.out.types;
        let mut found = vec![false; js.len()];
        let mut pair = |a: Region, b: Region, depth: u32| -> bool {
            let Some(k) = js.iter().position(|&j| b.as_bound() == Some((depth, j))) else {
                return true;
            };
            found[k] = true;
            match a.as_bound() {
                Some((d, i)) => {
                    d == depth && (i < parent || allowed.contains(&Region::bound(0, i)))
                }
                None => a == Region::STATIC,
            }
        };
        let pairs = |x: super::ty::List, y: super::ty::List| -> Vec<(u32, u32)> {
            types
                .list(x)
                .iter()
                .copied()
                .zip(types.list(y).iter().copied())
                .collect()
        };
        while let Some((a, b, depth)) = stack.pop() {
            match (types.kind(a), types.kind(b)) {
                (
                    TyKind::Reference {
                        region: r,
                        referent: x,
                        ..
                    },
                    TyKind::Reference {
                        region: s,
                        referent: y,
                        ..
                    },
                ) => {
                    if !pair(r, s, depth) {
                        return false;
                    }
                    stack.push((x, y, depth));
                }
                (
                    TyKind::Adt {
                        def,
                        args: r,
                        targs: x,
                    },
                    TyKind::Adt {
                        def: d,
                        args: s,
                        targs: y,
                    },
                )
                | (
                    TyKind::Projection {
                        def,
                        args: r,
                        targs: x,
                        ..
                    },
                    TyKind::Projection {
                        def: d,
                        args: s,
                        targs: y,
                        ..
                    },
                ) if def == d => {
                    for (p, q) in pairs(r, s) {
                        if !pair(Region::from_raw(p), Region::from_raw(q), depth) {
                            return false;
                        }
                    }
                    stack.extend(pairs(x, y).into_iter().map(|(p, q)| (p, q, depth)));
                }
                (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                    stack.extend(pairs(x, y).into_iter().map(|(p, q)| (p, q, depth)))
                }
                (
                    TyKind::Function {
                        params: x,
                        result: r,
                        ..
                    },
                    TyKind::Function {
                        params: y,
                        result: s,
                        ..
                    },
                ) => {
                    stack.extend(pairs(x, y).into_iter().map(|(p, q)| (p, q, depth + 1)));
                    stack.push((r, s, depth + 1));
                }
                (
                    TyKind::Dynamic {
                        shape,
                        args: r,
                        targs: x,
                        region: a,
                    },
                    TyKind::Dynamic {
                        shape: t,
                        args: s,
                        targs: y,
                        region: b,
                    },
                ) if types.same_erased_shape(shape, t) => {
                    let under = depth + types.object_level(types.list(t));
                    let same = pair(a, b, depth)
                        && pairs(r, s)
                            .into_iter()
                            .all(|(p, q)| pair(Region::from_raw(p), Region::from_raw(q), under));
                    if !same {
                        return false;
                    }
                    stack.extend(pairs(x, y).into_iter().map(|(p, q)| (p, q, under)));
                }
                (TyKind::Array { elem: x, .. }, TyKind::Array { elem: y, .. })
                | (TyKind::ArrayN { elem: x, .. }, TyKind::ArrayN { elem: y, .. })
                | (TyKind::Slice(x), TyKind::Slice(y))
                | (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. }) => {
                    stack.push((x, y, depth))
                }
                _ => {}
            }
        }
        found.into_iter().all(|f| f)
    }

    /// The outlives requirements of trait method `declared`'s trait
    /// results on impl method `own`'s implementations, their lifetimes
    /// by `region` in the contract's coordinates.
    pub(super) fn trait_result_outlives(
        &self,
        declared: u32,
        own: u32,
        region: &dyn Fn(super::ty::Region) -> super::ty::Region,
    ) -> Vec<super::Predicate> {
        let ids = self.trait_results(declared);
        let Some(&at) = self.out.traits.impl_member.get(&own) else {
            return Vec::new();
        };
        let self_def = self.out.traits.impls[at as usize].self_def;
        let mut out = Vec::new();
        for id in ids {
            let Some(m) = self.out.opaques.implementation(self_def, id) else {
                continue;
            };
            for &r in &self.out.opaques.decls[id as usize].outlives {
                out.push(super::Predicate {
                    subject: super::Subject::Type(m.template),
                    bound: region(r),
                });
            }
        }
        out
    }

    /// Impl method `own`'s implementations of trait method `declared`'s
    /// trait results in its contract's coordinates: the regions of the
    /// trait method's lifetimes by `region`, the impl method's early
    /// lifetimes as themselves. One naming another lifetime of the impl
    /// method's is left out.
    pub(super) fn contract_implementations(
        &mut self,
        declared: u32,
        own: u32,
        region: &dyn Fn(super::ty::Region) -> super::ty::Region,
    ) -> Vec<TyId> {
        use super::ty::Region;
        let ids = self.trait_results(declared);
        let Some(&at) = self.out.traits.impl_member.get(&own) else {
            return Vec::new();
        };
        let self_def = self.out.traits.impls[at as usize].self_def;
        let early: Vec<Option<Region>> = self
            .out
            .generics_of(own)
            .0
            .iter()
            .enumerate()
            .filter(|(_, p)| p.early)
            .map(|(i, _)| Some(Region::bound(0, i as u32)))
            .collect();
        let mut out = Vec::new();
        for id in ids {
            let Some(m) = self.out.opaques.implementation(self_def, id) else {
                continue;
            };
            let (template, slots) = (m.template, m.regions.clone());
            let mut regions = early.clone();
            for (i, slot) in slots.iter().enumerate() {
                if let Some((0, j)) = slot.as_bound() {
                    let j = j as usize;
                    regions.resize(regions.len().max(j + 1), None);
                    regions[j] = Some(region(Region::bound(0, i as u32)));
                }
            }
            let fill =
                |r: Region| -> Vec<Region> { regions.iter().map(|s| s.unwrap_or(r)).collect() };
            let (kept, marked) = (fill(Region::STATIC), fill(Region::AUTOREF));
            let found = self.out.types.subst(
                template,
                Subst {
                    regions: Some(&kept),
                    types: &[],
                },
            );
            if found
                == self.out.types.subst(
                    template,
                    Subst {
                        regions: Some(&marked),
                        types: &[],
                    },
                )
            {
                out.push(found);
            }
        }
        out
    }

    /// The trait's arguments under the impl's application `tref`, then
    /// impl method `own`'s own type and const parameters.
    fn trait_args_for(&self, own: u32, tref: TraitRef) -> Vec<TyId> {
        let mut args: Vec<TyId> = self.out.types.list(tref.targs).to_vec();
        args.extend(self.member_own_terms(own));
        args
    }

    /// Member function `def`'s own type and const parameters' terms.
    fn member_own_terms(&self, def: u32) -> Vec<TyId> {
        let all = self.params_of(def);
        let parent = all.len() - self.own_param_count(def);
        all[parent..].iter().map(|p| p.term).collect()
    }

    /// Whether impl `self_def`'s method `own`'s implementations of trait
    /// method `declared`'s trait results meet their bounds: each trait
    /// bound and its equalities under `env` (the impl's and the trait
    /// method's predicates), and the built-in ones.
    pub(super) fn keeps_trait_results(
        &mut self,
        self_def: u32,
        declared: u32,
        own: u32,
        tref: TraitRef,
        env: &[TraitRef],
    ) -> TResult<bool> {
        let ids = self.trait_results(declared);
        if ids.is_empty() {
            return Ok(true);
        }
        let args = self.trait_args_for(own, tref);
        let (file, node, _) = self.item_of(own);
        for id in ids {
            let Some(template) = self
                .out
                .opaques
                .implementation(self_def, id)
                .map(|m| m.template)
            else {
                continue;
            };
            let (app, refs) = {
                let d = &self.out.opaques.decls[id as usize];
                (d.app, d.refs.clone())
            };
            let bits = self
                .out
                .records
                .opaque_bits
                .get(id as usize)
                .copied()
                .unwrap_or(0)
                & (super::adt::COPY | super::adt::CLONE);
            if bits != 0 && !self.meets_builtin_in(own, template, bits) {
                return Ok(false);
            }
            // An opaque implementation meets the bounds it publishes.
            let mut env: Vec<TraitRef> = env.to_vec();
            if matches!(self.out.types.kind(template), TyKind::Opaque { .. }) {
                env.extend(self.out.opaque_refs(template));
            }
            // The bounds over the impl's parameters, the trait result its
            // implementation (numbered as the impl method's parameters:
            // `T` for `fn make<T: G<V = u8>>(t: T) -> impl G<V = u8>`).
            let app = self.out.types.subst(
                app,
                Subst {
                    regions: None,
                    types: &args,
                },
            );
            for r in refs {
                let goal: Vec<TyId> = self.out.types.list(r.targs).to_vec();
                let goal: Vec<TyId> = goal
                    .into_iter()
                    .map(|t| {
                        let t = self.out.types.subst(
                            t,
                            Subst {
                                regions: None,
                                types: &args,
                            },
                        );
                        match t == app {
                            true => template,
                            false => self.implemented_values(self_def, t),
                        }
                    })
                    .collect();
                // An equality's projection normalizes to its value (rustc's
                // `check_type_bounds`: `impl G<V = u16>` or `u8` with `type
                // V = u16` for `impl G<V = u8>`, E0271). A quantified
                // bound's own regions are placeholders: `impl V<'static>
                // for u8` does not implement `impl for<'a> V<'a>`
                // (`missing-quantifier`, rustc's leak check in
                // `compare_impl_method`).
                if super::quantified::ref_has_local(&self.out.types, &r) {
                    let regions: Vec<super::ty::Region> = self
                        .out
                        .types
                        .list(r.args)
                        .iter()
                        .map(|&a| super::ty::Region::from_raw(a))
                        .collect();
                    let (proved, holds) = self.prove_placeholders(
                        &env,
                        vec![(r.def, goal, regions)],
                        (file, node),
                        &[],
                    )?;
                    if proved && !holds {
                        return Err(self.error(file, node, super::family::METHOD_CONTRACT));
                    }
                    if !proved {
                        return Ok(false);
                    }
                    continue;
                }
                if !self.proves(&env, r.def, &goal, &[], 0, file, node)? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// `ty` (a use's signature, its regions kept) with each trait result
    /// application whose `Self` selects an impl replaced by that impl's
    /// implementation under the application's regions (rustc normalizes
    /// the synthesized projection with its arguments, so the region
    /// check sees what the implementation captures: `<u8 as
    /// Make>::make(&x)` for `fn make<'a>(x: &'a u8) -> impl Copy +
    /// use<>` holds no loan of `x`).
    pub(super) fn select_trait_results_keeping(&mut self, ty: TyId) -> TyId {
        if !self.out.types.has_trait_results(ty) {
            return ty;
        }
        let mut map: FxMap<TyId, TyId> = FxMap::default();
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            if !types.has_trait_results(t) || map.contains_key(&t) {
                continue;
            }
            match types.kind(t) {
                TyKind::Opaque { id, targs, .. } => {
                    if types
                        .list(targs)
                        .iter()
                        .any(|&a| types.has_trait_results(a))
                    {
                        stack.extend_from_slice(types.list(targs));
                    } else if types.is_trait_result(id) {
                        let found = self.keep_trait_result(t).unwrap_or(t);
                        map.insert(t, found);
                    }
                }
                kind => push_children(types, kind, &mut stack),
            }
        }
        map.retain(|k, v| k != v);
        if map.is_empty() {
            return ty;
        }
        let f = |_: &mut super::ty::Types, _: u32, app: TyId, _: &[TyId]| map.get(&app).copied();
        self.out.types.map_opaques(ty, &f, 1)
    }

    /// The implementation trait result application `app` selects (as
    /// [`Typed::resolve_trait_result`]) with its regions: an impl lifetime
    /// by the trait method lifetime it implements (the application's
    /// argument in the declaration's place) or else by the goal's header
    /// regions, the implementation's other regions by the trait method's.
    /// `None` when the implementation names a region the application
    /// does not give (a lifetime the trait result excludes).
    fn keep_trait_result(&mut self, app: TyId) -> Option<TyId> {
        use super::ty::Region;
        let TyKind::Opaque { id, args, targs } = self.out.types.kind(app) else {
            return None;
        };
        let parent = self.out.types.opaque_order.get(&id)?.0 as usize;
        let (owner, declared) = {
            let d = &self.out.opaques.decls[id as usize];
            (d.owner, d.app)
        };
        let &decl = self.out.traits.member_of.get(&owner)?;
        let trait_def = self.out.traits.decls[decl as usize].def;
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        let self_ty = *items.first()?;
        if items.len() < parent
            || self.out.types.has_params(self_ty)
            || matches!(
                self.out.types.kind(self_ty),
                TyKind::Opaque { .. } | TyKind::Projection { .. }
            )
        {
            return None;
        }
        let (imp, matched) = self.out.select_concrete(trait_def, &items[..parent])?;
        let self_def = self.out.traits.impls[imp as usize].self_def;
        let m = self.out.opaques.implementation(self_def, id)?;
        let (template, slots) = (m.template, m.regions.clone());
        let TyKind::Opaque { args: places, .. } = self.out.types.kind(declared) else {
            return None;
        };
        let (places, given) = (
            self.out.types.list(places).to_vec(),
            self.out.types.list(args).to_vec(),
        );
        if places.len() != given.len() {
            return None;
        }
        let (mut regions, mut out) = self.out.header_bindings(imp, &items[..parent], &matched)?;
        for (i, slot) in slots.iter().enumerate() {
            let Some((0, j)) = slot.as_bound() else {
                continue;
            };
            let at = places
                .iter()
                .position(|&p| Region::from_raw(p) == Region::bound(0, i as u32));
            if let Some(k) = at {
                let j = j as usize;
                regions.resize(regions.len().max(j + 1), None);
                regions[j] = Some(Region::from_raw(given[k]));
            }
        }
        out.extend_from_slice(&items[parent..]);
        // A region the application does not give fails the substitution
        // twice over (`'static`, then a marker).
        let fill = |r: Region| -> Vec<Region> { regions.iter().map(|s| s.unwrap_or(r)).collect() };
        let (kept, marked) = (fill(Region::STATIC), fill(Region::AUTOREF));
        let found = self.out.types.subst(
            template,
            Subst {
                regions: Some(&kept),
                types: &out,
            },
        );
        let again = self.out.types.subst(
            template,
            Subst {
                regions: Some(&marked),
                types: &out,
            },
        );
        (found == again).then_some(found)
    }
}

impl Body<'_, '_> {
    /// The type a use's application of trait result `id` over arguments
    /// `targs` (the trait's, `Self` first, then the method's own; the
    /// method's may still be open) normalizes to: the implementation of
    /// the unique impl its complete `Self` selects, over that impl's
    /// arguments and the method's own (rustc's projection of the
    /// synthesized associated type, `[?T; 0]` deciding `?T` from its
    /// use). A rigid `Self` (a parameter, opaque or projection), an impl
    /// without an override (the trait's default body) or no unique impl
    /// keeps the application.
    pub(super) fn trait_result_target(
        &mut self,
        id: u32,
        (targs, args): (&[T], super::ty::List),
        proved: bool,
    ) -> Option<T> {
        let (imp, parent) = self.result_impl(id, targs)?;
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        let (template, own, declared) = {
            let m = self.cx.out.opaques.implementation(self_def, id)?;
            (
                m.template,
                m.regions.len() as u32 - m.parent_regions.min(m.regions.len() as u32),
                m.ty,
            )
        };
        let mut vars = self.match_impl(imp, &targs[..parent])?;
        vars.extend_from_slice(&targs[parent..]);
        if proved
            && let Some(t) =
                self.result_proof_target(imp, &vars, (template, own), (id, targs, args), parent)
        {
            return Some(t);
        }
        if proved {
            self.opened_result((template, declared), own, &vars);
        }
        Some(
            self.inf
                .instantiate(&mut self.cx.out.types, template, &vars),
        )
    }

    /// The semantic view's normal form of a settled use's trait result
    /// `id` proved again over its now complete `targs` and `args` (its
    /// proof open, an impl without lifetimes): the implementation under
    /// the proof's openings, then under the callee's binder, interned
    /// (`shared-method-input`: `opaque2<'5, u8>`, `opaque2<'^0, u8>`
    /// after the application `opaque0<'^0, u8, u8>`).
    pub(super) fn reproved_result(&mut self, id: u32, targs: &[T]) {
        let Some((imp, parent)) = self.result_impl(id, targs) else {
            return;
        };
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        if self.cx.impl_lifetime_count(self_def) != 0 {
            return;
        }
        let Some((template, own, declared)) =
            self.cx.out.opaques.implementation(self_def, id).map(|m| {
                (
                    m.template,
                    m.regions.len() as u32 - m.parent_regions.min(m.regions.len() as u32),
                    m.ty,
                )
            })
        else {
            return;
        };
        let Some(mut vars) = self.match_impl(imp, &targs[..parent]) else {
            return;
        };
        vars.extend_from_slice(&targs[parent..]);
        let Some(closed) = vars
            .iter()
            .map(|&v| self.complete(v))
            .collect::<Option<Vec<TyId>>>()
        else {
            return;
        };
        self.opened_result((template, declared), own, &vars);
        self.cx.out.types.subst(
            template,
            Subst {
                regions: None,
                types: &closed,
            },
        );
    }

    /// The semantic view's implementation `template` of a use's trait
    /// result under its open proof's binder openings (`own` method
    /// lifetimes, an impl without lifetimes) and its arguments `vars`
    /// when complete (else over the trait method's own parameters, as
    /// `declared`), interned: the reference meets the definition there
    /// first, as a family member's ([`Body::family_regions`]).: `<u8 as
    /// A>::f(&n)` for `fn f<'a>(x: &'a u8) -> (impl Copy + 'a, impl Copy
    /// + 'a)` interns `opaque3<'2>` (the second result's proof opening
    /// `'2`) before the call's types: `opaque3<'2, u8>` for `f::<u8>`;
    /// `shared-method-input`: `opaque3<'2, T>` while `T` is open.
    fn opened_result(&mut self, (template, declared): (TyId, TyId), own: u32, vars: &[T]) {
        if !self.cx.semantics || self.inf.probing() || !self.proving() {
            return;
        }
        let openings = self.proof_openings();
        if openings.is_empty() {
            return;
        }
        let opened: Vec<super::ty::Region> = (0..own)
            .map(|k| super::ty::Region::bound(0, k))
            .map(|r| openings.iter().find(|o| o.0 == r).map_or(r, |o| o.1))
            .collect();
        match vars
            .iter()
            .map(|&v| self.complete(v))
            .collect::<Option<Vec<TyId>>>()
        {
            Some(closed) => self.cx.out.types.subst(
                template,
                Subst {
                    regions: Some(&opened),
                    types: &closed,
                },
            ),
            None => self.cx.out.types.subst(
                declared,
                Subst {
                    regions: Some(&opened),
                    types: &[],
                },
            ),
        };
    }

    /// `Self` type `t` of a trait result's application once an impl may
    /// be selected by it: its head is known and no alias or parameter,
    /// its arguments maybe open (rustc's: `Some(0.5).items().next()` for
    /// `impl<T> Items for Option<T>` before the float is decided).
    fn result_self(&mut self, t: T) -> Option<T> {
        if self.rigid_self(t) {
            return None;
        }
        match self.complete(t) {
            Some(known) => Some(T::canon(known)),
            None => {
                let t = self.inf.shallow(t);
                (!self.inf.is_var(t)).then_some(t)
            }
        }
    }

    /// Whether trait result `Self` type `t` is a parameter, a projection
    /// or an opaque type, the last one's arguments maybe open: its
    /// applications stay as they are.
    fn rigid_self(&mut self, t: T) -> bool {
        match self.complete(t) {
            Some(known) => matches!(
                self.cx.out.types.kind(known),
                TyKind::Param { .. } | TyKind::Opaque { .. } | TyKind::Projection { .. }
            ),
            None => self.inf.is_local_opaque(t),
        }
    }

    /// Whether a use's application of trait result `id` over `targs`,
    /// some of them open, stays itself: no impl implements it for a rigid
    /// `Self`, and an impl that keeps the trait's default body has none.
    pub(super) fn keeps_result(&mut self, id: u32, targs: &[T]) -> bool {
        let Some(&first) = targs.first() else {
            return false;
        };
        if self.rigid_self(first) {
            return true;
        }
        let Some((imp, _)) = self.result_impl(id, targs) else {
            return false;
        };
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        self.cx.out.opaques.implementation(self_def, id).is_none()
    }

    /// The unique impl a use's application of trait result `id` over
    /// `targs` selects through its `Self` ([`Body::result_self`]), with
    /// the count of the trait's arguments among `targs`.
    fn result_impl(&mut self, id: u32, targs: &[T]) -> Option<(u32, usize)> {
        let (owner, parent) = {
            let d = &self.cx.out.opaques.decls[id as usize];
            (d.owner, self.cx.out.types.opaque_order.get(&id)?.0 as usize)
        };
        let self_ty = self.result_self(*targs.first()?)?;
        let decl = *self.cx.out.traits.member_of.get(&owner)?;
        let trait_def = self.cx.out.traits.decls[decl as usize].def;
        let parent = parent.min(targs.len());
        let mut viable = Vec::new();
        for imp in self.goal_candidates(trait_def, Some(self_ty)) {
            self.inf.probe();
            let matched = self.match_impl(imp, &targs[..parent]).is_some();
            self.inf.rollback();
            if matched {
                viable.push(imp);
            }
        }
        match viable.as_slice() {
            &[imp] => Some((imp, parent)),
            _ => None,
        }
    }

    /// The semantic view's rows of a use's application of trait result
    /// `id` (over `targs`, lifetimes `args`) that settles as itself
    /// because the impl its `Self` selects keeps the trait's default body:
    /// each lifetime argument equal to itself, all of them twice
    /// (`S.make()` for `fn make(&self) -> impl Value { 7u8 }` records `'1
    /// = '1` twice; `fn make(&self, y: &'b u8)` records `'1 = '1`, `'2 =
    /// '2`, then both again; an impl's override records them once, not
    /// here).
    pub(super) fn default_result_rows(&mut self, id: u32, targs: &[T], args: super::ty::List) {
        // The callee signature's application under its binder is no use.
        let free = |r: &u32| super::ty::Region::from_raw(*r).as_bound().is_none();
        if !self.cx.semantics
            || self.inf.probing()
            || args == super::ty::List::EMPTY
            || !self.cx.out.types.list(args).iter().all(free)
        {
            return;
        }
        let Some((imp, _)) = self.result_impl(id, targs) else {
            return;
        };
        let self_def = self.cx.out.traits.impls[imp as usize].self_def;
        if self.cx.out.opaques.implementation(self_def, id).is_some() {
            return;
        }
        let body = (self.file, self.root.index());
        let regions: Vec<u32> = self.cx.out.types.list(args).to_vec();
        for _ in 0..2 {
            for &r in &regions {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: r,
                    right: r,
                });
            }
        }
    }

    /// The semantic view's normal form of use's trait result `id` over
    /// `targs` and `args` (its proof open) through impl `imp` (arguments
    /// `vars`) with lifetimes, implemented as `template` (`own` method
    /// lifetimes after the impl's): a `quantified-proof` region per impl
    /// lifetime, the impl's trait arguments interned under them, the
    /// goal's application, the goal's regions equal to the header's
    /// (goal first), and the implementation under them; the normal form
    /// maps them to the goal's (`impl-parent-lifetime`: `S<'4>`, `&'4
    /// u8`, then `&'1 u8`; `trait-parent-lifetime`). `None` otherwise,
    /// as [`Body::quantified_proof`](super::assoc) for associated types.
    fn result_proof_target(
        &mut self,
        imp: u32,
        vars: &[T],
        (template, own): (TyId, u32),
        (id, targs, args): (u32, &[T], super::ty::List),
        parent: usize,
    ) -> Option<T> {
        use super::ty::Region;
        if !self.cx.semantics || self.inf.probing() || !self.proving() {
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
        let goal: Vec<TyId> = targs[..parent]
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<_>>()?;
        let node = self.open_proof_use()?;
        let fresh: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(node, "quantified-proof"))
            .collect();
        let mut regions = fresh.clone();
        regions.extend((0..own).map(|k| Region::bound(0, k)));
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
                super::semantic::region_pairs(&self.cx.out.types, i, g, &mut pairs);
            }
        }
        if let Some(items) = targs
            .iter()
            .map(|&t| self.complete(t))
            .collect::<Option<Vec<TyId>>>()
        {
            let list = self.cx.out.types.intern_list(&items);
            self.cx.out.types.intern(TyKind::Opaque {
                id,
                args,
                targs: list,
            });
        }
        let given: Vec<Region> = self
            .cx
            .out
            .types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        pairs.extend(
            self.cx
                .instantiate_regions(tref.args, Some(&fresh))
                .into_iter()
                .zip(given),
        );
        for &(q, g) in &pairs {
            let g = self.opened(g);
            self.proof_relation(false, g, q);
        }
        let v = self.cx.out.types.subst(template, s);
        let inst = self.inf.instantiate(&mut self.cx.out.types, v, vars);
        let Some(under) = self.complete(inst) else {
            return Some(inst);
        };
        let (mut from, mut to) = (Vec::new(), Vec::new());
        for (q, g) in pairs {
            if fresh.contains(&q) && !from.contains(&q) {
                from.push(q);
                to.push(g);
            }
        }
        Some(T::canon(self.cx.out.types.map_vars(under, &from, &to)))
    }
}

impl Typed {
    /// `ty` with each trait result application over concrete arguments
    /// (none of them a trait result) whose `Self` selects an impl
    /// replaced by that impl's implementation, or the trait's default
    /// body's where the impl keeps it (the concrete phases' reveal of a
    /// generic caller's `T::make()` once `T` is known; `regional` and
    /// `None` as [`Opaques::applied`](super::opaque::Opaques::applied)'s).
    pub(super) fn select_trait_results(&mut self, ty: TyId, regional: bool) -> Option<TyId> {
        if !self.types.has_trait_results(ty) {
            return Some(ty);
        }
        let mut map: FxMap<TyId, TyId> = FxMap::default();
        let mut stack = vec![ty];
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        while let Some(t) = stack.pop() {
            if !self.types.has_trait_results(t) || seen.insert(t, ()).is_some() {
                continue;
            }
            let types = &self.types;
            match types.kind(t) {
                TyKind::Opaque { id, targs, .. } => {
                    let inner = types
                        .list(targs)
                        .iter()
                        .any(|&a| types.has_trait_results(a));
                    if inner {
                        stack.extend_from_slice(types.list(targs));
                    } else if types.is_trait_result(id)
                        && let Some(found) = self.resolve_trait_result(t, regional)
                    {
                        if found == NONE {
                            return None;
                        }
                        map.insert(t, found);
                    }
                }
                TyKind::FnItem { sig, targs, .. } => {
                    stack.push(sig);
                    stack.extend_from_slice(types.list(targs));
                }
                kind => push_children(types, kind, &mut stack),
            }
        }
        if map.is_empty() {
            return Some(ty);
        }
        let f = |_: &mut super::ty::Types, _: u32, app: TyId, _: &[TyId]| map.get(&app).copied();
        // (A constructor's signature in its item maps a level less.)
        Some((self.types).map_opaques(ty, &f, super::opaque::REVEAL_DEPTH))
    }

    /// The implementation trait result application `app` selects: its
    /// `Self` concrete, the impl its trait arguments select, that impl's
    /// override's template under the impl's arguments and the method's
    /// own, else the hidden type of the trait's default body.
    pub(super) fn resolve_trait_result(&mut self, app: TyId, regional: bool) -> Option<TyId> {
        let TyKind::Opaque { targs, .. } = self.types.kind(app) else {
            return None;
        };
        let items: Vec<TyId> = self.types.list(targs).to_vec();
        if self.types.has_params(*items.first()?) {
            return None;
        }
        self.select_trait_result(app)?
            .or_else(|| (self.opaques).applied(&mut self.types, app, &items, regional))
    }

    /// The impl trait result application `app`'s `Self` selects (a
    /// nominal head, its parameters rigid: `Z<U>` selects `impl<V> A for
    /// Z<V>`) and that impl's implementation under its arguments and the
    /// method's own, `None` when the impl keeps the trait's default body.
    pub(super) fn select_trait_result(&mut self, app: TyId) -> Option<Option<TyId>> {
        let TyKind::Opaque { id, targs, .. } = self.types.kind(app) else {
            return None;
        };
        let parent = self.types.opaque_order.get(&id)?.0 as usize;
        let owner = self.opaques.decls[id as usize].owner;
        let &decl = self.traits.member_of.get(&owner)?;
        let trait_def = self.traits.decls[decl as usize].def;
        let args: Vec<TyId> = self.types.list(targs).to_vec();
        let self_ty = *args.first()?;
        if args.len() < parent
            || matches!(
                self.types.kind(self_ty),
                TyKind::Param { .. } | TyKind::Opaque { .. } | TyKind::Projection { .. }
            )
        {
            return None;
        }
        let (imp, mut out) = self.select_concrete(trait_def, &args[..parent])?;
        let self_def = self.traits.impls[imp as usize].self_def;
        let Some(template) = self
            .opaques
            .implementation(self_def, id)
            .map(|m| m.template)
        else {
            return Some(None);
        };
        out.extend_from_slice(&args[parent..]);
        Some(Some(self.types.subst(
            template,
            Subst {
                regions: None,
                types: &out,
            },
        )))
    }
}

/// Opaque declaration `d`'s quantified bounds as instance rows: each
/// trait bound (environment form) and each built-in one over the
/// application (no projection), each equality over its projection, with
/// its own lifetime count.
pub(super) fn quantified_bounds(
    d: &super::opaque::Opaque,
) -> Vec<(u32, Option<TyId>, super::semantic::Bound)> {
    let mut out = Vec::new();
    let mut rows = d
        .bounds
        .iter()
        .zip(&d.foralls)
        .filter(|(_, f)| f.is_some())
        .map(|(b, _)| *b);
    for &(count, from, to) in &d.quantified {
        if from == to {
            if let Some((_, b)) = rows.next() {
                out.push((count, None, b));
            }
            continue;
        }
        for r in &d.refs[from as usize..to as usize] {
            match rows.next() {
                Some((x, b @ super::semantic::Bound::Equal(_))) => out.push((count, Some(x), b)),
                _ => out.push((count, None, super::semantic::Bound::Trait(*r))),
            }
        }
    }
    out
}
