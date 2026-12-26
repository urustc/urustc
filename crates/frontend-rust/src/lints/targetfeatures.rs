//! The `#[target_feature]` contracts.
//!
//! The item contracts ([`super::attrs`]) collect each `#[target_feature]`
//! attribute and each function's first `#[inline]` when it is
//! `#[inline(always)]`; this pass follows them, before typing, in their
//! order (the reference's: b13–b18 report an `#[inline]` contract of a
//! later item first). Per attribute: a non-function owner, then a
//! malformed input, then each requested name that is unknown, forbidden
//! ([`features::INVALID`]) or behind a language gate the crate does not
//! request ([`features::GATE`]), at its `enable` element; after a
//! function's attributes, an `#[inline(always)]` (rustc's
//! `check_result`). A safe trait method or trait impl method with target
//! features is reported once the pass is done (probes b01, b05: later
//! owner and inline errors come first). A statement or expression owner
//! is [`super::attrs`]'s, as its lint scope is evaluated.

use std::collections::hash_map::Entry;

use super::{LResult, LintError, Linter};
use crate::attr::AttrInput;
pub use crate::isa::features::Table;
use crate::isa::features::{self, Stability};
use crate::names::{DefKind, FxMap, NONE};

use crate::syntax::{ItemKind, Kind, NodeId, Safety};

/// A `#[target_feature]` attribute of an item: its unit, owner
/// definition (or [`NONE`] for the crate root), offset and input, and
/// whether the owner is a function.
#[derive(Clone, Copy, Debug)]
pub struct Pending {
    pub file: u32,
    pub def: u32,
    pub at: u32,
    pub input: AttrInput,
    pub function: bool,
    /// Written `#[unsafe(target_feature(..))]`.
    pub unsafe_wrapper: bool,
}

/// Checks the collected `#[target_feature]` attributes.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    if linter.target_attrs.is_empty() {
        return Ok(());
    }
    let pending = std::mem::take(&mut linter.target_attrs);
    let k = linter.k;
    let table = Table::of(linter.expanded.state.config.platform);
    // Each crate's own gate requests (a whole-graph guest's).
    let mut requested_of: FxMap<u32, Vec<String>> = FxMap::default();
    let mut safe_trait = None;
    for (i, p) in pending.iter().enumerate() {
        let source = &k.files[p.file as usize];
        let (forest, src) = (source.ast.attr_forest(), source.text.as_str());
        let error = |at: u32, message: &'static str| LintError::new(p.file, at, message);
        if !p.function {
            return Err(error(p.at, features::OWNER));
        }
        if p.unsafe_wrapper {
            return Err(error(p.at, features::FORM));
        }
        let captured = |node: &_| linter.expanded.state.captured_str(p.file, src, node);
        let requests = features::requests(forest, src, p.input, &captured)
            .map_err(|e| error(e.at.unwrap_or(p.at), e.message))?;
        for request in &requests {
            for name in request.value.split(',') {
                let Some(at) = table.index(name) else {
                    return Err(error(request.at, features::INVALID));
                };
                match table.stability(at) {
                    Stability::Stable => {}
                    Stability::Forbidden => return Err(error(request.at, features::INVALID)),
                    Stability::Unstable(gate) => {
                        let scope = k.defs[p.def as usize].scope;
                        let root = k.crate_root(k.scopes[scope as usize].module);
                        let requested = match requested_of.entry(root) {
                            Entry::Occupied(known) => known.into_mut(),
                            Entry::Vacant(new) => {
                                new.insert(crate::sysroot::stability::requested_in(linter, root)?)
                            }
                        };
                        if !requested.iter().any(|r| r == gate) {
                            return Err(error(request.at, features::GATE));
                        }
                    }
                }
            }
            if request.trailing {
                return Err(error(p.at, features::COMMA));
            }
        }
        if table.restrict_calls() && safe_trait.is_none() && safe_trait_member(linter, p.def) {
            safe_trait = Some((p.file, p.at));
        }
        let last = pending.get(i + 1).is_none_or(|next| next.def != p.def);
        if last && let Some(&(file, at)) = linter.inline_always.get(&p.def) {
            return Err(LintError::new(file, at, features::INLINE_ALWAYS));
        }
    }
    match safe_trait {
        Some((file, at)) => Err(LintError::new(file, at, features::SAFE_TRAIT)),
        None => Ok(()),
    }
}

/// Whether function `def` is a trait's or a trait impl's member declared
/// without `unsafe` (rustc's `check_target_feature_trait_unsafe`).
fn safe_trait_member(linter: &Linter<'_>, def: u32) -> bool {
    let k = linter.k;
    let d = k.defs[def as usize];
    if d.kind != DefKind::Function || d.scope == NONE {
        return false;
    }
    let Some(block) = linter.block_self(d.scope) else {
        return false;
    };
    let b = k.defs[block as usize];
    let ast = &k.files[b.file as usize].ast;
    let of_trait = match ast.node(NodeId::from_index(b.node)).kind {
        Kind::Item(id) => match ast.item(id).kind {
            ItemKind::Trait { .. } => true,
            ItemKind::Impl { trait_path, .. } => trait_path.is_some(),
            _ => false,
        },
        _ => false,
    };
    let ast = &k.files[d.file as usize].ast;
    of_trait
        && matches!(ast.node(NodeId::from_index(d.node)).kind,
            Kind::Item(id) if matches!(ast.item(id).kind,
                ItemKind::Function(sig) if sig.safety != Safety::Unsafe))
}
