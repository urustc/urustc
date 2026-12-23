//! The semantic view's storage walks (PA20 `field-normalization`): the
//! normalized storage of a body's locals and temporaries after its
//! writeback, a value's layout, and the per-aggregate memo of whether an
//! aggregate's storage names a projection. Moved from [`super::semantic`]
//! (loop 116) with the temporaries' walk.

use super::Cx;
use super::body::Body;
use super::infer::T;
use super::ty::{List, Region, Subst, TyId, TyKind};
use crate::names::{FxMap, NONE};
use crate::syntax::{Kind, NodeId};

impl Cx<'_> {
    /// Adds to the aggregates `kept`, those with a projected field, the
    /// ones holding by value an instance of one over their own parameters
    /// (`X<'a, T> { w: W<'a, T> }`; not `M<'a> { s: S<'a, u8> }` nor `J<'a,
    /// T> { s: &'a S<'a, T> }`), through any depth of fields.
    pub(super) fn close_projected_fields(&self, kept: &mut FxMap<u32, ()>) {
        if kept.is_empty() {
            return;
        }
        let types = &self.out.types;
        let mut holders: FxMap<u32, Vec<u32>> = FxMap::default();
        let mut held = Vec::new();
        for a in &self.out.records.adts {
            let TyKind::Adt { def, .. } = types.kind(a.ty) else {
                continue;
            };
            for f in self.field_types(def) {
                held_instances(types, f, &mut held);
            }
            for t in held.drain(..) {
                if let TyKind::Adt { def: inner, .. } = types.kind(t)
                    && types.has_params(t)
                {
                    holders.entry(inner).or_default().push(def);
                }
            }
        }
        let mut work: Vec<u32> = kept.keys().copied().collect();
        while let Some(def) = work.pop() {
            for holder in holders.remove(&def).unwrap_or_default() {
                if kept.insert(holder, ()).is_none() {
                    work.push(holder);
                }
            }
        }
    }
}

impl Body<'_, '_> {
    /// The locals' and temporaries' normalized storage, after the body's
    /// node types and before its value goals (`field-normalization/
    /// conditional-lifetimes`): the return place and parameters
    /// ([`Body::output_storage`]), the bindings, then the values of the
    /// body's calls and struct expressions in preorder, each instance once
    /// ([`Body::storage_fields`]; `generic-lifetime-nested-context`:
    /// `make::<u8>(..)`'s `Outer<'1, u8>` after its `let`'s generalized
    /// `Outer<'6, u8>`). Lazily created universal aliases record their
    /// equalities right after, before the value goals' selections.
    pub(super) fn locals_storage(&mut self) {
        // A type met again adds nothing [`Body::storage_fields`] keeps (N
        // `let a = t;` of one wide tuple walked it N times); a parameter
        // walked as declared is not walked again as a binding
        // (`loop118/a1`: `w: W<'a, 'b>` proves its field once).
        let mut walked: FxMap<TyId, ()> = FxMap::default();
        if let Some((result, params)) = self.sem.output.take() {
            self.output_storage(result, &params, &mut walked);
        }
        let mut tys: Vec<TyId> = Vec::with_capacity(self.bindings.len());
        for at in 0..self.bindings.len() {
            if let Some(t) = self.resolve(self.bindings[at].1)
                && walked.insert(t, ()).is_none()
            {
                held_instances(&self.cx.out.types, t, &mut tys);
            }
        }
        let ast = self.ast;
        let types = &self.cx.out.node_types[self.file as usize];
        let mut temps: Vec<(u32, std::cmp::Reverse<u32>, TyId)> = Vec::new();
        for &(node, _) in self.nodes.iter() {
            let n = ast.node(NodeId::from_index(node));
            if matches!(
                n.kind,
                Kind::Call { .. } | Kind::MethodCall(_) | Kind::Struct { .. }
            ) {
                let ty = types.get(node as usize).copied().unwrap_or(NONE);
                if ty != NONE {
                    temps.push((n.span.lo, std::cmp::Reverse(n.span.hi), ty));
                }
            }
        }
        temps.sort_unstable();
        for (_, _, t) in temps {
            if walked.insert(t, ()).is_none() {
                held_instances(&self.cx.out.types, t, &mut tys);
            }
        }
        self.storage_fields(&tys, Storage::Bindings);
        self.copy_rows();
        self.finish_hits();
        self.alias_rows();
    }

    /// The semantic view's normalized storage of the body's locals of
    /// types `tys` (PA20, after their types): each aggregate instance
    /// with projection fields has those field types instantiated and
    /// normalized at the body (layout's storage), and each aggregate
    /// instance a normalized field holds by value then has all its field
    /// types instantiated and normalized in turn (`field-normalization/
    /// array-field`, `drop-zero-array`'s `&'1 mut u8`).
    /// A value's layout ([`Storage::Value`]) instantiates only the
    /// aggregates with type arguments, held ones too.
    pub(super) fn storage_fields(&mut self, tys: &[TyId], mode: Storage) {
        let mut seen: FxMap<TyId, ()> = FxMap::default();
        let mut work: Vec<(TyId, bool)> = tys.iter().rev().map(|&t| (t, false)).collect();
        while let Some((ty, held)) = work.pop() {
            if seen.insert(ty, ()).is_some() {
                continue;
            }
            // A growing instantiation (`type Out = Option<Z<(T, T)>>` for
            // `Z<T: A> { v: T::Out }`) never ends: the walk stops at the
            // crate's instance limit, which the instance pass then reports
            // (`audit/review117/grow_*`; rustc E0320).
            if seen.len() > super::instances::MAX_RECORDS {
                break;
            }
            let TyKind::Adt { def, args, targs } = self.cx.out.types.kind(ty) else {
                continue;
            };
            if targs == List::EMPTY && (args == List::EMPTY || mode == Storage::Value) {
                continue;
            }
            if !held && mode == Storage::Bindings && !self.storage_projected(def) {
                continue;
            }
            let fields = self.cx.field_types(def);
            let types: Vec<TyId> = self.cx.out.types.list(targs).to_vec();
            let regions: Vec<Region> = self
                .cx
                .out
                .types
                .list(args)
                .iter()
                .map(|&r| Region::from_raw(r))
                .collect();
            let mut found: Vec<TyId> = Vec::new();
            for f in fields {
                let regions = (!regions.is_empty()).then_some(&regions[..]);
                let field = self.cx.out.types.subst(
                    f,
                    Subst {
                        regions,
                        types: &types,
                    },
                );
                let normal = self.storage_normal(field, 0);
                held_instances(&self.cx.out.types, normal, &mut found);
            }
            work.extend(found.into_iter().rev().map(|t| (t, true)));
        }
    }

    /// The storage of the return place `ty` and of the parameters
    /// `params`: the aggregates each holds by value, walked after typing
    /// in that order, before the bindings' ([`Body::storage_fields`];
    /// `fn go(x: W<u32>) -> (W<u16>, W<i8>)` interns `<u16 as A>::Out`,
    /// `<i8 as A>::Out`, then `<u32 as A>::Out`, all after the body's
    /// types). An aggregate behind a reference or in a fn pointer is not
    /// storage (`x: &W<u8>` instantiates nothing).
    pub(super) fn output_storage(
        &mut self,
        ty: TyId,
        params: &[TyId],
        walked: &mut FxMap<TyId, ()>,
    ) {
        let mut held: Vec<TyId> = Vec::new();
        let mut local: Vec<TyId> = Vec::new();
        for (at, &t) in std::iter::once(&ty).chain(params).enumerate() {
            local.clear();
            held_instances(&self.cx.out.types, t, &mut local);
            if self.local_walked(&local) {
                held.extend_from_slice(&local);
                if at > 0 {
                    walked.insert(t, ());
                }
            }
        }
        self.storage_fields(&held, Storage::Declared);
    }

    /// Whether the storage of a declared local whose by-value aggregate
    /// instances are `held` is walked: one of them has trait predicates
    /// (`W<'a, T: A<'a>>`), or holds storage that names a projection, its
    /// definition's ([`Body::storage_projected`]) or a type argument's
    /// by-value instances' (`Pair<W<u8>, W<u16>>` for `W<T: A> { v:
    /// T::Out }`; `S<'a, T>(&'a T)` is not walked).
    fn local_walked(&mut self, held: &[TyId]) -> bool {
        // `(instance, whether the local holds it directly)`.
        let mut work: Vec<(TyId, bool)> = held.iter().map(|&t| (t, true)).collect();
        let mut met: FxMap<TyId, ()> = FxMap::default();
        let mut args: Vec<TyId> = Vec::new();
        while let Some((t, top)) = work.pop() {
            if met.insert(t, ()).is_some() {
                continue;
            }
            let TyKind::Adt { def, targs, .. } = self.cx.out.types.kind(t) else {
                continue;
            };
            let traits = &self.cx.out.traits;
            if top
                && traits
                    .preds_of(def)
                    .iter()
                    .any(|p| !traits.is_equality(p.tref.def))
            {
                return true;
            }
            if self.storage_projected(def) {
                return true;
            }
            args.clear();
            for &arg in self.cx.out.types.list(targs) {
                held_instances(&self.cx.out.types, arg, &mut args);
            }
            work.extend(args.iter().map(|&a| (a, false)));
        }
        false
    }

    /// Whether aggregate `def`'s storage names a projection: one of its
    /// field types, or one of an aggregate a field holds by value.
    pub(super) fn storage_projected(&mut self, def: u32) -> bool {
        if let Some(&known) = self.cx.storage_projected.get(&def) {
            return known;
        }
        let projected = self.storage_walk(def);
        self.cx.storage_projected.insert(def, projected);
        projected
    }

    /// [`Body::storage_projected`]'s walk of `def`'s storage.
    fn storage_walk(&self, def: u32) -> bool {
        let types = &self.cx.out.types;
        let mut seen: FxMap<u32, ()> = FxMap::default();
        let mut defs = vec![def];
        while let Some(def) = defs.pop() {
            if seen.insert(def, ()).is_some() {
                continue;
            }
            if let Some(&known) = self.cx.storage_projected.get(&def) {
                if known {
                    return true;
                }
                continue;
            }
            for f in self.cx.field_types(def) {
                if types.has_projections(f) {
                    return true;
                }
                let mut held = Vec::new();
                held_instances(types, f, &mut held);
                defs.extend(held.into_iter().filter_map(|t| match types.kind(t) {
                    TyKind::Adt { def, .. } => Some(def),
                    _ => None,
                }));
            }
        }
        false
    }

    /// Whether a struct expression of aggregate `def` has projected
    /// fields in the semantic view ([`Cx::keeps_projected_fields`]).
    pub(super) fn literal_projected(&self, def: u32) -> bool {
        match &self.cx.projected_fields {
            Some(kept) => kept.contains_key(&def),
            None => self.formation_literal(def),
        }
    }

    /// [`Body::literal_projected`] in a constant a declaration needs
    /// before the declarations are formed: in a trait impl's constant, an
    /// aggregate with a field of a const-generic aggregate, whose own
    /// fields the reference has not formed there (`value-readiness/
    /// semantics/formation-paid-late`: `V<'a> { n: &'a u8, pad: X<3> }`;
    /// not `pad: [u8; 3]` or `pad: Q<u8>`, nor in an inherent constant).
    fn formation_literal(&self, def: u32) -> bool {
        let out = &self.cx.out;
        self.def != NONE
            && out.traits.impl_member.contains_key(&self.def)
            && self.cx.field_types(def).into_iter().any(|f| {
                matches!(out.types.kind(f), TyKind::Adt { targs, .. }
                if out.types.list(targs).iter().any(|&t| {
                    matches!(out.types.kind(t), TyKind::ConstValue { .. })
                }))
            })
    }

    /// Storage field type `t` with its closed projections normalized at
    /// the body (outer first): through an impl with lifetimes in a proof
    /// there (`field-normalization/borrowed-result`: `&'5 u8`), else its
    /// definition.
    fn storage_normal(&mut self, t: TyId, depth: u32) -> TyId {
        if !self.cx.out.types.has_projections(t) || depth > 64 {
            return t;
        }
        match self.cx.out.types.kind(t) {
            TyKind::Projection {
                def,
                owner,
                args,
                targs,
            } if !self.cx.out.types.has_params(t) => {
                let p = super::infer::Projection {
                    var: T::canon(t),
                    def,
                    owner,
                    args,
                    targs: self
                        .cx
                        .out
                        .types
                        .list(targs)
                        .iter()
                        .map(|&x| T::canon(x))
                        .collect(),
                    done: false,
                    depth: 0,
                    node: NONE,
                    site: NONE,
                    bound: NONE,
                    use_at: NONE,
                    brought: NONE,
                    origin: NONE,
                    mapped: false,
                    goal_at: NONE,
                    equality: false,
                    condition: false,
                    given: false,
                    quantified: false,
                    equated: false,
                    value: NONE,
                    binder: 0,
                    pointers: 0,
                    scope: 0,
                };
                self.sem.proof_site = Some(self.root);
                self.sem.site_only = true;
                let normal = self.normalize_one(&p).and_then(|n| self.complete(n));
                self.projection_pick = None;
                self.sem.site_only = false;
                self.sem.proof_site = None;
                normal.unwrap_or(t)
            }
            TyKind::Array {
                elem,
                len_lo,
                len_hi,
            } => {
                let elem = self.storage_normal(elem, depth + 1);
                self.cx.out.types.intern(TyKind::Array {
                    elem,
                    len_lo,
                    len_hi,
                })
            }
            TyKind::Slice(elem) => {
                let elem = self.storage_normal(elem, depth + 1);
                self.cx.out.types.intern(TyKind::Slice(elem))
            }
            TyKind::Reference {
                mutable,
                region,
                referent,
            } => {
                let referent = self.storage_normal(referent, depth + 1);
                self.cx.out.types.intern(TyKind::Reference {
                    mutable,
                    region,
                    referent,
                })
            }
            TyKind::Tuple(items) => {
                let items: Vec<TyId> = self.cx.out.types.list(items).to_vec();
                let items: Vec<TyId> = items
                    .into_iter()
                    .map(|i| self.storage_normal(i, depth + 1))
                    .collect();
                self.cx.out.types.tuple(&items)
            }
            _ => t,
        }
    }
}

/// Which locals' storage [`Body::storage_fields`] walks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Storage {
    /// Bindings: an aggregate with projected storage, and what it holds.
    Bindings,
    /// The return place and parameters: every aggregate they hold.
    Declared,
    /// A constant's or static's value: the aggregates with type arguments.
    Value,
}

/// Pushes the aggregate instances `ty` holds by value (through arrays
/// and tuples) onto `out`, outer first, each once: a type met again adds
/// nothing its first meeting did not (`type T2 = (T1, T1)` nested d deep
/// held 2^d entries).
pub(super) fn held_instances(types: &super::ty::Types, ty: TyId, out: &mut Vec<TyId>) {
    let mut stack = vec![ty];
    let mut met: FxMap<TyId, ()> = FxMap::default();
    while let Some(t) = stack.pop() {
        if met.insert(t, ()).is_some() {
            continue;
        }
        match types.kind(t) {
            TyKind::Adt { args, targs, .. } if args != List::EMPTY || targs != List::EMPTY => {
                out.push(t)
            }
            TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().rev().copied()),
            _ => {}
        }
    }
}
