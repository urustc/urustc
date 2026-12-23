//! The field types of by-value storage (PA42), in the printed views.
//!
//! The reference interns the field types of the aggregate instances an
//! item stores by value: `identity<T, const N: usize>(x: Generic<T, N>)`
//! interns that function's `[T; N]`. Probes `student.tests/pa42/tails/`
//! and `walk/` against the reference give the order:
//!
//! - before the bodies' annotations, in the semantic view, fields of the
//!   generic applications the declarations name
//!   ([`Cx::application_fields`]);
//! - before the bodies, the concrete instances the aggregates' fields
//!   hold by value, aggregates in definition order, each instance's
//!   fields interned at once (each variant's in declaration order) and
//!   then visited first to last (`struct H(P<u8>, G<i16>)` interns
//!   `P<u8>`'s fields, then `G<u8>`'s, `G<(u8,)>`'s and `G<i16>`'s); a
//!   field naming the aggregate's parameters interns nothing;
//! - after each function's body, its closures innermost first, then the
//!   function itself, each its result, its parameters and its locals in
//!   definition order; every instance it holds by value, generic or
//!   concrete, has its fields interned, then visited from the last (a
//!   parameter `(G<U>, G<(U, u8)>)` interns `[(U, u8); 2]` before
//!   `[U; 2]`);
//! - then the listed fields of the generic applications the body named
//!   anywhere, behind pointers too, in table order
//!   ([`Cx::sweep_applications`]; `student.tests/pa21/body-types/`);
//! - and before that, of those named so far, each time the body reads the
//!   field types of a generic aggregate's listed instance: at a field
//!   expression, at a pattern and before each initializer of a struct
//!   literal ([`Body::list_read_storage`]), and as the node of a literal,
//!   a unit variant or a constructor is written back
//!   ([`Body::list_built_storage`]).
//!
//! In the storage walks tuple and array elements are storage; nothing
//! behind a pointer or a reference is. Field types are substituted with the instance's own
//! region arguments, not erased as an instance record's
//! ([`super::instances`]): `W<'_, u8>`'s `(u8, &'1 i8)`. A lifetime-only
//! instance is not visited. Each type is visited once, so the cost is
//! linear in the bodies' local types plus the instances' fields;
//! recursive storage was rejected before
//! ([`super::adt::Adts::check_generic_recursion`]). LowIR and the
//! constants view never read these types and skip the walk.

use super::Cx;
use super::body::{Body, Expect};
use super::infer::{T, View};
use super::ty::{List, Region, Subst, TyId, TyKind};
use crate::names::{DefKind, FxMap, FxSet, NONE, Ns, ScopeKind};
use crate::syntax::{Kind, NodeId};

/// At most this many instances are visited (a bound, not a rule).
const MAX_INSTANCES: usize = 100_000;

/// When a struct literal of a generic aggregate lists its instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LiteralListing {
    /// As the body's nodes are written back.
    Written,
    /// As its first field naming a projection is typed.
    Projected,
    /// Then too, after the literal it is a field's value of: it has the
    /// type its expectation names (`X::<T4> { w: W { v: .. } }`).
    Expected,
    /// It is listed.
    Listed,
}

/// The initializer of a struct literal's field whose value is typed.
#[derive(Clone, Copy)]
pub(super) struct FieldValue {
    pub value: NodeId,
    /// The literal's type.
    pub literal: T,
    /// Whether that is listed.
    pub listed: bool,
}

/// The walk's state across the bodies.
#[derive(Default)]
pub(super) struct StorageWalk {
    /// Per function, the locals and parameters of its body (its
    /// closures' included) in definition order.
    locals: FxMap<u32, Vec<u32>>,
    seen: FxSet<TyId>,
    visited: usize,
}

/// The sweeps over the type table for the generic applications interned
/// since the last one ([`Cx::sweep_applications`]).
#[derive(Default)]
pub(super) struct Sweep {
    /// The table's extent at the last sweep.
    at: TyId,
    /// How many hidden types were listed by then
    /// ([`Types::reveals_since`](super::ty::Types::reveals_since)).
    revealed: usize,
    seen: FxSet<TyId>,
    /// The structs left to the bodies ([`Cx::lifetime_storage`]).
    late: FxSet<u32>,
    /// Whether the fields' values are listed too ([`Cx::field_values`]).
    values: bool,
}

impl Cx<'_> {
    /// Starts the walk: maps the locals to their functions and interns
    /// the aggregates' concrete field storage.
    pub(super) fn begin_storage_walk(&mut self) -> StorageWalk {
        let k = self.k;
        let mut walk = StorageWalk::default();
        self.application_sweep = Some(Sweep {
            late: self.lifetime_storage(),
            values: true,
            ..Sweep::default()
        });
        for (def, d) in k.defs.iter().enumerate() {
            if !matches!(d.kind, DefKind::Local | DefKind::Parameter) {
                continue;
            }
            let mut scope = d.scope;
            while scope != NONE {
                let s = k.scopes[scope as usize];
                if matches!(s.kind, ScopeKind::Item | ScopeKind::AssocItem) && s.owner != NONE {
                    walk.locals.entry(s.owner).or_default().push(def as u32);
                    break;
                }
                scope = s.parent;
            }
        }
        for (def, d) in k.defs.iter().enumerate() {
            let Some(&template) = (d.file != NONE
                && matches!(d.kind, DefKind::Struct | DefKind::Enum))
            .then(|| self.out.records.of_def.get(&(def as u32)))
            .flatten() else {
                continue;
            };
            for field in self.template_fields(template) {
                self.visit_concrete(field, &mut walk);
            }
        }
        walk
    }

    /// Interns the fields ([`Cx::listed_field`]) of the generic aggregate
    /// applications the declarations name: those the aggregates' fields
    /// hold, then the others in their order, each before those its own
    /// fields hold by value (`fn g<Y>(x: &P<Y>)` with `struct P<T>([T;
    /// 2])` lists `[Y; 2]`; PA21 `contract-input`, `receiver-bounds` and
    /// 140 probes, `student.tests/pa21/projected-applications/`).
    pub(super) fn application_fields(&mut self) {
        let mut held: Vec<(u32, u32)> = (self.out.records.of_def.iter())
            .map(|(&def, &template)| (def, template))
            .collect();
        held.sort_unstable();
        let mut sweep = Sweep {
            late: self.lifetime_storage(),
            ..Sweep::default()
        };
        for (_, template) in held {
            for field in self.template_fields(template) {
                self.list_fields(field, &mut sweep);
            }
        }
        // Not what they intern: the fields' own applications are listed.
        for root in 0..self.out.types.len() as TyId {
            self.list_fields(root, &mut sweep);
        }
    }

    /// Lists the values ([`Cx::field_values`]) of the applications among
    /// the first `declared` types, those the declarations name, now that
    /// the impls are indexed: before the types of the impls' checks.
    pub(super) fn declared_field_values(&mut self, declared: u32) {
        if !self.semantics || self.constants_view {
            return;
        }
        let late = self.lifetime_storage();
        for t in 0..declared {
            let types = &self.out.types;
            if let TyKind::Adt { def, targs, .. } = types.kind(t)
                && targs != List::EMPTY
                && !late.contains(&def)
                && !types.has_params(t)
                && !types.is_hidden(t)
            {
                self.field_values(t, Some(declared));
            }
        }
    }

    /// Interns the fields of application `t`, which names no type
    /// parameter, then the values of those naming projections, and so the
    /// applications they are: `A<u8, T4>` of `struct A<T, N: Z>(N::S<T>)`
    /// lists `<T4 as Z>::S<u8>` and `[u8; 4]`, behind a pointer too
    /// (`student.tests/pa21/field-values.txt`).
    /// `declared`: where the table's listing places them.
    fn field_values(&mut self, t: TyId, declared: Option<u32>) {
        let mut work = vec![t];
        while let Some(t) = work.pop() {
            let TyKind::Adt { def, .. } = self.out.types.kind(t) else {
                continue;
            };
            if !self.names_projection(def)
                || self.valued_storage.len() >= MAX_INSTANCES
                || !self.valued_storage.insert(t)
            {
                continue;
            }
            let extent = self.out.types.len() as TyId;
            let fields = self.instance_fields_where(t, def, Self::built_field);
            let mut values = Vec::new();
            for field in fields {
                if self.out.types.has_projections(field) {
                    let mark = self.out.types.listing_mark();
                    let value = self.normalize_in_kept(field);
                    self.out.types.unlist_normalized(field, mark);
                    self.list_normal_application(field);
                    self.out.types.reveal_parts(value);
                    values.push(value);
                }
                // As a pointer to one, a projection of a primitive builds
                // no type: `<u8 as P>::Out` lists its value alone.
                let types = &mut self.out.types;
                if field >= extent
                    && let TyKind::Projection { args, targs, .. } = types.kind(field)
                    && args == List::EMPTY
                    && let &[only] = types.list(targs)
                    && matches!(types.kind(only), TyKind::Prim(_))
                {
                    types.hide(field);
                } else if let Some(at) = declared {
                    types.list_earlier(at, field);
                }
            }
            if let Some(at) = declared {
                for &value in &values {
                    self.out.types.list_earlier(at, value);
                }
            }
            work.extend(values.into_iter().rev());
        }
    }

    /// Lists projection `field` with its trait application's types
    /// normalized, where they name projections (`<T2 as Z>::S<u8>` for
    /// `<<T4 as D<T2>>::O as Z>::S<u8>`).
    fn list_normal_application(&mut self, field: TyId) {
        let TyKind::Projection {
            def,
            owner,
            args,
            targs,
        } = self.out.types.kind(field)
        else {
            return;
        };
        let types = &self.out.types;
        if !types.list(targs).iter().any(|&t| types.has_projections(t)) {
            return;
        }
        let mark = types.listing_mark();
        let mut items = types.list(targs).to_vec();
        for t in &mut items {
            *t = self.normalize_in_kept(*t);
        }
        self.out.types.unlist(mark);
        let targs = self.out.types.intern_list(&items);
        let application = self.out.types.intern(TyKind::Projection {
            def,
            owner,
            args,
            targs,
        });
        self.out.types.reveal_parts(application);
    }

    /// The normal form of declared type `input` under `under`, listed
    /// after each projection it names and that one's own.
    fn list_normal_input(&mut self, input: TyId, under: Subst) -> TyId {
        let mut named = Vec::new();
        let mut stack = vec![input];
        while let Some(t) = stack.pop() {
            match self.out.types.kind(t) {
                TyKind::Projection { .. } => named.push(t),
                _ => self.out.types.push_parts(t, &mut stack),
            }
        }
        named.push(input);
        let mut value = input;
        for t in named {
            let mark = self.out.types.listing_mark();
            let t = self.out.types.subst(t, under);
            value = self.normalize_in_kept(t);
            self.out.types.unlist(mark);
            if matches!(self.out.types.kind(t), TyKind::Projection { .. }) {
                self.out.types.reveal_parts(t);
            }
            self.out.types.reveal_parts(value);
        }
        value
    }

    /// Interns the fields ([`Cx::listed_field`]) of the generic
    /// applications listed since the last sweep, wherever they are named
    /// (`q::<*const P<u8>>()`), each before those its own fields hold.
    /// The sweeps together read the table once; without a view that lists
    /// the storage there is none.
    pub(super) fn sweep_applications(&mut self) {
        let Some(mut sweep) = self.application_sweep.take() else {
            return;
        };
        let revealed = self.out.types.reveals_since(sweep.revealed).to_vec();
        sweep.revealed += revealed.len();
        let mut later: FxSet<TyId> = revealed.iter().map(|r| r.1).collect();
        let mut revealed = revealed.into_iter().peekable();
        loop {
            // A hidden type takes its place where it was listed.
            while let Some((_, t)) = revealed.next_if(|r| r.0 <= sweep.at) {
                later.remove(&t);
                self.list_fields(t, &mut sweep);
            }
            if sweep.at as usize >= self.out.types.len() {
                break;
            }
            let root = sweep.at;
            sweep.at += 1;
            if !later.contains(&root) && !self.out.types.is_hidden(root) {
                self.list_fields(root, &mut sweep);
            }
        }
        self.application_sweep = Some(sweep);
    }

    /// [`Cx::sweep_applications`] of the applications that make up `types`
    /// alone.
    fn list_storage(&mut self, types: &[TyId]) {
        let Some(mut sweep) = self.application_sweep.take() else {
            return;
        };
        let mut stack: Vec<TyId> = types.iter().rev().copied().collect();
        while let Some(t) = stack.pop() {
            if matches!(self.out.types.kind(t), TyKind::Adt { .. }) {
                self.list_fields(t, &mut sweep);
            }
            self.out.types.push_parts(t, &mut stack);
        }
        self.application_sweep = Some(sweep);
    }

    /// [`Cx::sweep_applications`] of the application `root`.
    fn list_fields(&mut self, root: TyId, sweep: &mut Sweep) {
        let mut stack = vec![root];
        while let Some(t) = stack.pop() {
            let types = &self.out.types;
            let (def, targs) = match types.kind(t) {
                TyKind::Adt { def, targs, .. } => (def, targs),
                // A field's elements (`[P<T>; 2]`, `(P<T>, u8)`).
                TyKind::Tuple(items) => {
                    stack.extend(types.list(items).iter().rev());
                    continue;
                }
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => {
                    stack.push(elem);
                    continue;
                }
                _ => continue,
            };
            if targs == List::EMPTY || sweep.seen.len() >= MAX_INSTANCES || !sweep.seen.insert(t) {
                continue;
            }
            let fields = self.instance_fields_where(t, def, |cx, field, targs| {
                cx.listed_field(field, targs, &sweep.late)
            });
            if sweep.values && !self.out.types.has_params(t) {
                self.field_values(t, None);
            }
            stack.extend(fields.into_iter().rev());
        }
    }

    /// Whether the reference interns field type `t` with an application
    /// the declarations name, of type arguments `targs`: when it builds a
    /// type ([`Cx::built_field`]), but not a plain projection, nor an
    /// array of one over its trait's lifetimes, nor a struct of `late`
    /// ([`Cx::lifetime_storage`]): a body's use of the aggregate interns
    /// those.
    fn listed_field(&self, t: TyId, targs: &[TyId], late: &FxSet<u32>) -> bool {
        let types = &self.out.types;
        if let TyKind::Adt { def, .. } = types.kind(t)
            && late.contains(&def)
        {
            return false;
        }
        let plain = |t: TyId| match types.kind(t) {
            TyKind::Projection { def, .. } => types.family_counts(def) == (0, 0),
            _ => false,
        };
        let mut elem = t;
        while let TyKind::Array { elem: e, .. } | TyKind::ArrayN { elem: e, .. } = types.kind(elem)
        {
            elem = e;
        }
        let deferred = plain(elem) && (elem == t || types.has_regions(elem));
        !deferred && self.built_field(t, targs)
    }

    /// The structs with a field naming a projection and a lifetime.
    fn lifetime_storage(&self) -> FxSet<u32> {
        let types = &self.out.types;
        let late = |t: &TyId| types.has_projections(*t) && types.has_regions(*t);
        (self.out.records.of_def.iter())
            .filter(|&(&def, &template)| {
                self.k.defs[def as usize].kind == DefKind::Struct
                    && self.template_fields(template).iter().any(late)
            })
            .map(|(&def, _)| def)
            .collect()
    }

    /// Whether substituting `targs` in field type `t` builds a type the
    /// reference interns. A pointer or a reference of the aggregate's
    /// lifetime builds none to a parameter, a primitive or a type the
    /// arguments leave alone, nor does an array whose length alone is a
    /// parameter: `*const T` for `T = u8`, `&'a str`, `[u8; N]`.
    fn built_field(&self, t: TyId, targs: &[TyId]) -> bool {
        let types = &self.out.types;
        let changed = |t: TyId| types.has_params(t) || types.has_regions(t);
        let built = |t: TyId| match types.kind(t) {
            TyKind::Param { index, .. } => (targs.get(index as usize))
                .is_some_and(|&t| !matches!(types.kind(t), TyKind::Param { .. } | TyKind::Prim(_))),
            _ => changed(t),
        };
        match types.kind(t) {
            TyKind::Param { .. } => false,
            TyKind::Pointer { pointee, .. } => built(pointee),
            TyKind::Reference {
                region, referent, ..
            } if region != Region::STATIC => built(referent),
            TyKind::ArrayN { elem, .. } => changed(elem),
            _ => changed(t),
        }
    }

    /// Visits the storage of function `def`'s body, just typed: its
    /// closures innermost first, then its own. `typed` is the function
    /// and closure record counts before its typing (a body an auto trait
    /// proof typed earlier is searched for).
    pub(super) fn walk_body_storage(
        &mut self,
        def: u32,
        typed: (usize, usize),
        walk: &mut StorageWalk,
    ) {
        let early = self.leaks.early.contains_key(&def);
        let (functions, recs) = if early { (0, 0) } else { typed };
        let Some(f) = self.out.functions[functions..]
            .iter()
            .rev()
            .find(|f| f.def == def)
        else {
            return;
        };
        let signature = f.signature;
        let locals = walk.locals.remove(&def).unwrap_or_default();
        // Closures end before their enclosing closures (sorted by end,
        // the inner first at a shared end).
        let mut closures: Vec<(u32, u32, u32, TyId)> = Vec::new();
        for (id, rec) in self.out.closures.recs.iter().enumerate().skip(recs) {
            if rec.def != def || rec.node == NONE {
                continue;
            }
            let span = self.span(rec.file, NodeId::from_index(rec.node));
            let sig = self.out.types.closures.get(id).map_or(NONE, |c| c.sig);
            closures.push((rec.file, span.lo, span.hi, sig));
        }
        closures.sort_by_key(|&(file, lo, hi, _)| (file, hi, std::cmp::Reverse(lo)));
        // Each local belongs to the innermost closure holding it.
        let mut held: Vec<Vec<u32>> = vec![Vec::new(); closures.len() + 1];
        for &local in &locals {
            let d = self.k.defs[local as usize];
            let at = (d.node != NONE).then(|| self.span(d.file, NodeId::from_index(d.node)).lo);
            let owner = at.and_then(|at| {
                closures
                    .iter()
                    .position(|&(file, lo, hi, _)| file == d.file && lo <= at && at < hi)
            });
            held[owner.unwrap_or(closures.len())].push(local);
        }
        let mut sigs: Vec<TyId> = closures.iter().map(|c| c.3).collect();
        sigs.push(signature);
        self.sweep_applications();
        for (sig, locals) in sigs.into_iter().zip(held) {
            let mut roots = Vec::new();
            if sig != NONE
                && let TyKind::Function { params, result, .. } = self.out.types.kind(sig)
            {
                roots.push(result);
                roots.extend_from_slice(self.out.types.list(params));
            }
            roots.extend(
                locals
                    .iter()
                    .map(|&l| self.out.def_ty.get(l as usize).copied().unwrap_or(NONE)),
            );
            for root in roots {
                self.visit_storage(root, walk);
            }
        }
        self.sweep_applications();
    }

    /// Interns the fields of the concrete instances `root` holds by
    /// value, each instance's fields visited first to last.
    fn visit_concrete(&mut self, root: TyId, walk: &mut StorageWalk) {
        let mut stack = vec![root];
        while let Some(t) = stack.pop() {
            if t == NONE || self.out.types.has_params(t) {
                continue;
            }
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Tuple(items) => stack.extend(types.list(items).iter().rev()),
                TyKind::Array { elem, .. } => stack.push(elem),
                TyKind::Adt { def, targs, .. } if targs != List::EMPTY && walk.seen.insert(t) => {
                    if walk.visited >= MAX_INSTANCES {
                        return;
                    }
                    walk.visited += 1;
                    let fields = self.instance_fields_where(t, def, Self::built_field);
                    stack.extend(fields.into_iter().rev());
                }
                _ => {}
            }
        }
    }

    /// Interns the fields of every instance `root` holds by value, each
    /// instance's fields visited last to first.
    fn visit_storage(&mut self, root: TyId, walk: &mut StorageWalk) {
        let mut stack = vec![root];
        while let Some(t) = stack.pop() {
            if t == NONE {
                continue;
            }
            let types = &self.out.types;
            match types.kind(t) {
                TyKind::Tuple(items) => stack.extend_from_slice(types.list(items)),
                TyKind::Array { elem, .. } | TyKind::ArrayN { elem, .. } => stack.push(elem),
                TyKind::Adt { def, targs, .. } if targs != List::EMPTY && walk.seen.insert(t) => {
                    if walk.visited >= MAX_INSTANCES {
                        return;
                    }
                    walk.visited += 1;
                    let fields = self.instance_fields_where(t, def, Self::built_field);
                    stack.extend(fields);
                }
                _ => {}
            }
        }
    }

    /// Whether a field type of aggregate `def` names a projection.
    fn names_projection(&mut self, def: u32) -> bool {
        if let Some(&known) = self.names_projection.get(&def) {
            return known;
        }
        let types = &self.out.types;
        let fields = self.field_types(def);
        let names = fields.into_iter().any(|t| types.has_projections(t));
        self.names_projection.insert(def, names);
        names
    }

    /// The field types of aggregate template `template`, each variant's
    /// in declaration order.
    fn template_fields(&self, template: u32) -> Vec<TyId> {
        let a = self.out.records.adts[template as usize];
        (a.first..a.first + a.count)
            .flat_map(|v| self.out.records.variant_fields(v).iter().map(|f| f.ty))
            .collect()
    }

    /// The field types of instance `t` of aggregate `def`: the template's
    /// with the instance's region and type arguments substituted.
    pub(super) fn instance_fields(&mut self, t: TyId, def: u32) -> Vec<TyId> {
        self.instance_fields_where(t, def, |_, _, _| true)
    }

    /// [`Cx::instance_fields`] of the template's fields `listed` accepts.
    fn instance_fields_where(
        &mut self,
        t: TyId,
        def: u32,
        listed: impl Fn(&Self, TyId, &[TyId]) -> bool,
    ) -> Vec<TyId> {
        let Some(&template) = self.out.records.of_def.get(&def) else {
            return Vec::new();
        };
        let TyKind::Adt { args, targs, .. } = self.out.types.kind(t) else {
            return Vec::new();
        };
        let regions: Vec<Region> = (self.out.types.list(args).iter())
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let types: Vec<TyId> = self.out.types.list(targs).to_vec();
        let mut fields = self.template_fields(template);
        fields.retain(|&field| listed(self, field, &types));
        for field in &mut fields {
            let s = Subst {
                regions: Some(&regions),
                types: &types,
            };
            *field = self.out.types.subst(*field, s);
        }
        fields
    }
}

impl Body<'_, '_> {
    /// [`Body::list_read_storage`] of a field expression on a value of
    /// type `t`. A field declared with a projection, `template`, is not
    /// read from an instance over the body's type parameters (`q.v` with
    /// `q: S<T>`, `struct S<T: A> { v: T::Out }`; also where an impl or a
    /// bound decides the projection).
    pub(super) fn list_field_read(&mut self, t: T, template: TyId) {
        if self.cx.out.types.has_projections(template)
            && let View::Adt(_, args) = self.view(t)
        {
            let types = &self.cx.out.types;
            let open = (0..self.inf.child_count(args, types)).any(|at| {
                let arg = self.inf.child(args, types, at).as_canon();
                arg.is_some_and(|arg| types.has_params(arg))
            });
            if open {
                return;
            }
        }
        self.list_read_storage(t);
    }

    /// Lists the storage of the applications named so far as the fields of
    /// a value of type `t` are read, a generic aggregate's instance.
    pub(super) fn list_read_storage(&mut self, t: T) {
        if self.written_instance(t) {
            self.cx.sweep_applications();
        }
    }

    /// When a struct literal of type `adt`, under type arguments `targs`,
    /// lists its instance; one of a known instance without projected
    /// fields does so here, before its field types (`N::<u8> { f: &[1, 2]
    /// }`: `N<u8>` before `&'static [u8]`).
    pub(super) fn literal_listing(&mut self, adt: T, targs: &[T]) -> LiteralListing {
        if !self.cx.semantics || targs.is_empty() {
            return LiteralListing::Written;
        }
        let View::Adt(def, _) = self.view(adt) else {
            return LiteralListing::Written;
        };
        let known = targs.iter().all(|t| t.as_canon().is_some());
        match self.projected_literal(def) {
            None if known => {
                self.resolve(adt);
                LiteralListing::Listed
            }
            None => {
                self.sem.literals.push(adt);
                LiteralListing::Written
            }
            Some(at) if known => at,
            Some(_) => LiteralListing::Written,
        }
    }

    /// The later place of a known instance of aggregate `def` in its
    /// struct literals: none without a field naming a projection; the
    /// write-back where a field's type is one, or an aggregate with a
    /// field naming one (`struct K<T: A> { w: T::Out }`, `{ w: H<T> }`
    /// with `struct H<T: A>([T::Out; 2])`); else the first field naming
    /// one (`{ w: [T::Out; 2] }`).
    pub(super) fn projected_literal(&mut self, def: u32) -> Option<LiteralListing> {
        if let Some(&known) = self.cx.projected_literals.get(&def) {
            return known;
        }
        let mut at = None;
        for field in self.cx.field_types(def) {
            let waits = match self.cx.out.types.kind(field) {
                TyKind::Projection { .. } => true,
                TyKind::Adt { def, .. } => self.cx.names_projection(def),
                _ => false,
            };
            if waits {
                at = Some(LiteralListing::Written);
                break;
            }
            if self.cx.out.types.has_projections(field) {
                at = Some(LiteralListing::Projected);
            }
        }
        self.cx.projected_literals.insert(def, at);
        at
    }

    /// Lists the type `ty` of a field declared with type `template` as
    /// the initializer of a struct literal of known type `adt` is typed,
    /// and before it the literal's own type at its first field naming a
    /// projection. An aggregate with a field naming one waits.
    pub(super) fn list_field(
        &mut self,
        node: NodeId,
        listing: &mut LiteralListing,
        (adt, template): (T, TyId),
        ty: T,
    ) -> T {
        let known = *listing != LiteralListing::Written || self.written_instance(adt);
        if !self.cx.semantics || !known {
            return ty;
        }
        if self.cx.out.types.has_projections(template) {
            if *listing == LiteralListing::Expected
                && let Some(outer) = self.sem.field_value.filter(|f| f.value == node)
            {
                self.resolve(outer.literal);
            }
            if *listing != LiteralListing::Written {
                self.resolve(adt);
                *listing = LiteralListing::Listed;
            }
        }
        let waits = match self.cx.out.types.kind(template) {
            TyKind::Adt { def, .. } => self.cx.names_projection(def),
            _ => false,
        };
        match waits {
            true => ty,
            false => self.resolve(ty).map_or(ty, T::canon),
        }
    }

    /// Lists the normal forms of the inputs item `callee` declares with
    /// projections, under the type arguments the type `expect` expects of
    /// call `node`'s value gives, before the arguments are typed; a
    /// constructor's (`ctor`) signature there too (`let w: A<u8, T4> =
    /// A(..)` for `struct A<T, N: Z>(N::S<T>)`: `<T4 as Z>::S<u8>`, `[u8;
    /// 4]`, `fn([u8; 4]) -> A<u8, T4>`). A borrow's operand waits.
    pub(super) fn list_expected_inputs(
        &mut self,
        (node, callee): (NodeId, T),
        ctor: bool,
        expect: Expect,
    ) {
        let Expect::Has(expected) = expect else {
            return;
        };
        if !self.cx.semantics || self.sem.borrowed_tuple == Some(node.index()) {
            return;
        }
        let (Some(expected), View::FnItem(def, ..), Some((params, result))) = (
            self.inf.shallow(expected).as_canon(),
            self.view(callee),
            self.declared_signature(callee),
        ) else {
            return;
        };
        let types = &self.cx.out.types;
        let inputs = types.list(params).to_vec();
        if types.has_regions(expected) || !inputs.iter().any(|&t| types.has_projections(t)) {
            return;
        }
        let own: Vec<u32> = self.cx.params_of(def).iter().map(|p| p.def).collect();
        let mut targs = vec![NONE; own.len()];
        let types = &mut self.cx.out.types;
        if !super::regionnorm::bind_kept(types, &own, (result, expected), &mut targs)
            || targs.contains(&NONE)
        {
            return;
        }
        let under = Subst {
            regions: None,
            types: &targs,
        };
        let mut normal = Vec::with_capacity(inputs.len());
        for input in inputs {
            normal.push(match self.cx.out.types.has_projections(input) {
                true => self.cx.list_normal_input(input, under),
                false => self.cx.out.types.subst(input, under),
            });
        }
        if ctor {
            let types = &mut self.cx.out.types;
            let params = types.intern_list(&normal);
            types.intern(TyKind::Function {
                binders: 0,
                is_unsafe: false,
                c_abi: super::ty::Conv::Rust,
                params,
                result: expected,
            });
        }
    }

    /// Whether type `t` is an instance of a generic aggregate whose type
    /// arguments are written ones, not inferred (`F::<u8> { f: 1 }`, not
    /// `F { f: 1u8 }`).
    fn written_instance(&mut self, t: T) -> bool {
        let t = self.inf.shallow(t);
        let types = &self.cx.out.types;
        match self.inf.view(t, types) {
            View::Adt(_, args) => {
                let count = self.inf.child_count(args, types);
                count > 0
                    && (0..count).all(|at| self.inf.child(args, types, at).as_canon().is_some())
            }
            _ => false,
        }
    }

    /// Whether borrow expression `node` of a known place is listed as it is
    /// typed, with its reborrow: an argument of a picked or an open call, or
    /// the initializer of a field of a struct literal whose instance is
    /// listed.
    pub(super) fn lists_borrow(&self, node: NodeId) -> bool {
        self.sem.arguments.picked
            || self.in_open_call(true)
            || (self.sem.field_value).is_some_and(|f| f.value == node && f.listed)
    }

    /// Lists the storage of the types whose projections the body's written
    /// types proved over its lifetimes, its goals met (`let h: <&A<u8, T4>
    /// as P<T2>>::R;`: `<T4 as Z>::S<u8>`, `[u8; 4]`, then the value's).
    pub(super) fn proved_storage(&mut self) {
        let types = std::mem::take(&mut self.sem.proved);
        if !types.is_empty() {
            self.cx.list_storage(&types);
        }
    }

    /// Lists the storage of the applications named so far if expression
    /// `node`, of type `ty` and just written back, builds a value of a
    /// generic aggregate: a struct literal, a constructor or a unit
    /// variant.
    pub(super) fn list_built_storage(&mut self, node: NodeId, ty: TyId) {
        let (k, types) = (self.cx.k, &self.cx.out.types);
        let builds = |def: u32| {
            matches!(
                k.defs[def as usize].kind,
                DefKind::Struct | DefKind::Constructor | DefKind::Variant
            )
        };
        let built = match (self.ast.node(node).kind, types.kind(ty)) {
            (Kind::Struct { .. }, TyKind::Adt { targs, .. }) => targs != List::EMPTY,
            (
                Kind::Name | Kind::Path { .. } | Kind::Qualified { .. },
                TyKind::FnItem { def, targs, .. },
            ) => targs != List::EMPTY && builds(def),
            (
                Kind::Name | Kind::Path { .. } | Kind::Qualified { .. },
                TyKind::Adt { targs, .. },
            ) => {
                targs != List::EMPTY
                    && (self.cx.reference(self.file, node, Ns::Value)).is_some_and(builds)
            }
            _ => false,
        };
        if built {
            self.cx.sweep_applications();
        }
    }
}
