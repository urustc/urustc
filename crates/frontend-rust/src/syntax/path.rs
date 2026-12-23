//! Paths (PA5): type paths, expression and pattern paths with turbofish
//! arguments, module paths, qualified paths and generic arguments.
//!
//! A segment with arguments is an `applied` node over its name. A relative
//! path of one plain segment is its name node; any other path is a `path`
//! node. Angle brackets split compound tokens (`<<`, `<-`, `<=`, `<<=`,
//! `>>`, `>=`, `>>=`) in place at the grammar's boundary, so nothing is
//! lexed twice.

use super::cursor::Tok;
use super::error::{ErrorKind, ParseError};
use super::expr::Outer;
use super::parser::{PResult, Parser};
use super::{BlockFlavor, Kind, ListId, NodeId, UnOp};
use crate::lexer::{Keyword, Punct, TokenKind};

/// Which arguments a path's segments take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathStyle {
    /// Expressions and patterns: arguments follow `::` (turbofish).
    Expr,
    /// Types: `<` or `(` right after a segment starts its arguments.
    Type,
    /// The path of a cast type: angle arguments as in a type, no
    /// function-trait arguments, and an argument list that fails to
    /// parse is reported as a comparison or shift after the cast.
    Cast,
    /// Visibility restrictions, macro paths and use paths: no arguments.
    Mod,
}

/// Whether the token starts generic arguments after a segment: `<`, `<<`,
/// `<-`, or `(` when function-trait arguments are allowed.
fn is_args_start(tok: &Tok, paren: bool) -> bool {
    tok.is(Punct::Lt)
        || tok.is(Punct::Shl)
        || tok.is(Punct::LArrow)
        || (paren && tok.is(Punct::OpenParen))
}

impl Parser<'_> {
    /// An expression or pattern path.
    pub(super) fn path(&mut self) -> PResult<NodeId> {
        self.path_with(PathStyle::Expr)
    }

    /// A path of the given style: `a`, `a::b`, `::a::<T>::b`, `A<T>`.
    pub(super) fn path_with(&mut self, style: PathStyle) -> PResult<NodeId> {
        let tok = self.tok()?;
        if tok.kind == Some(TokenKind::Opaque) {
            return self.opaque_path(tok, style);
        }
        let lo = tok.span.lo;
        let absolute = self.eat(Punct::PathSep)?;
        let first = self.path_segment(style)?;
        let plain = matches!(self.kind(first), Kind::Name);
        if !absolute && plain && !self.at(Punct::PathSep)? {
            // The common case: one plain name.
            return Ok(first);
        }
        self.path_rest(lo, absolute, first, plain, style)
    }

    /// The opaque `path` fragment at `tok`, which rustc's path parser
    /// takes whole wherever a path starts. A type or module-style path is
    /// also a `ty` fragment that is a plain path (rustc's
    /// `reparse_metavar_seq` of a `ty` whose kind is a path).
    #[cold]
    #[inline(never)]
    fn opaque_path(&mut self, tok: Tok, style: PathStyle) -> PResult<NodeId> {
        match style {
            PathStyle::Mod => self.opaque_module_path(tok, ErrorKind::ExpectedPathSegment),
            PathStyle::Type if self.is_opaque_type_path(&tok) => self.install_opaque(tok),
            _ => {
                let kinds = [super::Fragment::Path];
                self.opaque_of(tok, &kinds, ErrorKind::ExpectedPathSegment)
            }
        }
    }

    /// The opaque fragment at `tok` as a whole module-style path: an
    /// import path, a visibility's restriction or an item macro's path.
    /// Such a path takes no generic arguments. A fragment that is no path
    /// is the error `kind`.
    #[cold]
    #[inline(never)]
    pub(super) fn opaque_module_path(&mut self, tok: Tok, kind: ErrorKind) -> PResult<NodeId> {
        if !self.is_opaque_type_path(&tok) {
            return Err(self.error_at(tok, kind));
        }
        let path = self.install_opaque(tok)?;
        self.check_plain_path(tok, path)?;
        Ok(path)
    }

    /// Checks that no segment of `path`, installed from the fragment at
    /// `tok`, has generic arguments.
    pub(super) fn check_plain_path(&self, tok: Tok, path: NodeId) -> PResult<()> {
        let plain = match self.kind(path) {
            Kind::Path { segments, .. } => self
                .ast
                .list(segments)
                .iter()
                .all(|&segment| self.ast.nodes()[segment as usize].kind == Kind::Name),
            kind => kind == Kind::Name,
        };
        if !plain {
            return Err(self.error_at(tok, ErrorKind::PathArguments));
        }
        Ok(())
    }

    /// Whether `tok` is an opaque `path` fragment, or a `ty` fragment that
    /// is a plain path.
    pub(super) fn is_opaque_type_path(&self, tok: &Tok) -> bool {
        use super::Fragment as F;
        if tok.kind != Some(TokenKind::Opaque) {
            return false;
        }
        let Some(found) = self.opaque_at(*tok) else {
            return false;
        };
        let super::generated::OpaqueRoot::Nodes { last, .. } = found.root else {
            return false;
        };
        match found.fragment {
            F::Path => true,
            F::Ty => matches!(self.opaque_node(last).kind, Kind::Name | Kind::Path { .. }),
            _ => false,
        }
    }

    /// Whether `tok` is an opaque `path` fragment (rustc's
    /// `is_path_start` of a path metavariable).
    pub(super) fn is_opaque_path(&self, tok: &Tok) -> bool {
        tok.kind == Some(TokenKind::Opaque)
            && self
                .opaque_at(*tok)
                .is_some_and(|found| found.fragment == super::Fragment::Path)
    }

    /// The segments after the first of a path that is not one plain name.
    fn path_rest(
        &mut self,
        lo: u32,
        absolute: bool,
        first: NodeId,
        mut plain: bool,
        style: PathStyle,
    ) -> PResult<NodeId> {
        let mark = self.mark();
        self.push_item(first);
        let mut last = first;
        loop {
            if !self.at(Punct::PathSep)? {
                break;
            }
            let next = self.peek(1)?;
            // rustc's `is_import_coupler`: `::{` and `::*` end a path
            // before the `::`. A macro fragment parses without recovery,
            // so the matcher sees the `::`; elsewhere rustc's
            // `maybe_recover_from_bad_qpath` takes it and reports the
            // missing segment, as below.
            if self.cursor.is_list() && (next.is(Punct::OpenBrace) || next.is(Punct::Star)) {
                break;
            }
            self.bump()?;
            if !next.is_path_segment() {
                return Err(self.error_at(next, ErrorKind::ExpectedPathSegment));
            }
            let segment = self.path_segment(style)?;
            plain &= matches!(self.kind(segment), Kind::Name);
            self.push_item(segment);
            last = segment;
        }
        self.check_trailing_angles(style, last)?;
        Ok(self.finish_path(lo, absolute, mark, plain))
    }

    /// rustc's `check_trailing_angle_brackets` after an expression path:
    /// a segment with angle arguments followed by `>` or `>>` and `::`, as
    /// in `Vec::<u8>>::new()`, is an unmatched angle bracket, reported at
    /// the `>`. (rustc skips any run of `>` tokens; a run of two or more
    /// before `::` is no expression either, so one token decides.)
    #[inline(always)]
    fn check_trailing_angles(&mut self, style: PathStyle, last: NodeId) -> PResult<()> {
        if style != PathStyle::Expr || !matches!(self.kind(last), Kind::Applied { .. }) {
            return Ok(());
        }
        let tok = self.tok()?;
        if (tok.is(Punct::Gt) || tok.is(Punct::Shr)) && self.peek(1)?.is(Punct::PathSep) {
            return Err(self.error_at(tok, ErrorKind::UnmatchedAngle));
        }
        Ok(())
    }

    /// The node of the segments pushed since `mark`: the name itself for a
    /// relative path of one plain segment, otherwise a `path` node.
    pub(super) fn finish_path(
        &mut self,
        lo: u32,
        absolute: bool,
        mark: usize,
        plain: bool,
    ) -> NodeId {
        if !absolute && plain && self.mark() == mark + 1 {
            let name = self.pop_item();
            return name;
        }
        let segments = self.finish_list(mark);
        self.node(lo, Kind::Path { absolute, segments })
    }

    /// One segment name and the arguments its style allows.
    fn path_segment(&mut self, style: PathStyle) -> PResult<NodeId> {
        let tok = self.tok()?;
        if !tok.is_path_segment() {
            return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
        }
        self.bump()?;
        let name = self.node_span(tok.span, Kind::Name);
        let next = self.tok()?;
        let args_start = match style {
            PathStyle::Mod => false,
            PathStyle::Expr => next.is(Punct::PathSep) && is_args_start(&self.peek(1)?, true),
            PathStyle::Type => {
                is_args_start(&next, true)
                    || (next.is(Punct::PathSep) && is_args_start(&self.peek(1)?, true))
            }
            PathStyle::Cast => {
                is_args_start(&next, false)
                    || (next.is(Punct::PathSep) && is_args_start(&self.peek(1)?, false))
            }
        };
        if !args_start {
            return Ok(name);
        }
        self.eat(Punct::PathSep)?;
        let open = self.tok()?;
        let paren = open.is(Punct::OpenParen);
        let (args, output) = if paren {
            self.fn_trait_args()?
        } else {
            self.eat_lt()?;
            let args = if style == PathStyle::Cast {
                // rustc reparses `x as T < y` as a comparison when `T<...`
                // is no type.
                self.generic_args().map_err(|error| {
                    if error.kind.is_lexical() {
                        error
                    } else {
                        ParseError::new(open.span.lo, ErrorKind::CastLess)
                    }
                })?
            } else {
                self.generic_args()?
            };
            (args, None)
        };
        Ok(self.node(
            tok.span.lo,
            Kind::Applied {
                base: name,
                args,
                output,
                paren,
            },
        ))
    }

    /// `(A, B) -> C` arguments of a function trait, at `(`.
    fn fn_trait_args(&mut self) -> PResult<(ListId, Option<NodeId>)> {
        self.expect(Punct::OpenParen)?;
        let mark = self.mark();
        loop {
            if self.eat(Punct::CloseParen)? {
                break;
            }
            let arg = self.ty()?;
            self.push_item(arg);
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseParen)?;
                break;
            }
        }
        let args = self.finish_list(mark);
        let output = if self.eat(Punct::RArrow)? {
            Some(self.ty_no_plus()?)
        } else {
            None
        };
        Ok((args, output))
    }

    /// The arguments after `<`, through the closing `>`.
    pub(super) fn generic_args(&mut self) -> PResult<ListId> {
        let mark = self.mark();
        loop {
            if self.eat_gt()? {
                break;
            }
            let arg = self.generic_arg(true)?;
            self.push_item(arg);
            if !self.eat(Punct::Comma)? {
                self.expect_gt()?;
                break;
            }
        }
        Ok(self.finish_list(mark))
    }

    /// A generic argument: a lifetime, a const argument (literal, negated
    /// literal or block), a type, or with `constraints` an associated item
    /// constraint `Name = Type` / `Name: Bounds`. A name is a type path
    /// here; resolution decides whether it denotes a constant.
    pub(super) fn generic_arg(&mut self, constraints: bool) -> PResult<NodeId> {
        let tok = self.tok()?;
        if tok.is_lifetime() && constraints {
            self.check_lifetime(tok, false)?;
            self.bump()?;
            return Ok(self.node_span(tok.span, Kind::Name));
        }
        if tok.is_literal() {
            return self.literal();
        }
        if self.is_opaque_const_arg(&tok) {
            return self.opaque_const_arg(tok);
        }
        if tok.is(Punct::Minus) {
            self.bump()?;
            let operand = self.tok()?;
            if !matches!(operand.kind, Some(TokenKind::Integer | TokenKind::Float)) {
                return Err(self.error_at(tok, ErrorKind::NegativePattern));
            }
            let operand = self.literal()?;
            return Ok(self.node(
                tok.span.lo,
                Kind::Unary {
                    op: UnOp::Negate,
                    operand,
                },
            ));
        }
        if tok.is(Punct::OpenBrace) {
            return self.block(tok.span.lo, BlockFlavor::Plain, Outer::NONE);
        }
        let ty = self.ty()?;
        if !constraints {
            return Ok(ty);
        }
        let next = self.tok()?;
        let simple = match self.kind(ty) {
            Kind::Name => true,
            Kind::Path {
                absolute: false,
                segments,
            } => self.ast.list(segments).len() == 1,
            _ => false,
        };
        if !(simple && (next.is(Punct::Eq) || next.is(Punct::Colon))) {
            return Ok(ty);
        }
        self.bump()?;
        let (eq, bounds) = if next.is(Punct::Eq) {
            (Some(self.ty()?), ListId::EMPTY)
        } else {
            (None, self.bounds(true)?)
        };
        let lo = self.lo(ty);
        Ok(self.node(
            lo,
            Kind::Constraint {
                target: ty,
                eq,
                bounds,
            },
        ))
    }

    /// Whether `tok` is an opaque `expr`, `literal` or `block` fragment,
    /// which rustc takes as a const argument (`can_begin_const_arg`).
    pub(super) fn is_opaque_const_arg(&self, tok: &Tok) -> bool {
        use super::Fragment as F;
        tok.kind == Some(TokenKind::Opaque)
            && self
                .opaque_at(*tok)
                .is_some_and(|found| matches!(found.fragment, F::Expr | F::Literal | F::Block))
    }

    /// The opaque const argument at `tok`: a block, a literal, a negated
    /// literal or a name (rustc's `expr_is_valid_const_arg`), which
    /// resolution takes as an unforwarded one. The course rejects any
    /// other forwarded expression, a longer path included, as a missing
    /// path segment where rustc asks for braces.
    #[cold]
    #[inline(never)]
    fn opaque_const_arg(&mut self, tok: Tok) -> PResult<NodeId> {
        let arg = self.install_opaque(tok)?;
        let mut node = arg;
        while let Kind::Attributed { owned, .. } = self.kind(node) {
            node = owned;
        }
        let literal = |kind| matches!(kind, Kind::Literal(_) | Kind::DeferredLiteral(_));
        let valid = match self.kind(node) {
            Kind::Block { flavor, .. } => {
                matches!(flavor, BlockFlavor::Plain | BlockFlavor::Unsafe)
            }
            Kind::Label { body, .. } => matches!(self.kind(body), Kind::Block { .. }),
            Kind::Unary {
                op: UnOp::Negate,
                operand,
            } => literal(self.kind(operand)),
            Kind::Name => true,
            kind => literal(kind),
        };
        if !valid {
            return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
        }
        Ok(arg)
    }

    /// `<TYPE [as TRAIT]>::segment::...`, at `<` or `<<`. The segments after
    /// `>::` take arguments of `style`.
    pub(super) fn qualified_path(&mut self, style: PathStyle) -> PResult<NodeId> {
        let lo = self.tok()?.span.lo;
        self.eat_lt()?;
        let ty = self.ty()?;
        let trait_path = if self.eat_kw(Keyword::As)? {
            Some(self.path_with(PathStyle::Type)?)
        } else {
            None
        };
        self.expect_gt()?;
        self.expect(Punct::PathSep)?;
        let rest_lo = self.tok()?.span.lo;
        let mark = self.mark();
        let mut plain = true;
        loop {
            let segment = self.path_segment(style)?;
            plain &= matches!(self.kind(segment), Kind::Name);
            self.push_item(segment);
            if !(self.at(Punct::PathSep)? && self.peek(1)?.is_path_segment()) {
                self.check_trailing_angles(style, segment)?;
                break;
            }
            self.bump()?;
        }
        let rest = self.finish_path(rest_lo, false, mark, plain);
        Ok(self.node(
            lo,
            Kind::Qualified {
                ty,
                trait_path,
                rest,
            },
        ))
    }

    // ----- angle brackets -------------------------------------------------

    /// Consumes one `<`, splitting `<<`, `<-`, `<=` or `<<=`.
    pub(super) fn eat_lt(&mut self) -> PResult<bool> {
        let tok = self.tok()?;
        let rest = match tok.kind {
            Some(TokenKind::Punct(Punct::Lt)) => {
                self.bump()?;
                return Ok(true);
            }
            Some(TokenKind::Punct(Punct::Shl)) => Punct::Lt,
            Some(TokenKind::Punct(Punct::LArrow)) => Punct::Minus,
            Some(TokenKind::Punct(Punct::Le)) => Punct::Eq,
            Some(TokenKind::Punct(Punct::ShlEq)) => Punct::Le,
            _ => return Ok(false),
        };
        self.cursor.split(tok.span.lo + 1, TokenKind::Punct(rest));
        Ok(true)
    }

    /// Consumes `<` (or the first `<` of a compound) or reports "expected
    /// punctuation".
    pub(super) fn expect_lt(&mut self) -> PResult<()> {
        if self.eat_lt()? {
            return Ok(());
        }
        let tok = self.tok()?;
        Err(self.error_at(tok, ErrorKind::ExpectedPunctuation))
    }

    /// Consumes one `>`, splitting `>>`, `>=` or `>>=`.
    pub(super) fn eat_gt(&mut self) -> PResult<bool> {
        let tok = self.tok()?;
        let rest = match tok.kind {
            Some(TokenKind::Punct(Punct::Gt)) => {
                self.bump()?;
                return Ok(true);
            }
            Some(TokenKind::Punct(Punct::Shr)) => Punct::Gt,
            Some(TokenKind::Punct(Punct::Ge)) => Punct::Eq,
            Some(TokenKind::Punct(Punct::ShrEq)) => Punct::Ge,
            _ => return Ok(false),
        };
        self.cursor.split(tok.span.lo + 1, TokenKind::Punct(rest));
        Ok(true)
    }

    /// Consumes `>` (or the first `>` of a compound) or reports "expected
    /// punctuation".
    pub(super) fn expect_gt(&mut self) -> PResult<()> {
        if self.eat_gt()? {
            return Ok(());
        }
        let tok = self.tok()?;
        Err(self.error_at(tok, ErrorKind::ExpectedPunctuation))
    }
}
