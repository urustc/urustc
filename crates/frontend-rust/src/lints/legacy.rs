//! `#[rustc_legacy_const_generics(I, ...)]` (PA29): a free function whose
//! const generic parameters another crate's direct calls write as call
//! operands, the parameters in order at the listed positions of the
//! original argument list. The crate's own calls are unaffected (rustc
//! rewrites only calls of other crates' functions); its metadata carries
//! the positions ([`crate::names::legacy`] rewrites a client's calls).

use super::{LResult, LintError, Linter};
use crate::attr::AttrInput;
use crate::lexer::TokenKind;
use crate::names::{NONE, ScopeKind};
use crate::syntax::{GenericKind, ItemKind, Kind, NodeId};
use crate::tree::{Forest, NodeKind};

const FEATURE: &str = "rustc_legacy_const_generics requires its rustc_attrs request";
const LIST: &str = "rustc_legacy_const_generics requires an index list";
const LITERAL: &str = "legacy index requires an unsuffixed integer literal";
const TARGET: &str = "legacy marker requires a free function";
const COUNT: &str = "legacy index count must equal the const generic parameter count";
const RANGE: &str = "legacy const index exceeds the original call argument count";

/// Checks the attribute at `at` of `file` on definition `def` and records
/// its positions (the reference's checks, in order).
pub(super) fn attribute(
    linter: &mut Linter<'_>,
    (file, at): (u32, u32),
    def: u32,
    input: AttrInput,
    (forest, src): (&Forest, &str),
) -> LResult<()> {
    let error = |message: &'static str| Err(LintError::new(file, at, message));
    if !linter.requests(file, "rustc_attrs") {
        return Err(LintError::new(0, 0, FEATURE));
    }
    let AttrInput::Group(group) = input else {
        return error(LIST);
    };
    let positions = positions(forest, src, group).map_err(|m| LintError::new(file, at, m))?;
    let k = linter.k;
    let Some(d) = (def != NONE).then(|| k.defs[def as usize]) else {
        return error(TARGET);
    };
    let ast = &k.files[d.file as usize].ast;
    let item = match ast.node(NodeId::from_index(d.node)).kind {
        Kind::Item(id) => Some(ast.item(id)),
        _ => None,
    };
    let free = d.scope == NONE
        || !matches!(
            k.scopes[d.scope as usize].kind,
            ScopeKind::Impl | ScopeKind::Trait | ScopeKind::AssocItem
        );
    let Some((item, sig)) = item.and_then(|item| match item.kind {
        ItemKind::Function(sig) if free => Some((item, sig)),
        _ => None,
    }) else {
        return error(TARGET);
    };
    let consts = (ast.list(item.generics).iter())
        .filter(|&&raw| match ast.node(NodeId::from_index(raw)).kind {
            Kind::Generic(id) => ast.generic(id).kind == GenericKind::Const,
            _ => false,
        })
        .count();
    if positions.len() != consts {
        return error(COUNT);
    }
    let original = ast.list(sig.params).len() + positions.len();
    if positions.iter().any(|&p| p as usize >= original) {
        return error(RANGE);
    }
    linter.legacy.insert(def, positions);
    Ok(())
}

/// The positions listed by the marker's group `group`: unsuffixed integer
/// literals separated by commas, at least one.
pub(crate) fn positions(forest: &Forest, src: &str, group: u32) -> Result<Vec<u32>, &'static str> {
    let mut positions = Vec::new();
    let range = forest.children(group);
    let mut id = range.start;
    while id < range.end {
        let node = forest.node(id);
        let text = &src[node.span.range()];
        match node.kind {
            NodeKind::Token(TokenKind::Integer) if text.bytes().all(|b| b.is_ascii_digit()) => {
                positions.push(text.parse::<u32>().unwrap_or(u32::MAX));
            }
            _ => return Err(LITERAL),
        }
        id = node.after;
        if id < range.end {
            let comma = forest.node(id);
            if !matches!(comma.kind, NodeKind::Token(_)) || &src[comma.span.range()] != "," {
                return Err(LITERAL);
            }
            id = comma.after;
        }
    }
    match positions.is_empty() {
        true => Err(LIST),
        false => Ok(positions),
    }
}
