//! The crate root items rustc injects (`rustc_builtin_macros::
//! standard_library_imports`): a `no_std` root's core prelude and
//! `macro_use` crate, a std-linking root's std prelude, appended as text
//! so the root's offsets stay.

use crate::configuration::Config;
use crate::names::walk;
use crate::syntax::Kind;

/// How an injected `extern crate` of a root of `edition` is named: from
/// edition 2018 on rustc's name is hygienic, so the root may have an item
/// of that name (`pub mod core;`) and paths find the crate in the extern
/// prelude.
fn renaming(edition: crate::edition::Edition) -> &'static str {
    match edition {
        crate::edition::Edition::E2015 => "",
        _ => " as _",
    }
}

/// The items rustc injects into a `no_std` crate root (its prelude path
/// starts at the extern prelude): its edition's prelude.
pub(super) fn no_std_injection(edition: crate::edition::Edition, prelude: bool) -> String {
    let year = edition.year();
    let prelude = if prelude {
        format!("\n#[prelude_import]\nuse ::core::prelude::rust_{year}::*;")
    } else {
        String::new()
    };
    let name = renaming(edition);
    format!("{prelude}\n#[macro_use]\nextern crate core{name};\n")
}

/// Whether offset `at` of crate root text `text` starts the
/// `#[prelude_import]` of an injection ([`no_std_injection`],
/// [`std_injection`], which later expansions' text may follow): rustc's
/// injected import may use the attribute.
pub fn injected_prelude(text: &str, at: usize) -> bool {
    use crate::edition::Edition as E;
    let Some(rest) = at.checked_sub(1).and_then(|start| text.get(start..)) else {
        return false;
    };
    [E::E2015, E::E2018, E::E2021, E::E2024]
        .into_iter()
        .any(|edition| {
            [
                no_std_injection(edition, true),
                std_injection(edition, true),
            ]
            .iter()
            .any(|injection| rest.starts_with(injection.as_str()))
        })
}

/// rustc's injection into a crate root that links std: std's prelude
/// and `#[macro_use] extern crate std` (a whole-graph crate after std).
pub(super) fn std_injection(edition: crate::edition::Edition, prelude: bool) -> String {
    let year = edition.year();
    let prelude = if prelude {
        format!("\n#[prelude_import]\nuse ::std::prelude::rust_{year}::*;")
    } else {
        String::new()
    };
    let name = renaming(edition);
    format!("{prelude}\n#[macro_use]\nextern crate std{name};\n")
}

/// Whether crate root `ast` declares its own `#[prelude_import]` (std's
/// `use prelude::rust_2024::*`). rustc injects core's prelude import
/// first, and a later prelude glob import replaces it, so the root's own
/// is the crate's prelude.
pub(super) fn declares_prelude_import(
    ast: &crate::syntax::Ast,
    text: &str,
    config: &Config,
) -> bool {
    if !text.contains("prelude_import") {
        return false;
    }
    let mut list = ast.root();
    while let Kind::Attributed { owned, .. } = ast.node(list).kind {
        list = owned;
    }
    let mut items = Vec::new();
    walk::children(ast, list, &mut items);
    items.into_iter().any(|item| {
        matches!(ast.node(item).kind, Kind::Attributed { .. })
            && walk::effective_attrs(ast, text, config, item)
                .is_ok_and(|attrs| walk::has_word_attr(ast, text, &attrs, "prelude_import"))
    })
}

/// [`declares_prelude_import`] of a root that is not parsed yet: only one
/// that has the word is parsed for it.
pub(super) fn imports_prelude(text: &str, config: &Config) -> bool {
    text.contains("prelude_import")
        && crate::syntax::parse_crate_in(text, config.edition)
            .is_ok_and(|ast| declares_prelude_import(&ast, text, config))
}

/// And its `compiler_builtins`, unless the crate is that crate.
pub(super) const NO_STD_BUILTINS: &str = "extern crate compiler_builtins as _;\n";
