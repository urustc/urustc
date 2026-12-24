//! The `hidden_glob_reexports` lint, warn by default, after
//! rustc_resolve's `check_hidden_glob_reexports`.
//!
//! A module's item or single import that is not `pub` shadows the binding
//! a `pub` glob import gives the same name in one namespace, where that
//! glob binding is public (the glob's and its source binding's access)
//! and the glob is *exported*: some binding it still gives (one no item
//! or single import shadows) is public in a module a public path from a
//! crate root names, or a public import chain from such a binding passes
//! through it (rustc's effective visibilities: `pub use hidden::other;`
//! exports the glob in private `hidden` that provides `other`).
//!
//! The reference reports each shadowed name once, for the first exported
//! glob that gives it: first the shadowing single imports in import
//! order, then the shadowing items by glob import and the source's
//! binding order (probes: a name two globs give is reported for the
//! second when only it is exported; `mod y {} fn x() {}` under a glob of
//! `{ fn x, mod y }` reports `x` first; `use private::b; mod a {}`
//! reports `b` first). A finding is at the shadowing item's start or the
//! import leaf, with its levels (an import's lint chain); resolution
//! lints come before the declaration checks ([`crate::cli`]). A crate
//! without a shadowed public glob binding costs one pass over its public
//! glob imports' sources.

use super::{LResult, Lint, LintError, Linter};
use crate::names::imports::{ImportKind, State};
use crate::names::{Binding, Crate, FxMap, NONE, Ns, Origin, PUBLIC, binding_key};
use crate::syntax::NodeId;

/// Reports every hidden glob re-export.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    if linter.cap == super::Level::Allow {
        return Ok(());
    }
    let k = linter.k;
    let candidates = shadowed(k);
    if candidates.is_empty() {
        return Ok(());
    }
    let exported = exported_imports(k);
    let mut seen: FxMap<u64, ()> = FxMap::default();
    for (shadow, glob) in candidates {
        let key = binding_key(shadow.scope, shadow.ns, shadow.name);
        if !exported[glob as usize] || seen.insert(key, ()).is_some() {
            continue;
        }
        let (file, at) = position(k, &shadow);
        let levels = match shadow.origin {
            Origin::Import => linter.chain_levels(k.imports[shadow.import as usize].lint),
            _ => linter.levels(shadow.def)?,
        };
        let message = format!(
            "private item shadows public glob reexport in the {} namespace",
            shadow.ns.name()
        );
        linter.report(
            &levels,
            Lint::HiddenGlobReexports,
            LintError::new(file, at, message),
        )?;
    }
    Ok(())
}

/// The non-public bindings that shadow a public glob binding, each with
/// a glob import giving it, in the reference's report order: the single
/// imports in import order (each in type, value, macro order), then the
/// items, by glob import and then the source's binding order.
fn shadowed(k: &Crate) -> Vec<(Binding, u32)> {
    // The public resolved globs: import, importer scope and source.
    let globs: Vec<(u32, u32, u32)> = (k.imports.iter().enumerate())
        .filter(|(_, import)| {
            import.kind == ImportKind::Glob
                && import.state == State::Done
                && import.access == PUBLIC
                && import.site == NONE
        })
        .map(|(id, import)| {
            let source = k.import_sources.get(id).map_or(NONE, |s| s.0);
            (id as u32, import.scope, source)
        })
        .filter(|g| g.2 != NONE)
        .collect();
    if globs.is_empty() {
        return Vec::new();
    }
    let gives = |source: u32, ns: Ns, name| {
        k.binding(source, ns, name)
            .is_some_and(|b| b.access == PUBLIC && !k.defs[b.def as usize].kind.is_local())
    };
    let mut out = Vec::new();
    for (id, import) in k.imports.iter().enumerate() {
        if import.kind == ImportKind::Glob
            || import.state != State::Done
            || !globs.iter().any(|g| g.1 == import.scope)
        {
            continue;
        }
        for ns in [Ns::Type, Ns::Value, Ns::Macro] {
            let Some(&shadow) = k.binding(import.scope, ns, import.name) else {
                continue;
            };
            if shadow.origin != Origin::Import
                || shadow.import != id as u32
                || shadow.access == PUBLIC
            {
                continue;
            }
            for &(glob, _, source) in globs.iter().filter(|g| g.1 == import.scope) {
                if gives(source, ns, import.name) {
                    out.push((shadow, glob));
                }
            }
        }
    }
    for &(glob, scope, source) in &globs {
        for b in k.bindings_of(source) {
            if !gives(source, b.ns, b.name) {
                continue;
            }
            let Some(&shadow) = k.binding(scope, b.ns, b.name) else {
                continue;
            };
            if shadow.origin == Origin::Direct
                && shadow.access != PUBLIC
                && k.defs[shadow.def as usize].file != NONE
            {
                out.push((shadow, glob));
            }
        }
    }
    out
}

/// The imports one of whose bindings a public path from a crate root
/// names, directly or through a chain of public imports (each binding on
/// a chain followed once, whatever its import's mark). `unreachable_pub`
/// asks the same of each `pub use`.
pub(super) fn exported_imports(k: &Crate) -> Vec<bool> {
    let module_of: FxMap<u32, u32> = (0..k.modules.len() as u32)
        .map(|m| (k.modules[m as usize].def, m))
        .collect();
    let mut seen = vec![false; k.modules.len()];
    let mut exported = vec![false; k.imports.len()];
    // Each import binding is followed once: a glob already marked may
    // still lead other names to deeper, unmarked imports.
    let mut followed: FxMap<u64, ()> = FxMap::default();
    let mut queue: Vec<u32> = (0..=k.guests.len() as u32)
        .map(|krate| k.root_of_crate(krate))
        .collect();
    for &root in &queue {
        seen[root as usize] = true;
    }
    while let Some(module) = queue.pop() {
        for b in k.bindings_of(k.modules[module as usize].scope) {
            if b.access != PUBLIC || b.ambiguous || b.member {
                continue;
            }
            let mut link = b;
            while link.origin != Origin::Direct
                && let Some(slot) = exported.get_mut(link.import as usize)
                && (followed.insert(binding_key(link.scope, link.ns, link.name), ())).is_none()
            {
                *slot = true;
                let (scope, name) = k.import_sources[link.import as usize];
                let name = match link.origin {
                    Origin::Glob => link.name,
                    _ => name,
                };
                match (scope != NONE)
                    .then(|| k.binding(scope, link.ns, name))
                    .flatten()
                {
                    Some(&next) if next.access == PUBLIC && !next.ambiguous => link = next,
                    _ => break,
                }
            }
            if let Some(&m) = module_of.get(&b.def)
                && !std::mem::replace(&mut seen[m as usize], true)
            {
                queue.push(m);
            }
        }
    }
    exported
}

/// Where a shadowing binding is reported: an import's leaf, an item's
/// start.
fn position(k: &Crate, shadow: &Binding) -> (u32, u32) {
    if shadow.origin == Origin::Import {
        let import = &k.imports[shadow.import as usize];
        return (import.file, import.offset);
    }
    let d = k.defs[shadow.def as usize];
    let at = k.files[d.file as usize]
        .ast
        .node(NodeId::from_index(d.node))
        .span
        .lo;
    (d.file, at)
}
