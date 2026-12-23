//! Generic parameters, `for<...>` binders, where clauses and bounds.

use super::error::ErrorKind;
use super::parser::{PResult, Parser};
use super::path::PathStyle;
use super::{GenericKind, GenericParam, Kind, ListId, NodeId};
use crate::lexer::{Keyword, Punct, TokenKind};

impl Parser<'_> {
    /// `<PARAMS>` when the current token opens it, else the empty list.
    pub(super) fn opt_generic_params(&mut self) -> PResult<ListId> {
        let tok = self.tok()?;
        if tok.is(Punct::Lt) || tok.is(Punct::Shl) || tok.is(Punct::LArrow) {
            self.generic_params()
        } else {
            Ok(ListId::EMPTY)
        }
    }

    /// `<PARAMS>` at `<`: lifetime, type and const parameters, each
    /// possibly attributed.
    pub(super) fn generic_params(&mut self) -> PResult<ListId> {
        self.eat_lt()?;
        let mark = self.mark();
        loop {
            let attrs = self.outer_attributes()?;
            let tok = self.tok()?;
            let lo = tok.span.lo;
            let start = self.next_id();
            let param = if tok.is_lifetime() {
                self.check_lifetime_param(tok)?;
                self.bump()?;
                let bounds = if self.eat(Punct::Colon)? {
                    self.lifetime_bounds()?
                } else {
                    ListId::EMPTY
                };
                GenericParam {
                    kind: GenericKind::Lifetime,
                    name: tok.span,
                    ty: None,
                    bounds,
                    default: None,
                }
            } else if tok.is_kw(Keyword::Const) {
                self.bump()?;
                let name = self.ident()?;
                self.expect(Punct::Colon)?;
                let ty = self.ty()?;
                let default = if self.eat(Punct::Eq)? {
                    Some(self.const_default()?)
                } else {
                    None
                };
                GenericParam {
                    kind: GenericKind::Const,
                    name,
                    ty: Some(ty),
                    bounds: ListId::EMPTY,
                    default,
                }
            } else if tok.is_name() {
                self.bump()?;
                let bounds = if self.eat(Punct::Colon)? {
                    self.bounds(true)?
                } else {
                    ListId::EMPTY
                };
                let default = if self.eat(Punct::Eq)? {
                    Some(self.ty()?)
                } else {
                    None
                };
                GenericParam {
                    kind: GenericKind::Type,
                    name: tok.span,
                    ty: None,
                    bounds,
                    default,
                }
            } else {
                if !attrs.is_empty() {
                    return Err(self.error_at(tok, ErrorKind::ExpectedIdentifier));
                }
                break;
            };
            let generic = self.ast.push_generic(param);
            let id = self.node(lo, Kind::Generic(generic));
            let id = self.attributed(attrs, start, id);
            self.push_item(id);
            if !self.eat(Punct::Comma)? {
                break;
            }
        }
        self.expect_gt()?;
        Ok(self.finish_list(mark))
    }

    /// A const parameter's default after `=`: a literal, a negated
    /// literal, a block, or one path segment (rustc's
    /// `expr_is_valid_const_arg`). Any other expression must be braced;
    /// that is reported at its start.
    fn const_default(&mut self) -> PResult<NodeId> {
        let tok = self.tok()?;
        if tok.is(Punct::OpenBrace) || self.is_opaque_const_arg(&tok) {
            return self.generic_arg(false);
        }
        let arg = if tok.is_literal() || tok.is(Punct::Minus) {
            self.generic_arg(false)?
        } else if tok.is_path_segment() {
            self.bump()?;
            self.node_span(tok.span, Kind::Name)
        } else {
            return Err(self.error_at(tok, ErrorKind::ConstArgBraces));
        };
        let next = self.tok()?;
        let ends = next.is(Punct::Comma)
            || next.is(Punct::Gt)
            || next.is(Punct::Shr)
            || next.is(Punct::Ge)
            || next.is(Punct::ShrEq);
        if !ends {
            return Err(self.error_at(tok, ErrorKind::ConstArgBraces));
        }
        Ok(arg)
    }

    /// `'b + 'c` after a lifetime parameter's `:`, a trailing `+` allowed.
    fn lifetime_bounds(&mut self) -> PResult<ListId> {
        let mark = self.mark();
        loop {
            let tok = self.tok()?;
            if !tok.is_lifetime() {
                break;
            }
            let bound = self.lifetime_bound(tok)?;
            self.push_item(bound);
            if !self.eat_plus()? {
                break;
            }
        }
        Ok(self.finish_list(mark))
    }

    /// Consumes `+` between bounds, splitting `+=` (rustc's `eat_plus`), so
    /// `T: Copy+= u8` is a bound and a default.
    #[inline]
    fn eat_plus(&mut self) -> PResult<bool> {
        let tok = self.tok()?;
        if tok.is(Punct::Plus) {
            self.bump()?;
            return Ok(true);
        }
        if tok.is(Punct::PlusEq) {
            self.cursor
                .split(tok.span.lo + 1, crate::lexer::TokenKind::Punct(Punct::Eq));
            return Ok(true);
        }
        Ok(false)
    }

    /// A lifetime as a bound: its name inside a `bound` node.
    fn lifetime_bound(&mut self, tok: super::cursor::Tok) -> PResult<NodeId> {
        self.check_lifetime(tok, false)?;
        self.bump()?;
        let value = self.node_span(tok.span, Kind::Name);
        Ok(self.node_span(
            tok.span,
            Kind::Bound {
                maybe: false,
                has_binder: false,
                constness: super::BOUND_PLAIN,
                binders: ListId::EMPTY,
                value,
            },
        ))
    }

    /// `for<'a, ...>` at `for`: the binder's lifetime parameters.
    pub(super) fn binder(&mut self) -> PResult<ListId> {
        self.bump()?;
        let open = self.tok()?;
        if !(open.is(Punct::Lt) || open.is(Punct::Shl) || open.is(Punct::LArrow)) {
            return Err(self.error_at(open, ErrorKind::ExpectedPunctuation));
        }
        let params = self.generic_params()?;
        for &id in self.ast.list(params) {
            let node = self.ast.nodes()[id as usize];
            let kind = match node.kind {
                Kind::Generic(generic) => self.ast.generic(generic).kind,
                _ => GenericKind::Type,
            };
            if kind != GenericKind::Lifetime {
                return Err(super::ParseError::new(
                    node.span.lo,
                    ErrorKind::ForBinderLifetimes,
                ));
            }
        }
        Ok(params)
    }

    /// `where PREDICATES` when the current token is `where`.
    pub(super) fn opt_where_clause(&mut self) -> PResult<ListId> {
        if !self.at_kw(Keyword::Where)? {
            return Ok(ListId::EMPTY);
        }
        let mark = self.mark();
        self.where_predicates()?;
        Ok(self.finish_list(mark))
    }

    /// Pushes the predicates of `where PREDICATES` when the current token
    /// is `where`, so a type alias can join the clauses before and after
    /// its `= TYPE` into one list. A `where` after a predicate is rustc's
    /// `MultipleWhereClauses`, reported at the token after it.
    pub(super) fn where_predicates(&mut self) -> PResult<()> {
        if !self.eat_kw(Keyword::Where)? {
            return Ok(());
        }
        loop {
            let tok = self.tok()?;
            let lo = tok.span.lo;
            let (has_binder, binders) = if tok.is_kw(Keyword::For) {
                (true, self.binder()?)
            } else {
                (false, ListId::EMPTY)
            };
            let tok = self.tok()?;
            let (subject, bounds) = if tok.is_lifetime() {
                if has_binder {
                    // A binder starts a type predicate.
                    return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
                }
                self.check_lifetime(tok, false)?;
                self.bump()?;
                let subject = self.node_span(tok.span, Kind::Name);
                self.expect(Punct::Colon)?;
                (subject, self.lifetime_bounds()?)
            } else if self.starts_type(&tok) {
                let subject = self.ty()?;
                self.expect(Punct::Colon)?;
                (subject, self.bounds(true)?)
            } else if has_binder {
                return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
            } else {
                break;
            };
            let id = self.node(
                lo,
                Kind::Where {
                    has_binder,
                    binders,
                    subject,
                    bounds,
                },
            );
            self.push_item(id);
            let comma = self.eat(Punct::Comma)?;
            if self.eat_kw(Keyword::Where)? {
                let tok = self.tok()?;
                return Err(self.error_at(tok, ErrorKind::MultipleWhereClauses));
            }
            if !comma {
                break;
            }
        }
        Ok(())
    }

    /// Bounds separated by `+`, a trailing `+` allowed. Without
    /// `allow_plus` (`&dyn A`, a function-trait output) there is one.
    pub(super) fn bounds(&mut self, allow_plus: bool) -> PResult<ListId> {
        let mark = self.mark();
        loop {
            let tok = self.tok()?;
            if !self.starts_bound(&tok)? {
                break;
            }
            let bound = self.bound()?;
            self.push_item(bound);
            if !allow_plus || !self.eat_plus()? {
                break;
            }
        }
        Ok(self.finish_list(mark))
    }

    /// The bounds of a bare trait object (PA41) after its first, `first`:
    /// with `allow_plus`, each `+ BOUND` that follows.
    pub(super) fn remaining_bounds(&mut self, first: NodeId, allow_plus: bool) -> PResult<ListId> {
        let mark = self.mark();
        self.push_item(first);
        while allow_plus && self.eat_plus()? {
            let tok = self.tok()?;
            if !self.starts_bound(&tok)? {
                break;
            }
            let bound = self.bound()?;
            self.push_item(bound);
        }
        Ok(self.finish_list(mark))
    }

    /// A plain trait bound over type path `path`, which starts at `lo`.
    pub(super) fn path_bound(&mut self, lo: u32, path: NodeId) -> NodeId {
        self.node(
            lo,
            Kind::Bound {
                maybe: false,
                has_binder: false,
                constness: super::BOUND_PLAIN,
                binders: ListId::EMPTY,
                value: path,
            },
        )
    }

    /// A higher-ranked trait bound whose `for<...>` binder, `binders`,
    /// was read at `lo`.
    pub(super) fn bound_after_binder(&mut self, lo: u32, binders: ListId) -> PResult<NodeId> {
        self.enter()?;
        let bound = self.trait_bound_with(lo, false, Some(binders))?;
        self.leave();
        Ok(bound)
    }

    /// Whether `tok` is an opaque `path` or `ty` fragment, which a bound
    /// takes when it is a path.
    fn is_opaque_type(&self, tok: &super::cursor::Tok) -> bool {
        use super::Fragment as F;
        tok.kind == Some(TokenKind::Opaque)
            && self
                .opaque_at(*tok)
                .is_some_and(|found| matches!(found.fragment, F::Path | F::Ty))
    }

    /// Whether a bound can start at `tok`.
    fn starts_bound(&mut self, tok: &super::cursor::Tok) -> PResult<bool> {
        Ok(tok.is_lifetime()
            || tok.is(Punct::Question)
            || tok.is(Punct::PathSep)
            || tok.is(Punct::OpenParen)
            || tok.is(Punct::Tilde)
            || tok.is_kw(Keyword::For)
            || tok.is_kw(Keyword::Use)
            || tok.is_path_segment()
            || self.is_opaque_type(tok)
            || self.at_maybe_const(tok)?
            || ((tok.is_kw(Keyword::Const) || tok.is_kw(Keyword::Async))
                && self.peek(1)?.is_path_segment()))
    }

    /// One bound: a lifetime, `use<...>`, or a possibly parenthesized,
    /// relaxed (`?`) or higher-ranked trait path.
    fn bound(&mut self) -> PResult<NodeId> {
        self.enter()?;
        let tok = self.tok()?;
        let id = if tok.is_lifetime() {
            self.lifetime_bound(tok)?
        } else if tok.is_kw(Keyword::Use) && self.peek(1)?.is(Punct::Lt) {
            self.precise_capture()?
        } else if tok.is(Punct::OpenParen) {
            // The parentheses belong to the bound's span.
            self.bump()?;
            self.trait_bound(tok.span.lo, true)?
        } else {
            self.trait_bound(tok.span.lo, false)?
        };
        self.leave();
        Ok(id)
    }

    /// Whether `[const]` starts at `tok` (rustc's
    /// `can_begin_maybe_const_bound`).
    fn at_maybe_const(&mut self, tok: &super::cursor::Tok) -> PResult<bool> {
        Ok(tok.is(Punct::OpenBracket)
            && self.peek(1)?.is_kw(Keyword::Const)
            && self.peek(2)?.is(Punct::CloseBracket))
    }

    /// `[for<...>] [[const]|~const|const] [async] [?] PATH`, starting at
    /// `lo`, and the `)` of a parenthesized bound. A relaxed `?` bound
    /// takes no other modifier (rustc's `parse_trait_bound_modifiers`).
    fn trait_bound(&mut self, lo: u32, paren: bool) -> PResult<NodeId> {
        self.trait_bound_with(lo, paren, None)
    }

    /// [`Self::trait_bound`], its binder already read when `binder`.
    fn trait_bound_with(
        &mut self,
        lo: u32,
        paren: bool,
        binder: Option<ListId>,
    ) -> PResult<NodeId> {
        let mut has_binder = binder.is_some();
        let mut binders = binder.unwrap_or(ListId::EMPTY);
        let tok = self.tok()?;
        if binder.is_none() && tok.is_kw(Keyword::For) {
            has_binder = true;
            binders = self.binder()?;
        }
        // `[const]` (rustc 1.98's maybe-const bound), which a `?` cannot
        // follow.
        let tok = self.tok()?;
        let mut constness = super::BOUND_PLAIN;
        if self.at_maybe_const(&tok)? {
            constness = super::BOUND_MAYBE_CONST;
            self.bump()?;
            self.bump()?;
            self.bump()?;
            let after = self.tok()?;
            if after.is(Punct::Question) {
                return Err(self.error_at(after, ErrorKind::ExpectedPathSegment));
            }
        }
        let tok = self.tok()?;
        let maybe = tok.is(Punct::Question);
        if maybe {
            if has_binder {
                return Err(self.error_at(tok, ErrorKind::HigherRankedRelaxed));
            }
            self.bump()?;
            let next = self.tok()?;
            if next.is_kw(Keyword::For) {
                self.binder()?;
                let after = self.tok()?;
                return Err(self.error_at(after, ErrorKind::HigherRankedRelaxed));
            }
        }
        // `~const`, `const` and `async` trait modifiers, which rustc reads
        // before `?` and does not combine with it.
        if !maybe {
            if self.at(Punct::Tilde)? {
                self.bump()?;
                let kw = self.tok()?;
                if !kw.is_kw(Keyword::Const) {
                    return Err(self.error_at(kw, ErrorKind::ExpectedPunctuation));
                }
                self.bump()?;
                constness = super::BOUND_MAYBE_CONST;
            } else {
                let tok = self.tok()?;
                if (tok.is_kw(Keyword::Const) || tok.is_kw(Keyword::Async))
                    && self.peek(1)?.is_path_segment()
                {
                    if tok.is_kw(Keyword::Const) {
                        constness = super::BOUND_CONST;
                    }
                    self.bump()?;
                }
            }
        }
        let tok = self.tok()?;
        if tok.is_lifetime() {
            let kind = if has_binder {
                ErrorKind::HigherRankedLifetime
            } else {
                ErrorKind::RelaxedLifetime
            };
            return Err(self.error_at(tok, kind));
        }
        if !(tok.is_path_segment() || tok.is(Punct::PathSep) || self.is_opaque_type_path(&tok)) {
            return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
        }
        let path = self.path_with(PathStyle::Type)?;
        if paren {
            self.expect(Punct::CloseParen)?;
        }
        Ok(self.node(
            lo,
            Kind::Bound {
                maybe,
                has_binder,
                constness,
                binders,
                value: path,
            },
        ))
    }

    /// `use<T, 'a, Self>` at `use`: names, `Self` and lifetimes.
    fn precise_capture(&mut self) -> PResult<NodeId> {
        let lo = self.bump()?.span.lo;
        self.expect_lt()?;
        let mark = self.mark();
        loop {
            if self.eat_gt()? {
                break;
            }
            let tok = self.tok()?;
            if tok.is_lifetime() {
                self.check_lifetime(tok, false)?;
            } else if !(tok.is_name() || tok.is_kw(Keyword::SelfUpper)) {
                return Err(self.error_at(tok, ErrorKind::ExpectedIdentifier));
            }
            self.bump()?;
            let name = self.node_span(tok.span, Kind::Name);
            self.push_item(name);
            if !self.eat(Punct::Comma)? {
                self.expect_gt()?;
                break;
            }
        }
        let names = self.finish_list(mark);
        Ok(self.node(lo, Kind::PreciseCapture(names)))
    }
}
