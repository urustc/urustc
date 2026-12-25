//! Region types: type checking's canonical structures over graph
//! regions.
//!
//! A region type ([`RTy`]) is a canonical type of the region check's own
//! [`Types`] table whose free regions are graph regions ([`Rg`] as
//! [`Region::var`], `'static` as itself) and whose function pointers keep
//! their bound regions. Aggregates and function items carry their
//! lifetime arguments; an annotation's `_` is the [`RTypes::hole`] marker
//! until a coercion fills it. Hash-consing makes "identical" one
//! comparison.
//!
//! Every transformation is one structural fold ([`RTypes::fold`]) over a
//! type and a region map that sees each region with its depth below the
//! folded root's function binders: importing a type checking type,
//! substituting an item's parameters, opening a binder, renaming free
//! positions. Type syntax nests at most the expression parser's nesting
//! budget, so folds recurse.

use super::graph::{Rg, STATIC};
use crate::names::FxMap;
use crate::short::Short;
use crate::types::ty::{self, List, Region, TyId, TyKind, Types};

/// A region type.
pub type RTy = TyId;

/// The type-level spelling of a graph region.
pub fn region(rg: Rg) -> Region {
    if rg == STATIC {
        Region::STATIC
    } else {
        Region::var(rg)
    }
}

/// The graph region of a free region; `None` for a bound one.
pub fn rg(region: Region) -> Option<Rg> {
    if region.as_bound().is_some() {
        None
    } else {
        Some(region.as_var().unwrap_or(STATIC))
    }
}

/// Where a fold reads its input from.
#[derive(Clone, Copy)]
pub enum Src<'a> {
    Own,
    /// This table, and the fold changes no `'static` region: a type that
    /// names no other stays as it is.
    Bound,
    Typer(&'a Types),
}

/// [`RTypes::walk`] modes: only the regions a value can hold
/// ([`RTypes::visit_live`]); only those type checking's types name, a
/// closure's environment left out ([`RTypes::visit_named`]), and an
/// object's bound after its arguments ([`RTypes::visit_labeled`]).
const LIVE: u8 = 1;
const NAMED: u8 = 2;
const BOUND_LAST: u8 = 4;

pub struct RTypes {
    pub t: Types,
    pub hole: RTy,
    /// Type checking types without regions, imported once.
    plain: FxMap<TyId, RTy>,
    /// Type checking types with their regions as they are, imported once
    /// ([`Self::import_same`]).
    same: FxMap<TyId, RTy>,
    /// Each type checking type's identity without facts
    /// ([`super::ident::Idents::erased`]), imported once.
    pub erased_of: FxMap<TyId, RTy>,
    /// Per opaque declaration, its lifetime bounds (its own and its
    /// traits' bounds on `Self`) as capture positions, `None` for
    /// `'static` ([`super::opaque_bounds`]).
    pub opaque_bounds: Vec<Vec<Option<u32>>>,
    /// Folds drop closures' environment regions (identities, which key a
    /// closure type checking named by its enclosing arguments alone).
    pub strip: bool,
    /// Folds give a closure type checking named without its environment's
    /// regions those of its value in the walked body
    /// ([`Self::closure_args`]), or an erased region at each position for
    /// the fold's function to map (a defining body's hidden result, a
    /// call's type arguments).
    pub fill: bool,
    /// The walked body's closure values' environment regions by closure:
    /// a later import of the closure's type names them (one set of
    /// regions per closure and body, not one per use).
    pub closure_args: FxMap<u32, List>,
    /// Each closure value's environment in its body's graph, while facts
    /// are retained: its type's region arguments, and its captures'
    /// region types, which name them in order (what destroying a value
    /// of the type requires, [`crate::drops::Dropck`]).
    pub environments: FxMap<u32, (List, List)>,
    /// Whether a fold reused [`Self::closure_args`] (not a plain import).
    reused: bool,
    /// Folds give an aggregate type checking named without its region
    /// arguments (a struct expression's type with no expectation) an
    /// erased region at each of its lifetime parameters
    /// ([`Self::adt_lifetimes`]) for the fold's function to map (a call's
    /// type arguments: `R { r: p }.m()` for `trait M { fn m(self) -> Self;
    /// }` ties the receiver's regions to the result's), and for each
    /// region of a function pointer its binder lacks.
    pub fill_adts: bool,
    /// With [`Self::fill_adts`], a region a function pointer's binder
    /// lacks is given as it is: in a closure's signature it is the
    /// enclosing item's lifetime.
    pub keep_unbound: bool,
    /// The number of lifetime parameters of each aggregate that has any.
    pub adt_lifetimes: FxMap<u32, u32>,
    /// The closures of other crates, whose types type checking names
    /// with their environment's regions ([`super::published`]).
    pub imported_closures: FxMap<u32, ()>,
    /// Per future of this crate's async closures' calls, where its type's
    /// regions come from ([`future_origins`]).
    pub futures: FxMap<u32, Vec<Origin>>,
    /// The number of early lifetime parameters of each function item
    /// that has any ([`Self::fill_adts`]).
    pub fn_lifetimes: FxMap<u32, u32>,
    /// Active `(fn_depth, binders)` frames while folding a `TyKind::Function`
    /// with `unbound` (`Src::Typer` + `fill_adts`), avoiding dynamic closure wrapping.
    unbound_binders: Vec<(u32, u32)>,
}

impl RTypes {
    pub fn new() -> RTypes {
        let mut t = Types::new();
        let hole = t.intern(TyKind::Prim(u8::MAX));
        RTypes {
            t,
            hole,
            plain: FxMap::default(),
            same: FxMap::default(),
            erased_of: FxMap::default(),
            opaque_bounds: Vec::new(),
            strip: false,
            fill: false,
            closure_args: FxMap::default(),
            environments: FxMap::default(),
            reused: false,
            fill_adts: false,
            keep_unbound: false,
            adt_lifetimes: FxMap::default(),
            imported_closures: FxMap::default(),
            futures: FxMap::default(),
            fn_lifetimes: FxMap::default(),
            unbound_binders: Vec::new(),
        }
    }

    /// The regions a value of opaque declaration `id`'s type keeps live
    /// by its lifetime bounds (rustc's liveness visitor for aliases):
    /// `Some(None)` none (a `'static` bound), `Some(Some(k))` capture `k`
    /// alone (a unique bound); `None` every capture.
    fn opaque_live(&self, id: u32) -> Option<Option<u32>> {
        let bounds = self.opaque_bounds.get(id as usize)?;
        let first = *bounds.first()?;
        if bounds.contains(&None) {
            return Some(None);
        }
        bounds.iter().all(|&b| b == first).then_some(first)
    }

    pub fn kind(&self, ty: RTy) -> TyKind {
        self.t.kind(ty)
    }

    pub fn list(&self, list: List) -> &[u32] {
        self.t.list(list)
    }

    #[inline(always)]
    fn map_region<F: FnMut(Region, u32) -> Region>(
        unbound: &[(u32, u32)],
        r: Region,
        depth: u32,
        f: &mut F,
    ) -> Region {
        if !unbound.is_empty()
            && let Some((d, index)) = r.as_bound()
        {
            for &(fn_depth, binders) in unbound.iter().rev() {
                if d + fn_depth + 1 == depth && index >= binders {
                    return f(Region::AUTOREF, depth);
                }
            }
        }
        f(r, depth)
    }

    /// Rebuilds `ty` (read from `src`) with each region replaced by
    /// `f(region, depth)`, `depth` counting the function binders between
    /// the root and the region.
    pub fn fold<F: FnMut(Region, u32) -> Region>(
        &mut self,
        src: Src<'_>,
        ty: TyId,
        depth: u32,
        f: &mut F,
    ) -> RTy {
        if matches!(src, Src::Bound) && !self.fill && !self.t.has_regions(ty) {
            return ty;
        }
        let is_own = !matches!(src, Src::Typer(_));
        let kind = match src {
            Src::Own | Src::Bound => self.t.kind(ty),
            Src::Typer(types) => types.kind(ty),
        };
        let list = |this: &Self, list: List| -> Short<u32, 16> {
            match src {
                Src::Own | Src::Bound => Short::of(this.t.list(list), 0),
                Src::Typer(types) => Short::of(types.list(list), 0),
            }
        };
        let kind = match kind {
            TyKind::Never => return crate::types::ty::NEVER,
            TyKind::Prim(i) => {
                if is_own {
                    return ty;
                }
                if (i as usize) < crate::names::PRIMITIVES.len() {
                    return crate::types::ty::prim(u32::from(i));
                }
                kind
            }
            TyKind::Foreign { .. } | TyKind::Param { .. } | TyKind::ConstParam { .. } => {
                if is_own {
                    return ty;
                }
                kind
            }
            TyKind::Tuple(items_id) => {
                if is_own && items_id == List::EMPTY {
                    return ty;
                }
                let mut items = list(self, items_id);
                let mut changed = !is_own;
                for at in 0..items.len() {
                    let item = items[at];
                    let next = self.fold(src, item, depth, f);
                    if next != item {
                        items[at] = next;
                        changed = true;
                    }
                }
                if !changed {
                    return ty;
                }
                return self.t.tuple(&items);
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.fold(src, elem, depth, f),
                len_lo,
                len_hi,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.fold(src, elem, depth, f)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.fold(src, base, depth, f),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.fold(src, pointee, depth, f),
            },
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let region = Self::map_region(&self.unbound_binders, region, depth, f);
                TyKind::Reference {
                    mutable,
                    region,
                    referent: self.fold(src, referent, depth, f),
                }
            }
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params: params_id,
                result,
            } => {
                // A lifetime type checking left from a function item's
                // own binder in a pointer type that binds none (`g as
                // fn(_) -> _`).
                let unbound = !is_own && self.fill_adts && !self.keep_unbound;
                if unbound {
                    self.unbound_binders.push((depth, u32::from(binders)));
                }
                let mut params = list(self, params_id);
                let mut changed = !is_own;
                for at in 0..params.len() {
                    let p = params[at];
                    let next = self.fold(src, p, depth + 1, f);
                    if next != p {
                        params[at] = next;
                        changed = true;
                    }
                }
                let next_result = self.fold(src, result, depth + 1, f);
                if unbound {
                    self.unbound_binders.pop();
                }
                if !changed && next_result == result {
                    return ty;
                }
                return self.t.function_abi(
                    u32::from(binders),
                    &params,
                    next_result,
                    is_unsafe,
                    c_abi,
                );
            }
            TyKind::FnItem {
                def,
                sig,
                args: args_id,
                targs: targs_id,
            } => {
                let mut raws = list(self, args_id);
                let mut extended = false;
                // An item type checking named without its early regions
                // (a call's `F` argument) gets one each, as an
                // aggregate does: an empty list would leave them bound
                // in its signature.
                if let (Src::Typer(_), true, true) = (src, raws.is_empty(), self.fill_adts)
                    && let Some(&count) = self.fn_lifetimes.get(&def)
                {
                    raws.extend(std::iter::repeat_n(Region::AUTOREF.raw(), count as usize));
                    extended = true;
                }
                let args = self.fold_args(is_own && !extended, args_id, raws, depth, f);
                let targs = self.fold_types(src, targs_id, list(self, targs_id), depth, f);
                TyKind::FnItem {
                    def,
                    sig: match src {
                        Src::Own | Src::Bound => sig,
                        Src::Typer(_) => crate::types::ty::NEVER,
                    },
                    args,
                    targs,
                }
            }
            TyKind::Adt {
                def,
                args: args_id,
                targs: targs_id,
            } => {
                let mut raws = list(self, args_id);
                let mut extended = false;
                if raws.is_empty()
                    && self.fill_adts
                    && let Some(&count) = self.adt_lifetimes.get(&def)
                {
                    raws.extend(std::iter::repeat_n(Region::AUTOREF.raw(), count as usize));
                    extended = true;
                }
                TyKind::Adt {
                    def,
                    args: self.fold_args(is_own && !extended, args_id, raws, depth, f),
                    targs: self.fold_types(src, targs_id, list(self, targs_id), depth, f),
                }
            }
            TyKind::Projection {
                def,
                owner,
                args: args_id,
                targs: targs_id,
            } => TyKind::Projection {
                def,
                owner,
                args: self.fold_args(is_own, args_id, list(self, args_id), depth, f),
                targs: self.fold_types(src, targs_id, list(self, targs_id), depth, f),
            },
            TyKind::Opaque {
                id,
                args: args_id,
                targs: targs_id,
            } => TyKind::Opaque {
                id,
                args: self.fold_args(is_own, args_id, list(self, args_id), depth, f),
                targs: self.fold_types(src, targs_id, list(self, targs_id), depth, f),
            },
            // Type checking names a closure without its environment's
            // regions; the walk's closure values carry one per position,
            // so a filled import gets its value's or an erased region at
            // each (`shared-reborrow-captures/root`: `impl Fn() +
            // 'static` of `||x` borrowing `x`).
            TyKind::Closure {
                id,
                args: args_id,
                targs: targs_id,
            } => {
                let raws = list(self, args_id);
                let args = match self.strip {
                    true => List::EMPTY,
                    false if self.fill => self.fill_closure(src, (id, raws.to_vec()), depth, f),
                    false => self.fold_args(is_own, args_id, raws, depth, f),
                };
                TyKind::Closure {
                    id,
                    args,
                    targs: self.fold_types(src, targs_id, list(self, targs_id), depth, f),
                }
            }
            // A trait object's principal lies under its binder; its shape
            // words are re-interned in this table.
            TyKind::Dynamic {
                shape: shape_id,
                args: args_id,
                targs: targs_id,
                region,
            } => {
                let words = list(self, shape_id);
                let inner = depth + self.t.object_level(&words);
                let shape = if is_own {
                    shape_id
                } else {
                    self.t.intern_list(&words)
                };
                TyKind::Dynamic {
                    shape,
                    args: self.fold_args(is_own, args_id, list(self, args_id), inner, f),
                    targs: self.fold_types(src, targs_id, list(self, targs_id), inner, f),
                    region: Self::map_region(&self.unbound_binders, region, depth, f),
                }
            }
            TyKind::ConstValue { ty: cty, value } => {
                if is_own {
                    return ty;
                }
                let bits = match src {
                    Src::Own | Src::Bound => self.t.value(value),
                    Src::Typer(types) => types.value(value),
                };
                return self.t.const_value(cty, bits);
            }
            TyKind::ArrayN { elem, len } => {
                let next_elem = self.fold(src, elem, depth, f);
                let next_len = self.fold(src, len, depth, f);
                if is_own && next_elem == elem && next_len == len {
                    return ty;
                }
                return self.t.array_of(next_elem, next_len);
            }
        };
        if is_own && self.t.kind(ty) == kind {
            return ty;
        }
        self.t.intern(kind)
    }

    fn fold_types<F: FnMut(Region, u32) -> Region>(
        &mut self,
        src: Src<'_>,
        orig: List,
        mut items: Short<u32, 16>,
        depth: u32,
        f: &mut F,
    ) -> List {
        if items.is_empty() {
            return List::EMPTY;
        }
        let mut changed = matches!(src, Src::Typer(_));
        for at in 0..items.len() {
            let item = items[at];
            let next = self.fold(src, item, depth, f);
            if next != item {
                items[at] = next;
                changed = true;
            }
        }
        if !changed {
            return orig;
        }
        self.t.intern_list(&items)
    }

    fn fold_args<F: FnMut(Region, u32) -> Region>(
        &mut self,
        own: bool,
        orig: List,
        mut raws: Short<u32, 16>,
        depth: u32,
        f: &mut F,
    ) -> List {
        if raws.is_empty() {
            return List::EMPTY;
        }
        let mut changed = !own;
        for raw in raws.iter_mut() {
            let old = *raw;
            let next =
                Self::map_region(&self.unbound_binders, Region::from_raw(old), depth, f).raw();
            if next != old {
                *raw = next;
                changed = true;
            }
        }
        if !changed {
            return orig;
        }
        self.t.intern_list(&raws)
    }

    /// A type checking type with its regions mapped by `f`.
    pub fn import<F: FnMut(Region, u32) -> Region>(
        &mut self,
        types: &Types,
        ty: TyId,
        f: &mut F,
    ) -> RTy {
        let filled = self.fill || self.fill_adts;
        if let (Some(&plain), false) = (self.plain.get(&ty), filled) {
            return plain;
        }
        let mut regions = false;
        self.reused = false;
        let out = self.fold(Src::Typer(types), ty, 0, &mut |r, depth| {
            regions = true;
            f(r, depth)
        });
        // A stripped or reused closure's import is not its plain one.
        if !regions && !self.strip && !self.fill && !self.reused {
            self.plain.insert(ty, out);
        }
        out
    }

    /// A type checking type with its regions as they are.
    pub fn import_same(&mut self, types: &Types, ty: TyId) -> RTy {
        // Only a filled or stripped import depends on more than the type.
        let plain = !(self.fill || self.fill_adts || self.strip);
        if let (Some(&same), true) = (self.same.get(&ty), plain) {
            return same;
        }
        let out = self.import(types, ty, &mut |r, _| r);
        if plain {
            self.same.insert(ty, out);
        }
        out
    }

    /// `ty` with its parameters `bound(depth, INDEX)` at the root's level
    /// replaced by `args[INDEX]`.
    pub fn substitute(&mut self, ty: RTy, args: &[Rg]) -> RTy {
        self.fold(Src::Bound, ty, 0, &mut |r, depth| match r.as_bound() {
            Some((d, index)) if d == depth => args
                .get(index as usize)
                .map_or(Region::STATIC, |&a| region(a)),
            _ => r,
        })
    }

    /// `ty` with its region parameters replaced by `args` (as
    /// [`Self::substitute`]) and its type and const parameters by
    /// `targs`.
    pub fn substitute_all(&mut self, ty: RTy, args: &[Rg], targs: List) -> RTy {
        let ty = self.substitute(ty, args);
        if targs == List::EMPTY {
            return ty;
        }
        let items: Vec<RTy> = self.t.list(targs).to_vec();
        self.t.subst(
            ty,
            crate::types::ty::Subst {
                regions: None,
                types: &items,
            },
        )
    }

    /// The parameters and result of function pointer `sig` under its own
    /// binder opened by `map`: a mapped index becomes its region; an
    /// unmapped one stays bound, renumbered by first appearance. Returns
    /// the opened function type.
    pub fn open(&mut self, sig: RTy, map: &[Option<Rg>]) -> RTy {
        let TyKind::Function {
            is_unsafe,
            params,
            result,
            ..
        } = self.t.kind(sig)
        else {
            return sig;
        };
        let params: Vec<RTy> = self.t.list(params).to_vec();
        let mut renumber: Vec<u32> = Vec::new();
        let mut f = |r: Region, depth: u32| match r.as_bound() {
            Some((d, index)) if d == depth => match map.get(index as usize) {
                Some(&Some(a)) => region(a),
                _ => {
                    let at = match renumber.iter().position(|&i| i == index) {
                        Some(at) => at,
                        None => {
                            renumber.push(index);
                            renumber.len() - 1
                        }
                    };
                    Region::bound(d, at as u32)
                }
            },
            _ => r,
        };
        // The children fold as roots of the opened binder.
        let params: Vec<RTy> = params
            .into_iter()
            .map(|p| self.fold(Src::Own, p, 0, &mut f))
            .collect();
        let result = self.fold(Src::Own, result, 0, &mut f);
        let binders = renumber.len() as u32;
        self.t.function(binders, &params, result, is_unsafe)
    }

    /// `ty` with each free region replaced by `fresh()`, in preorder.
    pub fn freshen(&mut self, ty: RTy, fresh: &mut dyn FnMut() -> Rg) -> RTy {
        self.fold(Src::Own, ty, 0, &mut |r, _| match r.as_bound() {
            Some(_) => r,
            None => region(fresh()),
        })
    }

    /// The region arguments of closure `id` in a filled import, of the
    /// ones its type in `src` lists, `raws`. Type checking names a
    /// future of an async closure's call, in a use's types, with those
    /// of the call alone: the others are the closures' values'
    /// ([`Origin`]).
    fn fill_closure<F: FnMut(Region, u32) -> Region>(
        &mut self,
        src: Src<'_>,
        (id, mut raws): (u32, Vec<u32>),
        depth: u32,
        f: &mut F,
    ) -> List {
        if raws.is_empty()
            && let Some(&known) = self.closure_args.get(&id)
        {
            self.reused = true;
            return known;
        }
        let Src::Typer(types) = src else {
            return self.fold_args(false, List::EMPTY, Short::of(&raws, 0), depth, f);
        };
        let Some(origins) = self.futures.get(&id) else {
            if raws.is_empty() {
                raws = vec![Region::AUTOREF.raw(); env_regions(types, id)];
            }
            return self.fold_args(false, List::EMPTY, Short::of(&raws, 0), depth, f);
        };
        let mut named = raws.into_iter().map(Region::from_raw);
        let mut out = Vec::with_capacity(origins.len());
        for &origin in origins {
            let held = match origin {
                Origin::Call => None,
                Origin::Held(id, at) => (self.closure_args.get(&id))
                    .and_then(|&args| self.t.list(args).get(at as usize).copied()),
            };
            self.reused |= held.is_some();
            out.push(held.unwrap_or_else(|| {
                let named = (origin == Origin::Call).then(|| named.next());
                Self::map_region(
                    &self.unbound_binders,
                    named.flatten().unwrap_or(Region::AUTOREF),
                    depth,
                    f,
                )
                .raw()
            }));
        }
        self.t.intern_list(&out)
    }

    /// `ty` with each closure it names without its environment's regions
    /// given those of its value ([`Self::closure_args`]).
    pub fn with_environments(&mut self, ty: RTy) -> RTy {
        let fill = std::mem::replace(&mut self.fill, true);
        let ty = self.fold(Src::Own, ty, 0, &mut |r, _| r);
        self.fill = fill;
        ty
    }

    /// Calls `f(region, depth)` on each region of `ty` in preorder.
    pub fn visit<F: FnMut(Region, u32)>(&self, ty: RTy, depth: u32, f: &mut F) {
        self.walk(ty, depth, 0, f)
    }

    /// [`Self::visit`] of the regions type checking labels as a use's
    /// slots (`types::useneeds` `label_with`): a closure's are its
    /// value's environment, which type checking names without, so it
    /// has none, but an imported one's, and an async closure's future
    /// has its call's ([`Origin::Call`]). An object's bound follows its
    /// arguments.
    pub fn visit_labeled<F: FnMut(Region, u32)>(&self, ty: RTy, depth: u32, f: &mut F) {
        self.walk(ty, depth, NAMED | BOUND_LAST, f)
    }

    /// [`Self::visit`] of the regions type checking's type of a value
    /// names, in the order of its marks (`types::generated`).
    pub fn visit_named<F: FnMut(Region, u32)>(&self, ty: RTy, depth: u32, f: &mut F) {
        self.walk(ty, depth, NAMED, f)
    }

    /// Calls `f(region, depth)` on each region a value of type `ty` can
    /// hold, in preorder. A zero-length array's element regions count, as
    /// rustc's liveness names every region of a live local's type
    /// (`loans/storage-ends-...-010`: `let b=a;` keeps `a: [&u8; 0]`
    /// live; `loans/empty-call-result-reject`: `mk(&mut x)`'s `[&'a mut
    /// u8; 0]` keeps `x`'s loan until `keep(a)`).
    pub fn visit_live<F: FnMut(Region, u32)>(&self, ty: RTy, depth: u32, f: &mut F) {
        self.walk(ty, depth, LIVE, f)
    }

    fn walk<F: FnMut(Region, u32)>(&self, ty: RTy, depth: u32, mode: u8, f: &mut F) {
        let live = mode & LIVE != 0;
        match self.t.kind(ty) {
            TyKind::Closure { id, args, targs }
                if mode & NAMED != 0 && !self.imported_closures.contains_key(&id) =>
            {
                let Some(origins) = self.futures.get(&id).filter(|_| mode & BOUND_LAST != 0) else {
                    return;
                };
                for (&raw, &origin) in self.t.list(args).iter().zip(origins) {
                    if origin == Origin::Call {
                        f(Region::from_raw(raw), depth);
                    }
                }
                for &item in self.t.list(targs) {
                    self.walk(item, depth, mode, f);
                }
            }
            TyKind::Never | TyKind::Foreign { .. } | TyKind::Prim(_) => {}
            TyKind::Tuple(items) => {
                for &item in self.t.list(items) {
                    self.walk(item, depth, mode, f);
                }
            }
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => self.walk(elem, depth, mode, f),
            TyKind::Pointer { pointee, .. } => self.walk(pointee, depth, mode, f),
            TyKind::Reference {
                region, referent, ..
            } => {
                f(region, depth);
                self.walk(referent, depth, mode, f);
            }
            TyKind::Function { params, result, .. } => {
                for &p in self.t.list(params) {
                    self.walk(p, depth + 1, mode, f);
                }
                self.walk(result, depth + 1, mode, f);
            }
            // A bounded opaque value holds only its bound's region
            // (`guarantees/accepted/lowir/excluded-live-input`).
            TyKind::Opaque { id, args, .. } if live && self.opaque_live(id).is_some() => {
                if let Some(Some(k)) = self.opaque_live(id) {
                    f(Region::from_raw(self.t.list(args)[k as usize]), depth);
                }
            }
            TyKind::FnItem { args, targs, .. }
            | TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::Closure { args, targs, .. } => {
                for &raw in self.t.list(args) {
                    f(Region::from_raw(raw), depth);
                }
                for &item in self.t.list(targs) {
                    self.walk(item, depth, mode, f);
                }
            }
            TyKind::ArrayN { elem, .. } => self.walk(elem, depth, mode, f),
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let last = mode & BOUND_LAST != 0;
                if !last {
                    f(region, depth);
                }
                let inner = depth + self.t.object_level(self.t.list(shape));
                for &raw in self.t.list(args) {
                    f(Region::from_raw(raw), inner);
                }
                for &item in self.t.list(targs) {
                    self.walk(item, inner, mode, f);
                }
                if last {
                    f(region, depth);
                }
            }
            TyKind::Param { .. } | TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => {}
        }
    }

    /// Pushes the closures whose values a live value of type `ty` holds
    /// ([`Self::visit_live`]'s components): their signatures' inferred
    /// regions are live with it ([`super::facts::BodyFacts::closure_sigs`]).
    pub fn live_closures(&self, ty: RTy, out: &mut Vec<u32>) {
        held_closures(&self.t, ty, out, &|id| self.opaque_live(id).is_some());
    }

    /// Whether `ty` holds an annotation hole.
    pub fn has_hole(&self, ty: RTy) -> bool {
        if ty == self.hole {
            return true;
        }
        match self.t.kind(ty) {
            TyKind::Tuple(items) => self.t.list(items).iter().any(|&i| self.has_hole(i)),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. } => self.has_hole(elem),
            TyKind::Pointer { pointee: inner, .. }
            | TyKind::Reference {
                referent: inner, ..
            } => self.has_hole(inner),
            TyKind::Function { params, result, .. } => {
                self.t.list(params).iter().any(|&p| self.has_hole(p)) || self.has_hole(result)
            }
            TyKind::Adt { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::Dynamic { targs, .. } => self.t.list(targs).iter().any(|&t| self.has_hole(t)),
            TyKind::ArrayN { elem, .. } => self.has_hole(elem),
            _ => false,
        }
    }

    /// `ty` with every function binder, outermost first, opened by fresh
    /// regions from `fresh`.
    pub fn instantiate_all(&mut self, ty: RTy, fresh: &mut dyn FnMut() -> Rg) -> RTy {
        let mut env: Vec<Vec<Rg>> = Vec::new();
        self.instantiate_in(ty, &mut env, fresh)
    }

    fn instantiate_in(
        &mut self,
        ty: RTy,
        env: &mut Vec<Vec<Rg>>,
        fresh: &mut dyn FnMut() -> Rg,
    ) -> RTy {
        let kind = self.t.kind(ty);
        let map_region = |r: Region, env: &Vec<Vec<Rg>>| match r.as_bound() {
            Some((d, index)) => env
                .len()
                .checked_sub(1 + d as usize)
                .and_then(|at| env[at].get(index as usize))
                .map_or(r, |&a| region(a)),
            None => r,
        };
        let kind = match kind {
            TyKind::Never | TyKind::Foreign { .. } | TyKind::Prim(_) => return ty,
            TyKind::Tuple(items) => {
                let items: Vec<RTy> = self.t.list(items).to_vec();
                let items: Vec<RTy> = items
                    .into_iter()
                    .map(|i| self.instantiate_in(i, env, fresh))
                    .collect();
                return self.t.tuple(&items);
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => TyKind::Array {
                elem: self.instantiate_in(elem, env, fresh),
                len_lo,
                len_hi,
            },
            TyKind::Slice(elem) => TyKind::Slice(self.instantiate_in(elem, env, fresh)),
            TyKind::Pattern { base, pat } => TyKind::Pattern {
                base: self.instantiate_in(base, env, fresh),
                pat,
            },
            TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
                mutable,
                pointee: self.instantiate_in(pointee, env, fresh),
            },
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => TyKind::Reference {
                mutable,
                region: map_region(region, env),
                referent: self.instantiate_in(referent, env, fresh),
            },
            TyKind::Function {
                binders,
                is_unsafe,
                c_abi,
                params,
                result,
            } => {
                env.push((0..binders).map(|_| fresh()).collect());
                let params: Vec<RTy> = self.t.list(params).to_vec();
                let params: Vec<RTy> = params
                    .into_iter()
                    .map(|p| self.instantiate_in(p, env, fresh))
                    .collect();
                let result = self.instantiate_in(result, env, fresh);
                env.pop();
                return self.t.function_abi(0, &params, result, is_unsafe, c_abi);
            }
            TyKind::FnItem {
                def,
                sig,
                args,
                targs,
            } => {
                let raws: Vec<u32> = self.t.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| map_region(Region::from_raw(raw), env).raw())
                    .collect();
                let targs = self.instantiate_list(targs, env, fresh);
                TyKind::FnItem {
                    def,
                    sig,
                    args: self.t.intern_list(&raws),
                    targs,
                }
            }
            TyKind::Adt { def, args, targs } => {
                let raws: Vec<u32> = self.t.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| map_region(Region::from_raw(raw), env).raw())
                    .collect();
                let targs = self.instantiate_list(targs, env, fresh);
                TyKind::Adt {
                    def,
                    args: self.t.intern_list(&raws),
                    targs,
                }
            }
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } => {
                let raws: Vec<u32> = self.t.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| map_region(Region::from_raw(raw), env).raw())
                    .collect();
                let targs = self.instantiate_list(targs, env, fresh);
                TyKind::Projection {
                    def,
                    owner,
                    args: self.t.intern_list(&raws),
                    targs,
                }
            }
            TyKind::Opaque { id, args, targs } => {
                let raws: Vec<u32> = self.t.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| map_region(Region::from_raw(raw), env).raw())
                    .collect();
                let targs = self.instantiate_list(targs, env, fresh);
                TyKind::Opaque {
                    id,
                    args: self.t.intern_list(&raws),
                    targs,
                }
            }
            TyKind::Closure { id, args, targs } => {
                let raws: Vec<u32> = self.t.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| map_region(Region::from_raw(raw), env).raw())
                    .collect();
                let targs = self.instantiate_list(targs, env, fresh);
                TyKind::Closure {
                    id,
                    args: self.t.intern_list(&raws),
                    targs,
                }
            }
            // A trait object keeps its binder: its own regions stay bound,
            // outer ones map as outside it.
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                let region = map_region(region, env);
                let level = self.t.object_level(self.t.list(shape)) > 0;
                if level {
                    env.push(Vec::new());
                }
                let raws: Vec<u32> = self.t.list(args).to_vec();
                let raws: Vec<u32> = raws
                    .into_iter()
                    .map(|raw| map_region(Region::from_raw(raw), env).raw())
                    .collect();
                let targs = self.instantiate_list(targs, env, fresh);
                if level {
                    env.pop();
                }
                TyKind::Dynamic {
                    shape,
                    args: self.t.intern_list(&raws),
                    targs,
                    region,
                }
            }
            TyKind::ArrayN { elem, len } => TyKind::ArrayN {
                elem: self.instantiate_in(elem, env, fresh),
                len,
            },
            TyKind::Param { .. } | TyKind::ConstParam { .. } | TyKind::ConstValue { .. } => {
                return ty;
            }
        };
        self.t.intern(kind)
    }

    fn instantiate_list(
        &mut self,
        list: List,
        env: &mut Vec<Vec<Rg>>,
        fresh: &mut dyn FnMut() -> Rg,
    ) -> List {
        if list == List::EMPTY {
            return list;
        }
        let items: Vec<RTy> = self.t.list(list).to_vec();
        let items: Vec<RTy> = items
            .into_iter()
            .map(|i| self.instantiate_in(i, env, fresh))
            .collect();
        self.t.intern_list(&items)
    }

    /// `template` with each hole taking the corresponding part of
    /// `source`.
    pub fn fill(&mut self, template: RTy, source: RTy) -> RTy {
        if template == self.hole {
            return source;
        }
        if !self.has_hole(template) {
            return template;
        }
        let kind = match (self.t.kind(template), self.t.kind(source)) {
            (TyKind::Tuple(a), TyKind::Tuple(b)) => {
                let (a, b) = (self.t.list(a).to_vec(), self.t.list(b).to_vec());
                let hole = self.hole;
                let items: Vec<RTy> = a
                    .iter()
                    .zip(b.iter().copied().chain(std::iter::repeat(hole)))
                    .map(|(&x, y)| self.fill(x, y))
                    .collect();
                return self.t.tuple(&items);
            }
            (
                TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                },
                TyKind::Array { elem: e, .. } | TyKind::Slice(e),
            ) => TyKind::Array {
                elem: self.fill(elem, e),
                len_lo,
                len_hi,
            },
            (
                TyKind::Slice(elem),
                TyKind::Slice(e) | TyKind::Array { elem: e, .. } | TyKind::ArrayN { elem: e, .. },
            ) => TyKind::Slice(self.fill(elem, e)),
            (TyKind::ArrayN { elem, len }, TyKind::ArrayN { elem: e, .. } | TyKind::Slice(e)) => {
                TyKind::ArrayN {
                    elem: self.fill(elem, e),
                    len,
                }
            }
            (TyKind::Pointer { mutable, pointee }, TyKind::Pointer { pointee: p, .. }) => {
                TyKind::Pointer {
                    mutable,
                    pointee: self.fill(pointee, p),
                }
            }
            (
                TyKind::Reference {
                    mutable,
                    region,
                    referent,
                },
                TyKind::Reference { referent: r, .. },
            ) => TyKind::Reference {
                mutable,
                region,
                referent: self.fill(referent, r),
            },
            (
                TyKind::Function {
                    binders,
                    is_unsafe,
                    c_abi,
                    params,
                    result,
                },
                TyKind::Function {
                    params: p,
                    result: r,
                    ..
                },
            ) => {
                let (a, b) = (self.t.list(params).to_vec(), self.t.list(p).to_vec());
                let hole = self.hole;
                let params: Vec<RTy> = a
                    .iter()
                    .zip(b.iter().copied().chain(std::iter::repeat(hole)))
                    .map(|(&x, y)| self.fill(x, y))
                    .collect();
                let result = self.fill(result, r);
                return self
                    .t
                    .function_abi(u32::from(binders), &params, result, is_unsafe, c_abi);
            }
            (TyKind::Adt { def, args, targs }, TyKind::Adt { targs: t, .. }) => {
                let (a, b) = (self.t.list(targs).to_vec(), self.t.list(t).to_vec());
                let hole = self.hole;
                let items: Vec<RTy> = a
                    .iter()
                    .zip(b.iter().copied().chain(std::iter::repeat(hole)))
                    .map(|(&x, y)| self.fill(x, y))
                    .collect();
                TyKind::Adt {
                    def,
                    args,
                    targs: self.t.intern_list(&items),
                }
            }
            _ => return template,
        };
        self.t.intern(kind)
    }
}

/// Pushes the closures a value of type `ty` (of `types`) holds: its
/// components', not a bounded opaque's (`bounded`, which holds only its
/// bound's region). A closure type names its environment's regions, not
/// its captures' types: the walk adds a captured closure's signature to
/// its holder's ([`super::facts::BodyFacts::closure_sigs`]).
pub fn held_closures(types: &Types, ty: TyId, out: &mut Vec<u32>, bounded: &dyn Fn(u32) -> bool) {
    visit_closures(types, ty, bounded, &mut |id, _| {
        if !out.contains(&id) {
            out.push(id);
        }
    });
}

/// Calls `f` on each closure [`held_closures`] pushes and its region
/// arguments, once per occurrence.
pub fn visit_closures(
    types: &Types,
    ty: TyId,
    bounded: &dyn Fn(u32) -> bool,
    f: &mut dyn FnMut(u32, List),
) {
    let mut stack = Short::<TyId, 16>::of(&[ty], ty);
    let mut steps = 0u32;
    while let Some(ty) = stack.pop() {
        steps += 1;
        if steps > 4096 {
            return;
        }
        match types.kind(ty) {
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().copied()),
            TyKind::Array { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Pointer { pointee: elem, .. }
            | TyKind::Reference { referent: elem, .. } => stack.push(elem),
            TyKind::Closure { id, args, targs } => {
                f(id, args);
                stack.extend(types.list(targs).iter().copied());
            }
            TyKind::Opaque { id, .. } if bounded(id) => {}
            TyKind::Adt { targs, .. }
            | TyKind::Projection { targs, .. }
            | TyKind::Opaque { targs, .. }
            | TyKind::FnItem { targs, .. } => stack.extend(types.list(targs).iter().copied()),
            _ => {}
        }
    }
}

/// The number of regions closure `id`'s environment fields name outside
/// their own binders, in type checking's types: the region arguments
/// the walk gives its closure values (`walk/closure.rs`,
/// `closure_value`).
pub fn env_regions(types: &Types, id: u32) -> usize {
    let mut count = 0;
    visit_env(types, id, &mut |_| count += 1);
    count
}

/// Calls `f` on each region [`env_regions`] counts, in order.
pub fn visit_env(types: &Types, id: u32, f: &mut dyn FnMut(Region)) {
    let Some(shape) = types.closures.get(id as usize) else {
        return;
    };
    let mut budget = 1u32 << 16;
    if shape.is_call_future() {
        return visit_future(types, id, &mut budget, &mut |r, _| f(r));
    }
    for &t in types.list(shape.fields) {
        visit_free(types, t, 0, &mut budget, f);
    }
}

/// Where the region at a position of the type of an async closure's
/// future comes from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    /// The call that gave it: a region its signature names, or that of the
    /// callee's borrow. Type checking can name these: they are known
    /// before what the closure captures.
    Call,
    /// Position `.1` of closure `.0`'s environment: the async closure's
    /// own, or that of one the signature names.
    Held(u32, u32),
}

/// The origins of the regions [`visit_env`] calls for future `id` of an
/// async closure, in order.
pub fn future_origins(types: &Types, id: u32) -> Vec<Origin> {
    let mut origins = Vec::new();
    let mut budget = 1u32 << 16;
    visit_future(types, id, &mut budget, &mut |_, origin| {
        origins.push(origin)
    });
    origins
}

/// [`visit_env`] of future `id` of an async closure: the regions of its
/// call's inputs, that of the closure's borrow where a call gives it,
/// the closure's own, then the value's (`walk/asyncclosure.rs`).
fn visit_future(types: &Types, id: u32, budget: &mut u32, f: &mut dyn FnMut(Region, Origin)) {
    let shape = &types.closures[id as usize];
    let maker = &types.closures[shape.maker as usize];
    let signature = |sig: TyId| match (sig != crate::names::NONE).then(|| types.kind(sig)) {
        Some(TyKind::Function { params, result, .. }) => (types.list(params), result),
        _ => (&[][..], ty::UNIT),
    };
    for &param in signature(maker.sig).0 {
        visit_origins(types, param, 0, budget, f);
    }
    if maker.futures.is_some_and(|both| both.called == id) {
        f(Region::AUTOREF, Origin::Call);
    }
    held_origins(types, shape.maker, f);
    visit_origins(types, signature(shape.sig).1, 0, budget, f);
}

/// Calls `f` on each region of closure `id`'s environment.
fn held_origins(types: &Types, id: u32, f: &mut dyn FnMut(Region, Origin)) {
    let mut at = 0;
    visit_env(types, id, &mut |r| {
        f(r, Origin::Held(id, at));
        at += 1;
    });
}

/// Calls `f` on each region of `ty` free `depth` binders down, in order,
/// named from outside those binders.
pub fn visit_free(
    types: &Types,
    ty: TyId,
    depth: u32,
    budget: &mut u32,
    f: &mut dyn FnMut(Region),
) {
    visit_origins(types, ty, depth, budget, &mut |r, _| f(r));
}

/// [`visit_free`] with each region's origin: a closure's environment or
/// the type itself ([`Origin::Call`]).
pub fn visit_origins(
    types: &Types,
    ty: TyId,
    depth: u32,
    budget: &mut u32,
    f: &mut dyn FnMut(Region, Origin),
) {
    *budget = budget.saturating_sub(1);
    if *budget == 0 {
        return;
    }
    fn free(r: Region, depth: u32, f: &mut dyn FnMut(Region, Origin)) {
        match r.as_bound() {
            Some((d, _)) if d < depth => {}
            Some((d, index)) => f(Region::bound(d - depth, index), Origin::Call),
            None => f(r, Origin::Call),
        }
    }
    match types.kind(ty) {
        TyKind::Tuple(items) => {
            for &item in types.list(items) {
                visit_origins(types, item, depth, budget, f);
            }
        }
        TyKind::Array { elem, .. } | TyKind::Slice(elem) | TyKind::ArrayN { elem, .. } => {
            visit_origins(types, elem, depth, budget, f)
        }
        TyKind::Pointer { pointee, .. } => visit_origins(types, pointee, depth, budget, f),
        TyKind::Reference {
            region, referent, ..
        } => {
            free(region, depth, f);
            visit_origins(types, referent, depth, budget, f);
        }
        TyKind::Function { params, result, .. } => {
            for &p in types.list(params) {
                visit_origins(types, p, depth + 1, budget, f);
            }
            visit_origins(types, result, depth + 1, budget, f);
        }
        TyKind::Closure { id, args, targs } if args == List::EMPTY => {
            held_origins(types, id, f);
            for &item in types.list(targs) {
                visit_origins(types, item, depth, budget, f);
            }
        }
        TyKind::FnItem { args, targs, .. }
        | TyKind::Adt { args, targs, .. }
        | TyKind::Projection { args, targs, .. }
        | TyKind::Opaque { args, targs, .. }
        | TyKind::Closure { args, targs, .. } => {
            for &raw in types.list(args) {
                free(Region::from_raw(raw), depth, f);
            }
            for &item in types.list(targs) {
                visit_origins(types, item, depth, budget, f);
            }
        }
        TyKind::Dynamic {
            shape,
            args,
            targs,
            region,
        } => {
            free(region, depth, f);
            let inner = depth + types.object_level(types.list(shape));
            for &raw in types.list(args) {
                free(Region::from_raw(raw), inner, f);
            }
            for &item in types.list(targs) {
                visit_origins(types, item, inner, budget, f);
            }
        }
        _ => {}
    }
}
