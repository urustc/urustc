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
use crate::types::ty::{Region, TyKind};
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
        // in `0..c.universals` (the impl's early lifetimes, the liberated
        // trait late range `c.region_map.late_range`, and any family
        // universals) is a universal of `c.region_map.own`.
        debug_assert_eq!(c.region_map.own, c.own);
        debug_assert!(c.region_map.late_range.1 <= c.universals);
        let (params, _) = typed.generics_of(c.region_map.own);
        let space: Vec<Rg> = (0..c.universals)
            .map(|i| match params.get(i as usize) {
                Some(p) if i < c.region_map.own_lifetimes && !p.early => self.g.var(),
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
        let implied: Vec<RTy> = c
            .trait_implied
            .iter()
            .map(|&t| self.rt.import(&typed.types, t, &mut import))
            .collect();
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
