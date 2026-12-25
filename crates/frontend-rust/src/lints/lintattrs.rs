//! Lint attribute forms and forbidden weakenings, as the reference
//! checks them during expansion.
//!
//! Collection checks the lint attributes (`allow`, `expect`, `warn`,
//! `deny`, `forbid`) of every attributed node it reaches, in source
//! order with the `#[deprecated]` contracts, before the unit's
//! invocations expand ([`collection_error`]). Each attribute checks in
//! order, every error at its `#`:
//!
//! - under `--cap-lints`, no `unsafe(..)` wrapper;
//! - a delimited list (a word or `= value` is "lint attribute requires a
//!   parenthesized lint list"; any delimiter is a list);
//! - each element in turn: one starting with the word `reason` (raw or
//!   not) needs `= ` and one token, then a string literal, then a valid
//!   unsuffixed one, then being last; otherwise, under `--cap-lints`, an
//!   identifier path `name` or `tool::name` of a registered tool, and
//!   without it an `expect`'s lint the reference may produce.
//!
//! After name resolution, the lint chain's attributes are applied in
//! collection order; the first weakening of a lint an attribute forbade
//! is the error ([`forbidden`]), before the expansion lints rustc buffers
//! (`duplicate_macro_attributes`) are reported.

use super::{
    Element, LINT_TOOLS, Level, Levels, LintError, LintPath, apply_to, elements, is_reason_name,
    lint_path,
};
use crate::attr::{AttrInput, AttrItem, AttrKind, Safety};
use crate::configuration::{AttrEffect, Captured};
use crate::lexer::{Punct, Token, TokenKind};
use crate::names::{Crate, NONE};
use crate::syntax::generated::OpaqueRoot;
use crate::syntax::{Ast, Fragment, Kind, NodeId};
use crate::tree::{Forest, NodeKind};

pub(super) const LIST_REQUIRED: &str = "lint attribute requires a parenthesized lint list";
const ONE_STRING: &str = "lint reason requires one string literal";
const REQUIRES_STRING: &str = "attribute requires a string literal";
const INVALID_STRING: &str = "invalid attribute string literal";
const REASON_LAST: &str = "lint reason must be the last argument";
const CAPPED_UNSAFE: &str = "capped lint attributes cannot use unsafe wrappers";
const CAPPED_PATH: &str = "capped lint attribute requires an identifier path";
const CAPPED_ARGUMENTS: &str = "capped lint attribute has malformed path arguments";
const CAPPED_TOOL_LINT: &str = "capped tool lint requires an identifier";
pub(super) const CAPPED_TOOL: &str = "unregistered tool in capped lint attribute";

/// Whether attributed node `node` may hold a lint attribute: a level word
/// or a substituted fragment (a `meta` one may be the attribute) among
/// its attribute tokens.
pub fn mentions(ast: &Ast, src: &str, node: NodeId) -> bool {
    let Kind::Attributed { first, end, .. } = ast.node(node).kind else {
        return false;
    };
    let forest = ast.attr_forest();
    ast.attr_captures()[first as usize..end as usize]
        .iter()
        .any(|capture| {
            if capture.first < capture.after
                && matches!(
                    forest.node(capture.first).kind,
                    NodeKind::Token(
                        TokenKind::OuterLineDoc
                            | TokenKind::InnerLineDoc
                            | TokenKind::OuterBlockDoc
                            | TokenKind::InnerBlockDoc
                    )
                )
            {
                return false;
            }
            (capture.first..capture.after).any(|at| {
                let node = forest.node(at);
                match node.kind {
                    NodeKind::Token(TokenKind::Ident) => matches!(
                        &src[node.span.range()],
                        "allow" | "expect" | "warn" | "deny" | "forbid"
                    ),
                    NodeKind::Token(TokenKind::Opaque) => true,
                    _ => false,
                }
            })
        })
}

/// The first collection-time error of the lint attributes `effects` of
/// an attributed node of unit `file` (the module comment's rules): the
/// attribute's offset and the message.
pub fn collection_error(
    state: &crate::expand::State,
    (ast, src): (&Ast, &str),
    file: u32,
    effects: &[AttrEffect],
) -> Option<(u32, &'static str)> {
    let forest = ast.attr_forest();
    let allowance = |_, _: &str| true;
    let mut ext = state.cfg_ext(file, 0, &allowance);
    if let Some(captured) = &mut ext.captured {
        captured.unit = Some(ast);
    }
    let cap = state.config.cap_lints;
    // (rustc's command line takes every lint: [`super::expect`].)
    let hosted = state.config.session.is_some();
    for effect in effects {
        let AttrKind::Normal(item) = effect.attr.kind else {
            continue;
        };
        let mut segments = item.path.segments(forest, src);
        let (Some(name), None) = (segments.next(), segments.next()) else {
            continue;
        };
        let Some(level) = Level::from_attr(name) else {
            continue;
        };
        let checked = (forest, src, ext.captured.as_ref());
        if let Some(message) = attr_error(checked, &item, level, (cap, hosted)) {
            return Some((effect.attr.span.lo, message));
        }
    }
    None
}

/// The error of one lint attribute `item` at `level`.
fn attr_error(
    (forest, src, captured): (&Forest, &str, Option<&Captured<'_>>),
    item: &AttrItem,
    level: Level,
    (cap, hosted): (bool, bool),
) -> Option<&'static str> {
    if cap && item.safety == Safety::Unsafe {
        return Some(CAPPED_UNSAFE);
    }
    let AttrInput::Group(group) = item.input else {
        return Some(LIST_REQUIRED);
    };
    for element in elements(forest, group) {
        if is_reason_name(forest, src, element) {
            match reason_error(forest, src, element, captured) {
                Some(message) => return Some(message),
                None => continue,
            }
        }
        if cap {
            if let Some(message) = capped_path_error(forest, src, element, captured) {
                return Some(message);
            }
        } else if level == Level::Expect && !hosted && !expectable(forest, src, element) {
            return Some(super::expect::UNSUPPORTED);
        }
    }
    None
}

/// Whether an `expect` element names a lint or group the reference may
/// find ([`super::expect`]).
fn expectable(forest: &Forest, src: &str, element: Element) -> bool {
    matches!(lint_path(forest, src, element),
        Some(LintPath::Name(name)) if super::expect::EXPECTABLE.binary_search(&name).is_ok())
}

/// The error of a lint list element under `--cap-lints`: an identifier,
/// or a registered tool's `tool::name`.
fn capped_path_error(
    forest: &Forest,
    src: &str,
    element: Element,
    captured: Option<&Captured<'_>>,
) -> Option<&'static str> {
    let ident =
        |id: u32| id < element.end && crate::tree::ident_name(src, forest.node(id)).is_some();
    if element.end > element.start
        && forest.node(element.start).kind == NodeKind::Token(TokenKind::Opaque)
    {
        let fragment = captured.and_then(|c| opaque(c, forest.node(element.start).span.lo));
        return match (fragment, element.end == element.start + 1) {
            (Some((Fragment::Path | Fragment::Meta, _)), true) => None,
            _ => Some(CAPPED_PATH),
        };
    }
    if !ident(element.start) {
        return Some(CAPPED_PATH);
    }
    let next = element.start + 1;
    if next == element.end {
        return None;
    }
    if !forest.node(next).is_punct(Punct::PathSep) || next + 1 == element.end {
        return Some(CAPPED_ARGUMENTS);
    }
    if !ident(next + 1) {
        return Some(CAPPED_TOOL_LINT);
    }
    if next + 2 != element.end {
        return Some(CAPPED_ARGUMENTS);
    }
    let tool = crate::tree::ident_name(src, forest.node(element.start)).map(|(name, _)| name);
    match tool {
        Some(tool) if LINT_TOOLS.contains(&tool) => None,
        _ => Some(CAPPED_TOOL),
    }
}

/// The substituted fragment whose opaque token starts at `lo`: its kind
/// and the root node of its syntax in `captured.fragments`, if any.
fn opaque(captured: &Captured<'_>, lo: u32) -> Option<(Fragment, Option<NodeId>)> {
    let at = captured.refs.partition_point(|r| r.lo < lo);
    let found = captured.refs.get(at).filter(|r| r.lo == lo)?;
    let root = match found.root {
        OpaqueRoot::Nodes { last, .. } => Some(NodeId::from_index(last)),
        _ => None,
    };
    Some((found.fragment, root))
}

/// The reference's error for a lint attribute's `reason` element: `=`
/// and exactly one token, a string literal (a substituted literal or
/// expression one too), an unsuffixed one that decodes, then the last
/// element. Without `captured`, a substituted value passes.
pub(super) fn reason_error(
    forest: &Forest,
    src: &str,
    element: Element,
    captured: Option<&Captured<'_>>,
) -> Option<&'static str> {
    let value = element.start + 2;
    let one = element.end == value + 1
        && forest.node(element.start + 1).is_punct(Punct::Eq)
        && forest.node(value).group().is_none();
    if !one {
        return Some(ONE_STRING);
    }
    let node = forest.node(value);
    let error = match node.kind {
        NodeKind::Token(kind @ (TokenKind::Str | TokenKind::RawStr)) => {
            let text = &src[node.span.range()];
            let token = Token {
                span: node.span,
                kind,
            };
            let valid = text.ends_with(['"', '#'])
                && crate::literal::decode(src, token, &mut Vec::new()).is_ok();
            (!valid).then_some(INVALID_STRING)
        }
        NodeKind::Token(TokenKind::Opaque) => match captured {
            Some(captured) => captured_reason(captured, src, node.span.lo),
            None => None,
        },
        _ => Some(REQUIRES_STRING),
    };
    error.or_else(|| (!element.last).then_some(REASON_LAST))
}

/// [`reason_error`] of a substituted `literal` or `expr` fragment value.
fn captured_reason(captured: &Captured<'_>, src: &str, lo: u32) -> Option<&'static str> {
    let Some((Fragment::Literal | Fragment::Expr, Some(root))) = opaque(captured, lo) else {
        return Some(REQUIRES_STRING);
    };
    let root = captured.fragments.node(root);
    match root.kind {
        Kind::DeferredLiteral(kind @ (TokenKind::Str | TokenKind::RawStr)) => {
            let token = Token {
                span: root.span,
                kind,
            };
            let text = &src[root.span.range()];
            let valid = text.ends_with(['"', '#'])
                && crate::literal::decode(src, token, &mut Vec::new()).is_ok();
            (!valid).then_some(INVALID_STRING)
        }
        Kind::Literal(lit) => match captured.fragments.literal_value(src, lit) {
            crate::literal::Literal::Str(_) => None,
            _ => Some(REQUIRES_STRING),
        },
        _ => Some(REQUIRES_STRING),
    }
}

/// Each weakening of a forbidden lint along the lint chain of the
/// resolved crate, as `(link, error)`, the first of each link in
/// collection order. Malformed forms are left to the item and body
/// checks.
pub fn forbidden(k: &Crate, state: &crate::expand::State) -> Vec<(u32, LintError)> {
    let mut errors = Vec::new();
    if state.config.cap_lints {
        return errors;
    }
    let chain = state.lint_chain();
    // Each link's nearest link with lint levels of its own, and those
    // levels.
    let mut nearest: Vec<u32> = Vec::with_capacity(chain.len());
    let mut levels: Vec<Levels> = Vec::new();
    for (at, link) in chain.iter().enumerate() {
        let parent = match link.parent {
            NONE => NONE,
            parent => nearest[parent as usize],
        };
        let source = &k.files[link.file as usize];
        let (ast, src) = (&source.ast, source.text.as_str());
        let effects = match mentions(ast, src, link.node) {
            true => state.effective_attrs(ast, src, link.file, link.node).ok(),
            false => None,
        };
        let Some(effects) = effects.filter(|effects| !effects.is_empty()) else {
            nearest.push(parent);
            continue;
        };
        let mut current = match parent {
            NONE => Levels::for_edition(k.edition_of(link.file)),
            parent => levels[parent as usize],
        };
        let forest = ast.attr_forest();
        for effect in effects.iter() {
            if let Err(error) = apply_to(&mut current, forest, src, link.file, effect, None, false)
            {
                errors.push((at as u32, error));
                break;
            }
        }
        levels.push(current);
        nearest.push(levels.len() as u32 - 1);
    }
    errors
}
