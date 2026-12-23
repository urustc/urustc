//! Late attribute checks (PA41), after the attribute contracts and
//! before type checking, as the reference orders them.
//!
//! First, every text literal token of every attribute the crate graph
//! parsed decodes: those of disabled owners and of unselected `cfg_attr`
//! branches too, though not their suffixes or numbers. The first escape
//! or character error is reported at its literal. Then no enabled
//! owner's `diagnostic::on_const`, `on_unmatched_args` or `on_move`
//! directive takes an `unsafe(..)` wrapper. Both report at unit offsets
//! ([`LintError::at_unit`]), as the reference does.

use super::{LResult, LintError, Linter, docattrs};
use crate::attr::{AttrKind, Safety};
use crate::lexer::{Token, TokenKind};
use crate::literal::{self, LiteralErrorKind};
use crate::tree::NodeKind;

const DIRECTIVE_UNSAFE: &str = "diagnostic directive cannot use an unsafe attribute wrapper";

/// The late attribute checks of the crate graph.
pub fn check(linter: &Linter<'_>) -> LResult<()> {
    literals(linter)?;
    directives(linter)
}

/// Decodes every text literal of every attribute capture, in unit and
/// source order.
fn literals(linter: &Linter<'_>) -> LResult<()> {
    let mut scratch = Vec::new();
    for (file, source) in linter.k.files.iter().enumerate() {
        let forest = source.ast.attr_forest();
        let bytes = source.text.as_bytes();
        for capture in source.ast.attr_captures() {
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
                continue;
            }
            for at in capture.first..capture.after {
                let node = forest.node(at);
                let NodeKind::Token(
                    kind @ (TokenKind::Char
                    | TokenKind::Byte
                    | TokenKind::Str
                    | TokenKind::RawStr
                    | TokenKind::ByteStr
                    | TokenKind::RawByteStr
                    | TokenKind::CStr
                    | TokenKind::RawCStr),
                ) = node.kind
                else {
                    continue;
                };
                // Fast path: plain cooked or raw string without escapes or bare CR.
                match kind {
                    TokenKind::Str => {
                        let slice = &bytes[node.span.range()];
                        if slice.len() >= 2 && slice[0] == b'"' && slice[slice.len() - 1] == b'"' {
                            let inner = &slice[1..slice.len() - 1];
                            if crate::source::find_byte(inner, 0, b'\\').is_none()
                                && crate::source::find_byte(inner, 0, b'\r').is_none()
                            {
                                continue;
                            }
                        }
                    }
                    TokenKind::RawStr => {
                        let slice = &bytes[node.span.range()];
                        if crate::source::find_byte(slice, 0, b'\r').is_none() {
                            continue;
                        }
                    }
                    _ => {}
                }
                scratch.clear();
                let token = Token {
                    span: node.span,
                    kind,
                };
                if let Err(error) = literal::decode(&source.text, token, &mut scratch)
                    && error.kind != LiteralErrorKind::NonNumericSuffix
                {
                    return Err(LintError::at_unit(
                        file as u32,
                        error.offset,
                        error.kind.message(),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// The unsafe wrappers of the diagnostic directives that reject one.
fn directives(linter: &Linter<'_>) -> LResult<()> {
    let k = linter.k;
    docattrs::for_indexed_layers(linter, docattrs::LayerKind::Unsafe, |file, _, attrs| {
        let source = &k.files[file as usize];
        let forest = source.ast.attr_forest();
        for effect in attrs {
            let AttrKind::Normal(item) = effect.attr.kind else {
                continue;
            };
            if item.safety != Safety::Unsafe {
                continue;
            }
            let mut segments = item.path.segments(forest, &source.text);
            if let (Some("diagnostic"), Some("on_const" | "on_unmatched_args" | "on_move"), None) =
                (segments.next(), segments.next(), segments.next())
            {
                return Err(LintError::at_unit(
                    file,
                    effect.attr.span.lo,
                    DIRECTIVE_UNSAFE,
                ));
            }
        }
        Ok(())
    })
}
