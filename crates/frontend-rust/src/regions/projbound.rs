//! What a projection outlives (PA20, PA21): a region one of its bounds
//! does, or one all its components do.
//!
//! Its bounds are its declaration's and the environment's: explicit
//! clauses, and what the inputs imply (`x: &'a T::Out` gives `T::Out:
//! 'a`, and nothing of `T`). A requirement of a projection with several is
//! a disjunction (rustc's `VerifyBound::AnyBound`), which no requirement
//! between its regions can state: it is one of a region of the
//! projection's own, as a type parameter's is ([`Graph::param`]), whose
//! row holds what the bounds give and what every component's row does.
//!
//! [`Graph::param`]: super::graph::Graph::param

use super::Rx;
use super::graph::{Rg, STATIC, is_variable};
use super::relate::Tests;
use super::rty::{self, RTy};
use crate::types::ty::{Region, TyKind};

impl Rx<'_> {
    /// Pushes what projection `ty: bound` needs through its bounds
    /// ([`Self::projection_bounds`]); whether it has any (rustc's
    /// `alias_ty_must_outlive`). None is needed when one is `'static` or
    /// `bound` itself; a unique declared bound that every environment
    /// bound equals is an ordinary requirement; otherwise the projection
    /// is a type test of its own ([`Self::alias_region`]).
    pub(super) fn known_bound(
        &self,
        ty: RTy,
        bound: Rg,
        (out, params): (&mut Vec<(Rg, Rg)>, &mut Vec<RTy>),
        tests: &mut Tests,
    ) -> bool {
        let (mut item, mut env) = (Vec::new(), Vec::new());
        self.projection_bounds(ty, &mut item, &mut env);
        let Some(&first) = env.first().or(item.first()) else {
            return false;
        };
        if item.iter().chain(&env).any(|&b| b == STATIC || b == bound) {
            return true;
        }
        if !item.is_empty() && item.iter().chain(&env).all(|&b| b == first) {
            out.push((first, bound));
            return true;
        }
        let implied = |own: RTy| self.implied.iter().any(|&(at, _)| self.agree(at, own));
        let Some(own) = self.stated_alias(ty) else {
            // One naming the body's inferred regions, which no row holds.
            if item.is_empty() && implied(ty) {
                return false;
            }
            out.push((first, bound));
            tests.declared.push((first, bound));
            return true;
        };
        params.push(own);
        tests.projected.push(own);
        match item.is_empty() && implied(own) {
            true => tests.implied.push(own),
            false => tests.verified.push(own),
        }
        true
    }

    /// The type whose region answers for projection `ty`: itself when it
    /// names no inferred region, else the implied subject it agrees with.
    fn stated_alias(&self, ty: RTy) -> Option<RTy> {
        let rigid = |ty: RTy| {
            let mut rigid = true;
            self.rt.visit(ty, 0, &mut |r, _| {
                rigid &= rty::rg(r).is_none_or(|rg| !is_variable(rg));
            });
            rigid
        };
        if rigid(ty) {
            return Some(ty);
        }
        let mut implied = self.implied.iter().map(|b| b.0);
        implied.find(|&at| self.agree(at, ty) && rigid(at))
    }

    /// Whether implied subject `a` and type `b` are one type once the
    /// inferred regions of either are what the other names.
    fn agree(&self, a: RTy, b: RTy) -> bool {
        if a == b {
            return true;
        }
        let region = |x: Region, y: Region| {
            let inferred = |r: Region| rty::rg(r).is_some_and(is_variable);
            x == y || inferred(x) || inferred(y)
        };
        let lists = |x, y| {
            let (x, y) = (self.rt.list(x), self.rt.list(y));
            x.len() == y.len() && x.iter().zip(y).all(|(&x, &y)| self.agree(x, y))
        };
        let args = |x, y| {
            let (x, y) = (self.rt.list(x), self.rt.list(y));
            let pairs = x.iter().zip(y);
            (x.len() == y.len())
                && (pairs.into_iter())
                    .all(|(&x, &y)| region(Region::from_raw(x), Region::from_raw(y)))
        };
        match (self.rt.kind(a), self.rt.kind(b)) {
            (
                TyKind::Reference {
                    mutable: m,
                    region: r,
                    referent: x,
                },
                TyKind::Reference {
                    mutable: n,
                    region: s,
                    referent: y,
                },
            ) => m == n && region(r, s) && self.agree(x, y),
            (
                TyKind::Adt {
                    def: d,
                    args: r,
                    targs: x,
                },
                TyKind::Adt {
                    def: e,
                    args: s,
                    targs: y,
                },
            ) => d == e && args(r, s) && lists(x, y),
            (
                TyKind::Projection {
                    def: d,
                    args: r,
                    targs: x,
                    ..
                },
                TyKind::Projection {
                    def: e,
                    args: s,
                    targs: y,
                    ..
                },
            ) => d == e && args(r, s) && lists(x, y),
            (TyKind::Tuple(x), TyKind::Tuple(y)) => lists(x, y),
            (TyKind::Slice(x), TyKind::Slice(y)) => self.agree(x, y),
            _ => false,
        }
    }

    /// The region of parameter or bounded projection `ty` in a requirement
    /// of it.
    pub(super) fn param_region_of(&mut self, ty: RTy) -> Rg {
        match self.rt.kind(ty) {
            TyKind::Projection { .. } | TyKind::Opaque { .. } => self.alias_region(ty),
            _ => self.g.param(ty),
        }
    }

    /// The region of projection `ty`: it outlives what a bound of the
    /// projection does, and what all its components do.
    fn alias_region(&mut self, ty: RTy) -> Rg {
        if let Some(own) = self.g.known_param(ty) {
            return own;
        }
        let (mut bounds, mut env) = (Vec::new(), Vec::new());
        self.projection_bounds(ty, &mut bounds, &mut env);
        bounds.append(&mut env);
        let own = self.g.param(ty);
        for bound in bounds {
            self.g.assume(own, bound, false);
        }
        let (TyKind::Projection { args, targs, .. } | TyKind::Opaque { args, targs, .. }) =
            self.rt.kind(ty)
        else {
            return own;
        };
        let mut components = self.region_args(args);
        let mut pairs = Vec::new();
        // (These are no requirements: they test nothing.)
        let tests = (self.type_tests.len(), self.implied_tests.len());
        let fallback = self.g.component_pairs.len();
        for item in self.rt.list(targs).to_vec() {
            self.outlives(item, STATIC, &mut pairs);
        }
        self.type_tests.truncate(tests.0);
        self.implied_tests.truncate(tests.1);
        self.g.component_pairs.truncate(fallback);
        components.extend(pairs.into_iter().map(|(long, _)| long));
        self.g.alias(own, components);
        own
    }

    /// The outlives bounds of projection `ty` (PA20; rustc's
    /// `declared_bounds_from_definition` and environment bounds), pushed
    /// to `item` and `env`. Declared (item) bounds: its declaration's
    /// (`type Out: 'a`) and the outlives bounds of the traits its
    /// declaration names and their supertraits (`type Out: Need` with
    /// `trait Need: 'static`). Environment bounds: the body's assumptions
    /// on the same projection (trait and type arguments equal), what its
    /// inputs imply of it ([`Rx::implied`]), and its trait's where-clauses on it (`where Self::Out: 'a`, `where
    /// Self::Out: Need`), implied by the trait. All under its trait's
    /// region arguments.
    fn projection_bounds(&self, ty: RTy, item: &mut Vec<Rg>, env: &mut Vec<Rg>) {
        // An opaque type's are its declaration's (PA21).
        if let TyKind::Opaque { id, args, .. } = self.rt.kind(ty) {
            let captures = self.rt.list(args);
            for &b in self
                .rt
                .opaque_bounds
                .get(id as usize)
                .map_or(&[][..], Vec::as_slice)
            {
                item.extend(match b {
                    None => Some(STATIC),
                    Some(k) => captures
                        .get(k as usize)
                        .and_then(|&raw| rty::rg(Region::from_raw(raw))),
                });
            }
            return;
        }
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.rt.kind(ty)
        else {
            return;
        };
        for &(at, b) in &self.proj_env {
            if let TyKind::Projection {
                def: d, targs: t, ..
            } = self.rt.kind(at)
                && d == def
                && t == targs
            {
                env.push(b);
            }
        }
        let implied = self.implied.iter();
        env.extend(implied.filter(|&&(at, _)| self.agree(at, ty)).map(|b| b.1));
        let typed = self.typed;
        let traits = &typed.traits;
        let space: Vec<Option<Region>> = self
            .rt
            .list(args)
            .iter()
            .map(|&raw| Some(Region::from_raw(raw)))
            .collect();
        // A region over a trait's lifetimes under that trait's arguments.
        let inst = |r: Region, space: &[Option<Region>]| match r.as_bound() {
            Some((0, k)) => space.get(k as usize).copied().flatten(),
            Some(_) => None,
            None => (r == Region::STATIC).then_some(r),
        };
        for &r in traits
            .assoc_outlives
            .get(&def)
            .map_or(&[][..], Vec::as_slice)
        {
            item.extend(inst(r, &space).and_then(rty::rg));
        }
        for &r in traits
            .assoc_where_outlives
            .get(&def)
            .map_or(&[][..], Vec::as_slice)
        {
            env.extend(inst(r, &space).and_then(rty::rg));
        }
        if traits.self_outlives.is_empty() {
            return;
        }
        let self_term = traits
            .of_def
            .get(&owner)
            .map(|&t| traits.decls[t as usize].self_term);
        // Whether a predicate's subject is `def`'s formal projection.
        let on_def = |p: &&crate::types::traits::TraitPred| {
            let subject = typed
                .types
                .list(p.tref.targs)
                .first()
                .map(|&s| typed.types.kind(s));
            matches!(subject, Some(TyKind::Projection { def: d, targs: t, .. })
                if d == def && typed.types.list(t).first().copied() == self_term)
        };
        for (preds, out) in [
            (traits.preds_of(def), &mut *item),
            (traits.preds_of(owner), &mut *env),
        ] {
            let mut work: Vec<(u32, Vec<Option<Region>>)> = preds
                .iter()
                .filter(on_def)
                .map(|p| {
                    let regions = typed
                        .types
                        .list(p.tref.args)
                        .iter()
                        .map(|&raw| inst(Region::from_raw(raw), &space))
                        .collect();
                    (p.tref.def, regions)
                })
                .collect();
            let mut seen: Vec<u32> = Vec::new();
            while let Some((t, regions)) = work.pop() {
                if seen.contains(&t) {
                    continue;
                }
                seen.push(t);
                for &r in traits.self_outlives.get(&t).map_or(&[][..], Vec::as_slice) {
                    out.extend(inst(r, &regions).and_then(rty::rg));
                }
                for p in traits.supers_of(t) {
                    let inner = typed
                        .types
                        .list(p.tref.args)
                        .iter()
                        .map(|&raw| inst(Region::from_raw(raw), &regions))
                        .collect();
                    work.push((p.tref.def, inner));
                }
            }
        }
    }
}
