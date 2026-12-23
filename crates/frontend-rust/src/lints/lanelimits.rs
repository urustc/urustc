//! `#[rustc_simd_monomorphize_lane_limit = "N"]` (PA42): the largest lane
//! count of a `repr(simd)` struct's instances (rustc's
//! `RustcSimdMonomorphizeLaneLimitParser`, the reference's messages;
//! probes `student.tests/pa42/lanelimits/`).
//!
//! Each attribute is checked where it is written, by unit and source
//! order, after the target feature pass and with the representation
//! conflicts ([`super::attrs`]: an item's conflict comes first): its
//! owner must be a struct item (not a union, enum, field, impl or
//! function), then the crate must request `rustc_attrs` (or the macro
//! that spells it allow it), then a second one on the owner is a
//! duplicate, then its input must be a name-value (not a word or list),
//! outside an `unsafe(..)` wrapper and one literal token, a string (raw
//! or captured as a `literal`/`expr` fragment), whose value is a
//! decimal `u64` as `str::parse` reads it (`+8` and `008` are limits; an
//! empty, signed, spaced, hexadecimal or overflowing value is not). The
//! typer reads the limit of a valid one ([`limit`]) and checks a
//! concrete struct's lanes against it as it checks their count.

use super::{LResult, LintError, Linter, docattrs};
use crate::attr::{AttrInput, AttrKind, Safety};
use crate::lexer::TokenKind;
use crate::syntax::{ItemKind, Kind};
use crate::tree::{Forest, NodeKind};

/// The attribute's name.
pub const NAME: &str = "rustc_simd_monomorphize_lane_limit";
const OWNER: &str = "SIMD lane limit requires an actual struct";
const GATE: &str = "SIMD lane limit requires rustc_attrs";
const DUPLICATE: &str = "duplicate SIMD lane limit attribute";
const NAME_VALUE: &str = "SIMD lane limit requires a name-value string";
const ORDINARY: &str = "SIMD lane limit requires an ordinary string value";
const STRING: &str = "SIMD lane limit requires a string literal";
const DECIMAL: &str = "SIMD lane limit must be a target-width non-negative decimal integer";
/// A concrete struct's lane count above its limit, at the struct item.
pub const EXCEEDED: &str = "SIMD lane count exceeds the actual struct monomorphization limit";

/// The first invalid lane limit attribute: its owner item's unit and
/// offset (the representation conflicts of an item at or after it come
/// later) and the error.
pub type Invalid = (u32, u32, LintError);

/// Checks every lane limit attribute; the first error, if any.
pub fn check(linter: &Linter<'_>) -> LResult<Option<Invalid>> {
    let k = linter.k;
    let state = &linter.expanded.state;
    let mut first = None;
    docattrs::for_indexed_layers(
        linter,
        docattrs::LayerKind::LaneLimit,
        |file, owner, attrs| {
            // The first owner with an error stops the check.
            if first.is_some() {
                return Ok(());
            }
            let source = &k.files[file as usize];
            let (ast, src) = (&source.ast, source.text.as_str());
            let forest = ast.attr_forest();
            let mut item = owner;
            while let Kind::Attributed { owned, .. } = ast.node(item).kind {
                item = owned;
            }
            let is_struct = matches!(ast.node(item).kind,
            Kind::Item(id) if matches!(ast.item(id).kind, ItemKind::Struct { .. }));
            let mut seen = false;
            for effect in attrs {
                let AttrKind::Normal(attr) = effect.attr.kind else {
                    continue;
                };
                if !attr.path.is_word(forest, src, NAME) {
                    continue;
                }
                let at = effect.attr.span.lo;
                let mut error = |message| {
                    let lo = ast.node(item).span.lo;
                    first = Some((file, lo, LintError::new(file, at, message)));
                    Ok(())
                };
                if !is_struct {
                    return error(OWNER);
                }
                if !linter.requests(file, "rustc_attrs")
                    && !state.allows_internal(file, at, "rustc_attrs")
                {
                    return error(GATE);
                }
                if std::mem::replace(&mut seen, true) {
                    return error(DUPLICATE);
                }
                let AttrInput::Value { first, after } = attr.input else {
                    return error(NAME_VALUE);
                };
                let literal = after == first + 1 && is_literal(forest.node(first).kind);
                if attr.safety == Safety::Unsafe || !literal {
                    return error(ORDINARY);
                }
                let captured = |node: &_| state.captured_str(file, src, node);
                let Some(value) = string(forest, src, first, &captured) else {
                    return error(STRING);
                };
                if value.parse::<u64>().is_err() {
                    return error(DECIMAL);
                }
            }
            Ok(())
        },
    )?;
    Ok(first)
}

/// Whether a token kind is one literal (or a captured fragment, which
/// may hold one).
fn is_literal(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Token(
            TokenKind::Str
                | TokenKind::RawStr
                | TokenKind::ByteStr
                | TokenKind::RawByteStr
                | TokenKind::CStr
                | TokenKind::RawCStr
                | TokenKind::Char
                | TokenKind::Byte
                | TokenKind::Integer
                | TokenKind::Float
                | TokenKind::Opaque
        )
    )
}

/// The value of string literal token `first` (written or captured).
fn string(
    forest: &Forest,
    src: &str,
    first: u32,
    captured: &dyn Fn(&crate::tree::Node) -> Option<String>,
) -> Option<String> {
    let node = forest.node(first);
    match node.kind {
        NodeKind::Token(TokenKind::Opaque) => captured(node),
        _ => super::attrs::string_value(forest, src, first, first + 1),
    }
}

/// The lane limit of an aggregate item whose attributes in effect are
/// `attrs` (unit `file`), when it has a valid one (the typer's reading;
/// the attribute contracts reported an invalid one).
pub fn limit(
    state: &crate::expand::State,
    file: u32,
    (forest, src): (&Forest, &str),
    attrs: &[crate::cfg::AttrEffect],
) -> Option<u64> {
    attrs.iter().find_map(|effect| {
        let AttrKind::Normal(attr) = effect.attr.kind else {
            return None;
        };
        let AttrInput::Value { first, after } = attr.input else {
            return None;
        };
        if !attr.path.is_word(forest, src, NAME) || after != first + 1 {
            return None;
        }
        let captured = |node: &_| state.captured_str(file, src, node);
        string(forest, src, first, &captured)?.parse().ok()
    })
}
