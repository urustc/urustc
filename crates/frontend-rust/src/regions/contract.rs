//! Impl method lifetime contracts: each trait impl method's
//! [`MethodContract`] is checked in its own graph before the bodies
//! (rustc compares impl methods while checking item well-formedness).
//!
//! The graph's universals are the contract's: the impl method's early
//! lifetimes and the trait method's liberated late ones; the impl
//! method's late lifetimes are fresh variables. The assumptions are the
//! contract's predicates and the implied bounds of the trait method's
//! signature; the requirements are the contract's, each trait parameter
//! type a subtype of the impl's, and the impl's result a subtype of the
//! trait's.

use super::Rx;
use super::graph::{self, CheckScratch, Rg};
use super::relate::Variance;
use super::rty::{self, RTy};
use crate::names::FxSet;
use crate::syntax::NodeId;
use crate::types::traits::{MethodContract, TraitRef};
use crate::types::ty::{Region, Subst, TyId, TyKind};
use crate::types::{Subject, TResult, TypeError};

const CONTRACT: &str = "implementation method lifetime contract does not satisfy trait: required lifetime does not outlive its target";

impl Rx<'_> {
    /// Checks every recorded impl method contract in record order.
    pub(super) fn contracts(&mut self, scratch: &mut CheckScratch) -> TResult<()> {
        let typed = self.typed;
        for c in &typed.traits.contracts {
            self.contract(c);
            let holds = !self.g.overflow && matches!(self.g.check(scratch), Ok(None));
            if !holds {
                let (file, node) = c.source;
                let span = self.k.files[file as usize]
                    .ast
                    .node(NodeId::from_index(node))
                    .span;
                return Err(TypeError::new(file, span.lo, CONTRACT));
            }
        }
        Ok(())
    }

    /// Builds contract `c`'s graph.
    fn contract(&mut self, c: &MethodContract) {
        let typed = self.typed;
        self.reset(c.universals);
        self.universe = 0;
        let source = c.source.1;
        // The impl method's late lifetimes are fresh; every other index
        // is its universal.
        let (params, _) = typed.generics_of(c.own);
        let space: Vec<Rg> = (0..c.universals)
            .map(|i| match params.get(i as usize) {
                Some(p) if !p.early => self.g.var(),
                _ => graph::universal(i),
            })
            .collect();
        let mut import = |r: Region, depth: u32| match r.as_bound() {
            Some((d, index)) if d == depth => {
                space.get(index as usize).map_or(r, |&rg| rty::region(rg))
            }
            _ => r,
        };
        let theirs: Vec<RTy> = c
            .params
            .iter()
            .map(|&t| self.rt.import(&typed.types, t, &mut import))
            .collect();
        let their_result = self.rt.import(&typed.types, c.result, &mut import);
        let map: Vec<Option<Rg>> = space.iter().map(|&rg| Some(rg)).collect();
        let own = self.item(c.own).sig;
        let mine = self.rt.open(own, &map);
        let TyKind::Function {
            params: mine,
            result: my_result,
            ..
        } = self.rt.kind(mine)
        else {
            return;
        };
        let mine: Vec<RTy> = self.rt.list(mine).to_vec();
        // Assumptions: the predicates, then the trait signature's implied
        // bounds.
        let mut pairs = Vec::new();
        self.contract_pairs(&c.assumptions, &space, &mut import, &mut pairs, true);
        for (long, short) in pairs.drain(..) {
            self.g.assume(long, short, true);
        }
        let normal: Vec<RTy> = c
            .normal
            .iter()
            .map(|&t| self.rt.import(&typed.types, t, &mut import))
            .collect();
        let implied = self.trait_implied(c.own, &mut import);
        for &ty in theirs
            .iter()
            .chain([&their_result])
            .chain(&normal)
            .chain(&implied)
        {
            self.assume_wf(ty);
        }
        let (theirs, their_result) = match normal.split_last() {
            Some((&r, p)) => (p.to_vec(), r),
            None => (theirs, their_result),
        };
        self.contract_pairs(&c.requirements, &space, &mut import, &mut pairs, false);
        for (long, short) in pairs {
            self.g.require(long, short, source);
        }
        for &(mine, theirs) in &c.applications {
            self.application_follows(mine, theirs, &space, &mut import, source);
        }
        for &(mine, theirs) in &c.callables {
            let mine = self.rt.import(&typed.types, mine, &mut import);
            let theirs = self.rt.import(&typed.types, theirs, &mut import);
            self.callable_eq(theirs, mine, source);
        }
        let own_normal: Vec<RTy> = c
            .own_normal
            .iter()
            .map(|&t| self.rt.import(&typed.types, t, &mut import))
            .collect();
        let related = own_normal.last().copied().unwrap_or(my_result);
        let inputs = match own_normal.is_empty() {
            true => &mine,
            false => &own_normal,
        };
        for (&t, &m) in theirs.iter().zip(inputs) {
            self.relate(t, m, Variance::Co, source);
        }
        self.relate(related, their_result, Variance::Co, source);
        // The impl method's own signature is well formed under them
        // (rustc's `WellFormed` obligations on the impl signature's
        // inputs and output: `fn f<'b>(x: &'b Self) -> &'static &'p u8`
        // for `-> Self::Out<'a>` with `type Out<'a> = &'a &'p u8`, E0491).
        // What contains an associated type needs it of its normal form,
        // which the trait's signature implies (core's `fn index_mut(&mut
        // self, index: I) -> &mut Self::Output`).
        for (at, &m) in mine.iter().chain([&my_result]).enumerate() {
            match own_normal.get(at) {
                Some(&normal) if normal != m => {
                    self.require_wf(normal, source);
                    self.require_applications(m, source);
                }
                _ => self.require_wf(m, source),
            }
        }
        // Each implementation of a trait result is well-formed under them
        // (rustc's `check_type_bounds` of the synthesized associated type:
        // `fn f<'a, T>(x: &'a ()) -> &'a T` for `-> impl Sized`, E0309).
        for &t in &c.implementations {
            let t = self.rt.import(&typed.types, t, &mut import);
            self.require_wf(t, source);
        }
    }

    /// The trait method's signature types that name projections, under the
    /// impl's application before the impl's associated type definitions
    /// replaced them (`NonNull<Self::Target>` implies `Self` well formed).
    fn trait_implied(
        &mut self,
        own: u32,
        import: &mut impl FnMut(Region, u32) -> Region,
    ) -> Vec<RTy> {
        let typed = self.typed;
        let Some(&imp) = typed.traits.impl_member.get(&own) else {
            return Vec::new();
        };
        let decl = &typed.traits.impls[imp as usize];
        let Some(declared) = decl
            .members
            .iter()
            .find_map(|&(t, m)| (m == own).then_some(t))
        else {
            return Vec::new();
        };
        let TyKind::FnItem { sig, .. } = typed.types.kind(typed.def_ty[declared as usize]) else {
            return Vec::new();
        };
        let TyKind::Function { params, result, .. } = typed.types.kind(sig) else {
            return Vec::new();
        };
        let items: Vec<TyId> = typed
            .types
            .list(params)
            .iter()
            .copied()
            .chain([result])
            .filter(|&t| typed.types.has_projections(t))
            .collect();
        if items.is_empty() {
            return Vec::new();
        }
        let tref = decl.tref;
        let trait_lifetimes = typed
            .traits
            .member_of
            .get(&declared)
            .map_or(0, |&t| typed.traits.decls[t as usize].lifetimes as usize);
        let count = typed.generics_of(declared).0.len();
        let own_count = typed.generics_of(own).0.len() as u32;
        let their_early = typed.own_early(declared);
        let my_early = typed.own_early(own);
        let impl_args = typed.types.list(tref.args);
        let mut late = 0;
        let map: Vec<Region> = (0..count)
            .map(|i| {
                if i < trait_lifetimes {
                    return impl_args
                        .get(i)
                        .map_or(Region::STATIC, |&raw| Region::from_raw(raw));
                }
                match their_early.iter().position(|&at| at as usize == i) {
                    Some(k) => my_early
                        .get(k)
                        .map_or(Region::STATIC, |&to| Region::bound(0, to)),
                    None => {
                        late += 1;
                        Region::bound(0, own_count + late - 1)
                    }
                }
            })
            .collect();
        let parent_params = typed.params_of(decl.self_def).len();
        let all_own = typed.params_of(own);
        let own_tail = all_own.get(parent_params..).unwrap_or(&[]);
        let args: Vec<RTy> = typed
            .types
            .list(tref.targs)
            .iter()
            .copied()
            .chain(own_tail.iter().map(|p| p.term))
            .map(|t| self.rt.import(&typed.types, t, import))
            .collect();
        let mut out = Vec::with_capacity(items.len());
        for t in items {
            let mut remap = |r: Region, depth: u32| {
                let r = match r.as_bound() {
                    Some((d, i)) if d == depth => match map.get(i as usize).copied() {
                        Some(m) => match m.as_bound() {
                            Some((0, j)) => Region::bound(depth, j),
                            _ => m,
                        },
                        None => r,
                    },
                    _ => r,
                };
                import(r, depth)
            };
            let ty = self.rt.import(&typed.types, t, &mut remap);
            let ty = self.rt.t.subst(
                ty,
                Subst {
                    regions: None,
                    types: &args,
                },
            );
            out.push(ty);
        }
        out
    }

    /// Requires the well-formedness of the associated types `ty` names,
    /// but nothing of what they stand for.
    pub(super) fn require_applications(&mut self, ty: RTy, source: u32) {
        let mut seen = FxSet::default();
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            if !seen.insert(t) {
                continue;
            }
            match self.rt.kind(t) {
                TyKind::Projection { .. } => self.require_wf(t, source),
                TyKind::Tuple(items) | TyKind::Adt { targs: items, .. } => {
                    stack.extend_from_slice(self.rt.list(items));
                }
                TyKind::Function { params, result, .. } => {
                    stack.extend_from_slice(self.rt.list(params));
                    stack.push(result);
                }
                TyKind::Reference { referent: x, .. }
                | TyKind::Pointer { pointee: x, .. }
                | TyKind::Array { elem: x, .. }
                | TyKind::ArrayN { elem: x, .. }
                | TyKind::Slice(x) => stack.push(x),
                _ => {}
            }
        }
    }

    /// Requires trait application `mine`, an impl method's predicate, of
    /// `theirs`, the trait method's: `mine`'s own regions placeholders,
    /// `theirs`' fresh existentials, the arguments then equal (rustc's
    /// `for<'x> F: A<&'x u8>` proves `F: A<&'a u8>`, not the reverse).
    fn application_follows(
        &mut self,
        mine: TraitRef,
        theirs: TraitRef,
        space: &[Rg],
        import: &mut impl FnMut(Region, u32) -> Region,
        source: u32,
    ) {
        let typed = self.typed;
        let mut open = |this: &mut Self, side: TraitRef, placeholders: bool| {
            let mut locals: Vec<(u32, Rg)> = Vec::new();
            let mut regions: Vec<Option<Rg>> = Vec::new();
            for &raw in typed.types.list(side.args) {
                let r = Region::from_raw(raw);
                regions.push(match crate::types::quantified::local_slot(r, 0) {
                    Some(i) => Some(this.local(i, &mut locals, placeholders)),
                    None => Self::param_region(r, space),
                });
            }
            let mut types: Vec<RTy> = Vec::new();
            for &ty in typed.types.list(side.targs) {
                let ty = this.rt.import(&typed.types, ty, import);
                types.push(this.open_locals(ty, &mut locals, placeholders));
            }
            (regions, types)
        };
        let (regions, types) = open(self, mine, true);
        let (their_regions, their_types) = open(self, theirs, false);
        for (a, b) in regions.into_iter().zip(their_regions) {
            if let (Some(a), Some(b)) = (a, b) {
                self.g.require(a, b, source);
                self.g.require(b, a, source);
            }
        }
        for (a, b) in types.into_iter().zip(their_types) {
            self.relate(b, a, Variance::Inv, source);
        }
    }

    /// The outlives pairs of contract predicates `preds` over `space`
    /// (assumed, or required).
    ///
    /// A quantified predicate demands its components outlive fresh
    /// placeholders of its own regions, as at a use
    /// ([`Rx::predicate_pairs`]); assumed, one whose bound is its own
    /// gives only a parameter or projection subject's `'static` (the
    /// family contracts' `assumed_pairs`; rustc E0276 for `for<'q>
    /// Self: 'q` with `Self = &'x u8`, where `'x: 'q` is extra).
    fn contract_pairs(
        &mut self,
        preds: &[crate::types::Predicate],
        space: &[Rg],
        import: &mut impl FnMut(Region, u32) -> Region,
        out: &mut Vec<(Rg, Rg)>,
        assume: bool,
    ) {
        let typed = self.typed;
        for p in preds {
            let mut locals: Vec<(u32, Rg)> = Vec::new();
            let own = crate::types::quantified::local_slot(p.bound, 0);
            let bound = match own {
                Some(_) if assume => graph::STATIC,
                Some(i) => self.local(i, &mut locals, true),
                None => match Self::param_region(p.bound, space) {
                    Some(bound) => bound,
                    None => continue,
                },
            };
            match p.subject {
                Subject::Region(_) if assume && own.is_some() => {}
                Subject::Region(r) => {
                    let r = match crate::types::quantified::local_slot(r, 0) {
                        Some(i) if !assume => Some(self.local(i, &mut locals, true)),
                        _ => Self::param_region(r, space),
                    };
                    if let Some(r) = r {
                        out.push((r, bound));
                    }
                }
                Subject::Type(ty) => {
                    let ty = self.rt.import(&typed.types, ty, import);
                    if assume {
                        let rigid = matches!(
                            self.rt.kind(ty),
                            TyKind::Param { .. } | TyKind::Projection { .. }
                        );
                        if own.is_none() || rigid {
                            self.assume_outlives(ty, bound, out);
                        }
                    } else {
                        let ty = self.open_locals(ty, &mut locals, true);
                        self.outlives(ty, bound, out);
                    }
                }
            }
        }
    }
}
