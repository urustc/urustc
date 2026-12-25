//! Relations between region types, outlives components and
//! well-formedness.
//!
//! [`Rx::relate`] walks two types of one shape by variance and requires
//! the region pairs they meet: a shared reference is covariant in its
//! region and referent, a mutable one invariant in its referent, a raw
//! `*mut` invariant, an aggregate argument by its parameter's inferred
//! variance, and function items relate through their function-pointer
//! views. Identical types require nothing. A function-pointer subtyping
//! `sub <: sup` opens a fresh universe: `sup`'s binders become
//! placeholders, then `sub`'s become variables of that universe, and the
//! parameters relate contravariantly, the result covariantly. Invariance
//! opens each side in turn and equates the opened signatures.
//!
//! Outlives components follow rustc's: every free region of a type,
//! through references, raw pointers, tuples, arrays (zero-length ones
//! too), aggregate arguments and function pointers, each once; bound
//! regions and a function item's arguments are dropped. A type's
//! well-formedness requires each reference's referent to outlive its
//! region (unless the reference names an outer binder) and each
//! aggregate's predicates.

use super::Rx;
use super::graph::{Rg, STATIC};
use super::rty::{self, RTy};
use crate::names::FxMap;
use crate::types::ty::{List, Region, TyId, TyKind};

/// The tag of a region in a [`Seen`] set (types are their ids).
const REGION: u32 = 1 << 31;

/// A visited set of type ids and tagged regions: a short list, a hash
/// set once wide.
#[derive(Default)]
struct Seen {
    few: Vec<u32>,
    many: FxMap<u32, ()>,
}

impl Seen {
    /// Inserts `key`; whether it was new.
    fn insert(&mut self, key: u32) -> bool {
        if self.many.is_empty() {
            if self.few.contains(&key) {
                return false;
            }
            self.few.push(key);
            if self.few.len() > 16 {
                self.many.extend(self.few.drain(..).map(|k| (k, ())));
            }
            return true;
        }
        self.many.insert(key, ()).is_none()
    }
}

pub use crate::types::variance::Variance;

impl Rx<'_> {
    /// A use of an opaque type the body defines met by another type (its
    /// hidden type): its lifetime arguments equal the body's own
    /// (`recursive-results`: `f(n - 1, &y)` in `f`'s body requires the
    /// loan of `y` to be `'a`, rustc's opaque arguments mapped to
    /// universal regions).
    fn defining_use(&mut self, a: RTy, b: RTy, source: u32) {
        let typed = self.typed;
        for (x, y) in [(a, b), (b, a)] {
            let TyKind::Opaque { id, args, .. } = self.rt.kind(x) else {
                continue;
            };
            if !self.defined.contains(&id)
                || matches!(self.rt.kind(y), TyKind::Opaque { id: j, .. } if j == id)
            {
                continue;
            }
            let TyKind::Opaque { args: own, .. } =
                typed.types.kind(typed.opaques.decls[id as usize].app)
            else {
                continue;
            };
            let pairs: Vec<(u32, u32)> = self
                .rt
                .list(args)
                .iter()
                .copied()
                .zip(typed.types.list(own).iter().copied())
                .collect();
            for (x, own) in pairs {
                if let Some((0, index)) = Region::from_raw(own).as_bound() {
                    let u = super::rty::region(super::graph::universal(index));
                    self.regions(Region::from_raw(x), u, Variance::Inv, source);
                }
            }
        }
    }

    /// Requires what `a` (the actual type) needs to be a subtype of `b`
    /// (the expected type) under `v`.
    pub fn relate(&mut self, a: RTy, b: RTy, v: Variance, source: u32) {
        if a == b || v == Variance::Bi {
            return;
        }
        if !self.defined.is_empty() {
            self.defining_use(a, b, source);
        }
        match (self.rt.kind(a), self.rt.kind(b)) {
            (
                TyKind::Reference {
                    mutable,
                    region: r1,
                    referent: x,
                },
                TyKind::Reference {
                    region: r2,
                    referent: y,
                    ..
                },
            ) => {
                self.regions(r1, r2, v, source);
                let inner = if mutable { Variance::Inv } else { v };
                self.relate(x, y, inner, source);
            }
            // A raw pointer target's pointee: invariant under `*mut`,
            // under `*const` as the coercion's own variance (a reference
            // or `*mut` source coerces to it: `embedded-region`).
            (
                TyKind::Pointer { pointee: x, .. } | TyKind::Reference { referent: x, .. },
                TyKind::Pointer {
                    mutable,
                    pointee: y,
                },
            ) => {
                let inner = if mutable { Variance::Inv } else { v };
                self.relate(x, y, inner, source);
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                let pairs: Vec<(RTy, RTy)> = self
                    .rt
                    .list(x)
                    .iter()
                    .copied()
                    .zip(self.rt.list(y).iter().copied())
                    .collect();
                for (x, y) in pairs {
                    self.relate(x, y, v, source);
                }
            }
            // An array's elements, also under unsizing to a slice (a
            // const-generic length included).
            (
                TyKind::Array { elem: x, .. } | TyKind::ArrayN { elem: x, .. } | TyKind::Slice(x),
                TyKind::Array { elem: y, .. } | TyKind::ArrayN { elem: y, .. } | TyKind::Slice(y),
            ) => self.relate(x, y, v, source),
            (
                TyKind::Adt {
                    def,
                    args: x,
                    targs: tx,
                },
                TyKind::Adt {
                    args: y, targs: ty, ..
                },
            ) => {
                let pairs: Vec<(u32, u32)> = self
                    .rt
                    .list(x)
                    .iter()
                    .copied()
                    .zip(self.rt.list(y).iter().copied())
                    .collect();
                for (at, (x, y)) in pairs.into_iter().enumerate() {
                    let param = self.decls.variance(self.typed, def, at);
                    if param != Variance::Bi {
                        let w = v.xform(param);
                        self.regions(Region::from_raw(x), Region::from_raw(y), w, source);
                    }
                }
                // Type arguments relate by their parameters' variances
                // (`projected-shared-invariance`: `T` of `struct S<T: A> {
                // tail: T::Out }` is invariant), covariantly when none is
                // recorded.
                let pairs: Vec<(RTy, RTy)> = self
                    .rt
                    .list(tx)
                    .iter()
                    .copied()
                    .zip(self.rt.list(ty).iter().copied())
                    .collect();
                let typed = self.typed;
                let params = typed.type_variances_of(def);
                for (at, (x, y)) in pairs.into_iter().enumerate() {
                    let param = params.get(at).copied().unwrap_or(Variance::Co);
                    self.relate(x, y, v.xform(param), source);
                }
            }
            // A projection's arguments are invariant (rustc relates alias
            // arguments invariantly).
            (
                TyKind::Projection {
                    def,
                    args: x,
                    targs: tx,
                    ..
                },
                TyKind::Projection {
                    def: d,
                    args: y,
                    targs: ty,
                    ..
                },
            ) if def == d => {
                let from = self.g.edges.len();
                let pairs: Vec<(u32, u32)> = self
                    .rt
                    .list(x)
                    .iter()
                    .copied()
                    .zip(self.rt.list(y).iter().copied())
                    .collect();
                for (x, y) in pairs {
                    self.regions(
                        Region::from_raw(x),
                        Region::from_raw(y),
                        Variance::Inv,
                        source,
                    );
                }
                let pairs: Vec<(RTy, RTy)> = self
                    .rt
                    .list(tx)
                    .iter()
                    .copied()
                    .zip(self.rt.list(ty).iter().copied())
                    .collect();
                for (x, y) in pairs {
                    self.relate(x, y, Variance::Inv, source);
                }
                self.g.equates_from(from);
            }
            // So are an opaque application's captures (rustc relates alias
            // arguments invariantly): a value of `f(&local)`'s opaque type
            // keeps the loan its lifetime captures.
            (
                TyKind::Opaque {
                    id,
                    args: x,
                    targs: tx,
                },
                TyKind::Opaque {
                    id: j,
                    args: y,
                    targs: ty,
                },
            ) if id == j => {
                let pairs: Vec<(u32, u32)> = self
                    .rt
                    .list(x)
                    .iter()
                    .copied()
                    .zip(self.rt.list(y).iter().copied())
                    .collect();
                for (x, y) in pairs {
                    self.regions(
                        Region::from_raw(x),
                        Region::from_raw(y),
                        Variance::Inv,
                        source,
                    );
                }
                let pairs: Vec<(RTy, RTy)> = self
                    .rt
                    .list(tx)
                    .iter()
                    .copied()
                    .zip(self.rt.list(ty).iter().copied())
                    .collect();
                for (x, y) in pairs {
                    self.relate(x, y, Variance::Inv, source);
                }
            }
            // A closure's environment regions and enclosing arguments are
            // invariant (rustc's `relate_args_invariantly`). A type type
            // checking named without its environment's regions relates
            // only the arguments.
            (
                TyKind::Closure {
                    id,
                    args: x,
                    targs: tx,
                },
                TyKind::Closure {
                    id: j,
                    args: y,
                    targs: ty,
                },
            ) if id == j => {
                let pairs: Vec<(u32, u32)> = self
                    .rt
                    .list(x)
                    .iter()
                    .copied()
                    .zip(self.rt.list(y).iter().copied())
                    .collect();
                for (x, y) in pairs {
                    self.regions(
                        Region::from_raw(x),
                        Region::from_raw(y),
                        Variance::Inv,
                        source,
                    );
                }
                let pairs: Vec<(RTy, RTy)> = self
                    .rt
                    .list(tx)
                    .iter()
                    .copied()
                    .zip(self.rt.list(ty).iter().copied())
                    .collect();
                for (x, y) in pairs {
                    self.relate(x, y, Variance::Inv, source);
                }
            }
            // Objects: the object region and the quantified lifetimes are
            // covariant, the principal's arguments invariant
            // ([`Rx::relate_principals`]: an upcast's through the source's
            // supertrait closure).
            (TyKind::Dynamic { region: r1, .. }, TyKind::Dynamic { region: r2, .. }) => {
                self.regions(r1, r2, v, source);
                self.relate_principals(a, b, v, source);
            }
            // A sized referent unsizing to an object outlives its region
            // (rustc's `T: 'r` of `T: Unsize<dyn Trait + 'r>`).
            (_, TyKind::Dynamic { region, .. }) => {
                if let Some(r) = rty::rg(region) {
                    let mut pairs = std::mem::take(&mut self.pairs);
                    pairs.clear();
                    self.outlives(a, r, &mut pairs);
                    for &(long, short) in &pairs {
                        self.g.require(long, short, source);
                    }
                    self.pairs = pairs;
                }
            }
            (
                TyKind::FnItem {
                    def, args, targs, ..
                },
                _,
            ) => {
                let args: Vec<Rg> = self.region_args(args);
                let view = self.fn_view(def, &args, targs);
                // The pointer's type does not show what the item's
                // signature needs.
                if self.item(def).applies {
                    self.require_applications(view, source);
                }
                self.relate(view, b, v, source);
            }
            (
                _,
                TyKind::FnItem {
                    def, args, targs, ..
                },
            ) => {
                let args: Vec<Rg> = self.region_args(args);
                let view = self.fn_view(def, &args, targs);
                if self.item(def).applies {
                    self.require_applications(view, source);
                }
                self.relate(a, view, v, source);
            }
            // Invariance opens each side in turn and equates the opened
            // signatures (rustc's `NllTypeRelating::binders`: `exists A ==
            // forall B`, then `exists B == forall A`), so arguments that
            // share a binder region keep sharing it: `for<'a> fn(&'a u8,
            // &'a u8)` equals no `for<'a, 'b> fn(&'a u8, &'b u8)`.
            (TyKind::Function { .. }, TyKind::Function { .. }) => match v {
                Variance::Co => self.fn_sub(a, b, Variance::Co, source),
                Variance::Contra => self.fn_sub(b, a, Variance::Co, source),
                _ => {
                    self.fn_sub(a, b, Variance::Inv, source);
                    self.fn_sub(b, a, Variance::Inv, source);
                }
            },
            _ => {}
        }
    }

    /// The region arguments of an item or aggregate type.
    pub fn region_args(&self, args: crate::types::ty::List) -> Vec<Rg> {
        self.rt
            .list(args)
            .iter()
            .filter_map(|&raw| rty::rg(Region::from_raw(raw)))
            .collect()
    }

    pub(super) fn regions(&mut self, a: Region, b: Region, v: Variance, source: u32) {
        let (Some(a), Some(b)) = (rty::rg(a), rty::rg(b)) else {
            return;
        };
        match v {
            Variance::Co => self.g.require(a, b, source),
            Variance::Contra => self.g.require(b, a, source),
            Variance::Inv => {
                self.g.require(a, b, source);
                self.g.require(b, a, source);
            }
            Variance::Bi => {}
        }
    }

    /// Callable signature `actual` (a function item's, a pointer's or an
    /// assumption's) meets a callable bound's signature `bound`, in a
    /// fresh universe: `bound`'s own regions placeholders, `actual`'s
    /// fresh existentials, the inputs and output then equal (rustc's
    /// `Fn` candidates instantiate the found signature's binder with
    /// fresh variables and equate the trait arguments and `Output`:
    /// `fn(&u8) -> &'static u8` meets no `Fn(&u8) -> &u8`, E0308).
    pub fn callable_eq(&mut self, actual: RTy, bound: RTy, source: u32) {
        self.universe += 1;
        let universe = self.universe;
        let binders = |this: &Self, ty: RTy| match this.rt.kind(ty) {
            TyKind::Function { binders, .. } => u32::from(binders),
            _ => 0,
        };
        let placeholders: Vec<Option<Rg>> = (0..binders(self, bound))
            .map(|_| Some(self.g.hidden(universe, true)))
            .collect();
        let vars: Vec<Option<Rg>> = (0..binders(self, actual))
            .map(|_| Some(self.g.hidden(universe, false)))
            .collect();
        let bound = self.rt.open(bound, &placeholders);
        let actual = self.rt.open(actual, &vars);
        let (
            TyKind::Function {
                params: p1,
                result: r1,
                ..
            },
            TyKind::Function {
                params: p2,
                result: r2,
                ..
            },
        ) = (self.rt.kind(actual), self.rt.kind(bound))
        else {
            return;
        };
        let pairs: Vec<(RTy, RTy)> = self
            .rt
            .list(p1)
            .iter()
            .copied()
            .zip(self.rt.list(p2).iter().copied())
            .collect();
        for (x, y) in pairs {
            self.relate(x, y, Variance::Inv, source);
        }
        self.relate(r1, r2, Variance::Inv, source);
    }

    /// `sub <: sup` for two function pointers, in a fresh universe:
    /// `sup`'s binders placeholders, `sub`'s existentials; under `Inv`
    /// the opened signatures are equal rather than related by subtyping.
    fn fn_sub(&mut self, sub: RTy, sup: RTy, v: Variance, source: u32) {
        if sub == sup {
            return;
        }
        self.universe += 1;
        let universe = self.universe;
        let binders = |this: &Self, ty: RTy| match this.rt.kind(ty) {
            TyKind::Function { binders, .. } => u32::from(binders),
            _ => 0,
        };
        let placeholders: Vec<Option<Rg>> = (0..binders(self, sup))
            .map(|_| Some(self.g.hidden(universe, true)))
            .collect();
        let vars: Vec<Option<Rg>> = (0..binders(self, sub))
            .map(|_| Some(self.g.hidden(universe, false)))
            .collect();
        let sup = self.rt.open(sup, &placeholders);
        let sub = self.rt.open(sub, &vars);
        let (
            TyKind::Function {
                params: p1,
                result: r1,
                ..
            },
            TyKind::Function {
                params: p2,
                result: r2,
                ..
            },
        ) = (self.rt.kind(sub), self.rt.kind(sup))
        else {
            return;
        };
        let pairs: Vec<(RTy, RTy)> = self
            .rt
            .list(p1)
            .iter()
            .copied()
            .zip(self.rt.list(p2).iter().copied())
            .collect();
        for (x, y) in pairs {
            self.relate(y, x, v, source);
        }
        self.relate(r1, r2, v, source);
    }

    /// The function-pointer view of function item `def` with its early
    /// arguments and its type arguments `targs` (a use's argument regions
    /// are free, so `id::<&u8>` is no higher-ranked pointer): the late
    /// parameters stay bound.
    pub fn fn_view(&mut self, def: u32, args: &[Rg], targs: List) -> RTy {
        let item = self.item(def);
        let early = self.decls.early(item);
        let mut map: Vec<Option<Rg>> = vec![None; early.len()];
        let mut next = args.iter();
        for (at, &early) in early.iter().enumerate() {
            if early {
                map[at] = next.next().copied();
            }
        }
        let view = self.rt.open(item.sig, &map);
        if targs == List::EMPTY {
            return view;
        }
        let items: Vec<RTy> = self.rt.t.list(targs).to_vec();
        self.rt.t.subst(
            view,
            crate::types::ty::Subst {
                regions: None,
                types: &items,
            },
        )
    }

    /// Pushes `(x, bound)` for each outlives component region `x` of
    /// `ty`, each component once (rustc's visited set over the type's
    /// arguments). A function item's region arguments are no components,
    /// its type arguments are; a type parameter's component is its region
    /// ([`Graph::param`]), and so is that of a projection the environment
    /// bounds ([`Rx::alias_region`]).
    ///
    /// [`Graph::param`]: super::graph::Graph::param
    pub fn outlives(&mut self, ty: RTy, bound: Rg, out: &mut Vec<(Rg, Rg)>) {
        // A scalar has no components (a borrow of one is the common case).
        if matches!(self.rt.kind(ty), TyKind::Prim(_) | TyKind::Never) {
            return;
        }
        let mut seen = Seen::default();
        let mut params = std::mem::take(&mut self.param_scratch);
        params.clear();
        let mut tests = Tests::default();
        self.components(ty, bound, &mut seen, out, &mut params, &mut tests);
        while let Some((projection, targs)) = tests.captured.pop() {
            let own = self.rt.import_same(&self.typed.types, projection);
            let own = self.rt.substitute_all(own, &[], targs);
            if seen.insert(own) {
                self.components(own, bound, &mut seen, out, &mut params, &mut tests);
            }
        }
        if !tests.implied.is_empty() {
            // A parameter's own requirement comes before the projections'.
            let through: FxMap<RTy, ()> = tests.projected.iter().map(|&p| (p, ())).collect();
            params.sort_by_key(|p| through.contains_key(p));
        }
        for &p in &params {
            out.push((self.param_region_of(p), bound));
        }
        self.param_scratch = params;
        self.type_tests.extend(tests.declared);
        self.implied
            .extend(tests.assumed.into_iter().map(|t| (t, bound)));
        for p in tests.implied {
            let own = self.param_region_of(p);
            self.implied_tests.push((own, bound));
        }
        for p in tests.verified {
            let own = self.param_region_of(p);
            self.type_tests.push((own, bound));
        }
        self.g.component_pairs.extend(tests.fallback);
    }

    fn components(
        &self,
        ty: RTy,
        bound: Rg,
        seen: &mut Seen,
        out: &mut Vec<(Rg, Rg)>,
        params: &mut Vec<RTy>,
        tests: &mut Tests,
    ) {
        let region = |r: Region, seen: &mut Seen, out: &mut Vec<(Rg, Rg)>| {
            if let Some(x) = rty::rg(r)
                && seen.insert(REGION | x)
            {
                out.push((x, bound));
            }
        };
        let child = |this: &Self,
                     t: RTy,
                     seen: &mut Seen,
                     out: &mut Vec<(Rg, Rg)>,
                     params: &mut Vec<RTy>,
                     tests: &mut Tests| {
            if seen.insert(t) {
                this.components(t, bound, seen, out, params, tests);
            }
        };
        match self.rt.kind(ty) {
            TyKind::Never | TyKind::Foreign { .. } | TyKind::Prim(_) => {}
            // A function item's type arguments are components, its region
            // arguments not (rustc's `FnDef` hack, issue 70917).
            TyKind::FnItem { targs: items, .. } | TyKind::Tuple(items) => {
                for &item in self.rt.list(items) {
                    child(self, item, seen, out, params, tests);
                }
            }
            TyKind::Array { elem, .. } => self.components(elem, bound, seen, out, params, tests),
            TyKind::Slice(elem) | TyKind::Pattern { base: elem, .. } => {
                child(self, elem, seen, out, params, tests)
            }
            TyKind::Pointer { pointee, .. } => child(self, pointee, seen, out, params, tests),
            TyKind::Reference {
                region: r,
                referent,
                ..
            } => {
                region(r, seen, out);
                child(self, referent, seen, out, params, tests);
            }
            TyKind::Function {
                params: inputs,
                result,
                ..
            } => {
                for &p in self.rt.list(inputs) {
                    child(self, p, seen, out, params, tests);
                }
                child(self, result, seen, out, params, tests);
            }
            // What an implied bound gives a projection is its own, not its
            // components' (`x: &'a T::Out` does not give `T: 'a`).
            TyKind::Projection { .. } if self.assuming => tests.assumed.push(ty),
            // A projection with bounds outlives a region one of them does,
            // or that all its components do ([`Self::known_bound`]);
            // without any, one that every component of its application
            // does (rustc's `projection_must_outlive` fallback). So does
            // an opaque type with lifetime bounds
            // (`guarantees/accepted/lowir/static-scalar`).
            TyKind::Projection { .. } | TyKind::Opaque { .. }
                if !self.assuming && self.known_bound(ty, bound, (out, params), tests) => {}
            // A closure outlives a region its environment does (rustc's
            // components of `tupled_upvars_ty`): its fields' regions
            // and the enclosing arguments its fields name.
            TyKind::Closure { id, args, targs } => {
                for &raw in self.rt.list(args) {
                    region(Region::from_raw(raw), seen, out);
                }
                let named = closure_params(self.typed, id, |projection| {
                    tests.captured.push((projection, targs))
                });
                for (at, &item) in self.rt.list(targs).to_vec().iter().enumerate() {
                    if named.get(at).copied().unwrap_or(true) {
                        child(self, item, seen, out, params, tests);
                    }
                }
            }
            // An opaque type outlives a region its captures all do.
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. } => {
                let (start, first) = (out.len(), params.len());
                for &raw in self.rt.list(args) {
                    region(Region::from_raw(raw), seen, out);
                }
                for &item in self.rt.list(targs) {
                    child(self, item, seen, out, params, tests);
                }
                if matches!(self.rt.kind(ty), TyKind::Projection { .. }) && !self.implied.is_empty()
                {
                    tests.projected.extend_from_slice(&params[first..]);
                }
                // A projection's (or opaque type's) components are its
                // type test's (rustc verifies them with the test, in the
                // body that made it).
                if !matches!(self.rt.kind(ty), TyKind::Adt { .. }) {
                    tests.fallback.extend_from_slice(&out[start..]);
                }
            }
            TyKind::ArrayN { elem, .. } => self.components(elem, bound, seen, out, params, tests),
            // A trait object outlives a region its lifetime bound and its
            // principal's free regions do (rustc's
            // `compute_components_recursive`; its binder's own are skipped).
            TyKind::Dynamic {
                args,
                targs,
                region: r,
                ..
            } => {
                region(r, seen, out);
                for &raw in self.rt.list(args) {
                    region(Region::from_raw(raw), seen, out);
                }
                for &item in self.rt.list(targs) {
                    child(self, item, seen, out, params, tests);
                }
            }
            TyKind::Param { .. } => params.push(ty),
            TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => {}
        }
    }

    /// Whether `ty` names a bound region of a binder outside it.
    pub(super) fn escapes(&self, ty: RTy) -> bool {
        let mut found = false;
        self.rt.visit(ty, 0, &mut |r, depth| {
            if let Some((d, _)) = r.as_bound() {
                found |= d >= depth;
            }
        });
        found
    }

    /// Pushes the outlives pairs `ty`'s well-formedness needs; pairs with
    /// a bound region are dropped.
    pub fn wf(&mut self, ty: RTy, out: &mut Vec<(Rg, Rg)>) {
        match self.rt.kind(ty) {
            TyKind::Never | TyKind::Foreign { .. } | TyKind::Prim(_) | TyKind::FnItem { .. } => {}
            TyKind::Tuple(items) => {
                for item in self.rt.list(items).to_vec() {
                    self.wf(item, out);
                }
            }
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => self.wf(elem, out),
            TyKind::Pointer { pointee, .. } => self.wf(pointee, out),
            TyKind::Reference {
                region, referent, ..
            } => {
                // rustc skips the obligation of a reference that names a
                // binder outside it.
                if let Some(r) = rty::rg(region)
                    && !self.escapes(ty)
                {
                    self.outlives(referent, r, out);
                }
                self.wf(referent, out);
            }
            TyKind::Function { params, result, .. } => {
                for p in self.rt.list(params).to_vec() {
                    self.wf(p, out);
                }
                self.wf(result, out);
            }
            TyKind::Adt { def, args, targs } => {
                let raws = self.rt.list(args).to_vec();
                self.adt_pairs(def, &raws, targs, out);
                for item in self.rt.list(targs).to_vec() {
                    self.wf(item, out);
                }
            }
            TyKind::Projection {
                def, args, targs, ..
            } => {
                if !self.decls.families.is_empty() {
                    let raws = self.rt.list(args).to_vec();
                    self.family_pairs(def, &raws, targs, out);
                }
                for item in self.rt.list(targs).to_vec() {
                    self.wf(item, out);
                }
            }
            TyKind::Opaque { targs, .. } | TyKind::Closure { targs, .. } => {
                for item in self.rt.list(targs).to_vec() {
                    self.wf(item, out);
                }
            }
            TyKind::Dynamic { .. } => self.dyn_wf(ty, out),
            TyKind::ArrayN { elem, .. } => self.wf(elem, out),
            TyKind::Param { .. } | TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => {}
        }
    }

    /// Requires `ty`'s well-formedness at `source`.
    pub fn require_wf(&mut self, ty: RTy, source: u32) {
        let mut pairs = std::mem::take(&mut self.pairs);
        pairs.clear();
        self.binding_ranges.clear();
        self.wf(ty, &mut pairs);
        let mut ranges = self.binding_ranges.iter().peekable();
        for (at, &(long, short)) in pairs.iter().enumerate() {
            while ranges.next_if(|r| r.1 <= at).is_some() {}
            let binding = ranges.peek().is_some_and(|r| r.0 <= at);
            self.g.require_as(long, short, source, binding);
        }
        self.pairs = pairs;
    }

    /// [`Rx::require_wf`] where the value stating `ty` implies it: a
    /// borrow, or a call's formal ([`graph::Edge::quiet`]).
    ///
    /// [`graph::Edge::quiet`]: super::graph::Edge::quiet
    pub fn require_known_wf(&mut self, ty: RTy, source: u32) {
        let from = self.g.edges.len();
        self.require_wf(ty, source);
        self.g.quiet(from);
    }

    /// Whether type `ty`'s well-formedness may require an outlives
    /// relation: it holds a reference, an object, or an application of an
    /// aggregate or family declaring one (most written types, `*const T`,
    /// do not and are not imported for the check).
    pub(super) fn may_require(&self, mut ty: crate::types::ty::TyId) -> bool {
        let types = &self.typed.types;
        while let TyKind::Pointer { pointee: inner, .. }
        | TyKind::Slice(inner)
        | TyKind::Array { elem: inner, .. }
        | TyKind::ArrayN { elem: inner, .. } = types.kind(ty)
        {
            ty = inner;
        }
        if matches!(
            types.kind(ty),
            TyKind::Param { .. } | TyKind::ConstParam { .. } | TyKind::Prim(_)
        ) {
            return false;
        }
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            match types.kind(t) {
                TyKind::Reference { .. } | TyKind::Dynamic { .. } => return true,
                TyKind::Adt { def, .. } if self.decls.adts.contains_key(&def) => return true,
                TyKind::Projection { def, .. } if self.decls.families.contains_key(&def) => {
                    return true;
                }
                _ => types.parts(t, &mut stack),
            }
        }
        false
    }

    /// Whether `ty`'s well-formedness needs a lifetime to outlive
    /// `'static`.
    pub fn needs_static(&mut self, ty: RTy) -> bool {
        let mut pairs = std::mem::take(&mut self.pairs);
        pairs.clear();
        self.wf(ty, &mut pairs);
        let needs = (pairs.iter()).any(|&(long, short)| short == STATIC && !self.g.is_param(long));
        self.pairs = pairs;
        needs
    }

    /// Assumes `ty`'s well-formedness (an implied bound).
    pub fn assume_wf(&mut self, ty: RTy) {
        let pairs = self.implied_pairs(ty);
        for &(long, short) in &pairs {
            self.g.assume(long, short, false);
        }
        self.pairs = pairs;
    }

    /// Assumes for a closure's body what the well-formedness of its inputs
    /// and result `items` gives of the signature's `own` regions, of type
    /// parameters and of projections, the last two until
    /// [`Rx::leave_signature`]. What it would give of two regions around
    /// the closure is not known there: a function that writes `|_:
    /// Option<&'a &'b u8>| {}` does not thereby have `'b: 'a`, nor `T:
    /// 'static` by writing `|_: Option<&'static T>| {}`. It only tells the
    /// nearest of the regions above the signature's own ([`Graph::raised`]).
    ///
    /// [`Graph::raised`]: super::graph::Graph::raised
    pub fn enter_signature(&mut self, items: &[RTy], own: &[Option<Rg>]) -> Outer {
        let mut outer = Outer {
            implied: self.implied.len(),
            params: None,
        };
        // The parameters' regions given others, and those.
        let mut renewed: FxMap<Rg, Rg> = FxMap::default();
        for &ty in items {
            let pairs = self.implied_pairs(ty);
            for &(mut long, short) in &pairs {
                let is_own = |rg: Rg| own.contains(&Some(rg));
                if self.g.is_param(long) {
                    if let Some(&own) = renewed.get(&long) {
                        long = own;
                    } else if !is_own(short) {
                        let saved = outer.params.get_or_insert_with(|| self.g.saved_params());
                        if saved.values().any(|&rg| rg == long) {
                            let own = self.g.renew_param(long);
                            renewed.insert(long, own);
                            long = own;
                        }
                    }
                } else if !is_own(long) && !is_own(short) {
                    self.g.order(long, short);
                    continue;
                }
                self.g.assume(long, short, false);
            }
            self.pairs = pairs;
        }
        if self.implied.len() > outer.implied || outer.params.is_some() {
            outer.params.get_or_insert_with(|| self.g.saved_params());
            self.g.renew_aliases();
        }
        outer
    }

    /// Ends what [`Rx::enter_signature`] assumed.
    pub fn leave_signature(&mut self, outer: Outer) {
        self.implied.truncate(outer.implied);
        if let Some(params) = outer.params {
            self.g.restore_params(params);
        }
    }

    /// The outlives pairs `ty`'s well-formedness implies, in the scratch
    /// buffer the caller gives back.
    fn implied_pairs(&mut self, ty: RTy) -> Vec<(Rg, Rg)> {
        let mut pairs = std::mem::take(&mut self.pairs);
        pairs.clear();
        self.assuming = true;
        self.wf(ty, &mut pairs);
        self.assuming = false;
        pairs
    }
}

/// Per enclosing type argument of closure `id`, whether its environment's
/// fields name it: only those are the closure's components. A projection
/// the fields name without regions is a component of its own, given to
/// `captured`.
fn closure_params(
    typed: &crate::types::Typed,
    id: u32,
    mut captured: impl FnMut(TyId),
) -> Vec<bool> {
    let types = &typed.types;
    let Some(shape) = types.closures.get(id as usize) else {
        return Vec::new();
    };
    let n = types.list(shape.identity).len();
    let mut named = vec![false; n];
    let mut stack: Vec<TyId> = types.list(shape.fields).to_vec();
    let mut budget = 1u32 << 16;
    while let Some(t) = stack.pop() {
        budget = budget.saturating_sub(1);
        if budget == 0 {
            return vec![true; n];
        }
        if let Some(at) = types.list(shape.identity).iter().position(|&p| p == t) {
            named[at] = true;
            continue;
        }
        match types.kind(t) {
            TyKind::Projection { .. } if !types.has_regions(t) => captured(t),
            TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push(elem)
            }
            TyKind::Pointer { pointee, .. } => stack.push(pointee),
            TyKind::Reference { referent, .. } => stack.push(referent),
            TyKind::Function { params, result, .. } => {
                stack.extend_from_slice(types.list(params));
                stack.push(result);
            }
            TyKind::Adt { targs, .. }
            | TyKind::FnItem { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::Closure { targs, .. }
            | TyKind::Dynamic { targs, .. } => stack.extend_from_slice(types.list(targs)),
            _ => {}
        }
    }
    named
}

/// What [`Rx::enter_signature`] changed: how many implied bounds there
/// were, and the parameters' regions when others stand for them.
pub struct Outer {
    implied: usize,
    params: Option<FxMap<u32, Rg>>,
}

/// The type tests [`components`](Rx::outlives) meets: a projection's
/// declared bound's (`declared`, reported as a type's) and the regions of
/// a projection's or opaque type's component fallback (`fallback`,
/// ordered with its body's type tests, [`super::graph::Graph::check`]);
/// the projections being assumed, the parameters of any projection, and
/// the projections implied bounds and others' answer for.
#[derive(Default)]
pub(super) struct Tests {
    pub declared: Vec<(Rg, Rg)>,
    /// The projections a closure's fields name, with its type arguments.
    captured: Vec<(TyId, List)>,
    fallback: Vec<(Rg, Rg)>,
    assumed: Vec<RTy>,
    pub projected: Vec<RTy>,
    pub implied: Vec<RTy>,
    pub verified: Vec<RTy>,
}
