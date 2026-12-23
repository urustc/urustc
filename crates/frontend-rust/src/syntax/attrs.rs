//! Attribute captures.
//!
//! An attribute's tokens are pushed into one shared attribute forest as
//! the cursor reads them, so they are lexed once and grouped without
//! recursion. Each capture is checked with the token trees's attribute
//! grammar when it ends, as rustc parses attribute syntax at parse time;
//! cfg predicates are evaluated later by configuration. A boundary node
//! follows every capture, so the token trees grammar sees the position of
//! the token after the attribute as the end of its sequence, as it would
//! in a forest of the whole file.

use super::error::{ErrorKind, ParseError};
use super::parser::{PResult, Parser};
use super::{AttrCapture, Kind, NodeId, Owner};
use crate::lexer::{Punct, Span, TokenKind};
use crate::tree::Style;

/// The attribute captures `first..end` that precede or open one owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attrs {
    pub first: u32,
    pub end: u32,
    /// Start offset of the first attribute (including skipped doc comments),
    /// or `u32::MAX` when no attributes were present.
    pub first_lo: u32,
}

impl Attrs {
    pub const NONE: Attrs = Attrs {
        first: 0,
        end: 0,
        first_lo: u32::MAX,
    };

    /// Whether no attributes (not even skipped doc comments) were parsed.
    #[inline(always)]
    pub fn is_empty(self) -> bool {
        self.first_lo == u32::MAX
    }

    /// Whether at least one attribute capture was recorded in `attr_captures`.
    #[inline(always)]
    pub fn has_captures(self) -> bool {
        self.first != self.end
    }
}

impl Parser<'_> {
    /// The number of attribute captures so far: the ID of the next one.
    pub(super) fn attr_count(&self) -> u32 {
        self.ast.attr_captures.len() as u32
    }

    /// Whether the current token starts an outer attribute: `#[` or an
    /// outer documentation comment. Fragments have no attributes.
    #[inline(always)]
    pub(super) fn at_outer_attr(&mut self) -> PResult<bool> {
        if !self.is_crate() {
            return Ok(false);
        }
        let tok = self.tok()?;
        Ok(match tok.kind {
            Some(TokenKind::OuterLineDoc | TokenKind::OuterBlockDoc) => true,
            Some(TokenKind::Punct(Punct::Pound)) => self.peek(1)?.is(Punct::OpenBracket),
            _ => false,
        })
    }

    /// Whether the current token starts an inner attribute: `#![` or an
    /// inner documentation comment.
    #[inline(always)]
    fn at_inner_attr(&mut self) -> PResult<bool> {
        if !self.is_crate() {
            return Ok(false);
        }
        let tok = self.tok()?;
        Ok(match tok.kind {
            Some(TokenKind::InnerLineDoc | TokenKind::InnerBlockDoc) => true,
            Some(TokenKind::Punct(Punct::Pound)) => {
                self.peek(1)?.is(Punct::Not) && self.peek(2)?.is(Punct::OpenBracket)
            }
            _ => false,
        })
    }

    /// Captures the outer attributes at the current token. The common
    /// case, none, is an inline token test.
    #[inline(always)]
    pub(super) fn outer_attributes(&mut self) -> PResult<Attrs> {
        if self.at_outer_attr()? {
            self.capture_attributes(Style::Outer)
        } else {
            Ok(Attrs::NONE)
        }
    }

    /// Captures the inner attributes at the start of a crate, module,
    /// trait, impl, external block or block body.
    #[inline(always)]
    pub(super) fn inner_attributes(&mut self) -> PResult<Attrs> {
        if self.at_inner_attr()? {
            self.capture_attributes(Style::Inner)
        } else {
            Ok(Attrs::NONE)
        }
    }

    /// Captures the attributes of `style` from the current token on.
    #[inline(never)]
    fn capture_attributes(&mut self, style: Style) -> PResult<Attrs> {
        let first = self.attr_count();
        let first_lo = self.tok()?.span.lo;
        loop {
            if self.skip_docs {
                loop {
                    let tok = self.tok()?;
                    let is_doc = match style {
                        Style::Outer => matches!(
                            tok.kind,
                            Some(TokenKind::OuterLineDoc | TokenKind::OuterBlockDoc)
                        ),
                        Style::Inner => matches!(
                            tok.kind,
                            Some(TokenKind::InnerLineDoc | TokenKind::InnerBlockDoc)
                        ),
                    };
                    if !is_doc {
                        break;
                    }
                    let tok = self.cursor.bump()?;
                    if self.has_cr
                        && let Some(kind) = tok.kind
                        && let Some((_, body)) = crate::tree::doc_comment(kind, tok.span)
                        && crate::source::find_byte(&self.src.as_bytes()[body.range()], 0, b'\r')
                            .is_some()
                    {
                        return Err(crate::tree::TreeError {
                            offset: tok.span.lo,
                            kind: crate::tree::TreeErrorKind::BareCrInDoc,
                        }
                        .into());
                    }
                }
                let more_attr = match style {
                    Style::Outer => {
                        self.tok()?.is(Punct::Pound) && self.peek(1)?.is(Punct::OpenBracket)
                    }
                    Style::Inner => {
                        self.tok()?.is(Punct::Pound)
                            && self.peek(1)?.is(Punct::Not)
                            && self.peek(2)?.is(Punct::OpenBracket)
                    }
                };
                if !more_attr {
                    break;
                }
            }
            self.capture_attribute(style)?;
            let more = match style {
                Style::Outer => self.at_outer_attr()?,
                Style::Inner => self.at_inner_attr()?,
            };
            if !more {
                break;
            }
        }
        Ok(Attrs {
            first,
            end: self.attr_count(),
            first_lo,
        })
    }

    /// Captures one attribute: a documentation comment, or `#`, `!` for an
    /// inner attribute and the bracket group.
    fn capture_attribute(&mut self, style: Style) -> PResult<()> {
        let first = self.attr_builder.len();
        let lo = self.tok()?.span.lo;
        let doc = !self.tok()?.is(Punct::Pound);
        loop {
            let tok = self.cursor.bump()?;
            let Some(token) = tok.token() else {
                // The bracket group runs to the end of input.
                self.attr_builder.finish_reusing(0).ok();
                return Err(ParseError::new(tok.span.lo, ErrorKind::AttributeEof));
            };
            if token.kind == TokenKind::Opaque
                && (self.attr_meta(tok)? || self.attr_path(tok, first)?)
            {
                // A `meta` or `path` fragment's own tokens.
            } else if let Err(error) = self.attr_builder.push(self.src, token) {
                return Err(error.into());
            }
            if !doc && token.kind == TokenKind::Punct(Punct::Pound) {
                continue;
            }
            if !doc && token.kind == TokenKind::Punct(Punct::Not) && style == Style::Inner {
                continue;
            }
            if self.attr_builder.depth() == 0 {
                break;
            }
        }
        let after = self.attr_builder.len();
        let span = Span {
            lo,
            hi: self.prev_hi(),
        };
        let next = self.tok()?.span.lo;
        if !doc {
            let src = self.src;
            self.attr_builder.with_forest(next, |forest| {
                crate::attr::parse_attribute(forest, src, first, after)
                    .map(|_| ())
                    .map_err(|error| error.ends_at(span.hi))
            })?;
        }
        self.attr_builder.push_boundary(next);
        self.ast.attr_captures.push(AttrCapture {
            span,
            style,
            first,
            after,
        });
        Ok(())
    }

    /// Wraps `owned`, whose subtree starts at node `start`, in an
    /// attribute owner of `attrs` unless there are no captured attributes.
    #[inline(always)]
    pub(super) fn attributed(&mut self, attrs: Attrs, start: u32, owned: NodeId) -> NodeId {
        if !attrs.has_captures() {
            owned
        } else {
            self.attributed_node(attrs, start, owned)
        }
    }

    #[cold]
    #[inline(never)]
    fn attributed_node(&mut self, attrs: Attrs, start: u32, owned: NodeId) -> NodeId {
        let owned_span = self.ast.node(owned).span;
        let lo = attrs.first_lo.min(owned_span.lo);
        let id = self.node_span(
            Span {
                lo,
                hi: owned_span.hi,
            },
            Kind::Attributed {
                first: attrs.first,
                end: attrs.end,
                owned,
            },
        );
        self.ast.owners.push(Owner { start, node: id });
        id
    }

    /// Wraps an owner with outer attributes and inner attributes in its
    /// body: one owner when the captures are contiguous, otherwise the
    /// inner owner inside the outer one.
    pub(super) fn attributed_both(
        &mut self,
        outer: Attrs,
        inner: Attrs,
        start: u32,
        owned: NodeId,
    ) -> NodeId {
        if !outer.has_captures() {
            return self.attributed(inner, start, owned);
        }
        if !inner.has_captures() {
            return self.attributed(outer, start, owned);
        }
        if outer.end == inner.first {
            let all = Attrs {
                first: outer.first,
                end: inner.end,
                first_lo: outer.first_lo.min(inner.first_lo),
            };
            return self.attributed(all, start, owned);
        }
        let id = self.attributed(inner, start, owned);
        self.attributed(outer, start, id)
    }

    /// Moves the finished attribute forest into the AST.
    pub(super) fn finish_attributes(&mut self) {
        let eof = self.prev_hi();
        let builder = std::mem::take(&mut self.attr_builder);
        self.ast.attr_forest = builder
            .finish(eof)
            .expect("every attribute capture is closed");
    }
}
