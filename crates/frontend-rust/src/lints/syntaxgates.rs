//! The unstable syntax rustc's `rustc_ast_passes::feature_gate` refuses
//! and no other rule here does: const traits and their bounds, `async`
//! trait bounds, `final` trait functions, `X..` patterns in slices and
//! the `Fn` family's arguments without their parentheses (PA45 audit).
//!
//! The reference gates none of them, and the course's `no_core` fixtures
//! write const traits without the request. So only the hosted
//! toolchain's crates that are not the library's (`staged_api`) are read:
//! an application beside a source `core`, or a client of its artifact.
//! Each is one pass over its syntax.

use super::{LResult, LintError, Linter};
use crate::names::{Crate, NONE, Ns, Target, walk};
use crate::syntax::{Ast, BOUND_PLAIN, ItemKind, Kind, ModifierKind, NodeId, PatFlavor};

const CONST_TRAITS: (&str, &str) = ("const_trait_impl", "const trait impls are experimental");
const ASYNC_BOUNDS: (&str, &str) = ("async_trait_bounds", "`async` trait bounds are unstable");
const FINAL_FNS: (&str, &str) = (
    "final_associated_functions",
    "`final` on trait functions is experimental",
);
const SLICE_RANGES: (&str, &str) = (
    "half_open_range_patterns_in_slices",
    "`X..` patterns in slices are experimental",
);
const ANGLE_ARGS: (&str, &str) = (
    "unboxed_closures",
    "angle-bracket call trait bounds require unboxed_closures",
);
/// The language items whose arguments have the sugar.
const SUGARED: [&str; 6] = [
    "fn",
    "fn_mut",
    "fn_once",
    "async_fn",
    "async_fn_mut",
    "async_fn_once",
];

/// The crates that may need checking: a whole graph's guests, or the
/// hosted client itself.
fn checked(k: &Crate) -> std::ops::Range<u32> {
    match k.guests.len() as u32 {
        0 => 0..u32::from(k.hosted),
        guests => 1..guests + 1,
    }
}

/// The first gated syntax of an ordinary hosted crate whose feature is
/// neither requested nor allowed where it is spelled.
pub fn check(linter: &Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let state = &linter.expanded.state;
    for krate in checked(k) {
        let files = files_of(k, krate);
        if linter.requests(files.start, "staged_api") {
            continue;
        }
        for file in files {
            let source = &k.files[file as usize];
            for id in 0..source.ast.nodes().len() as u32 {
                let id = NodeId::from_index(id);
                let Some((at, (feature, message))) = gated(&source.ast, &source.text, id) else {
                    continue;
                };
                if !walk::is_disabled(&source.configured, id)
                    && !linter.requests(file, feature)
                    && !state.allows_internal(file, at, feature)
                {
                    return Err(LintError::new(file, at, message));
                }
            }
        }
    }
    angle_args(linter)
}

/// A callable trait of an ordinary hosted crate's path with angle
/// arguments.
fn angle_args(linter: &Linter<'_>) -> LResult<()> {
    let k = linter.k;
    let (feature, message) = ANGLE_ARGS;
    if !checked(k).any(|g| !linter.requests(files_of(k, g).start, feature)) {
        return Ok(());
    }
    let role = |name| k.imported.source_role(crate::metadata::LANG_ROLE, name);
    let sugared = SUGARED.map(|name| {
        let own = linter.roles.lang_item(name);
        own.or_else(|| role(name)).unwrap_or(NONE)
    });
    for r in &k.refs {
        let named = matches!(r.target, Target::Def(def) if def != NONE && sugared.contains(&def));
        if !named || r.ns != Ns::Type || !checked(k).contains(&k.crate_of_file(r.file)) {
            continue;
        }
        let ast = &k.files[r.file as usize].ast;
        let path = ast.node(NodeId::from_index(r.node));
        let last = match path.kind {
            Kind::Path { segments, .. } => ast.list(segments).last().copied(),
            _ => Some(r.node),
        };
        let angle = last.is_some_and(|at| {
            let kind = ast.node(NodeId::from_index(at)).kind;
            matches!(kind, Kind::Applied { paren: false, .. })
        });
        let at = path.span.lo;
        if angle
            && !value_member(ast, &k.files[r.file as usize].text, r.node)
            && !linter.requests(r.file, feature)
            && !linter.expanded.state.allows_internal(r.file, at, feature)
        {
            return Err(LintError::new(r.file, at, message));
        }
    }
    Ok(())
}

/// Whether `trait_path` is the trait of a qualified path to a function
/// (`<T as Fn<(u32,)>>::call`): rustc resolves that in the body and
/// lowers no trait reference, so no gate applies (`mir_calls_to_shims`
/// requests only `fn_traits`); `<T as FnOnce<A>>::Output` is a type.
fn value_member(ast: &Ast, src: &str, trait_path: u32) -> bool {
    (0..ast.nodes().len() as u32).any(|id| {
        matches!(ast.node(NodeId::from_index(id)).kind,
            Kind::Qualified { trait_path: Some(p), rest, .. }
                if p.index() == trait_path
                    && !src[ast.node(rest).span.range()].starts_with("Output"))
    })
}

/// The units of guest crate `krate`.
fn files_of(k: &Crate, krate: u32) -> std::ops::Range<u32> {
    let end = k
        .guests
        .get(krate as usize)
        .map_or(k.files.len() as u32, |next| next.first_file);
    let first = (krate as usize).checked_sub(1);
    first.map_or(0, |guest| k.guests[guest].first_file)..end
}

/// The gate node `id` itself needs, with where its syntax is.
fn gated(ast: &Ast, src: &str, id: NodeId) -> Option<(u32, (&'static str, &'static str))> {
    let node = ast.node(id);
    let lo = node.span.lo;
    match node.kind {
        Kind::Item(item) => match ast.item(item).kind {
            ItemKind::Trait { is_const: true, .. } | ItemKind::Impl { is_const: true, .. } => {
                Some((lo, CONST_TRAITS))
            }
            ItemKind::Function(_) => ast
                .item_modifier(item)
                .filter(|modifier| modifier.kind == ModifierKind::Final)
                .map(|_| (lo, FINAL_FNS)),
            _ => None,
        },
        Kind::Bound {
            constness, value, ..
        } => {
            // The tree keeps no `async`, the modifier before the path.
            let before = &src[lo as usize..ast.node(value).span.lo as usize];
            if constness != BOUND_PLAIN {
                Some((lo, CONST_TRAITS))
            } else if before.trim_end().ends_with("async") {
                Some((lo, ASYNC_BOUNDS))
            } else {
                None
            }
        }
        Kind::Pattern {
            flavor: PatFlavor::Slice,
            children,
            ..
        } => ast.list(children).iter().find_map(|&raw| {
            let child = NodeId::from_index(raw);
            let pat = match ast.node(child).kind {
                Kind::Binding { sub: Some(sub), .. } => sub,
                _ => child,
            };
            matches!(
                ast.node(pat).kind,
                Kind::PatternRange {
                    start: Some(_),
                    end: None,
                    ..
                }
            )
            .then(|| (ast.node(pat).span.lo, SLICE_RANGES))
        }),
        _ => None,
    }
}
