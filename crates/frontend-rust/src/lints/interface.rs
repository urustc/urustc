//! The crate-interface lints, after rustc_lint's `UnreachablePub` and
//! `MissingDoc`, both allow by default.
//!
//! An item is *exported* when a public path from the crate root names
//! it: a public binding of the root or of an exported module (a `pub use`
//! re-export and a glob among them), an exported enum's variant, an
//! exported trait's member, or a `pub` member of an exported type's
//! inherent impl. An item is *reachable* when it is exported or its
//! interface reaches it: the generics, bounds, parameters and result of
//! a reachable function, the `pub` field types of a reachable struct or
//! union, the field types of a reachable enum, the bounds of a reachable
//! trait (and its members), the enum of an exported variant, the type of a
//! reachable constant or static, and the aliased type of a reachable
//! alias, again of a reachable type's `pub` inherent members. So does an
//! impl whose trait and self type are
//! reachable: its header (generics, bounds, trait and self type with
//! their arguments) and a trait impl's members. The arguments do not
//! count for that, since inference can use the impl without naming them,
//! and neither does what a reference, a tuple or the like is made of. A
//! type alias is expanded wherever it is named, so it is not reached
//! itself (rustc's `EmbargoVisitor`).
//!
//! `unreachable_pub` reports each bare-`pub` item that is not reachable
//! (fields, trait members, trait impl members and macros aside), in
//! definition order at its start, then each `pub use` that is no link of a
//! public path to an item (a glob that gives nothing is none, nor is an
//! import that a private one names) at its leaf. `missing_docs` reports
//! the crate root (at offset 0) and then each exported item, `pub` named
//! field of an exported struct or union and named field of an exported
//! variant without documentation, in definition order, each field after
//! its owner.
//!
//! The reference runs them after the declaration checks, before the entry
//! check and the bodies ([`crate::cli`]). A crate with both lints allowed
//! everywhere costs one level lookup per item; otherwise one pass over
//! the definitions indexes the members, and each reachable signature is
//! walked once.

use super::{LResult, Lint, LintError, Linter};
use crate::names::{Crate, DefKind, FxMap, NONE, Ns, PUBLIC, ScopeKind, node_key, walk};
use crate::syntax::{ItemKind, Kind, NodeId, Shape};
use crate::types::ty::{TyId, TyKind, Types};

/// The definition a node references in a namespace (typing's table).
pub type Resolve<'r> = &'r dyn Fn(u32, NodeId, Ns) -> Option<u32>;

/// What typing knows of the declarations.
#[derive(Clone, Copy)]
pub struct Declared<'r> {
    pub types: &'r Types,
    /// The self type of an impl, by its `Self` definition.
    pub self_ty: &'r dyn Fn(u32) -> Option<TyId>,
    pub resolve: Resolve<'r>,
}

const UNREACHABLE: &str = "public item is unreachable from the crate root";
const MISSING: &str = "exported declaration is missing documentation";

const REACHABLE: u8 = 1;
const EXPORTED: u8 = 2;

/// Reports interface lints (`unreachable_pub`, `missing_docs`,
/// `private_bounds`) over the declared crate.
pub fn check_interface(linter: &mut Linter<'_>, typed: Declared<'_>) -> LResult<()> {
    let k = linter.k;
    let (mut unreachable, mut docs, mut private_bounds) = (false, false, false);
    for def in std::iter::once(k.root_def).chain(
        k.own_defs()
            .filter(|&def| item_kind(k, def) || k.defs[def as usize].kind == DefKind::SelfType),
    ) {
        let levels = linter.levels(def)?;
        unreachable |= !levels.suppressed(Lint::UnreachablePub);
        docs |= !levels.suppressed(Lint::MissingDocs);
        private_bounds |= !levels.suppressed(Lint::PrivateBounds);
        linter.asks_dead_code |= !levels.suppressed(Lint::DeadCode);
    }
    if !unreachable && !docs && !private_bounds {
        return Ok(());
    }
    if unreachable || docs {
        let interface = Interface::compute(linter, typed);
        if unreachable {
            report_unreachable(linter, &interface)?;
        }
        if docs {
            report_missing(linter, &interface)?;
        }
    }
    if private_bounds {
        report_private_bounds(linter, typed)?;
    }
    Ok(())
}

/// A sourced definition one of the lints may report.
fn item_kind(k: &Crate, def: u32) -> bool {
    let d = k.defs[def as usize];
    d.file != NONE
        && def != k.root_def
        && !k.imported.contains(def)
        && matches!(
            d.kind,
            DefKind::Module
                | DefKind::Function
                | DefKind::Struct
                | DefKind::Enum
                | DefKind::Variant
                | DefKind::Trait
                | DefKind::TraitAlias
                | DefKind::Alias
                | DefKind::Const
                | DefKind::Static
                | DefKind::Macro
                | DefKind::ForeignType
        )
}

/// The block an associated item belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Block {
    None,
    Trait(u32),
    /// An inherent impl and its self type's definition (or [`NONE`]).
    Inherent(u32),
    /// A trait impl, by its place in [`Impls`].
    TraitImpl(u32),
}

/// An impl: its `Self` definition, its trait and self type's definitions
/// ([`NONE`] when not a crate aggregate or trait) and, for a trait's, its
/// members.
struct Impl {
    self_def: u32,
    heads: [u32; 2],
    members: Vec<u32>,
}

/// The impls, and those each definition may open.
#[derive(Default)]
struct Impls {
    list: Vec<Impl>,
    by_def: FxMap<u32, Vec<u32>>,
}

impl Impls {
    /// Whether the impl's trait and self type are reachable.
    fn opens(&self, at: u32, level: &[u8]) -> bool {
        let heads = self.list[at as usize].heads;
        (heads.iter()).all(|&def| def == NONE || level[def as usize] >= REACHABLE)
    }
}

struct Interface {
    /// Each definition's level: 0, [`REACHABLE`] or [`EXPORTED`].
    level: Vec<u8>,
    /// Each associated item's block, by definition.
    blocks: FxMap<u32, Block>,
}

impl Interface {
    fn compute(linter: &Linter<'_>, typed: Declared<'_>) -> Interface {
        let (k, resolve) = (linter.k, typed.resolve);
        let mut level = vec![0u8; k.defs.len()];
        exported(k, &mut level);
        // The members each definition carries to its level: an enum's
        // variants, a trait's members, a type's `pub` inherent members.
        let mut members: FxMap<u32, Vec<u32>> = FxMap::default();
        let mut blocks = FxMap::default();
        let mut enums: Vec<(u32, u32)> = Vec::new();
        let mut scopes: FxMap<u32, Block> = FxMap::default();
        let mut impls = Impls::default();
        let mut item_at: FxMap<u64, u32> = FxMap::default();
        for (def, d) in k
            .own_defs()
            .map(|def| (def as usize, &k.defs[def as usize]))
        {
            if d.file != NONE && matches!(d.kind, DefKind::Struct | DefKind::Enum | DefKind::Trait)
            {
                item_at
                    .entry(node_key(d.file, d.node))
                    .or_insert(def as u32);
            }
        }
        for def in k.own_defs() {
            let d = k.defs[def as usize];
            if d.file == NONE || d.scope == NONE || k.imported.contains(def) {
                continue;
            }
            let scope = k.scopes[d.scope as usize];
            if d.kind == DefKind::Variant && scope.kind == ScopeKind::Adt && scope.owner != NONE {
                members.entry(scope.owner).or_default().push(def);
                enums.push((def, scope.owner));
                continue;
            }
            if !matches!(scope.kind, ScopeKind::Impl | ScopeKind::Trait) {
                continue;
            }
            let block = *scopes
                .entry(d.scope)
                .or_insert_with(|| block_of(linter, typed, &item_at, &mut impls, d.scope));
            if d.kind == DefKind::SelfType {
                continue;
            }
            blocks.insert(def, block);
            match block {
                Block::Trait(owner) => members.entry(owner).or_default().push(def),
                Block::Inherent(owner) if owner != NONE && d.access == PUBLIC => {
                    members.entry(owner).or_default().push(def);
                }
                Block::TraitImpl(at) => impls.list[at as usize].members.push(def),
                _ => {}
            }
        }
        let mut interface = Interface { level, blocks };
        interface.propagate(&members, EXPORTED, |_, _, _| {});
        // A public path to a variant alone reaches its enum.
        for (variant, owner) in enums {
            if interface.level[variant as usize] == EXPORTED {
                interface.raise(&[owner], REACHABLE);
            }
        }
        let mut aliases = FxMap::default();
        let mut opened = vec![false; impls.list.len()];
        let mut open = |level: &[u8], at: u32, out: &mut Vec<u32>, aliases: &mut _| {
            if !opened[at as usize] && impls.opens(at, level) {
                opened[at as usize] = true;
                let Impl {
                    self_def, members, ..
                } = &impls.list[at as usize];
                out.extend_from_slice(members);
                reach(k, resolve, *self_def, out, aliases);
            }
        };
        let mut seeds = Vec::new();
        for at in 0..impls.list.len() as u32 {
            open(&interface.level, at, &mut seeds, &mut aliases);
        }
        interface.raise(&seeds, REACHABLE);
        interface.propagate(&members, REACHABLE, |level, def, out| {
            reach(k, resolve, def, out, &mut aliases);
            for &at in impls.by_def.get(&def).into_iter().flatten() {
                open(level, at, out, &mut aliases);
            }
        });
        interface
    }

    fn raise(&mut self, defs: &[u32], level: u8) {
        for &def in defs {
            self.level[def as usize] = self.level[def as usize].max(level);
        }
    }

    /// Raises every member of a definition at `level` or above, and what
    /// `interface` reaches from it, to at least `level`.
    fn propagate(
        &mut self,
        members: &FxMap<u32, Vec<u32>>,
        level: u8,
        mut interface: impl FnMut(&[u8], u32, &mut Vec<u32>),
    ) {
        let mut work: Vec<u32> = (0..self.level.len() as u32)
            .filter(|&def| self.level[def as usize] >= level)
            .collect();
        let mut reached = Vec::new();
        while let Some(def) = work.pop() {
            reached.clear();
            if let Some(list) = members.get(&def) {
                reached.extend_from_slice(list);
            }
            interface(&self.level, def, &mut reached);
            for &next in &reached {
                if self.level[next as usize] < level {
                    self.level[next as usize] = level;
                    work.push(next);
                }
            }
        }
    }
}

/// Marks the definitions public paths from the root name as exported.
pub(super) fn exported(k: &Crate, level: &mut [u8]) {
    let module_of: FxMap<u32, u32> = (0..k.modules.len() as u32)
        .map(|m| (k.modules[m as usize].def, m))
        .collect();
    let mut seen = vec![false; k.modules.len()];
    let mut queue = vec![0u32];
    seen[0] = true;
    while let Some(module) = queue.pop() {
        for b in k.bindings_of(k.modules[module as usize].scope) {
            if b.access != PUBLIC || b.member || b.ambiguous {
                continue;
            }
            let d = k.defs[b.def as usize];
            if d.file == NONE || k.imported.contains(b.def) {
                continue;
            }
            level[b.def as usize] = EXPORTED;
            if d.kind == DefKind::Module
                && let Some(&m) = module_of.get(&b.def)
                && !std::mem::replace(&mut seen[m as usize], true)
            {
                queue.push(m);
            }
        }
    }
}

/// The block of an impl or trait scope's members.
fn block_of(
    linter: &Linter<'_>,
    typed: Declared<'_>,
    item_at: &FxMap<u64, u32>,
    impls: &mut Impls,
    scope: u32,
) -> Block {
    let k = linter.k;
    let Some(self_def) = linter.block_self(scope) else {
        return Block::None;
    };
    let b = k.defs[self_def as usize];
    let ast = &k.files[b.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(b.node)).kind else {
        return Block::None;
    };
    match ast.item(id).kind {
        ItemKind::Trait { .. } => match item_at.get(&node_key(b.file, b.node)) {
            Some(&owner) => Block::Trait(owner),
            None => Block::None,
        },
        ItemKind::Impl { trait_path, .. } => {
            let local = |&def: &u32| {
                def != NONE && k.defs[def as usize].file != NONE && !k.imported.contains(def)
            };
            let owner = (typed.self_ty)(self_def).map_or(NONE, |ty| head(typed.types, ty));
            let heads = [
                trait_path.and_then(|path| (typed.resolve)(b.file, path, Ns::Type)),
                Some(owner),
            ];
            let heads = heads.map(|def| def.filter(local).unwrap_or(NONE));
            let at = impls.list.len() as u32;
            for &def in heads.iter().filter(|&&def| def != NONE) {
                impls.by_def.entry(def).or_default().push(at);
            }
            impls.list.push(Impl {
                self_def,
                heads,
                members: Vec::new(),
            });
            match trait_path {
                Some(_) => Block::TraitImpl(at),
                None => Block::Inherent(owner),
            }
        }
        _ => Block::None,
    }
}

/// The aggregate, foreign type or trait (`dyn T`) that `ty` is, or
/// [`NONE`]: a reference, a tuple and the like have no definition.
fn head(types: &Types, ty: TyId) -> u32 {
    match types.kind(ty) {
        TyKind::Adt { def, .. } | TyKind::Foreign { def } => def,
        TyKind::Dynamic { shape, .. } => types.dyn_shape(shape).principal,
        _ => NONE,
    }
}

/// The type a crate's alias stands for.
fn aliased(k: &Crate, def: u32) -> Option<(u32, NodeId)> {
    let d = k.defs[def as usize];
    if d.file == NONE || k.imported.contains(def) {
        return None;
    }
    let ast = &k.files[d.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return None;
    };
    match ast.item(id).kind {
        ItemKind::TypeAlias { ty: Some(ty), .. } => Some((d.file, ty)),
        _ => None,
    }
}

/// Pushes the aggregates, traits and foreign types `def`'s interface
/// names, expanding the aliases it names (each once).
fn reach(
    k: &Crate,
    resolve: Resolve<'_>,
    def: u32,
    out: &mut Vec<u32>,
    aliases: &mut FxMap<u32, ()>,
) {
    let d = k.defs[def as usize];
    if d.file == NONE || d.kind == DefKind::Variant {
        return;
    }
    let ast = &k.files[d.file as usize].ast;
    let configured = &k.files[d.file as usize].configured;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return;
    };
    let item = ast.item(id);
    let mut roots: Vec<NodeId> = Vec::new();
    let list = |list, roots: &mut Vec<NodeId>| {
        roots.extend(ast.list(list).iter().map(|&raw| NodeId::from_index(raw)))
    };
    list(item.generics, &mut roots);
    list(item.where_clause, &mut roots);
    // The fields of a list whose types are part of the interface.
    let fields = |fields, all: bool, roots: &mut Vec<NodeId>| {
        for &raw in ast.list(fields) {
            if let Some(node) = walk::active(ast, configured, NodeId::from_index(raw))
                && let Kind::FieldDef(field) = ast.node(node).kind
                && (all || ast.field(field).vis.get() == Some(None))
            {
                roots.push(ast.field(field).ty);
            }
        }
    };
    match item.kind {
        ItemKind::Function(sig) => {
            list(sig.params, &mut roots);
            roots.extend(sig.result);
        }
        ItemKind::Struct { fields: list, .. } | ItemKind::Union { fields: list } => {
            fields(list, false, &mut roots)
        }
        ItemKind::Enum { variants } => {
            for &raw in ast.list(variants) {
                if let Some(node) = walk::active(ast, configured, NodeId::from_index(raw))
                    && let Kind::Variant(variant) = ast.node(node).kind
                {
                    fields(ast.variant(variant).fields, true, &mut roots);
                }
            }
        }
        ItemKind::Trait { bounds, .. } => list(bounds, &mut roots),
        ItemKind::Impl { trait_path, ty, .. } => {
            roots.extend(trait_path);
            roots.push(ty);
        }
        ItemKind::TypeAlias { bounds, ty } => {
            list(bounds, &mut roots);
            roots.extend(ty);
        }
        ItemKind::Const { ty, .. } | ItemKind::Static { ty, .. } => roots.push(ty),
        _ => return,
    }
    reach_types(k, resolve, d.file, roots, out, aliases);
}

/// [`reach`] over type syntax: the definitions its paths name.
fn reach_types(
    k: &Crate,
    resolve: Resolve<'_>,
    file: u32,
    roots: Vec<NodeId>,
    out: &mut Vec<u32>,
    aliases: &mut FxMap<u32, ()>,
) {
    let mut stack: Vec<(u32, NodeId)> = roots.into_iter().rev().map(|node| (file, node)).collect();
    let mut kids = Vec::new();
    while let Some((file, node)) = stack.pop() {
        let ast = &k.files[file as usize].ast;
        if let Some(def) = resolve(file, node, Ns::Type) {
            let d = k.defs[def as usize];
            let local = d.file != NONE && !k.imported.contains(def);
            match d.kind {
                DefKind::Struct
                | DefKind::Enum
                | DefKind::Trait
                | DefKind::TraitAlias
                | DefKind::ForeignType
                    if local =>
                {
                    out.push(def)
                }
                DefKind::Alias if local && aliases.insert(def, ()).is_none() => {
                    stack.extend(aliased(k, def));
                }
                _ => {}
            }
        }
        kids.clear();
        walk::children(ast, node, &mut kids);
        stack.extend(kids.iter().rev().map(|&kid| (file, kid)));
    }
}

/// Whether `def` is an item `unreachable_pub` checks: a bare-`pub`
/// item outside traits and trait impls, not a variant, constructor or
/// macro.
fn pub_item(k: &Crate, interface: &Interface, def: u32) -> bool {
    let d = k.defs[def as usize];
    item_kind(k, def)
        && d.access == PUBLIC
        && !matches!(d.kind, DefKind::Variant | DefKind::Macro)
        && !matches!(
            interface.blocks.get(&def),
            Some(Block::Trait(_) | Block::TraitImpl(_) | Block::None)
        )
}

fn report_unreachable(linter: &mut Linter<'_>, interface: &Interface) -> LResult<()> {
    let k = linter.k;
    for def in k.own_defs() {
        if interface.level[def as usize] != 0 || !pub_item(k, interface, def) {
            continue;
        }
        let d = k.defs[def as usize];
        let ast = &k.files[d.file as usize].ast;
        let span = ast.node(NodeId::from_index(d.node)).span;
        if linter.is_foreign_item(Lint::UnreachablePub, d.file, span) {
            continue;
        }
        let levels = linter.levels(def)?;
        linter.report(
            &levels,
            Lint::UnreachablePub,
            LintError::new(d.file, span.lo, UNREACHABLE),
        )?;
    }
    let exported = super::globs::exported_imports(k);
    for (import, exported) in k.imports.iter().zip(exported) {
        if import.access != PUBLIC || import.scope == NONE || exported {
            continue;
        }
        let scope = k.scopes[import.scope as usize];
        let levels = linter.levels(k.modules[scope.module as usize].def)?;
        linter.report(
            &levels,
            Lint::UnreachablePub,
            LintError::new(import.file, import.offset, UNREACHABLE),
        )?;
    }
    Ok(())
}

fn report_missing(linter: &mut Linter<'_>, interface: &Interface) -> LResult<()> {
    let k = linter.k;
    if !linter.documented(k.root_def)? {
        let levels = linter.levels(k.root_def)?;
        linter.report(&levels, Lint::MissingDocs, LintError::new(0, 0, MISSING))?;
    }
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        // A unit or tuple variant's value definition shares its node.
        if interface.level[def as usize] != EXPORTED
            || !item_kind(k, def)
            || (d.kind == DefKind::Variant && d.ns == Ns::Value)
        {
            continue;
        }
        if matches!(
            interface.blocks.get(&def),
            Some(Block::TraitImpl(_) | Block::None)
        ) {
            continue;
        }
        let levels = linter.levels(def)?;
        if levels.suppressed(Lint::MissingDocs) {
            continue;
        }
        if let Some(&Block::Inherent(owner)) = interface.blocks.get(&def)
            && owner != NONE
            && linter.is_doc_hidden(owner)?
        {
            continue;
        }
        let ast = &k.files[d.file as usize].ast;
        let node = ast.node(NodeId::from_index(d.node));
        if !linter.documented(def)? {
            linter.report(
                &levels,
                Lint::MissingDocs,
                LintError::new(d.file, node.span.lo, MISSING),
            )?;
        }
        // The named fields: a struct's or union's `pub` ones, all of a
        // variant's.
        let (fields, all) = match node.kind {
            Kind::Item(id) => match ast.item(id).kind {
                ItemKind::Struct {
                    shape: Shape::Record,
                    fields,
                }
                | ItemKind::Union { fields } => (fields, false),
                _ => continue,
            },
            Kind::Variant(id) if ast.variant(id).shape == Shape::Record => {
                (ast.variant(id).fields, true)
            }
            _ => continue,
        };
        let configured = &k.files[d.file as usize].configured;
        for &raw in ast.list(fields) {
            let wrapper = NodeId::from_index(raw);
            let Some(field) = walk::active(ast, configured, wrapper) else {
                continue;
            };
            let Kind::FieldDef(id) = ast.node(field).kind else {
                continue;
            };
            if (all || ast.field(id).vis.get() == Some(None))
                && !linter.documented_at(d.file, wrapper)?
            {
                let at = ast.node(field).span.lo;
                let levels = linter.levels_at(levels, d.file, wrapper)?;
                linter.report(
                    &levels,
                    Lint::MissingDocs,
                    LintError::new(d.file, at, MISSING),
                )?;
            }
        }
    }
    Ok(())
}

/// Effective visibility (`Some(PUBLIC)` or `Some(module_id)`, or `None` if
/// not reachable from any module in the crate's module tree) of every local
/// definition, accounting for re-exports and nested module restrictions.
/// Note that `NONE == PUBLIC == u32::MAX`, so reachability is encoded with
/// `Option<u32>`.
fn effective_visibilities(k: &Crate) -> Vec<Option<u32>> {
    let mut eff = vec![None; k.defs.len()];
    let mut mod_eff = vec![None; k.modules.len()];
    let module_of: FxMap<u32, u32> = (0..k.modules.len() as u32)
        .map(|m| (k.modules[m as usize].def, m))
        .collect();
    let mut queue = Vec::new();
    for (m, module) in k.modules.iter().enumerate() {
        if module.parent == NONE {
            mod_eff[m] = Some(PUBLIC);
            eff[module.def as usize] = Some(PUBLIC);
            queue.push(m as u32);
        }
    }
    while let Some(m) = queue.pop() {
        let m_vis = mod_eff[m as usize];
        for b in k.bindings_of(k.modules[m as usize].scope) {
            if b.member || b.ambiguous {
                continue;
            }
            let d = k.defs[b.def as usize];
            if d.file == NONE || k.imported.contains(b.def) {
                continue;
            }
            let Some(vis) = intersect_vis(k, m_vis, Some(b.access)) else {
                continue;
            };
            let prev = eff[b.def as usize];
            let next = join_vis(k, prev, Some(vis));
            if next != prev {
                eff[b.def as usize] = next;
                if d.kind == DefKind::Module
                    && let Some(&sub) = module_of.get(&b.def)
                    && mod_eff[sub as usize] != next
                {
                    mod_eff[sub as usize] = next;
                    queue.push(sub);
                }
            }
        }
    }
    eff
}

/// Whether visibility `a` is at least as wide as `b`.
fn at_least_vis(k: &Crate, a: Option<u32>, b: Option<u32>) -> bool {
    let Some(b) = b else {
        return true;
    };
    let Some(a) = a else {
        return false;
    };
    a == PUBLIC || (b != PUBLIC && k.is_within(b, a))
}

/// Intersection of two visibilities (`None` if disjoint or unreachable).
fn intersect_vis(k: &Crate, a: Option<u32>, b: Option<u32>) -> Option<u32> {
    let (a, b) = (a?, b?);
    if a == PUBLIC {
        Some(b)
    } else if b == PUBLIC || k.is_within(a, b) {
        Some(a)
    } else if k.is_within(b, a) {
        Some(b)
    } else {
        None
    }
}

/// Widest visibility covering both `a` and `b`.
fn join_vis(k: &Crate, a: Option<u32>, b: Option<u32>) -> Option<u32> {
    match (a, b) {
        (None, other) | (other, None) => other,
        (Some(PUBLIC), _) | (_, Some(PUBLIC)) => Some(PUBLIC),
        (Some(a), Some(b)) => Some(k.enclosing_both(a, b)),
    }
}

/// Effective visibility of an inherent impl's `Self` type: the head nominal
/// uses its effective visibility (so inherent impls on unexported `pub` types
/// inside private modules stay capped by the module), intersected with the
/// declared visibility of every local constituent inside the self type (so
/// private type arguments narrow the impl's visibility while sealed `pub`
/// types inside private modules remain public as in RFC 2145).
fn self_ty_visibility(k: &Crate, types: &Types, eff: &[Option<u32>], root: TyId) -> Option<u32> {
    let mut vis = Some(PUBLIC);
    let head_def = head(types, root);
    if head_def != NONE {
        let d = k.defs[head_def as usize];
        if d.file != NONE && !k.imported.contains(head_def) {
            vis = intersect_vis(k, vis, eff[head_def as usize]);
        }
    }
    let mut stack = Vec::new();
    types.parts(root, &mut stack);
    let mut seen: FxMap<TyId, ()> = FxMap::default();
    while let Some(ty) = stack.pop() {
        if seen.insert(ty, ()).is_some() {
            continue;
        }
        let mut visit_def = |def: u32| {
            if def == NONE {
                return;
            }
            let d = k.defs[def as usize];
            if d.file != NONE && !k.imported.contains(def) {
                vis = intersect_vis(k, vis, Some(d.access));
            }
        };
        match types.kind(ty) {
            TyKind::Adt { def, .. } | TyKind::Foreign { def } => visit_def(def),
            TyKind::Dynamic { shape, .. } => {
                let shape = types.dyn_shape(shape);
                visit_def(shape.principal);
                for &auto in shape.autos {
                    visit_def(auto);
                }
            }
            TyKind::Projection { owner, .. } => visit_def(owner),
            _ => {}
        }
        types.parts(ty, &mut stack);
    }
    vis
}

/// Reports `private_bounds` on module-visible items, inherent impl headers,
/// trait members and inherent impl members whose generic/where/supertrait
/// bounds mention a local trait or type whose declared visibility is strictly
/// narrower than the item's effective visibility (RFC 2145).
fn report_private_bounds(linter: &mut Linter<'_>, typed: Declared<'_>) -> LResult<()> {
    let k = linter.k;
    let eff = effective_visibilities(k);
    // Map `(file, node) -> trait_def` for trait scopes and cache inherent impl
    // receiver effective visibilities per impl scope.
    let mut trait_at: FxMap<u64, u32> = FxMap::default();
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        if d.file != NONE && !k.imported.contains(def) && d.kind == DefKind::Trait {
            trait_at.entry(node_key(d.file, d.node)).or_insert(def);
        }
    }
    let mut impl_vis_cache: FxMap<u32, Option<u32>> = FxMap::default();
    let mut inherent_vis = |scope: u32, self_def: Option<u32>| -> Option<u32> {
        *impl_vis_cache.entry(scope).or_insert_with(|| {
            let self_def = self_def?;
            let b = k.defs[self_def as usize];
            let ast = &k.files[b.file as usize].ast;
            let Kind::Item(id) = ast.node(NodeId::from_index(b.node)).kind else {
                return None;
            };
            let ItemKind::Impl {
                trait_path: None, ..
            } = ast.item(id).kind
            else {
                return None;
            };
            let self_ty = (typed.self_ty)(self_def)?;
            self_ty_visibility(k, typed.types, &eff, self_ty)
        })
    };
    let mut bound_roots = Vec::new();
    let mut kids = Vec::new();
    let mut stack = Vec::new();
    let mut seen_aliases = FxMap::default();
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        if d.file == NONE
            || d.scope == NONE
            || k.imported.contains(def)
            || !matches!(
                d.kind,
                DefKind::Function
                    | DefKind::Struct
                    | DefKind::Enum
                    | DefKind::Trait
                    | DefKind::TraitAlias
                    | DefKind::Alias
                    | DefKind::SelfType
            )
        {
            continue;
        }
        let item_vis = if d.kind == DefKind::SelfType {
            (k.scopes[d.scope as usize].kind == ScopeKind::Impl)
                .then(|| inherent_vis(d.scope, Some(def)))
                .flatten()
        } else {
            match k.scopes[d.scope as usize].kind {
                ScopeKind::Module => eff[def as usize],
                ScopeKind::Trait => linter.block_self(d.scope).and_then(|self_def| {
                    let b = k.defs[self_def as usize];
                    let owner = *trait_at.get(&node_key(b.file, b.node))?;
                    eff[owner as usize]
                }),
                ScopeKind::Impl => {
                    let self_def = linter.block_self(d.scope);
                    intersect_vis(k, inherent_vis(d.scope, self_def), Some(d.access))
                }
                _ => None,
            }
        };
        let Some(item_vis) = item_vis else {
            continue;
        };
        let levels = linter.levels(def)?;
        if levels.suppressed(Lint::PrivateBounds) {
            continue;
        }
        let ast = &k.files[d.file as usize].ast;
        let configured = &k.files[d.file as usize].configured;
        let item_node = NodeId::from_index(d.node);
        let item_span = ast.node(item_node).span;
        if linter.is_foreign_item(Lint::PrivateBounds, d.file, item_span) {
            continue;
        }
        let Kind::Item(id) = ast.node(item_node).kind else {
            continue;
        };
        let item = ast.item(id);
        bound_roots.clear();
        for &raw in ast.list(item.generics) {
            if let Some(node) = walk::active(ast, configured, NodeId::from_index(raw))
                && let Kind::Generic(g) = ast.node(node).kind
            {
                let bounds = ast.generic(g).bounds;
                bound_roots.extend(ast.list(bounds).iter().map(|&r| NodeId::from_index(r)));
            }
        }
        bound_roots.extend(
            ast.list(item.where_clause)
                .iter()
                .map(|&r| NodeId::from_index(r)),
        );
        match item.kind {
            ItemKind::Trait { bounds, .. } | ItemKind::TypeAlias { bounds, .. } => {
                bound_roots.extend(ast.list(bounds).iter().map(|&r| NodeId::from_index(r)));
            }
            _ => {}
        }
        if bound_roots.is_empty() {
            continue;
        }
        seen_aliases.clear();
        stack.clear();
        stack.extend(bound_roots.iter().rev().map(|&n| (d.file, n, n)));
        while let Some((file, node, site)) = stack.pop() {
            let ast = &k.files[file as usize].ast;
            if let Some(tdef) = (typed.resolve)(file, node, Ns::Type) {
                let td = k.defs[tdef as usize];
                if td.file != NONE && !k.imported.contains(tdef) {
                    match td.kind {
                        DefKind::Trait
                        | DefKind::TraitAlias
                        | DefKind::Struct
                        | DefKind::Enum
                        | DefKind::ForeignType
                            if !at_least_vis(k, Some(td.access), Some(item_vis)) =>
                        {
                            let sort = match td.kind {
                                DefKind::Trait | DefKind::TraitAlias => "trait",
                                _ => "type",
                            };
                            let at = k.files[d.file as usize].ast.node(site).span.lo;
                            let message = format!(
                                "{sort} `{}` is more private than the item `{}`",
                                k.name(td.name),
                                k.name(d.name)
                            );
                            linter.report(
                                &levels,
                                Lint::PrivateBounds,
                                LintError::new(d.file, at, message),
                            )?;
                        }
                        DefKind::Alias if seen_aliases.insert(tdef, ()).is_none() => {
                            if let Some((afile, aty)) = aliased(k, tdef) {
                                stack.push((afile, aty, site));
                            }
                        }
                        _ => {}
                    }
                }
            }
            kids.clear();
            walk::children(ast, node, &mut kids);
            stack.extend(kids.iter().rev().map(|&kid| {
                let next_site = if file == d.file { kid } else { site };
                (file, kid, next_site)
            }));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::Linter;
    use crate::configuration::Config;
    use crate::expand::{ExpandProvider, expand_crate};
    use crate::names::{DefKind, RootSource};
    use std::path::PathBuf;

    struct Single;
    impl crate::names::SourceProvider for Single {
        fn exists(&mut self, _: &std::path::Path) -> bool {
            false
        }
        fn load(&mut self, _: &std::path::Path) -> Result<crate::names::Provided, String> {
            Err("missing".into())
        }
    }
    impl ExpandProvider for Single {
        fn env(&mut self, _: &str) -> Option<Result<String, ()>> {
            None
        }
        fn read_raw(&mut self, _: &std::path::Path) -> Result<Vec<u8>, String> {
            Err("missing".into())
        }
        fn start(
            &mut self,
            _: &std::path::Path,
            _: &str,
            _: std::time::Duration,
        ) -> Result<
            Box<dyn crate::expand::procedural::host::MacroHost>,
            crate::expand::procedural::host::Failure,
        > {
            Err(crate::expand::procedural::host::Failure::Identity)
        }
    }

    #[test]
    fn is_doc_hidden_caches_owner_result() {
        let src =
            "#[doc(hidden)] pub struct H; pub struct V; impl H { pub fn a() {} pub fn b() {} }";
        let root = RootSource {
            text: src.to_owned(),
            path: PathBuf::from("lib.rs"),
            identity: Some(PathBuf::from("lib.rs")),
        };
        let expanded = expand_crate(
            root,
            "lib.rs".into(),
            &mut Single,
            &Config::course(&[]),
            None,
            Default::default(),
            &[],
        )
        .expect("expands");
        let k = &expanded.krate;
        let mut linter = Linter::new(&expanded);
        let h = k
            .own_defs()
            .find(|&d| {
                k.defs[d as usize].kind == DefKind::Struct && k.name(k.defs[d as usize].name) == "H"
            })
            .expect("struct H");
        let v = k
            .own_defs()
            .find(|&d| {
                k.defs[d as usize].kind == DefKind::Struct && k.name(k.defs[d as usize].name) == "V"
            })
            .expect("struct V");
        assert!(linter.doc_hidden.is_empty());
        assert!(linter.is_doc_hidden(h).expect("query H"));
        assert!(!linter.is_doc_hidden(v).expect("query V"));
        assert_eq!(linter.doc_hidden.get(&h), Some(&true));
        assert_eq!(linter.doc_hidden.get(&v), Some(&false));
        assert!(linter.is_doc_hidden(h).expect("cached H"));
    }
}
