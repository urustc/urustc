//! Quantified predicates: higher-ranked trait bounds `T: for<'a> A<'a>`
//! and where-clause binders `for<'a> &'a T: A<'a>`.
//!
//! A quantified predicate is kept with the item's other trait predicates
//! ([`super::traits::Traits::preds`]) in its environment form: the item's
//! lifetimes are `bound(0, j)` as an ordinary predicate's, and the
//! binder's own lifetime `i`, `k` function binders down, is
//! `bound(QDEPTH + k, i)`: a binder far outside every other, so
//! substituting the item's regions or opening a function pointer leaves
//! it alone and erasing outer regions erases it (selection matches up to
//! regions). What it means depends on the side that meets it:
//!
//! - as an assumption, each own region is instantiated by the goal it
//!   proves ([`Cx::instantiate_quantified`]): `for<'a> T: A<'a>` proves
//!   `T: A<'x>` for any `'x`, and `for<'a> T: A<'a, 'a>` relates the
//!   goal's two regions;
//! - as an obligation, each own region is a fresh placeholder that
//!   outlives only itself (the region check's [`crate::regions`] hidden
//!   placeholder regions): a proof that needs it equal to `'static` or
//!   to a caller region fails.
//!
//! [`super::traits::Traits::quantified`] marks each quantified bound by
//! its source node with its binder's region count.

use super::Cx;
use super::elab::Lower;
use super::traits::TraitRef;
use super::ty::{Region, TyId, TyKind, Types};
use crate::names::FxMap;
use crate::syntax::{Kind, ListId, NodeId};

/// The two instances' regions and the assumption's position.
type Instances = (Vec<Region>, Vec<Region>, u32);

/// The depth of a quantified predicate's own binder in its environment
/// form.
pub const QDEPTH: u32 = 1 << 12;

/// The first region slot of a quantified proof's existential regions
/// (an impl's lifetimes its header leaves free): `Region::var(EXISTENTIAL
/// + n)`, apart from a use's slots ([`super::useneeds`]).
pub const EXISTENTIAL: u32 = 1 << 28;

pub const NESTED: &str = "nested lifetime quantification is not allowed";

/// Whether `r` is a quantified predicate's own region `depth` function
/// binders down: its binder slot.
pub fn local_slot(r: Region, depth: u32) -> Option<u32> {
    match r.as_bound() {
        Some((d, i)) if d >= QDEPTH && d - QDEPTH == depth => Some(i),
        _ => None,
    }
}

/// The own lifetimes of a binder that lifetimes `args` and types `targs`
/// under it name, by number: `own` tells the number of a region some binders
/// down. With `constrained` not those a projection or an opaque type takes:
/// its value need not name them, so it decides none (rustc's
/// `ConstrainedCollector`).
pub fn own_regions(
    types: &Types,
    (args, targs): (&[u32], &[TyId]),
    constrained: bool,
    own: impl Fn(Region, u32) -> Option<u32>,
) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    let mut note = |r: Region, depth: u32| {
        if let Some(i) = own(r, depth).filter(|i| !out.contains(i)) {
            out.push(i);
        }
    };
    for &raw in args {
        note(Region::from_raw(raw), 0);
    }
    let mut stack: Vec<(TyId, u32)> = targs.iter().map(|&t| (t, 0)).collect();
    // A type without regions names none; a shared component is walked
    // once per binder depth (a nested tuple alias is a DAG).
    let mut seen: FxMap<(TyId, u32), ()> = FxMap::default();
    while let Some((t, depth)) = stack.pop() {
        if !types.has_regions(t) || seen.insert((t, depth), ()).is_some() {
            continue;
        }
        match types.kind(t) {
            TyKind::Projection { .. } | TyKind::Opaque { .. } if constrained => {}
            TyKind::Reference {
                region, referent, ..
            } => {
                note(region, depth);
                stack.push((referent, depth));
            }
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().map(|&p| (p, depth + 1)));
                stack.push((result, depth + 1));
            }
            TyKind::Dynamic {
                shape,
                args,
                targs,
                region,
            } => {
                note(region, depth);
                let inner = depth + types.object_level(types.list(shape));
                for &raw in types.list(args) {
                    note(Region::from_raw(raw), inner);
                }
                stack.extend(types.list(targs).iter().map(|&p| (p, inner)));
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. }
            | TyKind::FnItem { args, targs, .. } => {
                for &raw in types.list(args) {
                    note(Region::from_raw(raw), depth);
                }
                stack.extend(types.list(targs).iter().map(|&p| (p, depth)));
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&p| (p, depth))),
            TyKind::Array { elem, .. }
            | TyKind::ArrayN { elem, .. }
            | TyKind::Slice(elem)
            | TyKind::Pattern { base: elem, .. }
            | TyKind::Pointer { pointee: elem, .. } => stack.push((elem, depth)),
            _ => {}
        }
    }
    out
}

/// Environment-form region `r`, `depth` binders down, in canonical
/// form: an own region bound by the innermost binder, an enclosing one
/// a binder further out.
pub fn canonical_region(r: Region, depth: u32) -> Region {
    match (local_slot(r, depth), r.as_bound()) {
        (Some(i), _) => Region::bound(depth, i),
        (None, Some((d, i))) if d >= depth && d < QDEPTH => Region::bound(d + 1, i),
        _ => r,
    }
}

/// Whether `a` and `b` are one type but for their regions: an alias
/// recorded for an environment form names its canonical type only while
/// neither was rolled back and reused ([`Cx::env_ty`]).
pub fn same_but_regions(types: &Types, a: TyId, b: TyId) -> bool {
    let mut stack = vec![(a, b)];
    while let Some((x, y)) = stack.pop() {
        if x == y {
            continue;
        }
        let pairs = |p: super::ty::List, q: super::ty::List, stack: &mut Vec<(TyId, TyId)>| {
            let (p, q) = (types.list(p), types.list(q));
            p.len() == q.len() && {
                stack.extend(p.iter().copied().zip(q.iter().copied()));
                true
            }
        };
        let same = match (types.kind(x), types.kind(y)) {
            (
                TyKind::Reference {
                    mutable: m,
                    referent: r,
                    ..
                },
                TyKind::Reference {
                    mutable: n,
                    referent: q,
                    ..
                },
            ) => {
                stack.push((r, q));
                m == n
            }
            (
                TyKind::Pointer {
                    mutable: m,
                    pointee: r,
                },
                TyKind::Pointer {
                    mutable: n,
                    pointee: q,
                },
            ) => {
                stack.push((r, q));
                m == n
            }
            (TyKind::Slice(r), TyKind::Slice(q)) => {
                stack.push((r, q));
                true
            }
            (
                TyKind::Array {
                    elem: r,
                    len_lo: l,
                    len_hi: h,
                },
                TyKind::Array {
                    elem: q,
                    len_lo: m,
                    len_hi: i,
                },
            ) => {
                stack.push((r, q));
                (l, h) == (m, i)
            }
            (TyKind::ArrayN { elem: r, len: l }, TyKind::ArrayN { elem: q, len: m }) => {
                stack.push((r, q));
                l == m
            }
            (TyKind::Tuple(p), TyKind::Tuple(q)) => pairs(p, q, &mut stack),
            (
                TyKind::Adt {
                    def: d, targs: p, ..
                },
                TyKind::Adt {
                    def: e, targs: q, ..
                },
            ) => d == e && pairs(p, q, &mut stack),
            (
                TyKind::Projection {
                    def: d, targs: p, ..
                },
                TyKind::Projection {
                    def: e, targs: q, ..
                },
            ) => d == e && pairs(p, q, &mut stack),
            (
                TyKind::Opaque {
                    id: d, targs: p, ..
                },
                TyKind::Opaque {
                    id: e, targs: q, ..
                },
            ) => d == e && pairs(p, q, &mut stack),
            (
                TyKind::Function {
                    params: p,
                    result: r,
                    ..
                },
                TyKind::Function {
                    params: q,
                    result: s,
                    ..
                },
            ) => {
                stack.push((r, s));
                pairs(p, q, &mut stack)
            }
            (
                TyKind::FnItem {
                    def: d,
                    sig: r,
                    targs: p,
                    ..
                },
                TyKind::FnItem {
                    def: e,
                    sig: s,
                    targs: q,
                    ..
                },
            ) => {
                stack.push((r, s));
                d == e && pairs(p, q, &mut stack)
            }
            (
                TyKind::Dynamic {
                    shape: d, targs: p, ..
                },
                TyKind::Dynamic {
                    shape: e, targs: q, ..
                },
            ) => types.same_erased_shape(d, e) && pairs(p, q, &mut stack),
            _ => false,
        };
        if !same {
            return false;
        }
    }
    true
}

/// Whether `r` (at any depth) is a quantified predicate's own region.
pub fn is_local(r: Region) -> bool {
    r.as_bound().is_some_and(|(d, _)| d >= QDEPTH)
}

impl Cx<'_> {
    /// The lifetime definitions a `for<..>` binder list declares, in order.
    pub(super) fn binder_lifetimes(&self, file: u32, binders: ListId) -> Vec<u32> {
        let ast = &self.k.files[file as usize].ast;
        ast.list(binders)
            .iter()
            .filter_map(|&raw| self.def_at.get(&crate::names::node_key(file, raw)).copied())
            .collect()
    }

    /// Opens the active quantifier ([`Cx::quantifier`]) in `lower`, whose
    /// frames are open.
    pub(super) fn quantify(&self, lower: &mut Lower<'_>) {
        if let Some(own) = &self.quantifier {
            lower.quantifier = Some((own.clone(), lower.frame_depth()));
            lower.canonical = self.canonical_quantifier;
        }
    }

    /// Opens binder `own` as the active quantifier; the semantic views
    /// lower it canonically. Returns the outer state for [`Cx::close_quantifier`].
    pub(super) fn open_quantifier(&mut self, own: Option<Vec<u32>>) -> (Option<Vec<u32>>, bool) {
        let canonical = own.is_some() && self.semantics;
        let outer = (
            std::mem::replace(&mut self.quantifier, own),
            self.canonical_quantifier,
        );
        self.canonical_quantifier = canonical;
        outer
    }

    pub(super) fn close_quantifier(&mut self, outer: (Option<Vec<u32>>, bool)) {
        (self.quantifier, self.canonical_quantifier) = outer;
    }

    /// `ty`, lowered in item form, in a canonical quantifier's form: its
    /// free regions one binder further out.
    pub(super) fn canonical_subject(&mut self, ty: TyId) -> TyId {
        if !self.canonical_quantifier {
            return ty;
        }
        let shift = |r: Region, depth: u32| match r.as_bound() {
            Some((d, i)) if d >= depth && d < QDEPTH => Region::bound(d + 1, i),
            _ => r,
        };
        super::declproof::map_outer::<true, true>(
            &mut self.out.types,
            ty,
            0,
            &shift,
            &mut FxMap::default(),
        )
    }

    /// Canonical `ty` in its environment form ([`QDEPTH`]); a new type
    /// naming an own lifetime prints as its canonical one.
    pub(super) fn env_ty(&mut self, ty: TyId) -> TyId {
        if !self.canonical_quantifier {
            return ty;
        }
        let env = |r: Region, depth: u32| match r.as_bound() {
            Some((d, i)) if d == depth => Region::bound(QDEPTH + depth, i),
            Some((d, i)) if d > depth && d < QDEPTH => Region::bound(d - 1, i),
            _ => r,
        };
        let mark = self.out.types.len() as u32;
        let mut memo = FxMap::default();
        let out =
            super::declproof::map_outer::<true, true>(&mut self.out.types, ty, 0, &env, &mut memo);
        for ((c, _), e) in memo {
            if e >= mark && e != c && has_local(&self.out.types, e) {
                self.out.quantified_alias.entry(e).or_insert(c);
            }
        }
        out
    }

    /// Canonical quantified subject `ty` in its environment form
    /// ([`Cx::env_ty`]) outside an open canonical quantifier
    /// (`where-callable-outlives-unused`: `for<'a> fn(&'a T): 'static`
    /// lists `fn(&'1:0 T)`).
    pub(super) fn env_subject(&mut self, ty: TyId) -> TyId {
        let outer = std::mem::replace(&mut self.canonical_quantifier, true);
        let t = self.env_ty(ty);
        self.canonical_quantifier = outer;
        t
    }

    /// Canonical region `r` in its environment form.
    pub(super) fn env_region(&self, r: Region) -> Region {
        match (self.canonical_quantifier, r.as_bound()) {
            (true, Some((0, i))) => Region::bound(QDEPTH, i),
            (true, Some((d, i))) if d < QDEPTH => Region::bound(d - 1, i),
            _ => r,
        }
    }

    /// Canonical trait reference `r` in its environment form.
    pub(super) fn env_ref(&mut self, r: TraitRef) -> TraitRef {
        if !self.canonical_quantifier {
            return r;
        }
        let raws: Vec<u32> = self
            .out
            .types
            .list(r.args)
            .iter()
            .map(|&a| self.env_region(Region::from_raw(a)).raw())
            .collect();
        let items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
        let items: Vec<TyId> = items.into_iter().map(|t| self.env_ty(t)).collect();
        TraitRef {
            def: r.def,
            args: self.out.types.intern_list(&raws),
            targs: self.out.types.intern_list(&items),
        }
    }

    /// The binder `bound`, a bound node, opens: `None` without one, else
    /// its lifetimes; a binder inside another is an error.
    pub(super) fn bound_binder(
        &self,
        file: u32,
        bound: NodeId,
    ) -> super::TResult<Option<Vec<u32>>> {
        let Kind::Bound {
            has_binder: true,
            binders,
            ..
        } = self.k.files[file as usize].ast.node(bound).kind
        else {
            return Ok(None);
        };
        if !self.quantifiers {
            return Err(self.error(file, bound, super::traits::HIGHER_RANKED));
        }
        if self.quantifier.is_some() {
            return Err(self.error(file, bound, NESTED));
        }
        Ok(Some(self.binder_lifetimes(file, binders)))
    }

    /// The projection and value of associated equality `r`
    /// (`<S as Tr<A..>>::Out == X`, [`super::traits::Traits::is_equality`]).
    pub(super) fn equality_parts(&mut self, r: TraitRef) -> (TyId, TyId) {
        let items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
        let (&value, inputs) = items.split_last().expect("an equality's value");
        let owner = self.out.traits.decls[self.out.traits.assoc_of[&r.def] as usize].def;
        // A quantified one's projection prints as its canonical form,
        // interned first ([`Cx::canonical_projection`]).
        // Only a new one is aliased: a rollback removes both.
        let canonical = self.quantified_projection_canon(r.def, owner, r.args, inputs);
        let mark = self.out.types.len() as TyId;
        let targs = self.out.types.intern_list(inputs);
        let proj = self.out.types.intern(TyKind::Projection {
            def: r.def,
            owner,
            args: r.args,
            targs,
        });
        if let Some(c) = canonical.filter(|&c| c != proj && proj >= mark) {
            self.out.quantified_alias.entry(proj).or_insert(c);
        }
        (proj, value)
    }

    /// The canonical form of an environment-form projection `def` over
    /// `args` and `inputs` naming an own region, interned (the semantic
    /// view's; `result-inherited-result`: `<<Self as Family>::Item as
    /// A<'^0>>::Out` for `type Item: Mid` with `trait Mid: for<'a> A<'a,
    /// Out = &'a u8>`). `None` when it names none.
    pub(super) fn quantified_projection_canon(
        &mut self,
        def: u32,
        owner: u32,
        args: super::ty::List,
        inputs: &[TyId],
    ) -> Option<TyId> {
        let types = &self.out.types;
        let local = types
            .list(args)
            .iter()
            .any(|&a| is_local(Region::from_raw(a)))
            || inputs.iter().any(|&t| has_local(types, t));
        (self.semantics && local).then(|| self.canonical_projection(def, owner, args, inputs))
    }

    /// The canonical form of environment-form projection `def` over
    /// `args` and `inputs`: own regions bound by the innermost binder,
    /// enclosing ones one binder further out.
    pub(super) fn canonical_projection(
        &mut self,
        def: u32,
        owner: u32,
        args: super::ty::List,
        inputs: &[TyId],
    ) -> TyId {
        let raws: Vec<u32> = self
            .out
            .types
            .list(args)
            .iter()
            .map(|&a| canonical_region(Region::from_raw(a), 0).raw())
            .collect();
        let mut memo = FxMap::default();
        let items: Vec<TyId> = inputs
            .iter()
            .map(|&t| {
                super::declproof::map_outer::<true, true>(
                    &mut self.out.types,
                    t,
                    0,
                    &canonical_region,
                    &mut memo,
                )
            })
            .collect();
        let (args, targs) = (
            self.out.types.intern_list(&raws),
            self.out.types.intern_list(&items),
        );
        self.out.types.intern(TyKind::Projection {
            def,
            owner,
            args,
            targs,
        })
    }

    /// Records the predicate sourced at `(file, node)` as quantified over
    /// the active binder.
    pub(super) fn note_quantified(&mut self, file: u32, node: u32) {
        if let Some(own) = &self.quantifier {
            let count = own.len() as u32;
            self.out
                .traits
                .quantified
                .insert(crate::names::node_key(file, node), count);
            if let Some(p) = self
                .out
                .traits
                .preds
                .last()
                .filter(|p| p.file == file && p.node == node)
            {
                self.out
                    .traits
                    .quantified_refs
                    .entry(p.tref)
                    .or_insert(count);
            }
        }
    }

    /// Assumption `a` (environment form) with each own region replaced by
    /// the region of goal `(targs, regions)` at its first position; one
    /// the goal does not show stays `'static`. `a` itself when it has
    /// none.
    pub(super) fn instantiate_quantified(
        &mut self,
        a: TraitRef,
        goal: &[TyId],
        regions: &[Region],
    ) -> TraitRef {
        instantiate_in(&mut self.out.types, a, goal, regions)
    }
}

/// [`Cx::instantiate_quantified`] over `types`.
pub(super) fn instantiate_in(
    types_mut: &mut Types,
    a: TraitRef,
    goal: &[TyId],
    regions: &[Region],
) -> TraitRef {
    let types = &*types_mut;
    let raws = types.list(a.args);
    let items: Vec<TyId> = types.list(a.targs).to_vec();
    let has = raws.iter().any(|&r| is_local(Region::from_raw(r)))
        || items.iter().any(|&t| has_local(types, t));
    if !has {
        return a;
    }
    let mut map: FxMap<u32, Region> = FxMap::default();
    for (&raw, &g) in raws.iter().zip(regions) {
        if let Some(i) = local_slot(Region::from_raw(raw), 0) {
            map.entry(i).or_insert(g);
        }
    }
    for (&t, &g) in items.iter().zip(goal) {
        align(types, t, g, &mut map);
    }
    let subst = |r: Region, depth: u32| match local_slot(r, depth) {
        Some(i) => {
            let g = map.get(&i).copied().unwrap_or(Region::STATIC);
            match g.as_bound() {
                Some((d, k)) => Region::bound(d + depth, k),
                None => g,
            }
        }
        None => r,
    };
    let raws: Vec<u32> = raws
        .iter()
        .map(|&r| subst(Region::from_raw(r), 0).raw())
        .collect();
    let mut memo = FxMap::default();
    let items: Vec<TyId> = items
        .into_iter()
        .map(|t| super::declproof::map_outer::<true, true>(types_mut, t, 0, &subst, &mut memo))
        .collect();
    TraitRef {
        def: a.def,
        args: types_mut.intern_list(&raws),
        targs: types_mut.intern_list(&items),
    }
}

impl Cx<'_> {
    /// `r` with its own regions renumbered in first-occurrence order
    /// (region arguments, then type arguments): alpha-equivalent
    /// quantified predicates (`for<'a, 'b> A<'a, 'b>`, `for<'b, 'a>
    /// A<'a, 'b>`, `for<'unused, 'a> A<'a>` beside `for<'a> A<'a>`) are
    /// one predicate.
    pub(super) fn alpha_normal(&mut self, r: TraitRef) -> TraitRef {
        if !ref_has_local(&self.out.types, &r) {
            return r;
        }
        let order = std::cell::RefCell::new(Vec::<u32>::new());
        let note = |x: Region, depth: u32| {
            if let Some(i) = local_slot(x, depth)
                && !order.borrow().contains(&i)
            {
                order.borrow_mut().push(i);
            }
            x
        };
        for &a in self.out.types.list(r.args) {
            note(Region::from_raw(a), 0);
        }
        let items: Vec<TyId> = self.out.types.list(r.targs).to_vec();
        let mut memo = FxMap::default();
        for &t in &items {
            super::declproof::map_outer::<true, true>(&mut self.out.types, t, 0, &note, &mut memo);
        }
        let order = order.into_inner();
        if order.iter().enumerate().all(|(n, &i)| n as u32 == i) {
            return r;
        }
        let renumber = |x: Region, depth: u32| match local_slot(x, depth) {
            Some(i) => Region::bound(
                QDEPTH + depth,
                order.iter().position(|&j| j == i).unwrap_or(0) as u32,
            ),
            None => x,
        };
        let raws: Vec<u32> = self
            .out
            .types
            .list(r.args)
            .to_vec()
            .into_iter()
            .map(|a| renumber(Region::from_raw(a), 0).raw())
            .collect();
        let mut memo = FxMap::default();
        let items: Vec<TyId> = items
            .into_iter()
            .map(|t| {
                super::declproof::map_outer::<true, true>(
                    &mut self.out.types,
                    t,
                    0,
                    &renumber,
                    &mut memo,
                )
            })
            .collect();
        TraitRef {
            def: r.def,
            args: self.out.types.intern_list(&raws),
            targs: self.out.types.intern_list(&items),
        }
    }
}

/// The binder region count of quantified predicate `r` (environment
/// form): one past its highest own region slot, at any depth.
pub fn local_count(types: &Types, r: &TraitRef) -> u32 {
    let slot = |r: Region| match is_local(r) {
        true => r.as_bound().map_or(0, |(_, i)| i + 1),
        false => 0,
    };
    let own = types
        .list(r.args)
        .iter()
        .map(|&a| slot(Region::from_raw(a)));
    let items = types.list(r.targs).iter().map(|&t| slot_count(types, t));
    own.chain(items).max().unwrap_or(0)
}

/// Whether quantified predicate `r` (environment form) names its own
/// regions only inside its type arguments (`for<'a> T: Read<&'a u8>`).
pub fn type_local(types: &Types, r: &TraitRef) -> bool {
    !types
        .list(r.args)
        .iter()
        .any(|&a| is_local(Region::from_raw(a)))
        && types.list(r.targs).iter().any(|&t| has_local(types, t))
}

/// The region pairs of `a` against `b` (as [`super::semantic::
/// region_pairs`]) with the function binders around each, in preorder;
/// an identical part is walked only when it names a quantified
/// predicate's own region (`fn(&'a u8)` in `for<'a> Read<fn(&'a u8)>`:
/// the goal's opening and the assumption's instance relate there).
pub(super) fn depth_pairs(types: &Types, a: TyId, b: TyId, out: &mut Vec<(Region, Region, u32)>) {
    let mut stack = vec![(a, b, 0u32)];
    while let Some((a, b, d)) = stack.pop() {
        if a == b && !has_local(types, a) {
            continue;
        }
        let zip = |x: List, y: List, d: u32, stack: &mut Vec<(TyId, TyId, u32)>| {
            stack.extend(
                types
                    .list(x)
                    .iter()
                    .zip(types.list(y))
                    .rev()
                    .map(|(&p, &q)| (p, q, d)),
            );
        };
        match (types.kind(a), types.kind(b)) {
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
            ) if m == n => {
                out.push((r, s, d));
                stack.push((x, y, d));
            }
            (
                TyKind::Adt {
                    def: p,
                    args: r,
                    targs: x,
                },
                TyKind::Adt {
                    def: q,
                    args: s,
                    targs: y,
                },
            ) if p == q => {
                out.extend(
                    types
                        .list(r)
                        .iter()
                        .zip(types.list(s))
                        .map(|(&r, &s)| (Region::from_raw(r), Region::from_raw(s), d)),
                );
                zip(x, y, d, &mut stack);
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) if types.list(x).len() == types.list(y).len() => {
                zip(x, y, d, &mut stack)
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
            ) if types.list(x).len() == types.list(y).len() => {
                stack.push((r, s, d + 1));
                zip(x, y, d + 1, &mut stack);
            }
            (
                TyKind::Dynamic {
                    shape: p,
                    args: r,
                    targs: x,
                    region: o,
                },
                TyKind::Dynamic {
                    shape: q,
                    args: s,
                    targs: y,
                    region: l,
                },
            ) if p == q => {
                let inner = d + types.object_level(types.list(p));
                let own = types.list(r).iter().zip(types.list(s));
                out.extend(own.map(|(&r, &s)| (Region::from_raw(r), Region::from_raw(s), inner)));
                out.push((o, l, d));
                zip(x, y, inner, &mut stack);
            }
            (TyKind::Pointer { pointee: x, .. }, TyKind::Pointer { pointee: y, .. })
            | (TyKind::Slice(x), TyKind::Slice(y)) => stack.push((x, y, d)),
            _ => {}
        }
    }
}

/// Whether trait reference `r` names a quantified predicate's own region.
pub fn ref_has_local(types: &Types, r: &TraitRef) -> bool {
    types
        .list(r.args)
        .iter()
        .any(|&a| is_local(Region::from_raw(a)))
        || types.list(r.targs).iter().any(|&t| has_local(types, t))
}

/// Whether `ty` names a quantified predicate's own region.
pub fn has_local(types: &Types, ty: TyId) -> bool {
    types.has_regions(ty) && any_region(types, ty, &mut is_local)
}

/// How many slots of a quantified predicate's binder `ty` reaches: one
/// past the last it names.
pub fn slot_count(types: &Types, ty: TyId) -> u32 {
    let mut count = 0;
    any_region(types, ty, &mut |r| {
        if is_local(r) {
            count = count.max(r.as_bound().map_or(0, |(_, i)| i + 1));
        }
        false
    });
    count
}

/// Whether `test` holds of a region `ty` names, asked of each in turn.
/// Each distinct `TyId` is visited once so nested tuple/ADT DAGs stay
/// linear.
fn any_region(types: &Types, ty: TyId, test: &mut dyn FnMut(Region) -> bool) -> bool {
    let mut seen: FxMap<TyId, ()> = FxMap::default();
    let mut stack = vec![ty];
    while let Some(t) = stack.pop() {
        if !types.has_regions(t) || seen.insert(t, ()).is_some() {
            continue;
        }
        match types.kind(t) {
            TyKind::Reference {
                region, referent, ..
            } => {
                if test(region) {
                    return true;
                }
                stack.push(referent);
            }
            TyKind::Adt { args, targs, .. } | TyKind::Projection { args, targs, .. } => {
                if types.list(args).iter().any(|&r| test(Region::from_raw(r))) {
                    return true;
                }
                stack.extend(types.list(targs).iter().copied());
            }
            TyKind::Opaque { args, targs, .. } => {
                if types.list(args).iter().any(|&r| test(Region::from_raw(r))) {
                    return true;
                }
                stack.extend(types.list(targs).iter().copied());
            }
            TyKind::Dynamic {
                args,
                targs,
                region,
                ..
            } => {
                let own = types.list(args).iter().map(|&r| Region::from_raw(r));
                if own.chain([region]).any(&mut *test) {
                    return true;
                }
                stack.extend(types.list(targs).iter().copied());
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().copied()),
            TyKind::Function { params, result, .. } => {
                stack.extend(types.list(params).iter().copied());
                stack.push(result);
            }
            TyKind::FnItem { sig, targs, .. } => {
                stack.push(sig);
                stack.extend(types.list(targs).iter().copied());
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } | TyKind::Slice(elem) => {
                stack.push(elem)
            }
            TyKind::Pointer { pointee, .. } => stack.push(pointee),
            _ => {}
        }
    }
    false
}

/// Binds each own region of template `t` to the region at its position
/// in `g` (structurally equal up to regions), first occurrence first.
fn align(types: &Types, t: TyId, g: TyId, map: &mut FxMap<u32, Region>) {
    let mut stack = vec![(t, g, 0u32)];
    while let Some((t, g, depth)) = stack.pop() {
        if !types.has_regions(t) {
            continue;
        }
        let pair = |a: Region, b: Region, depth: u32, map: &mut FxMap<u32, Region>| {
            if let Some(i) = local_slot(a, depth) {
                // A goal region bound below the template's own binder
                // cannot instantiate it.
                let b = match b.as_bound() {
                    Some((d, _)) if d < depth => return,
                    Some((d, k)) => Region::bound(d - depth, k),
                    None => b,
                };
                map.entry(i).or_insert(b);
            }
        };
        match (types.kind(t), types.kind(g)) {
            (
                TyKind::Reference {
                    region: a,
                    referent: x,
                    ..
                },
                TyKind::Reference {
                    region: b,
                    referent: y,
                    ..
                },
            ) => {
                pair(a, b, depth, map);
                stack.push((x, y, depth));
            }
            (
                TyKind::Adt {
                    args: a, targs: x, ..
                },
                TyKind::Adt {
                    args: b, targs: y, ..
                },
            )
            | (
                TyKind::Projection {
                    args: a, targs: x, ..
                },
                TyKind::Projection {
                    args: b, targs: y, ..
                },
            )
            | (
                TyKind::Opaque {
                    args: a, targs: x, ..
                },
                TyKind::Opaque {
                    args: b, targs: y, ..
                },
            ) => {
                for (&r, &s) in types.list(a).iter().zip(types.list(b)) {
                    pair(Region::from_raw(r), Region::from_raw(s), depth, map);
                }
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied())
                        .map(|(x, y)| (x, y, depth)),
                );
            }
            (TyKind::Tuple(x), TyKind::Tuple(y)) => {
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied())
                        .map(|(x, y)| (x, y, depth)),
                );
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
                stack.extend(
                    types
                        .list(x)
                        .iter()
                        .copied()
                        .zip(types.list(y).iter().copied())
                        .map(|(x, y)| (x, y, depth + 1)),
                );
                stack.push((r, s, depth + 1));
            }
            (
                TyKind::Dynamic {
                    shape,
                    args: a,
                    targs: x,
                    region: r,
                },
                TyKind::Dynamic {
                    args: b,
                    targs: y,
                    region: s,
                    ..
                },
            ) => {
                pair(r, s, depth, map);
                let inner = depth + types.object_level(types.list(shape));
                for (&r, &s) in types.list(a).iter().zip(types.list(b)) {
                    pair(Region::from_raw(r), Region::from_raw(s), inner, map);
                }
                let items = types.list(x).iter().zip(types.list(y));
                stack.extend(items.map(|(&x, &y)| (x, y, inner)));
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
}

/// A quantified requirement no choice of its regions satisfies.
pub const REQUIRED: &str = "required lifetime does not outlive its target";

/// Whether the requirements `needs` (`long: short`) can hold when each
/// own region ([`is_local`]) is a placeholder that outlives only itself
/// and each existential (`var(n)`: an impl's free lifetime or a use's
/// slot) any region:
/// through existentials, a placeholder reaches only itself, and only
/// `'static` reaches a placeholder. Requirements between other regions
/// are left to the region checker; `statics` are known to outlive
/// `'static`.
pub fn placeholders_hold(needs: &[(Region, Region)], statics: &[Region]) -> bool {
    placeholder_reach(needs, |r, found| match is_local(r) {
        true => found.is_empty(),
        false => r == Region::STATIC || statics.contains(&r) || !found.iter().any(|&s| is_local(s)),
    })
}

/// Whether `needs` make one placeholder reach another (through
/// existentials): no region solution meets them.
pub fn placeholders_meet(needs: &[(Region, Region)]) -> bool {
    !placeholder_reach(needs, |r, found| {
        !is_local(r) || !found.iter().any(|&s| is_local(s) && s != r)
    })
}

/// Whether `check` holds for each non-existential region of `needs`
/// with the non-existential regions it reaches through existentials.
fn placeholder_reach(
    needs: &[(Region, Region)],
    check: impl Fn(Region, &[Region]) -> bool,
) -> bool {
    // A use's slots are body regions, free here as existentials are.
    let existential = |r: Region| r.as_var().is_some();
    let quantified = |r: Region| is_local(r) || existential(r);
    let mut edges: FxMap<Region, Vec<Region>> = FxMap::default();
    for &(long, short) in needs {
        if long != short && (quantified(long) || quantified(short)) {
            edges.entry(long).or_default().push(short);
        }
    }
    // The non-existential regions `from` reaches through existentials.
    let reach = |from: Region| {
        let mut seen: Vec<Region> = vec![from];
        let mut stack = vec![from];
        let mut found = Vec::new();
        while let Some(r) = stack.pop() {
            for &s in edges.get(&r).map_or(&[][..], Vec::as_slice) {
                if seen.contains(&s) {
                    continue;
                }
                seen.push(s);
                match existential(s) {
                    true => stack.push(s),
                    false => found.push(s),
                }
            }
        }
        found
    };
    edges
        .keys()
        .filter(|&&r| !existential(r))
        .all(|&r| check(r, &reach(r)))
}

impl super::body::Body<'_, '_> {
    /// Records the semantic view's instances of the body's quantified
    /// assumptions under its universal aliases (their `quantifier` rows:
    /// `where &'x T: for<'a> A<'a>` in a body is `&'1 T: for<'a> A<'a>`).
    pub(super) fn quantified_instances(&mut self) {
        if self.cx.out.traits.quantified.is_empty() {
            return;
        }
        let preds: Vec<super::traits::TraitPred> = self.cx.out.traits.preds_of(self.def).to_vec();
        let aliases = self.aliases.clone();
        for p in preds {
            let Some(&count) = self
                .cx
                .out
                .traits
                .quantified
                .get(&crate::names::node_key(p.file, p.node))
            else {
                continue;
            };
            let s = super::ty::Subst {
                regions: Some(&aliases),
                types: &[],
            };
            let raws: Vec<u32> = self.cx.out.types.list(p.tref.args).to_vec();
            let raws: Vec<u32> = raws
                .into_iter()
                .map(|r| match Region::from_raw(r).as_bound() {
                    Some((0, j)) => aliases
                        .get(j as usize)
                        .copied()
                        .unwrap_or(Region::from_raw(r))
                        .raw(),
                    _ => r,
                })
                .collect();
            if self.cx.out.traits.is_equality(p.tref.def) {
                self.equality_instance(count, (p.tref, &raws), s);
                continue;
            }
            let items: Vec<TyId> = self.cx.out.types.list(p.tref.targs).to_vec();
            let items: Vec<TyId> = items
                .into_iter()
                .map(|t| self.cx.out.types.subst(t, s))
                .collect();
            let r = TraitRef {
                def: p.tref.def,
                args: self.cx.out.types.intern_list(&raws),
                targs: self.cx.out.types.intern_list(&items),
            };
            let subject = self.cx.out.types.list(r.targs)[0];
            self.cx.out.quantified_instances.push((
                count,
                subject,
                super::semantic::Bound::Trait(r),
            ));
        }
    }

    /// The instance row of quantified equality `r` (environment form,
    /// `count` own lifetimes, lifetime arguments `raws` and types under
    /// the body's aliases `s`): its projection, then its value, interned
    /// in that order with own lifetimes bound by the quantifier
    /// (`for<'a> T: A<'a, Out = &'x u8>` is `<T as A<'^0>>::Out == &'1
    /// u8`).
    fn equality_instance(
        &mut self,
        count: u32,
        (r, raws): (TraitRef, &[u32]),
        s: super::ty::Subst<'_>,
    ) {
        let types = &mut self.cx.out.types;
        let Some(&decl) = self.cx.out.traits.assoc_of.get(&r.def) else {
            return;
        };
        let owner = self.cx.out.traits.decls[decl as usize].def;
        // One walk: an environment-form intermediate would print as
        // the canonical result (`equality-captured-result`).
        let aliases = s.regions.unwrap_or_default();
        let bound = |r: Region, depth: u32| match (local_slot(r, depth), r.as_bound()) {
            (Some(i), _) => Region::bound(depth, i),
            (None, Some((d, j))) if d == depth => aliases.get(j as usize).copied().unwrap_or(r),
            _ => r,
        };
        let mut memo = crate::names::FxMap::default();
        let items: Vec<TyId> = types.list(r.targs).to_vec();
        let Some((&value, inputs)) = items.split_last() else {
            return;
        };
        let inputs: Vec<TyId> = inputs
            .iter()
            .map(|&t| super::declproof::map_outer::<true, true>(types, t, 0, &bound, &mut memo))
            .collect();
        let args: Vec<u32> = raws
            .iter()
            .map(|&a| bound(Region::from_raw(a), 0).raw())
            .collect();
        let (args, targs) = (types.intern_list(&args), types.intern_list(&inputs));
        let subject = types.intern(TyKind::Projection {
            def: r.def,
            owner,
            args,
            targs,
        });
        let value = super::declproof::map_outer::<true, true>(types, value, 0, &bound, &mut memo);
        self.cx.out.quantified_instances.push((
            count,
            subject,
            super::semantic::Bound::Equal(value),
        ));
    }

    /// Whether quantified condition `p` of a lookup candidate, over its
    /// resolved goal `goal`, fails with its own regions placeholders
    /// (rustc's leak check while probing): `impl<F: for<'r> Tr<'r>>
    /// S<F>` does not apply to `S<u8>` under `impl Tr<'static> for u8`,
    /// so a trait member of that name is looked up instead (reference
    /// `scoped-lookup/fallback-static`). The candidate's own lifetimes
    /// are free; an unresolved goal decides nothing.
    pub(super) fn quantified_fails(&mut self, p: TraitRef, goal: &[super::infer::T]) -> bool {
        if !ref_has_local(&self.cx.out.types, &p) {
            return false;
        }
        let mut items = Vec::with_capacity(goal.len());
        for &t in goal {
            match self.complete(t) {
                Some(ty) => items.push(ty),
                None => return false,
            }
        }
        let regions: Vec<Region> = self
            .cx
            .out
            .types
            .list(p.args)
            .iter()
            .map(|&a| match Region::from_raw(a).as_bound() {
                Some((0, j)) => Region::var(1 + j),
                _ => Region::from_raw(a),
            })
            .collect();
        let env = self.env();
        let (file, node) = (self.file, self.root);
        let cx = &mut *self.cx;
        let mark = cx.out.types.mark();
        let saved = (
            cx.proofs.needs.replace(Vec::new()),
            cx.proofs.site,
            cx.proofs.use_site,
        );
        cx.proofs.site = (file, node.index(), "");
        cx.proofs.use_site = true;
        cx.proofs.probing = true;
        let proved = cx.proves(&env, p.def, &items, &regions, 0, file, node);
        cx.proofs.probing = false;
        let needs = std::mem::replace(&mut cx.proofs.needs, saved.0).unwrap_or_default();
        (cx.proofs.site, cx.proofs.use_site) = (saved.1, saved.2);
        cx.out.types.rollback(mark);
        if !matches!(proved, Ok(true)) {
            return false;
        }
        let pairs: Vec<(Region, Region)> = needs
            .iter()
            .filter_map(|n| match (n.long, n.short) {
                (super::declregions::RNode::Region(a), super::declregions::RNode::Region(b)) => {
                    Some((a, b))
                }
                _ => None,
            })
            .collect();
        !placeholders_hold(&pairs, &[])
    }

    /// Proves each quantified bound of the opened opaque declarations
    /// `vars` on its recorded hidden type, each own region a placeholder
    /// ([`placeholders_hold`]): `impl Read<'static> for u8` gives no `fn
    /// f() -> impl for<'a> Read<'a>`, reported at the opaque type. Then
    /// on the hidden types before their erasure (`signature`), which keep
    /// the signature's lifetimes, reported at the body as the region
    /// phase does (`false-every-lifetime`: `&'b u8` meets no `for<'a>
    /// All<'a>` under `impl<'a, 'b: 'a> All<'a> for &'b u8`).
    pub(super) fn quantified_opaque_bounds(
        &mut self,
        vars: &[(u32, super::infer::T)],
        signature: &[TyId],
    ) -> super::TResult<()> {
        // The semantic views leave the leak check to the region phase
        // (accepted there).
        if self.cx.semantics {
            return Ok(());
        }
        for (k, &(id, _)) in vars.iter().enumerate() {
            self.quantified_opaque_bound(id, None)?;
            if let Some(&hidden) = signature.get(k)
                && hidden != self.cx.out.opaques.decls[id as usize].hidden
            {
                self.quantified_opaque_bound(id, Some(hidden))?;
            }
        }
        Ok(())
    }

    /// [`Body::quantified_opaque_bounds`] of opaque declaration `id` on its
    /// recorded hidden type, else on `signature`'s.
    fn quantified_opaque_bound(&mut self, id: u32, signature: Option<TyId>) -> super::TResult<()> {
        {
            let decl = &self.cx.out.opaques.decls[id as usize];
            let (source, app) = (decl.source, decl.app);
            let hidden = signature.unwrap_or(decl.hidden);
            let types = &self.cx.out.types;
            let quantified = |r: &&TraitRef| {
                types
                    .list(r.args)
                    .iter()
                    .any(|&a| is_local(Region::from_raw(a)))
                    || types.list(r.targs).iter().any(|&t| has_local(types, t))
            };
            let refs: Vec<TraitRef> = decl.refs.iter().filter(quantified).copied().collect();
            if refs.is_empty() || hidden == crate::names::NONE {
                return Ok(());
            }
            let hidden = fill_static(&mut self.cx.out, hidden);
            let env = self.env();
            let node = NodeId::from_index(source.1);
            let cx = &mut *self.cx;
            let goals: Vec<(u32, Vec<TyId>, Vec<Region>)> = refs
                .into_iter()
                .map(|r| {
                    let goal: Vec<TyId> = cx
                        .out
                        .types
                        .list(r.targs)
                        .iter()
                        .map(|&t| if t == app { hidden } else { t })
                        .collect();
                    let regions: Vec<Region> = cx
                        .out
                        .types
                        .list(r.args)
                        .iter()
                        .map(|&a| Region::from_raw(a))
                        .collect();
                    (r.def, goal, regions)
                })
                .collect();
            // A lifetime the item bounds by `'static` is one (bound
            // checking: `where 'b: 'static`).
            let statics: Vec<Region> = match signature {
                Some(_) => cx
                    .owner_outlives(self.def)
                    .into_iter()
                    .filter_map(|p| match p.subject {
                        super::Subject::Region(r) if p.bound == Region::STATIC => Some(r),
                        _ => None,
                    })
                    .collect(),
                None => Vec::new(),
            };
            let (_, holds) = cx.prove_placeholders(&env, goals, (source.0, node), &statics)?;
            if !holds {
                let node = signature.map_or(node, |_| self.root);
                return Err(self.cx.error(source.0, node, REQUIRED));
            }
        }
        Ok(())
    }
}

impl Cx<'_> {
    /// Proves goals `(trait, arguments, lifetime arguments)` under `env`
    /// at `(file, node)`: whether every one proved, and whether the
    /// region relations the proofs need hold with each own region a
    /// placeholder ([`placeholders_hold`]).
    pub(super) fn prove_placeholders(
        &mut self,
        env: &[TraitRef],
        goals: Vec<(u32, Vec<TyId>, Vec<Region>)>,
        (file, node): (u32, NodeId),
        statics: &[Region],
    ) -> super::TResult<(bool, bool)> {
        let (proved, pairs) = self.placeholder_pairs(env, goals, (file, node))?;
        Ok((proved, placeholders_hold(&pairs, statics)))
    }

    /// [`Cx::prove_placeholders`]'s proof: whether `goals` are proved,
    /// with the region requirements they make.
    pub(super) fn placeholder_pairs(
        &mut self,
        env: &[TraitRef],
        goals: Vec<(u32, Vec<TyId>, Vec<Region>)>,
        (file, node): (u32, NodeId),
    ) -> super::TResult<(bool, Vec<(Region, Region)>)> {
        let saved = (
            self.proofs.needs.replace(Vec::new()),
            self.proofs.site,
            self.proofs.use_site,
        );
        self.proofs.site = (file, node.index(), "");
        self.proofs.use_site = true;
        let mut proved = Ok(true);
        for (def, goal, regions) in goals {
            proved = self.proves(env, def, &goal, &regions, 0, file, node);
            if !matches!(proved, Ok(true)) {
                break;
            }
        }
        let needs = std::mem::replace(&mut self.proofs.needs, saved.0).unwrap_or_default();
        (self.proofs.site, self.proofs.use_site) = (saved.1, saved.2);
        let proved = proved?;
        let pairs: Vec<(Region, Region)> = needs
            .iter()
            .filter_map(|n| match (n.long, n.short) {
                (super::declregions::RNode::Region(a), super::declregions::RNode::Region(b)) => {
                    Some((a, b))
                }
                _ => None,
            })
            .collect();
        Ok((proved, pairs))
    }
}

/// `ty`, a recorded hidden type (regions erased to `'static`), with the
/// lifetime arguments its erasure dropped from aggregates restored as
/// `'static` too.
pub(super) fn fill_static(out: &mut super::Typed, ty: TyId) -> TyId {
    let kind = match out.types.kind(ty) {
        TyKind::Tuple(items) => {
            let items: Vec<TyId> = out.types.list(items).to_vec();
            let items: Vec<TyId> = items.into_iter().map(|t| fill_static(out, t)).collect();
            return out.types.tuple(&items);
        }
        TyKind::Array {
            elem,
            len_lo,
            len_hi,
        } => TyKind::Array {
            elem: fill_static(out, elem),
            len_lo,
            len_hi,
        },
        TyKind::ArrayN { elem, len } => TyKind::ArrayN {
            elem: fill_static(out, elem),
            len,
        },
        TyKind::Slice(elem) => TyKind::Slice(fill_static(out, elem)),
        TyKind::Pattern { base, pat } => TyKind::Pattern {
            base: fill_static(out, base),
            pat,
        },
        TyKind::Pointer { mutable, pointee } => TyKind::Pointer {
            mutable,
            pointee: fill_static(out, pointee),
        },
        TyKind::Reference {
            mutable,
            region,
            referent,
        } => TyKind::Reference {
            mutable,
            region,
            referent: fill_static(out, referent),
        },
        TyKind::Adt { def, args, targs } => {
            let items: Vec<TyId> = out.types.list(targs).to_vec();
            let items: Vec<TyId> = items.into_iter().map(|t| fill_static(out, t)).collect();
            let lifetimes = out.generics_of(def).0.len();
            let args = match args == super::ty::List::EMPTY && lifetimes > 0 {
                true => out
                    .types
                    .intern_list(&vec![Region::STATIC.raw(); lifetimes]),
                false => args,
            };
            TyKind::Adt {
                def,
                args,
                targs: out.types.intern_list(&items),
            }
        }
        _ => return ty,
    };
    out.types.intern(kind)
}

use super::TResult;
use super::infer::{Projection, T};
use super::ty::List;
use crate::names::NONE;

impl Cx<'_> {
    /// A body's shorthand `X::Item` (path `node`, name segment `last`) of
    /// term `term` through its one quantified bound `(def, trait, file,
    /// bound)`: the bound's application with each binder lifetime a fresh
    /// annotation region, as `<X as Tr<'_>>::Item`
    /// (`higher-ranked-source/shorthand-local`: `T::Out` under `for<'a>
    /// T: A<'a>` is `<T as A<'1>>::Out`). Its own supertrait's member, or
    /// a binder lifetime in its types, stays unresolved.
    pub(super) fn quantified_shorthand(
        &mut self,
        lower: &mut Lower<'_>,
        node: NodeId,
        last: NodeId,
        term: TyId,
        (def, trait_def, bfile, bound): (u32, u32, u32, u32),
    ) -> TResult<T> {
        let file = lower.file;
        let ast = &self.k.files[bfile as usize].ast;
        let binders = match ast.node(NodeId::from_index(bound)).kind {
            Kind::Bound {
                has_binder: true,
                binders,
                ..
            } => Some(binders),
            _ => match self
                .binder_bounds
                .get(&crate::names::node_key(bfile, bound))
                .map(|&w| ast.node(NodeId::from_index(w)).kind)
            {
                Some(Kind::Where { binders, .. }) => Some(binders),
                _ => None,
            },
        };
        let (Some(binders), true) = (binders, self.assoc_of_trait(def) == trait_def) else {
            return Err(self.error(file, node, super::assoc::NO_SUCH));
        };
        let own = self.binder_lifetimes(bfile, binders);
        let outer = lower.quantifier.replace((own, lower.frame_depth()));
        let canonical = std::mem::replace(&mut lower.canonical, false);
        let lowered = self.shorthand_bound(lower, last, trait_def, bfile, bound, term);
        lower.quantifier = outer;
        lower.canonical = canonical;
        let (regions, targs) = lowered?;
        let types = &self.out.types;
        let closed = targs.iter().all(|t| {
            t.as_canon()
                .is_some_and(|t| !super::declproof::escapes(types, t, u32::MAX))
        });
        if !closed {
            return Err(self.error(file, node, super::assoc::NO_SUCH));
        }
        let mut opened: Vec<Option<Region>> = Vec::new();
        let mut raws = Vec::with_capacity(regions.len());
        for r in regions {
            let r = match super::quantified::local_slot(r, 0) {
                Some(i) => {
                    let i = i as usize;
                    if opened.len() <= i {
                        opened.resize(i + 1, None);
                    }
                    match opened[i] {
                        Some(f) => f,
                        None => *opened[i].insert(self.fresh_region(lower, node)),
                    }
                }
                None => r,
            };
            raws.push(r.raw());
        }
        let args = self.out.types.intern_list(&raws);
        self.projection_type(lower, node, def, trait_def, args, targs)
    }
}

impl super::body::Body<'_, '_> {
    /// The semantic view's rows of projection `p` at the proof site met
    /// by quantified assumption `a`: each lifetime argument that is a
    /// region variable equal to itself, a fresh `inference` region at the
    /// site per binder region, and the arguments equal to the binder's
    /// (`higher-ranked-source/shorthand-local`: `<T as A<'1>>::Out` under
    /// `for<'a> T: A<'a>` is `1 = 1`, `1 = 2`; `'static = 2` for
    /// `A<'static>`).
    pub(super) fn quantified_site_rows(&mut self, p: &Projection, a: TraitRef) {
        let Some(site) = self.sem.proof_site else {
            return;
        };
        if self.inf.probing() || p.use_at != NONE || p.goal_at != NONE || p.binder > 0 {
            return;
        }
        self.quantified_rows(site, p.args, a);
    }

    /// A body annotation's rigid projections met by quantified
    /// assumptions, proved again at annotation `node` as the body types
    /// it ([`Body::quantified_site_rows`];
    /// `higher-ranked-source/shorthand-local`: `<T as A<'1>>::Out` is
    /// `1 = 1`, `1 = 2` in the annotation pass, then `1 = 1`, `1 = 3`
    /// at the `let`).
    pub(super) fn quantified_annotation_rows(&mut self, node: NodeId, ty: TyId) {
        if !self.cx.semantics
            || self.inf.probing()
            || self.cx.out.traits.quantified_refs.is_empty()
            || !self.cx.out.types.has_projections(ty)
        {
            return;
        }
        let env = self.env();
        let mut found: Vec<(List, TraitRef)> = Vec::new();
        let types = &self.cx.out.types;
        let mut stack = vec![ty];
        while let Some(t) = stack.pop() {
            match types.kind(t) {
                TyKind::Projection {
                    owner, args, targs, ..
                } => {
                    let items = types.list(targs);
                    let assumed = env.iter().find(|a| {
                        a.def == owner && self.cx.out.traits.quantified_refs.contains_key(a) && {
                            let x = types.list(a.targs);
                            x.len() <= items.len()
                                && x.iter()
                                    .zip(items)
                                    .all(|(&p, &q)| super::assoc::same_erased(types, p, q))
                        }
                    });
                    if let Some(&a) = assumed {
                        found.push((args, a));
                    }
                }
                TyKind::Reference { referent: e, .. }
                | TyKind::Pointer { pointee: e, .. }
                | TyKind::Slice(e) => stack.push(e),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                TyKind::Adt { targs: items, .. } | TyKind::Tuple(items) => {
                    stack.extend(types.list(items).iter().rev().copied())
                }
                _ => {}
            }
        }
        for (args, a) in found {
            self.quantified_rows(node, args, a);
        }
    }

    /// The rows of a proof at `site` of an application over lifetime
    /// arguments `args` by quantified assumption `a`
    /// ([`Body::quantified_site_rows`]).
    fn quantified_rows(&mut self, site: NodeId, args: List, a: TraitRef) {
        let Some(&count) = self.cx.out.traits.quantified_refs.get(&a) else {
            return;
        };
        let types = &self.cx.out.types;
        let goal: Vec<Region> = types
            .list(args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let own: Vec<Region> = types
            .list(a.args)
            .iter()
            .map(|&r| Region::from_raw(r))
            .collect();
        let body = (self.file, self.root.index());
        for &g in &goal {
            if g.as_var().is_some() {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: g.raw(),
                    right: g.raw(),
                });
            }
        }
        let inst: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(site, "inference"))
            .collect();
        for (&g, &r) in goal.iter().zip(&own) {
            if let Some(&q) = super::quantified::local_slot(r, 0).and_then(|i| inst.get(i as usize))
            {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: g.raw(),
                    right: q.raw(),
                });
            }
        }
    }
}

impl Cx<'_> {
    /// Function `def`'s quantified where-clauses that name no trait
    /// ([`super::traits::Traits::quantified_extras`]): a bare parameter's
    /// outlives bound naming the binder's own lifetime, and built-in
    /// bounds (a composite subject as the semantic view lowered it).
    pub(super) fn quantified_extras(
        &mut self,
        def: u32,
    ) -> std::rc::Rc<Vec<super::traits::QuantifiedExtra>> {
        if let Some(e) = self.out.traits.quantified_extras.get(&def) {
            return e.clone();
        }
        let mut out = Vec::new();
        let (file, node) = (
            self.k.defs[def as usize].file,
            self.k.defs[def as usize].node,
        );
        let item = match (file != NONE && node != NONE).then(|| {
            self.k.files[file as usize]
                .ast
                .node(NodeId::from_index(node))
                .kind
        }) {
            Some(Kind::Item(id)) => Some(*self.k.files[file as usize].ast.item(id)),
            _ => None,
        };
        let wheres: Vec<u32> = item.map_or(Vec::new(), |item| {
            self.k.files[file as usize]
                .ast
                .list(item.where_clause)
                .to_vec()
        });
        // The user-trait bounds before each (its goal's place among the
        // use's trait goals, `g3`: `for<'a> T: 'a, for<'b> T: A<'b>`
        // proves the outlives bound first).
        let mut traits = 0u32;
        if let Some(item) = item {
            let ast = &self.k.files[file as usize].ast;
            for &g in ast.list(item.generics) {
                if let Kind::Generic(id) = ast.node(NodeId::from_index(g)).kind {
                    traits += ast
                        .list(ast.generic(id).bounds)
                        .iter()
                        .filter(|&&b| self.user_trait_of(file, NodeId::from_index(b)).is_some())
                        .count() as u32;
                }
            }
        }
        for raw in wheres {
            let ast = &self.k.files[file as usize].ast;
            let Kind::Where {
                has_binder,
                binders,
                subject,
                bounds,
            } = ast.node(NodeId::from_index(raw)).kind
            else {
                continue;
            };
            if !has_binder {
                traits += ast
                    .list(bounds)
                    .iter()
                    .filter(|&&b| self.user_trait_of(file, NodeId::from_index(b)).is_some())
                    .count() as u32;
                continue;
            }
            let own = self.binder_lifetimes(file, binders);
            let count = ast.list(binders).len() as u32;
            let param = self
                .reference(file, subject, crate::names::Ns::Type)
                .and_then(|d| self.out.param_terms.get(&d).copied());
            let composite = self
                .out
                .semantic
                .subject_at
                .get(&crate::names::node_key(file, subject.index()))
                .copied();
            let bounds: Vec<u32> = ast.list(bounds).to_vec();
            for b in bounds {
                let b = NodeId::from_index(b);
                if self.user_trait_of(file, b).is_some() {
                    traits += 1;
                    continue;
                }
                let bound = match self.k.files[file as usize].ast.node(b).kind {
                    Kind::Bound {
                        value,
                        maybe: false,
                        ..
                    } if self.is_lifetime(file, value) => {
                        let d = self.reference(file, value, crate::names::Ns::Lifetime);
                        match d.and_then(|d| own.iter().position(|&l| l == d)) {
                            Some(i) => Some(Region::bound(QDEPTH, i as u32)),
                            None => continue,
                        }
                    }
                    _ => match self.builtin_bound(file, b) {
                        Ok(Some(
                            super::generics::Builtin::Copy | super::generics::Builtin::Clone,
                        )) => None,
                        _ => continue,
                    },
                };
                let subject = match (param, bound) {
                    (Some(t), _) => t,
                    (None, None) => match composite {
                        Some(t) => t,
                        None => continue,
                    },
                    // A projection naming the binder: its goal's proof
                    // normalizes it (`projected-outlives-static`).
                    (None, Some(_)) => match self
                        .out
                        .semantic
                        .outlives_at
                        .get(&crate::names::node_key(file, subject.index()))
                        .copied()
                    {
                        Some(t) => match self.env_subject(t) {
                            e if super::subjectproof::names_binder(&self.out.types, e) => e,
                            _ => continue,
                        },
                        None => continue,
                    },
                };
                out.push((subject, bound, count, traits));
            }
        }
        let out = std::rc::Rc::new(out);
        self.out.traits.quantified_extras.insert(def, out.clone());
        out
    }
}

impl super::body::Body<'_, '_> {
    /// Pushes the goals of function `def`'s quantified where-clauses that
    /// name no trait at its use `node` under arguments `targs`, after its
    /// trait goals (`higher-ranked-source/copy-parameter`,
    /// `outlives-implies-static`).
    pub(super) fn push_quantified_extras(
        &mut self,
        node: NodeId,
        def: u32,
        targs: &[T],
        start: usize,
    ) {
        if !self.cx.semantics || !self.cx.quantifiers {
            return;
        }
        let extras = self.cx.quantified_extras(def);
        if extras.is_empty() {
            return;
        }
        let start = start.min(self.goals.len());
        for (k, &(subject, bound, count, before)) in extras.iter().enumerate() {
            let first = self.inf.projections.len();
            self.inf.quiet_closed = super::subjectproof::names_binder(&self.cx.out.types, subject);
            let t = self.inf.instantiate(&mut self.cx.out.types, subject, targs);
            self.inf.quiet_closed = false;
            if !matches!(self.cx.out.types.kind(subject), TyKind::Projection { .. })
                && names_own(&self.cx.out.types, subject)
            {
                self.sem
                    .extra_subjects
                    .entry(node.index())
                    .or_default()
                    .push(t);
            }
            self.note_quantified_subjects(first, &[t]);
            let regions = bound.map(|r| self.cx.out.types.intern_list(&[r.raw()]));
            self.push_goal(super::solve::Goal {
                def: super::solve::QUANTIFIED_GOAL,
                targs: vec![t].into(),
                node,
                regions,
                serial: 0,
                group: 0,
                binder: count,
                elaborated: false,
            });
            // In where-clause order among the use's trait goals, serials
            // kept increasing ([`Body::goals_since`]).
            let at = (start + before as usize + k).min(self.goals.len() - 1);
            if at + 1 < self.goals.len() {
                self.goals[at..].rotate_right(1);
                for goal in &mut self.goals[at..] {
                    goal.serial = self.inf.goal_serial;
                    self.inf.goal_serial += 1;
                }
            }
        }
    }

    /// Selects a quantified extra goal over `subject`
    /// ([`super::solve::QUANTIFIED_GOAL`]): once its subject is known, a
    /// proof under its binder at the use (its openings, nothing more for a
    /// built-in bound; an outlives bound's subject outliving its opened
    /// region as the proof's type debt). Pending while open. A subject
    /// naming the binder interns opened by the proof's regions, then with
    /// every region erased, its bound form waiting for its item
    /// ([`Body::write_nodes`]; `for<'a> (&'a u8, T): Copy` at `f((&v,
    /// 3u8))` interns `&'4 u8`, `(&'4 u8, u8)`, `&'static u8`, `(&'static
    /// u8, u8)`, the proof's type `(&'4 u8, u8)` for an outlives bound;
    /// `composite-copy`).
    pub(super) fn quantified_extra_goal(
        &mut self,
        subject: T,
        commit: Option<super::solve::Commit>,
    ) -> super::solve::Outcome {
        let Some(c) = commit else {
            return super::solve::Outcome::Proved;
        };
        if self.inf.probing() || c.binder == 0 {
            return super::solve::Outcome::Proved;
        }
        let opened = self
            .sem
            .extra_subjects
            .get(&c.node.index())
            .is_some_and(|v| v.contains(&subject));
        let ty = match opened {
            true => self
                .inf
                .regions_in(subject, &self.cx.out.types, &mut Vec::new())
                .then_some(NONE),
            false => self.complete(subject),
        };
        let Some(mut ty) = ty else {
            return super::solve::Outcome::Ambiguous;
        };
        // One whose subject proof opened its proof proves in it.
        if !std::mem::take(&mut self.sem.proofs.preopened) {
            if self.sem.proofs.goal.is_some() {
                let _ = self.complete(subject);
                return super::solve::Outcome::Proved;
            }
            self.open_goal_proof(c.node.index(), c.binder, false);
        }
        if opened {
            ty = match self.sem.proofs.goal.as_ref().map(|g| g.opened.clone()) {
                Some(regions) => {
                    let t =
                        self.inf
                            .instantiate_bound(&mut self.cx.out.types, subject, &regions, 0);
                    let ty = self.complete(t).unwrap_or(NONE);
                    if ty != NONE {
                        self.cx.out.types.erase_regions(ty);
                    }
                    ty
                }
                None => self.complete(subject).unwrap_or(NONE),
            };
        }
        let shorter = c
            .regions
            .and_then(|l| self.cx.out.types.list(l).first().copied())
            .map(Region::from_raw);
        let shorter = shorter.map(|r| self.sem.proofs.goal.as_ref().map_or(r, |g| g.open(r, 0)));
        self.close_goal_proof();
        let shared = self.sem.proofs.closed_shared;
        if let (Some(r), Some(block), true) = (shorter, self.closed_goal_block(shared), ty != NONE)
        {
            block.types.push((ty, r));
        }
        super::solve::Outcome::Proved
    }
}

/// Whether quantified subject `t` names its binder's own regions
/// (`bound:0:k` outside any function binder).
pub(super) fn names_own(types: &Types, t: TyId) -> bool {
    let mut regions = Vec::new();
    super::semantic::regions_of(types, t, &mut regions);
    regions
        .iter()
        .any(|r| r.as_bound().is_some_and(|(d, _)| d == 0))
}

impl Cx<'_> {
    /// Whether quantified predicate `p`'s types name its binder's regions:
    /// its goal's proof interns them opened, not its use
    /// ([`super::body::Body::opened_goal_types`]).
    fn opened_by_proof(&self, p: &TraitRef) -> bool {
        self.out.traits.quantified_refs.contains_key(p)
            && self
                .out
                .types
                .list(p.targs)
                .iter()
                .any(|&t| has_local(&self.out.types, t))
    }

    /// [`Cx::use_preds`] of `owner` without those
    /// [`Cx::opened_by_proof`].
    pub(super) fn unopened_use_preds(&mut self, owner: u32) -> Vec<TraitRef> {
        let mut preds = self.use_preds(owner);
        preds.retain(|p| !self.opened_by_proof(p));
        preds
    }
}

/// A goal outside every proof that a quantified assumption proved
/// ([`Body::note_quantified_hit`]): its use, lifetime arguments and
/// types, the assumption's index in the environment, its binder's
/// region count and their first instantiation.
pub struct Hit {
    node: NodeId,
    regions: List,
    targs: Vec<T>,
    at: usize,
    count: u32,
    opened: Vec<Region>,
}

impl super::body::Body<'_, '_> {
    /// Records goal `targs` (lifetime arguments `regions`) at `node` that
    /// assumption `at` proved when the assumption is a quantified
    /// where-clause (or its supertrait's) and no proof is open: the semantic view relates them as the body's typing
    /// ends ([`Body::finish_hits`]). Whether it was recorded.
    pub(super) fn note_quantified_hit(
        &mut self,
        node: NodeId,
        regions: Option<List>,
        targs: &[T],
        at: usize,
    ) -> bool {
        if !self.cx.semantics || self.sem.proofs.goal.is_some() {
            return false;
        }
        let a = self.env()[at];
        let count = local_count(&self.cx.out.types, &a);
        // A result contract's assumption is not instantiated
        // (`result-result-method`: `type Item: for<'a> A<'a>`).
        if count == 0 || at >= self.cx.direct_assumptions(self.def).len() {
            return false;
        }
        let regions = regions.unwrap_or(List::EMPTY);
        let hit = Hit {
            node,
            regions,
            targs: targs.to_vec(),
            at,
            count,
            opened: Vec::new(),
        };
        self.sem.proofs.hits.push(hit);
        true
    }

    /// Pins where-clause pick `node`'s trait arguments `targs` to
    /// assumption `assume`, but a deferred pick's (`lazy`) over a
    /// quantified assumption naming its own regions only in its type
    /// arguments, which takes its instance as it interns
    /// ([`Body::type_instances`]).
    /// Such a pick's arguments still meet the assumption's types as the
    /// goals are processed, as another pick's do ([`Body::call_pins`]).
    pub(super) fn pick_pin(&mut self, node: NodeId, targs: Vec<T>, assume: u32, lazy: bool) {
        let a = self.env()[assume as usize];
        match lazy && type_local(&self.cx.out.types, &a) {
            true => {
                self.sem.lazy_pins.push((node, targs.clone(), assume));
                drop(self.sem.instance_pins.insert(node.index(), (targs, assume)));
            }
            false => self.pin(node, targs, assume),
        }
    }

    /// Before a call argument coerces to `target`, a reference with an
    /// open referent, the pending where-clause picks take their
    /// non-quantified assumptions' arguments when they fit, whether or
    /// not a goal is pending: `x.value(a)` for `T: Read<u8>` and `a:
    /// &&u8` derefs `a` to `&u8`. A bare variable target decides nothing
    /// here: its mismatch is the call's own
    /// (`bound-argument-dot-priority`).
    pub(super) fn early_pins(&mut self, target: T) {
        let super::infer::View::Reference(_, _, referent) = self.view(target) else {
            return;
        };
        if self.pinned.is_empty() || !self.has_vars(referent) {
            return;
        }
        let env = self.env();
        for at in 0..self.pinned.len() {
            let (node, targs, assume) = &self.pinned[at];
            let (node, a) = (*node, env[*assume as usize]);
            if ref_has_local(&self.cx.out.types, &a) {
                continue;
            }
            let targs = targs.clone();
            self.inf.probe();
            let fits = self.unify_assumption(&targs, a.targs, false);
            self.inf.rollback();
            if fits {
                self.take_pin(node, &targs, a.targs);
            }
        }
    }

    /// Unifies the where-clause picks' trait arguments with their
    /// assumptions' types once a call's arguments are checked
    /// ([`Body::unify_pins`]), as the reference does before the next
    /// expression (- `v19`: `x.value(&a)` for `T: for<'a> Read<&'a u8>` and
    /// `let a = 4;` makes `a` a `u8` before integer defaulting, `let v =
    /// x.value(); *v` dereferences a known `&u8`, `x.value(&1u16)` fails at
    /// the call and `let r = x.value(&a); let _c: u16 = a;` at `a`). The
    /// semantic view's too, its deferred picks
    /// ([`Pending::lazy_pins`](super::semantic::Pending)) last, the
    /// writeback rebinding them to the pick's instance
    /// ([`Body::type_instances`]; `let v = t.value();` for `T:
    /// Read<&'static u8>` meets `v`'s `inference` region at its `let`).
    pub(super) fn call_pins(&mut self) -> super::TResult<()> {
        let mut pins = std::mem::take(&mut self.pinned);
        if self.cx.semantics {
            self.sem.pins_settled = 0;
            self.sem.pin_nodes.clear();
            pins.extend(std::mem::take(&mut self.sem.lazy_pins));
        }
        self.unify_pins(pins)
    }

    /// Assumption `a`'s type arguments with its own regions `opened`
    /// (by slot, at any depth), interned.
    fn opened_targs(&mut self, a: TraitRef, opened: &[Region]) -> Vec<TyId> {
        let subst = |r: Region, depth: u32| match local_slot(r, depth) {
            Some(i) => opened.get(i as usize).copied().unwrap_or(Region::STATIC),
            None => r,
        };
        let items: Vec<TyId> = self.cx.out.types.list(a.targs).to_vec();
        let mut memo = FxMap::default();
        items
            .into_iter()
            .map(|t| {
                super::declproof::map_outer::<true, true>(
                    &mut self.cx.out.types,
                    t,
                    0,
                    &subst,
                    &mut memo,
                )
            })
            .collect()
    }

    /// The semantic view's instances of a deferred where-clause pick
    /// `node` whose quantified assumption names its own regions only
    /// inside its type arguments ([`Pending::instance_pins`](super:
    /// semantic::Pending)): as the pick interns, an `inference` region
    /// per binder region, then again; the pick's trait arguments are the
    /// assumption under the first, interned before the pick's types
    /// (`x.value()` for `T: for<'a> Read<&'a u8>` interns `&'3 u8`
    /// before `&'static T` and `<T as Read<&'3 u8>>::value`;
    /// `nested-callable`: `fn(&'3 u8)`). Returns the instances.
    pub(super) fn type_instances(&mut self, node: u32) -> super::TResult<Option<Instances>> {
        let Some((targs, assume)) = self.sem.instance_pins.remove(&node) else {
            return Ok(None);
        };
        let a = self.env()[assume as usize];
        let count = local_count(&self.cx.out.types, &a);
        let at = NodeId::from_index(node);
        let first: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(at, "inference"))
            .collect();
        let second: Vec<Region> = (0..count)
            .map(|_| self.fresh_region(at, "inference"))
            .collect();
        let items = self.opened_targs(a, &first);
        for (t, item) in targs.into_iter().zip(items) {
            if self
                .inf
                .unify(t, T::canon(item), &self.cx.out.types)
                .is_err()
            {
                return Err(self.error(at, super::solve::UNPROVED));
            }
            self.inf.rebind_regions(t, item, &self.cx.out.types);
        }
        Ok(Some((first, second, assume)))
    }

    /// The second instances of [`Body::type_instances`], interned after
    /// the pick's types, each first region equal to its second (`&'4
    /// u8` after the receiver's borrow, `3 = 4`).
    pub(super) fn second_type_instances(
        &mut self,
        instances: Option<(Vec<Region>, Vec<Region>, u32)>,
    ) {
        let Some((first, second, assume)) = instances else {
            return;
        };
        let a = self.env()[assume as usize];
        self.opened_targs(a, &second);
        let body = (self.file, self.root.index());
        for (x, y) in first.into_iter().zip(second) {
            self.push_region(super::RegionRecord::Equal {
                body,
                left: x.raw(),
                right: y.raw(),
            });
        }
    }

    /// Relates where-clause pick `at`'s goal `targs` (lifetime arguments
    /// `regions`, when a pick's) at method call `node` with its
    /// assumption once its receiver is met, a quantified one's as the
    /// body's typing ends ([`Body::note_quantified_hit`]; by value or
    /// autoref).
    pub(super) fn pick_regions(
        &mut self,
        node: NodeId,
        regions: Option<List>,
        targs: &[T],
        at: usize,
    ) {
        let Some(regions) = regions else {
            return;
        };
        if !self.note_quantified_hit(node, Some(regions), targs, at) {
            self.assumption_regions(regions, targs, at);
        }
    }

    /// The reference instantiates the binder of each quantified
    /// assumption that proved a goal ([`Body::note_quantified_hit`])
    /// twice once the body's typing ends (with its locals' storage, or
    /// as the body ends): an inference region per binder region for
    /// every goal in order, then again, each first equal to its second;
    /// after the lazily created universal aliases' equalities, each goal
    /// lifetime equals the assumption's (its binder's regions the first
    /// instantiation) where they differ (`supertrait-bound`:
    /// `need::<'static, T>()` under `T: for<'a> A<'a>` relates `1 = 2`,
    /// then `'static = 1`; two goals number `1, 2` then `3, 4`).
    pub(super) fn finish_hits(&mut self) {
        let mut hits = std::mem::take(&mut self.sem.proofs.hits);
        let calls = std::mem::take(&mut self.sem.proofs.callable_hits);
        for h in &mut hits {
            h.opened = (0..h.count)
                .map(|_| self.fresh_region(h.node, "inference"))
                .collect();
        }
        let body = (self.file, self.root.index());
        let seconds: Vec<Vec<Region>> = hits
            .iter()
            .map(|h| {
                (0..h.count)
                    .map(|_| self.fresh_region(h.node, "inference"))
                    .collect()
            })
            .collect();
        for (h, second) in hits.iter().zip(&seconds) {
            for (a, b) in h.opened.iter().zip(second) {
                self.push_region(super::RegionRecord::Equal {
                    body,
                    left: a.raw(),
                    right: b.raw(),
                });
            }
        }
        self.callable_seconds(&calls);
        if self.lazy_aliases {
            self.alias_equalities();
            self.lazy_aliases = false;
        }
        self.callable_goal_equalities(&calls);
        if hits.is_empty() {
            return;
        }
        let env = self.env();
        for h in hits {
            let a = env[h.at];
            let mut pairs: Vec<(Region, Region)> = Vec::new();
            let items: Vec<TyId> = self.cx.out.types.list(a.targs).to_vec();
            for (&g, t) in h.targs.iter().zip(items) {
                if let Some(g) = self.resolve(g) {
                    super::semantic::region_pairs(&self.cx.out.types, g, t, &mut pairs);
                }
            }
            let types = &self.cx.out.types;
            let raw = |l: List| {
                types
                    .list(l)
                    .iter()
                    .map(|&r| Region::from_raw(r))
                    .collect::<Vec<Region>>()
            };
            pairs.extend(raw(h.regions).into_iter().zip(raw(a.args)));
            for (g, x) in pairs {
                let g = super::semantic::alias(&self.aliases, g);
                let x = match x.as_bound() {
                    Some((_, k)) if is_local(x) => h.opened.get(k as usize).copied().unwrap_or(x),
                    _ => super::semantic::alias(&self.aliases, x),
                };
                if g != x && g.as_bound().is_none() && x.as_bound().is_none() {
                    self.push_region(super::RegionRecord::Equal {
                        body,
                        left: g.raw(),
                        right: x.raw(),
                    });
                }
            }
        }
    }
}
