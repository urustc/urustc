//! Patterns of the expression parser body grammar: bindings, wildcards,
//! literals and negative numeric literals, paths,
//! parenthesized/tuple/slice/variant patterns, references, rest patterns
//! in collections, and alternatives where the owner allows them: match
//! arms, `let` conditions, `for`, and the elements of parenthesized,
//! tuple, slice and tuple-variant patterns (rustc's
//! `parse_pat_allow_top_guard` owners). A `let` statement takes
//! alternatives only in parentheses, and closure parameters, `@`
//! subpatterns and reference patterns take a single pattern.

use super::cursor::Tok;
use super::error::ErrorKind;
use super::parser::{PResult, Parser, is_canonical_index};
use super::path::PathStyle;
use super::{Kind, ListId, NodeId, PatFlavor, UnOp};
use crate::lexer::{Keyword, Punct, TokenKind};

impl Parser<'_> {
    /// A pattern that may have top-level alternatives and a leading `|`
    /// (`if let`, `while let`, `for` and match arms).
    pub(super) fn pattern_top(&mut self) -> PResult<NodeId> {
        self.alternatives(false)
    }

    /// A pattern of a `let` statement: top-level alternatives, including a
    /// lone leading `|`, are rejected at the pattern once it is parsed, as
    /// rustc's `parse_pat_before_ty` does.
    pub(super) fn pattern_let(&mut self) -> PResult<NodeId> {
        let tok = self.tok()?;
        let leading = tok.is(Punct::Or);
        let pat = self.alternatives(false)?;
        let or = matches!(
            self.kind(pat),
            Kind::Pattern {
                flavor: PatFlavor::Or,
                ..
            }
        );
        if leading || or {
            return Err(self.error_at(tok, ErrorKind::LetAlternatives));
        }
        Ok(pat)
    }

    /// Alternatives after an optional leading `|`. In a collection, a lone
    /// `..` is a rest pattern, which cannot be an alternative.
    fn alternatives(&mut self, in_collection: bool) -> PResult<NodeId> {
        self.eat(Punct::Or)?;
        let first = self.pattern(in_collection)?;
        if !self.at(Punct::Or)? {
            return Ok(first);
        }
        if self.kind(first) == Kind::RestPattern && !self.cursor.is_list() {
            let tok = self.tok()?;
            return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
        }
        let lo = self.lo(first);
        let mark = self.mark();
        self.push_item(first);
        while self.eat(Punct::Or)? {
            let alt = self.pattern(false)?;
            self.push_item(alt);
        }
        let children = self.finish_list(mark);
        Ok(self.node(
            lo,
            Kind::Pattern {
                flavor: PatFlavor::Or,
                path: None,
                children,
            },
        ))
    }

    /// A pattern without top-level alternatives (closure and function
    /// parameters).
    pub(super) fn pattern_single(&mut self) -> PResult<NodeId> {
        self.pattern(false)
    }

    /// One pattern; `..` is a rest pattern when it is an element of a
    /// tuple, slice or tuple-variant pattern and no range end follows. In
    /// a macro fragment it is one anywhere, as rustc parses it: only AST
    /// lowering, which a discarded fragment never reaches, rejects it
    /// elsewhere (checks substituted ones).
    fn pattern(&mut self, in_collection: bool) -> PResult<NodeId> {
        self.enter()?;
        let tok = self.tok()?;
        let lo = tok.span.lo;
        let id = if tok.kind == Some(TokenKind::Opaque) {
            use super::Fragment as F;
            let kinds = [F::Pat, F::PatParam, F::Literal, F::Path];
            let next = self.peek(1)?;
            let bound =
                next.is(Punct::DotDot) || next.is(Punct::DotDotEq) || next.is(Punct::DotDotDot);
            if self.is_opaque_path(&tok) {
                // rustc's pattern path start: a path fragment continues
                // as a tuple-struct, struct, range or macro pattern.
                let path = self.install_opaque(tok)?;
                if self.at(Punct::Not)? {
                    let mac = self.macro_after_path(lo, path)?;
                    self.ast.macro_pos.push((mac.index(), super::MacroPos::Pat));
                    mac
                } else {
                    self.path_pattern(lo, path)?
                }
            } else if self.is_opaque_pattern_expr(&tok, bound) {
                self.install_opaque(tok)?
            } else {
                let kind = self.opaque_pattern_error(&tok);
                self.opaque_of(tok, &kinds, kind)?
            }
        } else if tok.is_kw(Keyword::Underscore) {
            self.bump()?;
            self.node(lo, Kind::Wildcard)
        } else if tok.is(Punct::DotDot) || tok.is(Punct::DotDotEq) || tok.is(Punct::DotDotDot) {
            let next = self.peek(1)?;
            if self.starts_range_end(&next) {
                self.bump()?;
                if tok.is(Punct::DotDotDot) {
                    return Err(self.error_at(tok, ErrorKind::EllipsisRangeTo));
                }
                let end = self.range_end()?;
                self.node(
                    lo,
                    Kind::PatternRange {
                        start: None,
                        end: Some(end),
                        inclusive: tok.is(Punct::DotDotEq),
                    },
                )
            } else if tok.is(Punct::DotDot) && (in_collection || self.cursor.is_list()) {
                self.bump()?;
                self.node(lo, Kind::RestPattern)
            } else if tok.is(Punct::DotDotEq) {
                return Err(self.error_at(tok, ErrorKind::RangePatternEnd));
            } else {
                return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
            }
        } else if tok.is(Punct::And) || tok.is(Punct::AndAnd) {
            self.bump_and()?;
            let mutable = self.eat_kw(Keyword::Mut)?;
            self.reference_rest(lo, mutable)?
        } else if tok.is(Punct::OpenParen) {
            self.paren_pattern()?
        } else if tok.is(Punct::OpenBracket) {
            self.bump()?;
            let children = self.pattern_elements(Punct::CloseBracket)?;
            self.node(
                lo,
                Kind::Pattern {
                    flavor: PatFlavor::Slice,
                    path: None,
                    children,
                },
            )
        } else if tok.is(Punct::Minus) {
            self.negative_literal()?
        } else if tok.is_literal() {
            self.literal()?
        } else if tok.is_kw(Keyword::Ref) {
            self.bump()?;
            let mutable = self.eat_kw(Keyword::Mut)?;
            self.binding(lo, mutable, true, in_collection)?
        } else if tok.is_kw(Keyword::Mut) {
            self.bump()?;
            self.binding(lo, true, false, in_collection)?
        } else if tok.is_name() && self.is_binding_start()? {
            self.binding(lo, false, false, in_collection)?
        } else if tok.is(Punct::Lt) || tok.is(Punct::Shl) {
            let path = self.qualified_path(PathStyle::Expr)?;
            self.path_pattern(lo, path)?
        } else if tok.is_path_segment() || tok.is(Punct::PathSep) {
            let path = self.path()?;
            if self.at(Punct::Not)? {
                let mac = self.macro_after_path(lo, path)?;
                self.ast.macro_pos.push((mac.index(), super::MacroPos::Pat));
                mac
            } else {
                self.path_pattern(lo, path)?
            }
        } else {
            return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
        };
        let id = self.pattern_end(id)?;
        self.leave();
        Ok(id)
    }

    /// A range after a pattern `id`, when a range operator follows.
    #[inline(always)]
    fn pattern_end(&mut self, id: NodeId) -> PResult<NodeId> {
        let next = self.tok()?;
        if next.is(Punct::DotDot) || next.is(Punct::DotDotEq) || next.is(Punct::DotDotDot) {
            self.range_rest(id, next)
        } else {
            Ok(id)
        }
    }

    /// The subpattern of a reference pattern starting at `lo`, after `&`
    /// and any `mut`. An unparenthesized range there is ambiguous (rustc's
    /// `ban_pat_range_if_ambiguous`), reported at the range, except an
    /// obsolete `a...b` one.
    fn reference_rest(&mut self, lo: u32, mutable: bool) -> PResult<NodeId> {
        let pat = self.pattern(false)?;
        if matches!(self.kind(pat), Kind::PatternRange { .. })
            && self.ast.ellipsis_ranges.last() != Some(&pat.index())
        {
            let at = self.lo(pat);
            return Err(super::ParseError::new(at, ErrorKind::AmbiguousRangePattern));
        }
        Ok(self.node(lo, Kind::ReferencePattern { mutable, pat }))
    }

    /// A parameter pattern that started as a reference at `lo`, after `&`
    /// and, when `mutable`, `mut` (see `self_param`).
    #[cold]
    #[inline(never)]
    pub(super) fn reference_pattern_after(&mut self, lo: u32, mutable: bool) -> PResult<NodeId> {
        self.enter()?;
        let id = self.reference_rest(lo, mutable)?;
        let id = self.pattern_end(id)?;
        self.leave();
        Ok(id)
    }

    /// `-LITERAL`, at `-`.
    fn negative_literal(&mut self) -> PResult<NodeId> {
        let tok = self.tok()?;
        let next = self.peek(1)?;
        if !matches!(next.kind, Some(TokenKind::Integer | TokenKind::Float)) {
            return Err(self.error_at(tok, ErrorKind::NegativePattern));
        }
        self.bump()?;
        let operand = self.literal()?;
        Ok(self.node(
            tok.span.lo,
            Kind::Unary {
                op: UnOp::Negate,
                operand,
            },
        ))
    }

    /// A tuple-struct or struct pattern after its path, or the path.
    fn path_pattern(&mut self, lo: u32, path: NodeId) -> PResult<NodeId> {
        if self.at(Punct::OpenParen)? {
            self.bump()?;
            let children = self.pattern_elements(Punct::CloseParen)?;
            let pattern = self.node(
                lo,
                Kind::Pattern {
                    flavor: PatFlavor::Variant,
                    path: Some(path),
                    children,
                },
            );
            return Ok(self.constructed(path, pattern));
        }
        if self.at(Punct::OpenBrace)? {
            let pattern = self.struct_pattern(lo, path)?;
            return Ok(self.constructed(path, pattern));
        }
        Ok(path)
    }

    /// The pattern `pattern` of constructor `path`, noted if the path is a
    /// type-qualified one.
    fn constructed(&mut self, path: NodeId, pattern: NodeId) -> NodeId {
        if matches!(self.kind(path), Kind::Qualified { .. }) {
            self.ast.qualified_patterns.push(pattern.index());
        }
        pattern
    }

    /// `Path { field: pat, shorthand, ref name, 0: pat, .. }`, at `{`.
    fn struct_pattern(&mut self, lo: u32, path: NodeId) -> PResult<NodeId> {
        self.bump()?;
        let mark = self.mark();
        let mut rest = false;
        loop {
            let attrs = self.outer_attributes()?;
            let tok = self.tok()?;
            // Attributes need a field after them; `}` or `..` there is
            // "expected identifier", as in rustc's `parse_pat_field`.
            if attrs.is_empty() && tok.is(Punct::CloseBrace) {
                self.bump()?;
                break;
            }
            if attrs.is_empty() && tok.is(Punct::DotDot) {
                self.bump()?;
                rest = true;
                let comma = self.tok()?;
                if comma.is(Punct::Comma) {
                    if self.peek(1)?.is(Punct::CloseBrace) {
                        return Err(self.error_at(comma, ErrorKind::ExpectedPunctuation));
                    }
                    self.bump()?;
                }
                self.expect(Punct::CloseBrace)?;
                break;
            }
            let start = self.next_id();
            let field = self.pattern_field(tok)?;
            let field = self.attributed(attrs, start, field);
            self.push_item(field);
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseBrace)?;
                break;
            }
        }
        let fields = self.finish_list(mark);
        Ok(self.node(lo, Kind::StructPattern { path, fields, rest }))
    }

    /// `name: pat`, `0: pat`, or a shorthand binding `[ref] [mut] name`.
    fn pattern_field(&mut self, tok: Tok) -> PResult<NodeId> {
        let lo = tok.span.lo;
        if tok.kind == Some(TokenKind::Integer) {
            if !is_canonical_index(self.spelling(tok)) {
                return Err(self.error_at(tok, ErrorKind::StructField));
            }
            self.bump()?;
            if !self.eat(Punct::Colon)? {
                return Err(self.error_at(tok, ErrorKind::NumericFieldPattern));
            }
            let pat = self.alternatives(false)?;
            return Ok(self.node(
                lo,
                Kind::PatternField {
                    name: tok.span,
                    pat,
                },
            ));
        }
        if tok.is_name() && self.peek(1)?.is(Punct::Colon) {
            self.bump()?;
            self.bump()?;
            let pat = self.alternatives(false)?;
            return Ok(self.node(
                lo,
                Kind::PatternField {
                    name: tok.span,
                    pat,
                },
            ));
        }
        let by_ref = self.eat_kw(Keyword::Ref)?;
        let mutable = self.eat_kw(Keyword::Mut)?;
        let name = self.tok()?;
        if !name.is_name() {
            return Err(self.error_at(name, ErrorKind::ExpectedIdentifier));
        }
        self.bump()?;
        let binding = self.node(
            lo,
            Kind::Binding {
                mutable,
                by_ref,
                name: name.span,
                sub: None,
            },
        );
        Ok(self.node(
            lo,
            Kind::PatternField {
                name: name.span,
                pat: binding,
            },
        ))
    }

    /// Whether a range pattern's end can start at `tok`.
    fn starts_range_end(&self, tok: &Tok) -> bool {
        tok.is_literal()
            || tok.is(Punct::Minus)
            || tok.is(Punct::Lt)
            || tok.is(Punct::Shl)
            || tok.is(Punct::PathSep)
            || tok.is_path_segment()
            || tok.kind == Some(TokenKind::Opaque)
    }

    /// Whether `tok` is an opaque fragment that a pattern takes as an
    /// expression: a `literal` or `path` fragment, or an `expr` fragment
    /// that AST lowering admits in a pattern: a literal or a negated
    /// literal, or as a range `bound` also a path (rustc's
    /// `lower_expr_within_pat`).
    fn is_opaque_pattern_expr(&self, tok: &Tok, bound: bool) -> bool {
        use super::Fragment as F;
        if tok.kind != Some(TokenKind::Opaque) {
            return false;
        }
        let Some(found) = self.opaque_at(*tok) else {
            return false;
        };
        match found.fragment {
            F::Literal | F::Path => true,
            F::Expr => {
                let super::generated::OpaqueRoot::Nodes { last, .. } = found.root else {
                    return false;
                };
                match self.opaque_node(last).kind {
                    Kind::Name | Kind::Path { .. } => bound,
                    _ => self.opaque_literal(&found, true),
                }
            }
            _ => false,
        }
    }

    /// The error for an opaque fragment that is no pattern.
    fn opaque_pattern_error(&self, tok: &Tok) -> ErrorKind {
        match self.opaque_at(*tok) {
            Some(found) if found.fragment == super::Fragment::Expr => ErrorKind::PatternExpression,
            _ => ErrorKind::OpaqueFragment,
        }
    }

    /// A range pattern bound: a literal, a negated literal, or a path.
    fn range_end(&mut self) -> PResult<NodeId> {
        let tok = self.tok()?;
        if self.is_opaque_pattern_expr(&tok, true) {
            self.install_opaque(tok)
        } else if tok.is(Punct::Minus) {
            self.negative_literal()
        } else if tok.is_literal() {
            self.literal()
        } else if tok.is(Punct::Lt) || tok.is(Punct::Shl) {
            self.qualified_path(PathStyle::Expr)
        } else if tok.is_path_segment() || tok.is(Punct::PathSep) {
            self.path()
        } else {
            let kind = match self.opaque_at(tok) {
                Some(found) if tok.kind == Some(TokenKind::Opaque) => match found.fragment {
                    super::Fragment::Pat | super::Fragment::PatParam => ErrorKind::RangeBound,
                    _ => self.opaque_pattern_error(&tok),
                },
                _ => ErrorKind::RangeBound,
            };
            Err(self.error_at(tok, kind))
        }
    }

    /// The rest of a range pattern after its start `start`, at the range
    /// operator `op`.
    fn range_rest(&mut self, start: NodeId, op: Tok) -> PResult<NodeId> {
        let valid = matches!(
            self.kind(start),
            Kind::Literal(_)
                | Kind::DeferredLiteral(_)
                | Kind::Name
                | Kind::Path { .. }
                | Kind::Qualified { .. }
                | Kind::Unary {
                    op: UnOp::Negate,
                    ..
                }
        );
        let lo = self.lo(start);
        if !valid {
            return Err(super::ParseError::new(lo, ErrorKind::RangeBound));
        }
        self.bump()?;
        // `a...b` is an inclusive range the edition judges once the
        // syntax is configured.
        let ellipsis = op.is(Punct::DotDotDot);
        let inclusive = op.is(Punct::DotDotEq) || ellipsis;
        let next = self.tok()?;
        let end = if self.starts_range_end(&next) {
            Some(self.range_end()?)
        } else if inclusive {
            return Err(super::ParseError::new(lo, ErrorKind::RangePatternEnd));
        } else {
            None
        };
        let id = self.node(
            lo,
            Kind::PatternRange {
                start: Some(start),
                end,
                inclusive,
            },
        );
        if ellipsis {
            self.ast.ellipsis_ranges.push(id.index());
        }
        Ok(id)
    }

    /// Whether the name at the current token is a binding rather than the
    /// start of a path, tuple-variant, struct, range or macro pattern.
    fn is_binding_start(&mut self) -> PResult<bool> {
        let next = self.peek(1)?;
        Ok(!(next.is(Punct::OpenParen)
            || next.is(Punct::OpenBrace)
            || next.is(Punct::DotDotDot)
            || next.is(Punct::DotDotEq)
            || next.is(Punct::DotDot)
            || next.is(Punct::PathSep)
            || next.is(Punct::Not)))
    }

    /// `NAME [@ PAT]` after any `ref`/`mut` that started at `lo`.
    fn binding(
        &mut self,
        lo: u32,
        mutable: bool,
        by_ref: bool,
        in_collection: bool,
    ) -> PResult<NodeId> {
        let name = self.tok()?;
        if !name.is_name() {
            return Err(self.error_at(name, ErrorKind::ExpectedPathSegment));
        }
        self.bump()?;
        if mutable || by_ref {
            let next = self.tok()?;
            if next.is(Punct::OpenBrace) || next.is(Punct::OpenParen) || next.is(Punct::PathSep) {
                return Err(super::ParseError::new(lo, ErrorKind::BindingModifier));
            }
        }
        let sub = if self.eat(Punct::At)? {
            Some(self.pattern(in_collection)?)
        } else {
            None
        };
        Ok(self.node(
            lo,
            Kind::Binding {
                mutable,
                by_ref,
                name: name.span,
                sub,
            },
        ))
    }

    /// `()`, `(pat)`, `(pat,)`, `(..)` and `(a, b, ...)`.
    fn paren_pattern(&mut self) -> PResult<NodeId> {
        let lo = self.bump()?.span.lo;
        if self.eat(Punct::CloseParen)? {
            return Ok(self.tuple_pattern(lo, ListId::EMPTY));
        }
        let first = self.alternatives(true)?;
        if self.eat(Punct::CloseParen)? {
            if self.kind(first) == Kind::RestPattern {
                let mark = self.mark();
                self.push_item(first);
                let children = self.finish_list(mark);
                return Ok(self.tuple_pattern(lo, children));
            }
            return Ok(self.node(lo, Kind::Group(first)));
        }
        self.expect(Punct::Comma)?;
        let mark = self.mark();
        self.push_item(first);
        self.pattern_list(Punct::CloseParen)?;
        let children = self.finish_list(mark);
        Ok(self.tuple_pattern(lo, children))
    }

    fn tuple_pattern(&mut self, lo: u32, children: ListId) -> NodeId {
        self.node(
            lo,
            Kind::Pattern {
                flavor: PatFlavor::Tuple,
                path: None,
                children,
            },
        )
    }

    /// Comma-separated elements up to `close`, after the opening delimiter.
    fn pattern_elements(&mut self, close: Punct) -> PResult<ListId> {
        let mark = self.mark();
        self.pattern_list(close)?;
        Ok(self.finish_list(mark))
    }

    /// Elements up to and including `close`, a trailing comma allowed.
    fn pattern_list(&mut self, close: Punct) -> PResult<()> {
        while !self.eat(close)? {
            let item = self.alternatives(true)?;
            self.push_item(item);
            if !self.eat(Punct::Comma)? {
                self.expect(close)?;
                break;
            }
        }
        Ok(())
    }
}
