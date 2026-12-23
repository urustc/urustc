//! `non_camel_case_types` (PA41, PA46), after rustc_lint's
//! `NonCamelCaseTypes`: a type, trait, variant, associated type or type
//! parameter whose name is not upper camel case. rustc's command line
//! warns of each, as rustc does; the course modes report on request.
//!
//! A `#[repr(C)]` type keeps its foreign name, and a trait impl's
//! associated type has its trait's. A definition's levels are its own,
//! but an inherent associated type's are its impl's.

use super::{LResult, Lint, LintError, Linter};
use crate::attr::AttrKind;
use crate::names::{DefKind, NONE, Ns, ScopeKind, walk};
use crate::syntax::{GenericKind, ItemKind, Kind, NodeId};

/// Reports the crate's names in definition order.
pub fn check(linter: &mut Linter<'_>) -> LResult<()> {
    if linter.silent() {
        return Ok(());
    }
    let k = linter.k;
    for def in k.own_defs() {
        let d = k.defs[def as usize];
        if d.ns != Ns::Type || d.file == NONE || d.node == NONE || camel_case(k.name(d.name)) {
            continue;
        }
        let block = match d.scope {
            NONE => ScopeKind::Module,
            scope => k.scopes[scope as usize].kind,
        };
        let sort = match d.kind {
            DefKind::Struct | DefKind::Enum => "type",
            DefKind::Alias if matches!(block, ScopeKind::Impl | ScopeKind::Trait) => {
                "associated type"
            }
            DefKind::Alias => "type",
            DefKind::Trait => "trait",
            DefKind::TraitAlias => "trait alias",
            DefKind::Variant => "variant",
            DefKind::Generic => "type parameter",
            _ => continue,
        };
        if let Some((owner, at)) = subject(linter, def, block)? {
            let levels = linter.levels(owner)?;
            let name = k.name(d.name);
            let message = format!("{sort} `{name}` should have an upper camel case name");
            let error = LintError::new(d.file, at, message);
            linter.report(&levels, Lint::NonCamelCaseTypes, error)?;
        }
    }
    Ok(())
}

/// Whose levels the ill-named `def` of a `block` is reported at, and
/// where it is named, unless rustc leaves its name alone.
fn subject(linter: &Linter<'_>, def: u32, block: ScopeKind) -> LResult<Option<(u32, u32)>> {
    let k = linter.k;
    let d = k.defs[def as usize];
    let source = &k.files[d.file as usize];
    let ast = &source.ast;
    let id = match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => id,
        Kind::Variant(id) => return Ok(Some((def, ast.variant(id).name.lo))),
        Kind::Generic(id) => {
            let param = ast.generic(id);
            if param.kind != GenericKind::Type {
                return Ok(None);
            }
            // A derive's impl repeats its type's parameters.
            let derived = match linter.block_self(d.scope) {
                Some(block) => {
                    let forest = ast.attr_forest();
                    (linter.item_attrs(block)?.iter()).any(|effect| match effect.attr.kind {
                        AttrKind::Normal(item) => {
                            item.path
                                .is_word(forest, &source.text, "automatically_derived")
                        }
                        AttrKind::Doc(_) => false,
                    })
                }
                None => false,
            };
            return Ok((!derived).then_some((def, param.name.lo)));
        }
        _ => return Ok(None),
    };
    let item = ast.item(id);
    let Some(name) = item.name.get() else {
        return Ok(None);
    };
    if block == ScopeKind::Impl {
        let Some(owner) = linter.block_self(d.scope) else {
            return Ok(None);
        };
        let at = k.defs[owner as usize];
        let head = k.files[at.file as usize]
            .ast
            .node(NodeId::from_index(at.node));
        let inherent = match head.kind {
            Kind::Item(id) => matches!(
                k.files[at.file as usize].ast.item(id).kind,
                ItemKind::Impl {
                    trait_path: None,
                    ..
                }
            ),
            _ => false,
        };
        return Ok(inherent.then_some((owner, name.lo)));
    }
    let foreign = walk::lists_word(ast, &source.text, &linter.item_attrs(def)?, "repr", "C");
    Ok((!foreign).then_some((def, name.lo)))
}

/// Whether `name` is upper camel case: past the underscores around it, no
/// lowercase start, no `__`, and an underscore only between characters
/// without case (`X86_64`).
fn camel_case(name: &str) -> bool {
    let name = name.trim_matches('_');
    let Some(first) = name.chars().next() else {
        return true;
    };
    if name.is_ascii() {
        let bytes = name.as_bytes();
        let lettered = |at: usize| bytes[at] == b'_' || bytes[at].is_ascii_alphabetic();
        return !first.is_ascii_lowercase()
            && !(1..bytes.len() - 1)
                .any(|at| bytes[at] == b'_' && (lettered(at - 1) || lettered(at + 1)));
    }
    let mut last = '\0';
    let spaced = name.chars().any(|c| {
        let before = std::mem::replace(&mut last, c);
        match (before, c) {
            ('_', '_') => true,
            ('_', c) | (c, '_') if cased(c) => true,
            _ => c.is_uppercase() && titled(c),
        }
    });
    !(titled(first) || spaced)
}

/// Whether `c` has both cases in a word. (Title case, which the library
/// has not stabilized, is upper case but for Georgian, which has none,
/// and a few digraphs.)
fn cased(c: char) -> bool {
    !georgian(c) && !c.to_uppercase().eq(c.to_lowercase())
}

/// Whether `c` starting a word is another character.
fn titled(c: char) -> bool {
    !georgian(c) && !c.to_uppercase().eq([c])
}

fn georgian(c: char) -> bool {
    matches!(c, '\u{10d0}'..='\u{10ff}')
}
