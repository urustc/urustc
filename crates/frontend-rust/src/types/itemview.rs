//! The `--emit-types` view's item rows: each source trait's and impl's
//! `Self` definition with its type, and the item nodes of traits, impls
//! and aggregates typed as their `Self`. A field declaration has no node
//! row (the reference types the aggregate, not its fields), and of a
//! trait's items without a body only some nodes do ([`declared_nodes`]).
//!
//! The rows are gathered once from the typed declarations when the view
//! is requested ([`super::Cx::types_view`]) and merged into the writer's
//! definition and node passes in key order.

use super::Typed;
use super::drops::SelfInfo;
use super::ty::TyId;
use crate::names::{Crate, DefKind, FxMap, NONE, ScopeKind, node_key};
use crate::syntax::{ItemKind, Kind, NodeId};

/// `(Self definition, type)` of each source trait and impl, sorted: a
/// trait's `Self` is its parameter 0, an impl's its target over the
/// impl's parameters.
pub(super) fn self_rows(
    k: &Crate,
    out: &Typed,
    impls: [&FxMap<u32, SelfInfo>; 2],
) -> Vec<(u32, TyId)> {
    let traits = out.traits.decls.iter().map(|t| (t.self_def, t.self_term));
    let selfs = (out.traits.selfs.iter().chain(impls[0]).chain(impls[1]))
        .map(|(&def, info)| (def, info.template));
    let mut rows: Vec<(u32, TyId)> = traits
        .chain(selfs)
        .filter(|&(def, ty)| def != NONE && ty != NONE && k.defs[def as usize].file != NONE)
        .collect();
    rows.sort_unstable_by_key(|r| r.0);
    rows.dedup_by_key(|r| r.0);
    rows
}

/// The `Self` segments the view types as their trait's or impl's `Self`
/// (probe: `Self::f()`, `Self::V { .. }`, `Self::V` in a pattern and the
/// path of `Self { .. }`, whose pattern form has none), as `(file, node,
/// type)`.
pub(super) fn self_segments(cx: &super::Cx<'_>, rows: &[(u32, TyId)]) -> Vec<(u32, NodeId, TyId)> {
    let own = |def: u32| {
        let at = rows.binary_search_by_key(&def, |r| r.0).ok()?;
        Some(rows[at].1)
    };
    let mut found = Vec::new();
    for (&key, &def) in cx.self_paths.iter().chain(&cx.drops.associated) {
        let (file, node) = ((key >> 32) as u32, key as u32);
        let ast = &cx.k.files[file as usize].ast;
        if let Kind::Path { segments, .. } = ast.node(NodeId::from_index(node)).kind
            && let Some(&first) = ast.list(segments).first()
            && let Some(ty) = own(def)
        {
            found.push((file, NodeId::from_index(first), ty));
        }
    }
    for (file, source) in cx.k.files.iter().enumerate() {
        let file = file as u32;
        for node in source.ast.nodes() {
            if let Kind::Struct { path, .. } = node.kind
                && matches!(source.ast.node(path).kind, Kind::Name)
                && let Some(def) = cx.reference(file, path, crate::names::Ns::Type)
                && let Some(ty) = own(def)
            {
                found.push((file, path, ty));
            }
        }
    }
    found
}

/// What the view types of a trait's items without a body, as `(file,
/// node, type)`: each function's first parameter, `self` or not
/// (`type-names/trait-parameters`: `value: input`, and no node for the
/// second of `fn measure(&self, u8);`), and over a source core an
/// associated type (`await-typing/body`: `type Output;`), which has no
/// row otherwise (`type output;`).
pub(super) fn declared_nodes(cx: &super::Cx<'_>) -> Vec<(u32, NodeId, TyId)> {
    let mut found = Vec::new();
    let over_core = cx.source_core();
    for decl in &cx.out.traits.decls {
        for &def in decl.assoc.iter().filter(|_| over_core) {
            let (d, ty) = (&cx.k.defs[def as usize], cx.out.def_ty[def as usize]);
            if ty != NONE && d.file != NONE {
                found.push((d.file, NodeId::from_index(d.node), ty));
            }
        }
        for &def in &decl.members {
            let ty = cx.out.def_ty[def as usize];
            if ty == NONE || !bodiless_trait_fn(cx.k, def) {
                continue;
            }
            let super::ty::TyKind::FnItem { sig, .. } = cx.out.types.kind(ty) else {
                continue;
            };
            let super::ty::TyKind::Function { params, .. } = cx.out.types.kind(sig) else {
                continue;
            };
            if let Some((file, param)) = first_parameter(cx.k, def)
                && let Some(&ty) = cx.out.types.list(params).first()
            {
                found.push((file, param, ty));
            }
        }
    }
    found
}

/// The file and node of source function `def`'s first parameter.
fn first_parameter(k: &Crate, def: u32) -> Option<(u32, NodeId)> {
    let d = &k.defs[def as usize];
    let ast = &k.files.get(d.file as usize)?.ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return None;
    };
    let ItemKind::Function(sig) = ast.item(id).kind else {
        return None;
    };
    let &first = ast.list(sig.params).first()?;
    Some((d.file, NodeId::from_index(first)))
}

/// A `--emit-types` destructor row: a Drop impl's aggregate `item`,
/// `Self` definition, `drop` method, target (the impl's template),
/// lifetime parameter count and impl node.
#[derive(Clone, Copy, Debug)]
pub struct DestructorRow {
    pub item: u32,
    pub self_def: u32,
    pub method: u32,
    pub target: TyId,
    pub captures: u32,
    pub source: (u32, u32),
}

/// The destructor rows of the crate's checked Drop impls, in definition
/// order (the reference's: `impl<'a> Drop for L<'a>` captures 1, `impl<T>
/// Drop for G<T>` 0; a function body's impl among them). A source core's
/// own `Drop` impls are ordinary trait impls.
pub(super) fn destructor_rows(
    k: &Crate,
    out: &Typed,
    drops: &super::drops::DropImpls,
) -> Vec<DestructorRow> {
    let row = |self_def: u32, method: u32, (target, captures): (TyId, u32)| {
        let super::ty::TyKind::Adt { def: item, .. } = out.types.kind(target) else {
            return None;
        };
        let d = &k.defs[self_def as usize];
        Some(DestructorRow {
            item,
            self_def,
            method,
            target,
            captures,
            source: (d.file, d.node),
        })
    };
    let mut rows: Vec<DestructorRow> = (drops.impls.iter())
        .filter_map(|&def| {
            let info = drops.selfs.get(&def)?;
            let method = *drops.methods.get(&def)?.first()?;
            row(def, method, (info.template, info.count))
        })
        .collect();
    if drops.source_trait != NONE {
        for imp in out.traits.impls.iter() {
            let method = imp.members.first().map_or(NONE, |m| m.1);
            if imp.tref.def != drops.source_trait || method == NONE {
                continue;
            }
            let Some(info) = out.traits.selfs.get(&imp.self_def) else {
                continue;
            };
            rows.extend(row(imp.self_def, method, (info.template, info.count)));
        }
        rows.sort_by_key(|r| r.self_def);
    }
    rows
}

/// The view's definition rows: the typed definitions and the `Self`
/// rows, merged in definition order.
pub fn def_rows(k: &Crate, t: &Typed) -> Vec<(u32, TyId)> {
    // Each item's type parameter as its parameter type, a const
    // parameter as its value type.
    let params = t
        .params
        .iter()
        .map(|p| (p.def, if p.is_const() { p.ty } else { p.term }))
        .filter(|&(def, ty)| def != NONE && ty != NONE);
    // An enum's variants' type definitions as the enum
    // (`type-names/repr-and-spelling`, and a library enum's in
    // `lint-expectations/atomic-order-*`: `Relaxed`, `Ok`), but for a source
    // core's (`await-typing/body`: `Poll`'s have their constructors' rows).
    let over_core = t.over_source_core(k);
    let variants = t.adts.variant_of.iter().filter_map(|(&def, &v)| {
        let d = &k.defs[def as usize];
        let listed = d.kind == DefKind::Variant && !(over_core && d.file != NONE);
        let typed = t.def_types.binary_search_by_key(&def, |r| r.0).is_ok();
        let adt = &t.adts.adts[t.adts.variants[v as usize].adt as usize];
        (listed && !typed && adt.is_enum).then_some((def, adt.ty))
    });
    let mut rows = Vec::with_capacity(t.def_types.len() + t.self_rows.len() + t.params.len());
    rows.extend_from_slice(&t.def_types);
    rows.extend_from_slice(&t.self_rows);
    rows.extend(params);
    rows.extend(variants);
    rows.extend_from_slice(&t.callable_rows);
    // A builtin auto trait has no row (its bounds print by name).
    rows.retain(|r| !k.library.autos.contains(&r.0));
    rows.sort_by_key(|r| r.0);
    rows.dedup_by_key(|r| r.0);
    rows
}

/// The item node rows `(node key, type)` sorted by key: each `Self`
/// row's trait or impl and each aggregate definition's item.
pub fn item_nodes(k: &Crate, t: &Typed) -> Vec<(u64, TyId)> {
    let itemized = |def: u32| aggregate(k, def) || assigned_type(k, def);
    if t.self_rows.is_empty() && !t.def_types.iter().any(|&(def, _)| itemized(def)) {
        return Vec::new();
    }
    let items = t.def_types.iter().filter(|&&(def, _)| itemized(def));
    let mut rows: Vec<(u64, TyId)> = (t.self_rows.iter().chain(items))
        .map(|&(def, ty)| {
            let d = &k.defs[def as usize];
            (node_key(d.file, d.node), ty)
        })
        .collect();
    rows.sort_unstable_by_key(|r| r.0);
    rows.dedup_by_key(|r| r.0);
    rows
}

/// Whether `def` is an associated type an impl assigns, whose item node
/// the view types as its value (a trait's: [`declared_nodes`]).
fn assigned_type(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    d.kind == DefKind::Alias
        && d.file != NONE
        && d.scope != NONE
        && k.scopes[d.scope as usize].kind == ScopeKind::Impl
}

/// The generic node rows `(node key, parameter type, definition)` of
/// every item's type parameters, sorted by key: a const parameter has
/// none.
pub fn generic_nodes(k: &Crate, t: &Typed) -> Vec<(u64, TyId, u32)> {
    let mut rows: Vec<(u64, TyId, u32)> = (t.params.iter())
        .filter(|p| !p.is_const() && p.def != NONE && p.term != NONE)
        .filter_map(|p| {
            // A trait's `Self` has the trait's item node.
            let d = &k.defs[p.def as usize];
            let ast = &k.files.get(d.file as usize)?.ast;
            let node = NodeId::from_index(d.node);
            matches!(ast.node(node).kind, Kind::Generic(_))
                .then(|| (node_key(d.file, d.node), p.term, p.def))
        })
        .collect();
    rows.sort_unstable_by_key(|r| r.0);
    rows.dedup_by_key(|r| r.0);
    rows
}

fn aggregate(k: &Crate, def: u32) -> bool {
    let d = &k.defs[def as usize];
    d.file != NONE && matches!(d.kind, DefKind::Struct | DefKind::Enum)
}

/// Whether `def` is a source trait's function without a body, which the
/// view lists with `body=-` as it does a foreign function (probes: in
/// every edition, private trait or not).
pub fn bodiless_trait_fn(k: &Crate, def: u32) -> bool {
    let d = k.defs[def as usize];
    if d.kind != DefKind::Function
        || d.file == NONE
        || d.scope == NONE
        || k.scopes[d.scope as usize].kind != ScopeKind::Trait
    {
        return false;
    }
    let ast = &k.files[d.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return false;
    };
    matches!(ast.item(id).kind, ItemKind::Function(sig) if sig.body.is_none())
}

/// A function's `self` parameter, a `receiver` row of the view.
#[derive(Clone, Copy, Debug)]
pub struct Receiver {
    pub file: u32,
    /// The parameter node and its binding (`self` itself, under a
    /// reference pattern for `&self`, or the `&'a self` receiver node).
    pub param: u32,
    pub binding: u32,
    /// The binding's definition.
    pub def: u32,
    /// The signature's first parameter.
    pub ty: TyId,
    /// `mut self`.
    pub mutable: bool,
}

/// The `self` parameters of `functions` (`(definition, signature)`, every
/// function row, bodiless ones included), sorted by parameter node.
pub fn receivers(
    k: &Crate,
    t: &Typed,
    functions: impl Iterator<Item = (u32, TyId)>,
) -> Vec<Receiver> {
    let mut found = Vec::new();
    for (def, signature) in functions {
        let Some((file, first)) = first_parameter(k, def) else {
            continue;
        };
        let ast = &k.files[file as usize].ast;
        let Kind::Parameter { pat, .. } = ast.node(first).kind else {
            continue;
        };
        let (binding, mutable) = match ast.node(pat).kind {
            Kind::Binding { mutable, .. } => (pat, mutable),
            Kind::ReferencePattern { pat: inner, .. } => (inner, false),
            Kind::Receiver { .. } => (pat, false),
            _ => continue,
        };
        let super::ty::TyKind::Function { params, .. } = t.types.kind(signature) else {
            continue;
        };
        let Some(&ty) = t.types.list(params).first() else {
            continue;
        };
        found.push(Receiver {
            file,
            param: first.index(),
            binding: binding.index(),
            def: NONE,
            ty,
            mutable,
        });
    }
    if found.is_empty() {
        return found;
    }
    // The bindings' definitions: a `self` binding names one.
    let Some(name) = k.names.find("self") else {
        return Vec::new();
    };
    let mut defs: FxMap<u64, u32> = FxMap::default();
    for (def, d) in k
        .own_defs()
        .map(|def| (def as usize, &k.defs[def as usize]))
    {
        if d.name == name && d.file != NONE {
            defs.entry(node_key(d.file, d.node)).or_insert(def as u32);
        }
    }
    found.retain_mut(|r| match defs.get(&node_key(r.file, r.binding)) {
        Some(&def) => {
            r.def = def;
            true
        }
        None => false,
    });
    found.sort_by_key(|r| node_key(r.file, r.param));
    found
}

/// The published atomic methods' function rows `(definition, source,
/// signature)` (`lint-expectations/atomic-order-*`): bodiless, each at
/// the import or path whose resolution published `AtomicU32` (the
/// reference's `source=`).
pub fn library_functions(k: &Crate, t: &Typed) -> Vec<(u32, (u32, u32), TyId)> {
    let lib = &k.library;
    if lib.atomic_methods == NONE {
        return Vec::new();
    }
    let Some(site) = atomic_import_site(k).or_else(|| atomic_path_site(k)) else {
        return Vec::new();
    };
    let count = crate::names::library::ATOMIC_METHODS.len() as u32;
    (lib.atomic_methods..lib.atomic_methods + count)
        .filter_map(|def| {
            let at = t.def_types.binary_search_by_key(&def, |r| r.0).ok()?;
            match t.types.kind(t.def_types[at].1) {
                super::ty::TyKind::FnItem { sig, .. } => Some((def, site, sig)),
                _ => None,
            }
        })
        .collect()
}

/// The use tree whose path names the `atomic` segment of the import that
/// published `AtomicU32` (`use core::sync::atomic::{self, ..}`'s outer
/// tree, `use core::sync::atomic::AtomicU32`'s own).
fn atomic_import_site(k: &Crate) -> Option<(u32, u32)> {
    let (file, segment) = k.library.atomic_site;
    if file == NONE {
        return None;
    }
    let ast = &k.files[file as usize].ast;
    let names_segment = |path: NodeId| match ast.node(path).kind {
        Kind::Path { segments, .. } => ast.list(segments).contains(&segment),
        _ => path.index() == segment,
    };
    let tree = ast
        .nodes()
        .iter()
        .enumerate()
        .find_map(|(at, n)| match n.kind {
            Kind::UseTree(id) if ast.use_tree(id).prefix.is_some_and(names_segment) => {
                Some(at as u32)
            }
            _ => None,
        })?;
    Some((file, tree))
}

/// Without such an import, the first path in resolution order that names
/// `AtomicU32` or one of its members (`core::sync::atomic::AtomicU32::
/// new`): its resolution published them (a type path, an expression
/// path, a submodule's after the root module's items).
fn atomic_path_site(k: &Crate) -> Option<(u32, u32)> {
    let owner = k.library.atomic_u32;
    if owner == NONE {
        return None;
    }
    let members = k.defs[owner as usize].members;
    let named =
        |def: u32| def == owner || (members != NONE && k.defs[def as usize].scope == members);
    k.refs.iter().find_map(|r| match r.target {
        crate::names::Target::Def(def) | crate::names::Target::Associated(def) if named(def) => {
            Some((r.file, r.node))
        }
        _ => None,
    })
}
