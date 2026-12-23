//! Blocks and statements.

use super::cursor::Tok;
use super::error::{ErrorKind, ParseError};
use super::expr::{Outer, Res};
use super::generated::OpaqueStmt;
use super::item::ItemOwner;
use super::parser::{PResult, Parser};
use super::{BlockFlavor, Kind, LetStmt, NodeId, UnOp};
use crate::lexer::{Keyword, Punct, TokenKind};

impl Parser<'_> {
    /// `{ statements [tail] }` at the current `{`; the node starts at `lo`
    /// (an `unsafe`, `const` or `async` keyword, or the brace). Its
    /// statements inherit `outer` from the expression containing it. In a
    /// crate, inner attributes after the brace make the block their owner.
    pub(super) fn block(&mut self, lo: u32, flavor: BlockFlavor, outer: Outer) -> PResult<NodeId> {
        let tok = self.tok()?;
        if tok.kind == Some(TokenKind::Opaque) {
            return self.opaque_block(lo, flavor, tok);
        }
        self.enter()?;
        let start = self.next_id();
        self.expect(Punct::OpenBrace)?;
        let inner = self.inner_attributes()?;
        let saved = std::mem::replace(&mut self.outer, outer);
        let mark = self.mark();
        let mut tail = None;
        loop {
            let attrs = self.outer_attributes()?;
            let tok = self.tok()?;
            let stmt_lo = if attrs.is_empty() {
                tok.span.lo
            } else {
                attrs.first_lo
            };
            if tok.is(Punct::CloseBrace) {
                if !attrs.is_empty() {
                    return Err(self.error_at(tok, ErrorKind::ExpectedStatement));
                }
                self.bump()?;
                break;
            }
            if tok.is(Punct::Semi) {
                if !attrs.is_empty() {
                    return Err(self.error_at(tok, ErrorKind::ExpectedStatement));
                }
                self.bump()?;
                let empty = self.node(tok.span.lo, Kind::EmptyStatement);
                self.push_item(empty);
                continue;
            }
            if tok.kind == Some(TokenKind::Opaque)
                && let Some(stmt) = self.opaque_statement(tok, attrs, Some(Punct::CloseBrace))?
            {
                match stmt {
                    OpaqueStmt::Stmt(stmt) => self.push_item(stmt),
                    OpaqueStmt::Tail(expr) => {
                        self.bump()?;
                        tail = Some(expr);
                        break;
                    }
                }
                continue;
            }
            if tok.is_kw(Keyword::Let) || self.at_super_let(tok)? {
                let start = self.next_id();
                let stmt = self.let_stmt()?;
                let stmt = self.attributed(attrs, start, stmt);
                self.push_item(stmt);
                continue;
            }
            if self.is_crate() && self.at_block_item()? {
                let item = self.item(ItemOwner::Block, attrs)?;
                self.push_item(item);
                continue;
            }
            if tok.is_eof() && !attrs.is_empty() {
                return Err(self.error_at(tok, ErrorKind::ExpectedStatement));
            }
            let res = Res::statement(tok.span.lo);
            let expr = self.statement_expr(res, attrs)?.id;
            let next = self.tok()?;
            if next.is(Punct::Semi) {
                self.bump()?;
                let stmt = self.node(stmt_lo, Kind::Statement { expr, semi: true });
                self.push_item(stmt);
            } else if next.is(Punct::CloseBrace) {
                self.bump()?;
                tail = Some(expr);
                break;
            } else if self.is_complete(expr, res) {
                let span = self.ast.node(expr).span;
                let stmt = self.node_span(span, Kind::Statement { expr, semi: false });
                self.push_item(stmt);
            } else {
                return Err(self.error_at(next, ErrorKind::StatementEnd));
            }
        }
        let stmts = self.finish_list(mark);
        self.outer = saved;
        self.leave();
        let block = self.node(
            lo,
            Kind::Block {
                flavor,
                stmts,
                tail,
            },
        );
        Ok(self.attributed(inner, start, block))
    }

    /// The opaque `block` fragment at `tok` as a block of `flavor` that
    /// starts at `lo`. rustc's `parse_block_common` takes the fragment
    /// whole; an `unsafe` block is an error (rustc's `parse_expr_block`).
    #[cold]
    #[inline(never)]
    fn opaque_block(&mut self, lo: u32, flavor: BlockFlavor, tok: Tok) -> PResult<NodeId> {
        let kinds = [super::Fragment::Block];
        if flavor == BlockFlavor::Unsafe {
            return Err(self.error_at(tok, ErrorKind::OpaqueFragment));
        }
        let id = self.opaque_of(tok, &kinds, ErrorKind::OpaqueFragment)?;
        if flavor != BlockFlavor::Plain {
            let node = &mut self.ast.nodes[id.index() as usize];
            if let Kind::Block { stmts, tail, .. } = node.kind {
                node.kind = Kind::Block {
                    flavor,
                    stmts,
                    tail,
                };
                node.span.lo = lo;
            }
        }
        Ok(id)
    }

    /// Whether `tok` is an opaque `block` fragment, which rustc's parser
    /// takes where a block's `{` may stand (`is_metavar_block`).
    pub(super) fn is_opaque_block(&self, tok: &Tok) -> bool {
        tok.kind == Some(TokenKind::Opaque)
            && self
                .opaque_at(*tok)
                .is_some_and(|found| found.fragment == super::Fragment::Block)
    }

    /// A block that takes no inner attributes: an `if` or `else` branch,
    /// or the block of `let ... else` (rustc's `parse_block`, as opposed
    /// to `parse_inner_attrs_and_block`). The error is at the last inner
    /// attribute, once the block is parsed.
    pub(super) fn branch_block(&mut self, lo: u32, outer: Outer) -> PResult<NodeId> {
        let block = self.block(lo, BlockFlavor::Plain, outer)?;
        if let Kind::Attributed { end, .. } = self.kind(block) {
            return Err(self.inner_attribute_error(end));
        }
        Ok(block)
    }

    #[cold]
    #[inline(never)]
    fn inner_attribute_error(&self, end: u32) -> ParseError {
        let last = self.ast.attr_captures[end as usize - 1].span.lo;
        ParseError::new(last, ErrorKind::InnerAttributeNotPermitted)
    }

    /// One statement of a `stmt` macro fragment (rustc's `parse_stmt`
    /// without its trailing `;`): an empty statement, a `let` statement,
    /// an item, or an expression wrapped in a statement node.
    pub(super) fn stmt_fragment(&mut self) -> PResult<NodeId> {
        let attrs = self.outer_attributes()?;
        let tok = self.tok()?;
        if tok.is(Punct::Semi) || tok.is_eof() || tok.is(Punct::CloseBrace) {
            if !attrs.is_empty() {
                return Err(self.error_at(tok, ErrorKind::ExpectedStatement));
            }
            if tok.is(Punct::Semi) {
                self.bump()?;
                return Ok(self.node(tok.span.lo, Kind::EmptyStatement));
            }
        }
        if tok.is_kw(Keyword::Let) || self.at_super_let(tok)? {
            let start = self.next_id();
            let stmt = self.let_stmt_with(false)?;
            return Ok(self.attributed(attrs, start, stmt));
        }
        let opaque_item = tok.kind == Some(TokenKind::Opaque)
            && self.opaque_at(tok).is_some_and(|found| {
                matches!(found.fragment, super::Fragment::Item | super::Fragment::Vis)
            });
        if opaque_item || self.at_block_item()? {
            let item = self.item(ItemOwner::Block, attrs)?;
            // The block that takes the fragment is checked like an `item`
            // fragment's owner.
            let mut node = item;
            while let Kind::Attributed { owned, .. } = self.kind(node) {
                node = owned;
            }
            let offset = self.lo(node);
            if let Some(unfit) = self.ast.unfit.last_mut()
                && unfit.node == node.index()
            {
                unfit.late = true;
                unfit.offset = offset;
            }
            return Ok(item);
        }
        let res = Res::statement(tok.span.lo);
        let expr = self.statement_expr(res, attrs)?.id;
        let span = self.ast.node(expr).span;
        Ok(self.node_span(span, Kind::Statement { expr, semi: false }))
    }

    /// Whether the statement at the current token is an item, as rustc's
    /// `parse_stmt_without_recovery` decides: a path start is an
    /// expression unless it begins `union NAME`, `auto trait`,
    /// `macro_rules!` or `macro NAME`; `const`, `unsafe`, `async` and
    /// `static` start blocks and closures as expressions.
    #[inline(always)]
    pub(super) fn at_block_item(&mut self) -> PResult<bool> {
        let tok = self.tok()?;
        let next = self.peek(1)?;
        let closure =
            |t: &super::cursor::Tok| t.is(Punct::Or) || t.is(Punct::OrOr) || t.is_kw(Keyword::Move);
        Ok(match tok.kind {
            Some(TokenKind::Ident) => match tok.kw {
                None => match self.spelling(tok) {
                    // `union` before a reserved word, as in `union as u8`,
                    // is an expression.
                    b"union" => next.is_name(),
                    b"auto" => next.is_kw(Keyword::Trait),
                    b"macro_rules" => next.is(Punct::Not),
                    // A `safe` function or static, whose qualifier needs a
                    // foreign declaration (the item checks).
                    b"safe" => next.is_kw(Keyword::Fn) || next.is_kw(Keyword::Static),
                    _ => false,
                },
                Some(kw) => match kw {
                    Keyword::Fn
                    | Keyword::Pub
                    | Keyword::Struct
                    | Keyword::Enum
                    | Keyword::Trait
                    | Keyword::Impl
                    | Keyword::Type
                    | Keyword::Mod
                    | Keyword::Use
                    | Keyword::Extern
                    | Keyword::Final => true,
                    // A `macro` item (`decl_macro`): the reserved word
                    // starts no expression.
                    Keyword::Macro => next.is_name(),
                    Keyword::Static => !closure(&next),
                    Keyword::Const => {
                        !(next.is(Punct::OpenBrace)
                            || closure(&next)
                            || self.is_opaque_block(&next))
                    }
                    Keyword::Unsafe => !next.is(Punct::OpenBrace),
                    Keyword::Async => {
                        next.is_kw(Keyword::Fn)
                            || next.is_kw(Keyword::Unsafe)
                            || next.is_kw(Keyword::Extern)
                    }
                    _ => false,
                },
            },
            _ => false,
        })
    }

    /// `let PAT [: TYPE] [= INIT [else BLOCK]];`
    pub(super) fn let_stmt(&mut self) -> PResult<NodeId> {
        self.let_stmt_with(true)
    }

    /// Whether the statement at `tok` is a `super let` (rustc's
    /// `parse_stmt_without_recovery`: `super` before `let`; type
    /// checking gates it at the keyword).
    pub(super) fn at_super_let(&mut self, tok: super::cursor::Tok) -> PResult<bool> {
        Ok(tok.is_kw(Keyword::Super) && self.peek(1)?.is_kw(Keyword::Let))
    }

    /// A `let` or `super let` statement, with or without its `;` (a
    /// `stmt` macro fragment leaves it to the matcher). A `super let`
    /// statement starts at `super`.
    #[inline(always)]
    fn let_stmt_with(&mut self, semi: bool) -> PResult<NodeId> {
        let first = self.bump()?;
        let super_let = first.is_kw(Keyword::Super);
        if super_let {
            self.bump()?;
        }
        let lo = first.span.lo;
        let let_error = |kind| super::ParseError::new(lo, kind);
        let pat = self.pattern_let()?;
        // rustc rejects a comma after a `let` pattern even where no `;`
        // follows (a `stmt` macro fragment): `let a, b` is a missing tuple.
        if !semi && self.tok()?.is(Punct::Comma) {
            let tok = self.tok()?;
            return Err(self.error_at(tok, ErrorKind::ExpectedPunctuation));
        }
        let ty = if self.eat(Punct::Colon)? {
            Some(self.ty()?)
        } else {
            None
        };
        let init = if self.eat(Punct::Eq)? {
            Some(self.expr()?)
        } else {
            None
        };
        let els = if self.tok()?.is_kw(Keyword::Else) {
            let Some(init) = init else {
                return Err(let_error(ErrorKind::LetElseInit));
            };
            if matches!(self.owned_kind(init), Kind::Binary { op, .. } if op.is_lazy()) {
                return Err(let_error(ErrorKind::LetElseLazy));
            }
            if self.ends_with_brace(init) {
                return Err(let_error(ErrorKind::LetElseBrace));
            }
            self.bump()?;
            let block_lo = self.tok()?.span.lo;
            // rustc parses the else block at statement level, under the
            // enclosing block's restrictions.
            let outer = self.outer;
            Some(self.branch_block(block_lo, outer)?)
        } else {
            None
        };
        if semi {
            self.expect(Punct::Semi)?;
        }
        let stmt = self.ast.push_let(LetStmt {
            pat,
            ty,
            init,
            els,
            super_let,
        });
        Ok(self.node(lo, Kind::Let(stmt)))
    }

    /// Whether the expression's last token is a `}` that closes a block,
    /// a struct expression or a brace-delimited macro invocation (rustc's
    /// `expr_trailing_brace`).
    fn ends_with_brace(&self, mut id: NodeId) -> bool {
        loop {
            id = match self.kind(id) {
                Kind::Attributed { owned, .. } => owned,
                Kind::Unary { op, operand } if !matches!(op, UnOp::Try | UnOp::Await) => operand,
                Kind::Binary { right, .. } => right,
                Kind::Break {
                    value: Some(value), ..
                }
                | Kind::Return(Some(value))
                | Kind::Yield(Some(value))
                | Kind::LetCondition { value, .. } => value,
                Kind::Range { end: Some(end), .. } => end,
                Kind::Closure { body, .. } => body,
                Kind::ConstClosure(closure) => closure,
                Kind::Block { .. }
                | Kind::For { .. }
                | Kind::If { .. }
                | Kind::Loop(_)
                | Kind::Match { .. }
                | Kind::Struct { .. }
                | Kind::TryBlock(_)
                | Kind::While { .. }
                | Kind::Label { .. } => return true,
                Kind::Macro { capture, .. } => {
                    return self.ast.capture(capture).delim() == crate::tree::Delim::Brace;
                }
                _ => return false,
            };
        }
    }
}
