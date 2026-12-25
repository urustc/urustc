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

/// Reports both lints over the declared crate.
pub fn check_interface(linter: &mut Linter<'_>, typed: Declared<'_>) -> LResult<()> {
    let k = linter.k;
    let (mut unreachable, mut docs) = (false, false);
    for def in std::iter::once(k.root_def).chain(k.own_defs().filter(|&def| item_kind(k, def))) {
        let levels = linter.levels(def)?;
        unreachable |= !levels.suppressed(Lint::UnreachablePub);
        docs |= !levels.suppressed(Lint::MissingDocs);
        linter.asks_dead_code |= !levels.suppressed(Lint::DeadCode);
    }
    if !unreachable && !docs {
        return Ok(());
    }
    let interface = Interface::compute(linter, typed);
    if unreachable {
        report_unreachable(linter, &interface)?;
    }
    if docs {
        report_missing(linter, &interface)?;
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
        if let Some(&Block::Inherent(owner)) = interface.blocks.get(&def)
            && owner != NONE
            && linter.is_doc_hidden(owner)?
        {
            continue;
        }
        let levels = linter.levels(def)?;
        if levels.suppressed(Lint::MissingDocs) {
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
