//! The unnamed trait re-exports a library publishes (`pub use m::Tr as
//! _;`, PA29): bindings without a name ([`super::BINDING_UNNAMED`]).

use crate::names::{Crate, DefKind, NONE, PUBLIC};

/// The crate's public underscore imports of source traits (`pub use
/// m::Tr as _;`, those its globs spread too) as `(scope, trait)`, in
/// ascending order: a client's glob of such a module puts the traits in
/// scope without a name (PA29).
pub(super) fn public(k: &Crate) -> Vec<(u32, u32)> {
    let mut unnamed: Vec<(u32, u32)> = k.underscore_imports[k.imported.unnamed..]
        .iter()
        .filter(|&&(_, def, access)| {
            let d = &k.defs[def as usize];
            access == PUBLIC
                && matches!(d.kind, DefKind::Trait | DefKind::TraitAlias)
                && (d.file != NONE || k.imported.contains(def))
        })
        .map(|&(scope, def, _)| (scope, def))
        .collect();
    unnamed.sort_unstable();
    unnamed.dedup();
    unnamed
}

/// The records of [`public`] in `scope`.
pub(super) fn of_scope(unnamed: &[(u32, u32)], scope: u32) -> impl Iterator<Item = &(u32, u32)> {
    let first = unnamed.partition_point(|u| u.0 < scope);
    unnamed[first..].iter().take_while(move |u| u.0 == scope)
}
