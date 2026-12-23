//! Edition migration lints (PA34). `rust_2021_incompatible_or_patterns`:
//! a pre-2021 macro matcher's `$NAME:pat`, which takes no top-level `|`,
//! that a `|` may follow (expansion records each site, rustc's
//! `check_matcher_core`). rustc buffers it on the crate node, so the
//! crate root's levels decide it, whatever the attributes of the macro
//! or its module say; the reference reports it after the declaration
//! checks (PA34 probes `orp/p3`, `p4`, `q4`–`q7`). An imported macro's
//! matchers are not linted.

use super::{LResult, Lint, LintError, Linter};
use crate::expand::editions::Source;
use crate::names::{DefKind, FxMap, NONE};
use crate::syntax::{ItemKind, Kind, NodeId};
use crate::types::foreign::UnsafeLint;

const OR_PATTERNS: &str = "use pat_param for a single alternative in a pre-2021 macro matcher";
const ELLIPSIS: &str = "`...` range patterns are deprecated, use `..=`";
const ANONYMOUS: &str = "anonymous trait parameters are deprecated, use an explicit `_:` pattern";

/// Reports `ellipsis_inclusive_range_patterns` at an `a...b` pattern of
/// a pre-2021 crate as typing reaches it (PA41: the reference reports it
/// between the type errors of the body, at the operator), at the levels
/// of its body node (arm, statement and block attributes among them).
/// From edition 2021 configuration rejects the pattern instead
/// ([`crate::syntax::config`]).
pub fn ellipsis_range(
    linter: &mut Linter<'_>,
    bodies: &mut super::unsafeops::Bodies,
    site: &UnsafeLint,
) -> LResult<()> {
    let levels = super::unsafeops::site_levels(linter, bodies, site)?;
    linter.report(
        &levels,
        Lint::EllipsisInclusiveRangePatterns,
        LintError::new(site.file, site.offset, ELLIPSIS),
    )
}

/// Reports the overflowing literal typing found at `site`, `message`
/// saying what its type is not wide enough for (PA46).
pub fn overflowing_literal(
    linter: &mut Linter<'_>,
    bodies: &mut super::unsafeops::Bodies,
    site: &UnsafeLint,
    message: &'static str,
) -> LResult<()> {
    let levels = super::unsafeops::site_levels(linter, bodies, site)?;
    linter.report(
        &levels,
        Lint::OverflowingLiterals,
        LintError::new(site.file, site.offset, message),
    )
}

/// Reports each recorded `rust_2021_incompatible_or_patterns` site in
/// compile order, at its crate root's levels.
pub fn check_or_patterns(linter: &mut Linter<'_>) -> LResult<()> {
    let expanded = linter.expanded;
    let k = linter.k;
    for &(file, at) in &expanded.state.or_patterns {
        let root = k.modules[k.root_of_crate(k.crate_of_file(file)) as usize].def;
        let levels = linter.levels(root)?;
        linter.report(
            &levels,
            Lint::Rust2021IncompatibleOrPatterns,
            LintError::new(file, at, OR_PATTERNS),
        )?;
    }
    Ok(())
}

/// The edition-migration checks of the declarations (PA41), after the
/// other declaration checks and before typing, as the reference reports
/// them (probes `student.tests/pa41/legacy`), by [`Phase`]: the trait
/// objects written without `dyn` in the trait headers, the impl headers
/// and the traits' associated types, then definitions in order, each
/// function's anonymous trait parameters (last first) before the objects
/// of its signature, then the generics of the type aliases and
/// aggregates, the aggregates' fields and the bodies. Before edition
/// 2021 such an object is `bare_trait_objects`; from 2021 it is an
/// error.
pub fn check_legacy_syntax(linter: &mut Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let anonymous = k.files.iter().any(|file| file.ast.has_anonymous_params());
    if !anonymous && k.bare_objects.is_empty() {
        return Ok(());
    }
    let (bares, parents) = bare_objects(k);
    let signatures = bares.partition_point(|bare| bare.key.0 < Phase::Signature);
    for bare in &bares[..signatures] {
        bare_object(linter, bare, &parents)?;
    }
    let mut next = bares[signatures..].iter().peekable();
    for def in k.own_defs() {
        if anonymous {
            anonymous_params(linter, def)?;
        }
        while let Some(bare) = next.peek()
            && bare.key.0 == Phase::Signature
            && bare.key.1 == def
        {
            bare_object(linter, bare, &parents)?;
            next.next();
        }
    }
    for bare in next {
        bare_object(linter, bare, &parents)?;
    }
    Ok(())
}

const BARE: &str = "trait objects without an explicit `dyn` are deprecated";
const BARE_2021: &str = "trait object types require `dyn` in this edition";

/// Where a bare trait object is, in the order the reference reports them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Phase {
    /// A trait's header: generics, supertraits and where clause.
    Trait,
    /// An impl's header, wherever the impl is (in bodies too), in source
    /// order.
    Impl,
    /// A trait's associated type.
    Associated,
    /// Any other definition's signature.
    Signature,
    /// A type alias's or aggregate's generics and where clause.
    Predicates,
    /// A struct's, enum's or union's fields: each variant's in order, a
    /// variant's fields last first.
    Aggregate,
    /// A function's body or a constant's or static's value, in the order
    /// resolution reached them.
    Body,
}

/// A bare trait object: its order, the definition and the node (or
/// [`NONE`]) from which the levels of its own node are taken, and its
/// node.
#[derive(Clone, Copy)]
struct Bare {
    key: (Phase, u32, u32, u32, u32),
    def: u32,
    root: u32,
    file: u32,
    node: u32,
}

type Parents = FxMap<u32, FxMap<u32, u32>>;

/// Reports the bare trait object `bare`, at the levels of its node.
fn bare_object(linter: &mut Linter<'_>, bare: &Bare, parents: &Parents) -> LResult<()> {
    let k = linter.k;
    let node = NodeId::from_index(bare.node);
    let at = k.files[bare.file as usize].ast.node(node).span.lo;
    // The edition of the tokens' origin decides (rustc's span edition:
    // a 2018 crate's macro writes a bare object a 2024 crate expands,
    // PA41's hosted `shape_reader`), and another crate's macro's object
    // is not linted (rustc's lints in external macros).
    let state = &linter.expanded.state;
    if state.edition_at(k, bare.file, at).at_least_2021() {
        return Err(LintError::new(bare.file, at, BARE_2021));
    }
    match state.edition_source(bare.file, at) {
        Source::Unit(unit)
            if state.imported_unit(unit).is_none()
                && k.crate_of_file(unit) == k.crate_of_file(bare.file) => {}
        _ => return Ok(()),
    }
    let levels = match parents.get(&bare.file) {
        Some(parent) if bare.root != NONE => {
            let root = NodeId::from_index(bare.root);
            super::patterns::node_levels(linter, bare.def, bare.file, (root, parent), node)?
        }
        _ => linter.levels(bare.def)?,
    };
    linter.report(
        &levels,
        Lint::BareTraitObjects,
        LintError::new(bare.file, at, BARE),
    )
}

/// The recorded bare trait objects in report order, and the parents of
/// the nodes of their files.
fn bare_objects(k: &crate::names::Crate) -> (Vec<Bare>, Parents) {
    let mut seen: FxMap<(u32, u32), ()> = FxMap::default();
    let mut parents: Parents = FxMap::default();
    let mut items: FxMap<u32, FxMap<u32, u32>> = FxMap::default();
    let mut bares = Vec::new();
    for &(file, node) in &k.bare_objects {
        if seen.insert((file, node), ()).is_some() {
            continue;
        }
        let ast = &k.files[file as usize].ast;
        let parent = parents
            .entry(file)
            .or_insert_with(|| super::patterns::parents(ast, ast.root()));
        rewrap_params(ast, parent, node);
        let defs = items.entry(file).or_insert_with(|| item_defs(k, file));
        bares.push(place(k, (file, node), parent, defs));
    }
    bares.sort_by_key(|bare| bare.key);
    (bares, parents)
}

/// Relinks the attribute wrapper of each parameter around `node`, which
/// [`crate::syntax::Ast::settle_params`] unwrapped from its list (the
/// wrapper directly follows the parameter), so that its lint attributes
/// apply.
fn rewrap_params(ast: &crate::syntax::Ast, parent: &mut FxMap<u32, u32>, node: u32) {
    let nodes = ast.nodes().len() as u32;
    let mut at = node;
    while let Some(&up) = parent.get(&at) {
        let wrapper = at + 1;
        if matches!(
            ast.node(NodeId::from_index(at)).kind,
            Kind::Parameter { .. }
        ) && up != wrapper
            && wrapper < nodes
            && matches!(ast.node(NodeId::from_index(wrapper)).kind,
                Kind::Attributed { owned, .. } if owned.index() == at)
        {
            parent.insert(wrapper, up);
            parent.insert(at, wrapper);
        }
        at = up;
    }
}

/// The definition of each item node of `file`.
fn item_defs(k: &crate::names::Crate, file: u32) -> FxMap<u32, u32> {
    let ast = &k.files[file as usize].ast;
    let mut defs: FxMap<u32, u32> = FxMap::default();
    for (def, d) in k
        .own_defs()
        .map(|def| (def as usize, &k.defs[def as usize]))
    {
        if d.file == file
            && d.node != NONE
            && matches!(ast.node(NodeId::from_index(d.node)).kind, Kind::Item(_))
        {
            defs.entry(d.node).or_insert(def as u32);
        }
    }
    defs
}

/// The order and levels of the bare trait object at `node`: by its
/// innermost impl or non-module item definition, and the part of that
/// item it is in (`child`, the item's child around it).
fn place(
    k: &crate::names::Crate,
    (file, node): (u32, u32),
    parent: &FxMap<u32, u32>,
    defs: &FxMap<u32, u32>,
) -> Bare {
    let ast = &k.files[file as usize].ast;
    let at = ast.node(NodeId::from_index(node)).span.lo;
    let (mut variant, mut field, mut child) = (0, 0, node);
    while let Some(&item) = parent.get(&child) {
        let lo = ast.node(NodeId::from_index(item)).span.lo;
        match ast.node(NodeId::from_index(item)).kind {
            Kind::Variant(_) => variant = lo + 1,
            Kind::FieldDef(_) => field = u32::MAX - lo,
            Kind::Item(id) => {
                let it = ast.item(id);
                let generic = [it.generics, it.where_clause]
                    .iter()
                    .any(|&list| ast.list(list).contains(&child));
                if let ItemKind::Impl { trait_path, ty, .. } = it.kind {
                    // The self type, then the generics and where clause,
                    // then the trait.
                    let slot = match child {
                        _ if child == ty.index() => 0,
                        _ if trait_path.is_some_and(|path| path.index() == child) => 2,
                        _ => 1,
                    };
                    let (def, root) = enclosing(k, (file, item), parent, defs);
                    let key = (Phase::Impl, file, lo, slot, at);
                    return Bare {
                        key,
                        def,
                        root,
                        file,
                        node,
                    };
                }
                if let Some(&def) = defs.get(&item)
                    && k.defs[def as usize].kind != DefKind::Module
                {
                    let (key, root) = match it.kind {
                        ItemKind::Struct { .. }
                        | ItemKind::Enum { .. }
                        | ItemKind::Union { .. }
                            if !generic =>
                        {
                            ((Phase::Aggregate, def, variant, field, at), item)
                        }
                        ItemKind::Trait { .. } => ((Phase::Trait, def, 0, 0, at), item),
                        // Its generics and where clause, then its bounds.
                        ItemKind::TypeAlias { .. } if trait_member(k, def) => {
                            ((Phase::Associated, def, !generic as u32, 0, at), item)
                        }
                        ItemKind::TypeAlias { .. }
                        | ItemKind::Struct { .. }
                        | ItemKind::Enum { .. }
                        | ItemKind::Union { .. }
                            if generic =>
                        {
                            ((Phase::Predicates, def, 0, 0, at), item)
                        }
                        _ => match owner_body(k, def) {
                            Some(body) if below(parent, node, body.index()) => {
                                ((Phase::Body, def, 0, 0, 0), body.index())
                            }
                            // The inputs and output, then the generics and
                            // where clause.
                            _ => ((Phase::Signature, def, generic as u32, 0, at), item),
                        },
                    };
                    return Bare {
                        key,
                        def,
                        root,
                        file,
                        node,
                    };
                }
            }
            _ => {}
        }
        child = item;
    }
    let key = (Phase::Signature, NONE, 0, 0, at);
    Bare {
        key,
        def: k.root_def,
        root: NONE,
        file,
        node,
    }
}

/// The innermost definition around the impl at `item` and its item node,
/// or the module of the file and the file's root.
fn enclosing(
    k: &crate::names::Crate,
    (file, item): (u32, u32),
    parent: &FxMap<u32, u32>,
    defs: &FxMap<u32, u32>,
) -> (u32, u32) {
    let mut up = parent.get(&item).copied();
    while let Some(node) = up {
        if let Some(&def) = defs.get(&node) {
            return (def, node);
        }
        up = parent.get(&node).copied();
    }
    let module = k.modules.iter().find(|m| m.file == file);
    let root = k.files[file as usize].ast.root().index();
    (module.map_or(k.root_def, |m| m.def), root)
}

/// Whether `node` is `ancestor` or below it.
fn below(parent: &FxMap<u32, u32>, node: u32, ancestor: u32) -> bool {
    let mut at = Some(node);
    while let Some(node) = at {
        if node == ancestor {
            return true;
        }
        at = parent.get(&node).copied();
    }
    false
}

/// Whether definition `def` is a member of a trait.
fn trait_member(k: &crate::names::Crate, def: u32) -> bool {
    let scope = k.defs[def as usize].scope;
    scope != NONE && k.scopes[scope as usize].kind == crate::names::ScopeKind::Trait
}

/// The body node of item definition `def`: a function's block, or a
/// constant's or static's value.
fn owner_body(k: &crate::names::Crate, def: u32) -> Option<NodeId> {
    if def == NONE {
        return None;
    }
    let d = k.defs[def as usize];
    let ast = &k.files[d.file as usize].ast;
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return None;
    };
    match ast.item(id).kind {
        ItemKind::Function(sig) => sig.body,
        ItemKind::Const { value, .. } | ItemKind::Static { value, .. } => value,
        _ => None,
    }
}

/// Reports `anonymous_parameters` at each of function `def`'s edition
/// 2015 anonymous trait parameters, last first, at the parameter's
/// levels: the function's, then the parameter's own attributes (PA41
/// audit: `fn f(#[expect(anonymous_parameters)] u8)`).
fn anonymous_params(linter: &mut Linter<'_>, def: u32) -> LResult<()> {
    let k = linter.k;
    let d = k.defs[def as usize];
    if d.kind != DefKind::Function || d.file == NONE {
        return Ok(());
    }
    let ast = &k.files[d.file as usize].ast;
    if !ast.has_anonymous_params() {
        return Ok(());
    }
    let Kind::Item(id) = ast.node(NodeId::from_index(d.node)).kind else {
        return Ok(());
    };
    let ItemKind::Function(sig) = ast.item(id).kind else {
        return Ok(());
    };
    let anonymous: Vec<(NodeId, Option<NodeId>)> = (ast.list(sig.params).iter().rev())
        .map(|&raw| param_wrapper(ast, NodeId::from_index(raw)))
        .filter(|&(param, _)| ast.is_anonymous_param(param))
        .collect();
    if anonymous.is_empty() {
        return Ok(());
    }
    let function = linter.levels(def)?;
    for (param, wrapper) in anonymous {
        let mut levels = function;
        if let Some(wrapper) = wrapper {
            let source = &k.files[d.file as usize];
            let effects = (linter.expanded.state)
                .effective_attrs(&source.ast, &source.text, d.file, wrapper)
                .map_err(|error| LintError::new(d.file, error.offset, error.message))?;
            let mut touched = Vec::new();
            for effect in effects.iter() {
                linter.apply(&mut levels, d.file, effect, &mut touched)?;
            }
            linter.settle_expectations(&touched, &levels);
        }
        let at = ast.node(param).span.lo;
        let error = LintError::new(d.file, at, ANONYMOUS);
        linter.report(&levels, Lint::AnonymousParameters, error)?;
    }
    Ok(())
}

/// A parameter list entry's parameter and attribute wrapper: the entry's
/// own wrapper, or the one [`crate::syntax::Ast::settle_params`]
/// unwrapped, which directly follows the parameter.
fn param_wrapper(ast: &crate::syntax::Ast, entry: NodeId) -> (NodeId, Option<NodeId>) {
    if let Kind::Attributed { owned, .. } = ast.node(entry).kind {
        return (owned, Some(entry));
    }
    let wrapper = NodeId::from_index(entry.index() + 1);
    let wrapped = (wrapper.index() as usize) < ast.nodes().len()
        && matches!(ast.node(wrapper).kind, Kind::Attributed { owned, .. } if owned == entry);
    (entry, wrapped.then_some(wrapper))
}
