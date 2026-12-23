//! Quantified well-formedness of a body's types (PA21): what the
//! quantified predicates of the aggregates a `let`'s local type, the
//! types a path, method call or struct expression writes, or a generic
//! path's inferred type arguments name require of regions, for PA15 to
//! require at their sites ([`super::Typed::local_needs`]).
//!
//! The reference proves every aggregate such a type names (through
//! tuples, references, pointers, arrays, slices, function items' type
//! arguments and function pointers' inputs and result), each quantified
//! predicate's own regions placeholders of the instantiation. A pair is
//! kept when its sides are among those placeholders, an impl's
//! existentials, `'static` and the body owner's lifetimes (`bound(0, j)`,
//! also as an aggregate's lifetime argument) and it names a placeholder
//! or an owner lifetime: pairs naming the use's other regions stay with
//! the value's use. An owner lifetime of the type itself counts where it
//! is written (an annotation, a turbofish, a qualified path's types): one
//! inference carried into a local's or an argument's type is the value's,
//! whose own use proves it (`let s = S { x: t };` with `t: &'b u8` blames
//! `t`, `let s: S<&'b u8> = S { x: t };` the annotation). One an
//! assumption's proof names is kept (`fn g<'b, T>() where T: A<'b> {
//! take::<S<T>>(); }`).
//!
//! A function pointer's predicates naming its own bound regions are not
//! proved (rustc's `nominal_obligations` drops predicates with escaping
//! bound variables: `let f: for<'c> fn(S<&'c u8>);` holds, `let f:
//! fn(S<u8>);` does not).

use super::body::Body;
use super::declregions::RNode;
use super::infer::T;
use super::quantified::{EXISTENTIAL, local_slot};
use super::traits::TraitRef;
use super::ty::{List, Region, Subst, TyId, TyKind, Types};
use crate::names::{NONE, Ns, node_key};
use crate::syntax::{Kind, NodeId};

/// Per body, the kept needs of an aggregate under its type arguments
/// ([`Body::quantified_wf`]).
pub(super) type LocalCache = crate::names::FxMap<Aggregate, Vec<(RNode, RNode)>>;

impl Body<'_, '_> {
    /// Records what a `let`'s local type `t` requires ([`Body::quantified_wf`]),
    /// outer aggregate first: the reference proves the local's type well
    /// formed at its annotation, or its pattern (its initializer when the
    /// pattern destructures or borrows), before the initializer (PA21
    /// `nominal-static-only`: `let s = S { x: 7u8 };` with `struct S<T>
    /// where for<'a> T: A<'a>` and only `impl A<'static> for u8` fails at
    /// `s`; `let s: S<u8>;` at the annotation; `let s: S<&'b u8>;` under
    /// `impl<'a, 'b: 'a> A<'a> for &'b u8` at the annotation). The owner
    /// lifetimes of an unannotated local's type are inferred.
    pub(super) fn local_needs(
        &mut self,
        env: &[TraitRef],
        (pat, site, annotated): (NodeId, NodeId, bool),
        t: T,
        cache: &mut LocalCache,
    ) {
        let Some(ty) = self.resolve(t) else {
            return;
        };
        // What the parts of an inferred type need, the values they come
        // from do (`let v = (1, H(7i8));` at `H`).
        if !annotated && !matches!(self.cx.out.types.kind(ty), TyKind::Adt { .. }) {
            return;
        }
        let written = match annotated {
            true => self.hole_lifetimes(site),
            false => Some(Vec::new()),
        };
        let pairs = self.quantified_wf(env, ty, written.as_deref(), site, cache);
        if !pairs.is_empty() {
            let key = node_key(self.file, pat.index());
            let site = site.index();
            let needs = pairs
                .into_iter()
                .map(|(long, short)| (site, long, short))
                .collect();
            self.cx.out.local_needs.insert(key, needs);
        }
    }

    /// Records, for a value path or a method call `node`, what its
    /// written types require, each at itself in source order (a
    /// qualified path's self type, its trait's and every segment's type
    /// arguments: `<Option<S<u8>> as Tr>::f()` at `Option<S<u8>>`,
    /// `u16::f::<S<u8>>()` and `q.put::<S<u8>>()` at `S<u8>`), then what
    /// a path's other `inferred` type arguments require, at the path
    /// (before a call's arguments: `take(S { x: 7u8 })` at `take`; a
    /// method call's argument at its own use, `Q.put(S { .. })` at the
    /// struct). Every type owes its pairs: `two::<S<&'static u16>,
    /// S<u8>>()` fails at `S<u8>` though the first argument's hold.
    pub(super) fn path_needs(
        &mut self,
        env: &[TraitRef],
        node: NodeId,
        inferred: Option<List>,
        cache: &mut LocalCache,
    ) {
        let path = matches!(
            self.ast.node(node).kind,
            Kind::Path { .. } | Kind::Name | Kind::Qualified { .. }
        );
        if inferred.is_some() && !path {
            return;
        }
        let mut written = Vec::new();
        self.written_types(node, &mut written);
        let mut needs = Vec::new();
        let mut seen = Vec::with_capacity(written.len());
        for arg in written {
            let ty = self.cx.out.node_types[self.file as usize][arg.index() as usize];
            if ty == NONE {
                continue;
            }
            seen.push(ty);
            let lifetimes = self.hole_lifetimes(arg);
            let pairs = self.quantified_wf(env, ty, lifetimes.as_deref(), arg, cache);
            needs.extend(
                pairs
                    .into_iter()
                    .map(|(long, short)| (arg.index(), long, short)),
            );
        }
        let items: Vec<TyId> =
            inferred.map_or_else(Vec::new, |targs| self.cx.out.types.list(targs).to_vec());
        for ty in items {
            if seen.contains(&ty) {
                continue;
            }
            let pairs = self.quantified_wf(env, ty, Some(&[]), node, cache);
            needs.extend(
                pairs
                    .into_iter()
                    .map(|(long, short)| (node.index(), long, short)),
            );
        }
        if !needs.is_empty() {
            let key = node_key(self.file, node.index());
            self.cx.out.local_needs.insert(key, needs);
        }
    }

    /// The type syntax a path or method call `node` writes: a qualified
    /// path's self type, then each segment's type (and constant)
    /// arguments, lifetimes aside.
    pub(super) fn written_types(&self, node: NodeId, out: &mut Vec<NodeId>) {
        let text = &self.cx.k.files[self.file as usize].text;
        match self.ast.node(node).kind {
            Kind::Path { segments, .. } => {
                for &raw in self.ast.list(segments) {
                    self.written_types(NodeId::from_index(raw), out);
                }
            }
            Kind::Applied { args, .. } => out.extend(
                self.ast
                    .list(args)
                    .iter()
                    .map(|&raw| NodeId::from_index(raw))
                    .filter(|&a| !text[self.ast.node(a).span.range()].starts_with('\'')),
            ),
            Kind::Qualified {
                ty,
                trait_path,
                rest,
            } => {
                out.push(ty);
                if let Some(path) = trait_path {
                    self.written_types(path, out);
                }
                self.written_types(rest, out);
            }
            Kind::GenericMethodCall { method, .. } => self.written_types(method, out),
            _ => {}
        }
    }

    /// The owner lifetimes type syntax `node` writes when it holds a `_`
    /// (its other owner lifetimes are inferred), `None` when it holds none
    /// (each is written).
    fn hole_lifetimes(&self, node: NodeId) -> Option<Vec<u32>> {
        let text = &self.cx.k.files[self.file as usize].text;
        let owner = self.cx.out.generics_of(self.def).0;
        let (mut hole, mut written) = (false, Vec::new());
        let mut stack = vec![node];
        while let Some(node) = stack.pop() {
            let list = |list| {
                self.ast
                    .list(list)
                    .iter()
                    .map(|&raw| NodeId::from_index(raw))
            };
            match self.ast.node(node).kind {
                Kind::InferType => hole = true,
                Kind::Name if text[self.ast.node(node).span.range()].starts_with('\'') => {
                    let def = self.cx.reference(self.file, node, Ns::Lifetime);
                    if let Some(j) = def.and_then(|d| owner.iter().position(|p| p.def == d)) {
                        written.push(j as u32);
                    }
                }
                Kind::Group(inner) => stack.push(inner),
                Kind::Type { children, .. } => stack.extend(list(children)),
                Kind::Path { segments, .. } => stack.extend(list(segments)),
                Kind::Applied { args, .. } => stack.extend(list(args)),
                Kind::Qualified {
                    ty,
                    trait_path,
                    rest,
                } => stack.extend([ty, rest].into_iter().chain(trait_path)),
                Kind::FunctionType(id) => {
                    let fn_ty = *self.ast.fn_type(id);
                    for p in list(fn_ty.params) {
                        match self.ast.node(p).kind {
                            Kind::FieldDef(field) => stack.push(self.ast.field(field).ty),
                            _ => stack.push(p),
                        }
                    }
                    stack.extend(fn_ty.result);
                }
                _ => {}
            }
        }
        hole.then_some(written)
    }

    /// `ty` with the owner lifetimes not in `written` (when given) made
    /// inference regions, which [`Cx::needs_keeping`] labels as slots.
    ///
    /// [`Cx::needs_keeping`]: super::Cx::needs_keeping
    fn inferred_owners(&mut self, ty: TyId, written: Option<&[u32]>) -> TyId {
        let Some(written) = written else {
            return ty;
        };
        let named = named_owners(&self.cx.out.types, ty);
        if named.iter().all(|j| written.contains(j)) {
            return ty;
        }
        let count = named.iter().max().map_or(0, |&j| j + 1);
        let args: Vec<Region> = (0..count)
            .map(|j| match written.contains(&j) {
                true => Region::bound(0, j),
                false => Region::var(1),
            })
            .collect();
        self.cx.out.types.substitute(ty, &args)
    }

    /// The kept pairs ([module docs](self)) the quantified predicates of
    /// the aggregates `ty` names require at `site`, its owner lifetimes
    /// not in `written` (when given) inferred. The kept pairs of an
    /// aggregate depend only on it and its arguments: `cache` keeps them
    /// per body.
    pub(super) fn quantified_wf(
        &mut self,
        env: &[TraitRef],
        ty: TyId,
        written: Option<&[u32]>,
        site: NodeId,
        cache: &mut LocalCache,
    ) -> Vec<(RNode, RNode)> {
        let ty = self.inferred_owners(ty, written);
        let adts = self.wf_aggregates(ty);
        let kept = |n: &RNode| match *n {
            RNode::Region(r) => {
                r == Region::STATIC
                    || local_slot(r, 0).is_some()
                    || r.as_var().is_some_and(|v| v > EXISTENTIAL)
                    || matches!(r.as_bound(), Some((0, _)))
            }
            RNode::Param(_) | RNode::Held(_) => false,
        };
        let named = |n: &RNode| matches!(*n, RNode::Region(r) if local_slot(r, 0).is_some() || matches!(r.as_bound(), Some((0, _))));
        let mut pairs = Vec::new();
        for (key, escaping) in adts {
            if escaping.is_none()
                && let Some(found) = cache.get(&key)
            {
                pairs.extend_from_slice(found);
                continue;
            }
            let (def, args, targs) = key;
            let mut preds = self.cx.use_preds(def);
            let (traits, types) = (&self.cx.out.traits, &self.cx.out.types);
            preds.retain(|p| {
                traits.quantified_refs.contains_key(p) || super::quantified::ref_has_local(types, p)
            });
            if let Some(raw) = escaping {
                preds.retain(|p| !self.cx.escapes(p, raw));
            }
            let found: Vec<(RNode, RNode)> = match preds.is_empty() {
                true => Vec::new(),
                false => {
                    let mark = self.cx.out.types.mark();
                    let needs = self.cx.needs_keeping(
                        env,
                        (def, Some(args), targs),
                        (self.file, site),
                        preds,
                    );
                    self.cx.out.types.rollback(mark);
                    needs
                        .into_iter()
                        .filter(|(a, b, _)| kept(a) && kept(b) && (named(a) || named(b)))
                        .map(|(a, b, _)| (a, b))
                        .collect()
                }
            };
            pairs.extend_from_slice(&found);
            if escaping.is_none() {
                cache.insert(key, found);
            }
        }
        pairs
    }

    /// The aggregates `ty` names, outer first, with their arguments as the
    /// body sees them: one under function pointers moved out of them,
    /// and, when it names their own regions, with its arguments as
    /// written and the pointers' depth (its predicates naming those are
    /// not proved).
    fn wf_aggregates(&mut self, ty: TyId) -> Vec<(Aggregate, Option<Escaping>)> {
        let mut adts = Vec::new();
        let mut stack = vec![(ty, 0)];
        while let Some((ty, depth)) = stack.pop() {
            let types = &self.cx.out.types;
            match types.kind(ty) {
                TyKind::Adt { def, args, targs } => {
                    stack.extend(types.list(targs).iter().rev().map(|&t| (t, depth)));
                    if depth == 0 {
                        adts.push(((def, args, targs), None));
                        continue;
                    }
                    let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
                    let raws: Vec<u32> = types.list(args).to_vec();
                    let items: Vec<TyId> = types.list(targs).to_vec();
                    let escaping = raws.iter().any(|&raw| inner(Region::from_raw(raw)))
                        || items.iter().any(|&t| types.binds_within(t, depth));
                    let raws: Vec<u32> = raws
                        .into_iter()
                        .map(|raw| match Region::from_raw(raw).as_bound() {
                            Some((d, _)) if d < depth => Region::var(1).raw(),
                            Some((d, i)) => Region::bound(d - depth, i).raw(),
                            None => raw,
                        })
                        .collect();
                    let moved: Vec<TyId> = items
                        .into_iter()
                        .map(|t| match self.cx.out.types.binds_within(t, depth) {
                            true => super::ty::UNIT,
                            false => self.cx.out.types.unshift(t, depth),
                        })
                        .collect();
                    let key = (
                        def,
                        self.cx.out.types.intern_list(&raws),
                        self.cx.out.types.intern_list(&moved),
                    );
                    adts.push((key, escaping.then_some((args, targs, depth))));
                }
                TyKind::FnItem { targs, .. } => {
                    stack.extend(types.list(targs).iter().rev().map(|&t| (t, depth)))
                }
                TyKind::Tuple(items) => {
                    stack.extend(types.list(items).iter().rev().map(|&t| (t, depth)))
                }
                TyKind::Function { params, result, .. } => {
                    stack.push((result, depth + 1));
                    stack.extend(types.list(params).iter().rev().map(|&t| (t, depth + 1)));
                }
                TyKind::Reference {
                    referent: inner, ..
                }
                | TyKind::Pointer { pointee: inner, .. }
                | TyKind::Array { elem: inner, .. }
                | TyKind::ArrayN { elem: inner, .. }
                | TyKind::Slice(inner) => stack.push((inner, depth)),
                _ => {}
            }
        }
        adts
    }
}

/// An aggregate's definition, region arguments and type arguments.
type Aggregate = (u32, List, List);

/// An aggregate's region and type arguments as written under function
/// pointers, and their depth.
type Escaping = (List, List, u32);

impl super::Cx<'_> {
    /// Whether predicate `p` of an aggregate whose arguments `args` and
    /// `targs` sit under `depth` function pointers names one of their
    /// bound regions (rustc does not prove it).
    fn escapes(&mut self, p: &TraitRef, (args, targs, depth): Escaping) -> bool {
        let regions: Vec<Region> = self
            .out
            .types
            .list(args)
            .iter()
            .map(|&raw| Region::from_raw(raw))
            .collect();
        let inner = |r: Region| r.as_bound().is_some_and(|(d, _)| d < depth);
        let named =
            self.out
                .types
                .list(p.args)
                .iter()
                .any(|&raw| match Region::from_raw(raw).as_bound() {
                    Some((0, i)) => regions.get(i as usize).is_some_and(|&r| inner(r)),
                    _ => false,
                });
        if named {
            return true;
        }
        let items: Vec<TyId> = self.out.types.list(targs).to_vec();
        let s = Subst {
            regions: Some(&regions),
            types: &items,
        };
        let goal: Vec<TyId> = self.out.types.list(p.targs).to_vec();
        goal.into_iter().any(|t| {
            let t = self.out.types.subst(t, s);
            self.out.types.binds_within(t, depth)
        })
    }
}

/// The owner lifetimes (`bound(0, j)` outside every function binder of
/// `ty`) `ty` names.
fn named_owners(types: &Types, ty: TyId) -> Vec<u32> {
    let mut found: Vec<u32> = Vec::new();
    let mut note = |r: Region, depth: u32| {
        if let Some((d, j)) = r.as_bound()
            && d == depth
            && !found.contains(&j)
        {
            found.push(j);
        }
    };
    let mut stack = vec![(ty, 0)];
    while let Some((ty, depth)) = stack.pop() {
        if !types.has_regions(ty) {
            continue;
        }
        let mut raws = |args: List| {
            for &raw in types.list(args) {
                note(Region::from_raw(raw), depth);
            }
        };
        match types.kind(ty) {
            TyKind::Reference {
                region, referent, ..
            } => {
                note(region, depth);
                stack.push((referent, depth));
            }
            TyKind::Adt { args, targs, .. }
            | TyKind::Projection { args, targs, .. }
            | TyKind::Opaque { args, targs, .. } => {
                raws(args);
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::FnItem { args, targs, .. } => {
                if args != types.item_marker {
                    raws(args);
                }
                stack.extend(types.list(targs).iter().map(|&t| (t, depth)));
            }
            TyKind::Function { params, result, .. } => {
                stack.push((result, depth + 1));
                stack.extend(types.list(params).iter().map(|&t| (t, depth + 1)));
            }
            TyKind::Tuple(items) => stack.extend(types.list(items).iter().map(|&t| (t, depth))),
            TyKind::Array { elem: inner, .. }
            | TyKind::ArrayN { elem: inner, .. }
            | TyKind::Slice(inner)
            | TyKind::Pointer { pointee: inner, .. } => stack.push((inner, depth)),
            _ => {}
        }
    }
    found
}
