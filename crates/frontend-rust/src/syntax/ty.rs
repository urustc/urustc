//! Types: paths with generic arguments, qualified paths, grouped, tuple,
//! slice and array types, references, raw pointers, function pointers,
//! `dyn`/`impl` bounds, `_`, `!` and macro types.

use super::cursor::Tok;
use super::error::ErrorKind;
use super::parser::{PResult, Parser};
use super::path::PathStyle;
use super::{FieldDef, FnType, Kind, ListId, NodeId, OptSpan, PatFlavor, TyFlavor, Vis};
use crate::lexer::{Keyword, Punct, TokenKind};

impl Parser<'_> {
    /// Whether identifier `tok` is edition 2015's contextual `dyn` that
    /// starts a trait object type (PA41): a bound's start follows that
    /// does not continue a path (rustc's `is_explicit_dyn_type`:
    /// `dyn::Value` is a path, `dyn Trait` a type).
    fn dyn_2015(&mut self, tok: &Tok) -> PResult<bool> {
        if !self.cursor.idents_2015()
            || tok.kind != Some(TokenKind::Ident)
            || &self.src[tok.span.range()] != "dyn"
        {
            return Ok(false);
        }
        let next = self.peek(1)?;
        Ok(next.is_path_segment()
            || next.is_lifetime()
            || next.is(Punct::Question)
            || next.is(Punct::OpenParen)
            || next.is_kw(Keyword::For))
    }

    /// A type in which a trait type may take several `+` bounds.
    pub(super) fn ty(&mut self) -> PResult<NodeId> {
        Ok(self.ty_full(true, PathStyle::Type)?.0)
    }

    /// A type whose trait type takes one bound: after `&` or `*`, and a
    /// function-pointer or function-trait result.
    pub(super) fn ty_no_plus(&mut self) -> PResult<NodeId> {
        Ok(self.ty_full(false, PathStyle::Type)?.0)
    }

    /// The type after `as`, and whether it ends in a path without
    /// arguments, after which `<` would start generic arguments.
    pub(super) fn cast_ty(&mut self) -> PResult<(NodeId, bool)> {
        self.ty_full(false, PathStyle::Cast)
    }

    /// Whether a type can start at `tok`.
    pub(super) fn starts_type(&self, tok: &Tok) -> bool {
        use Keyword::*;
        match tok.kind {
            Some(TokenKind::Opaque) => true,
            Some(TokenKind::Punct(punct)) => matches!(
                punct,
                Punct::OpenParen
                    | Punct::OpenBracket
                    | Punct::And
                    | Punct::AndAnd
                    | Punct::Star
                    | Punct::Not
                    | Punct::Lt
                    | Punct::Shl
                    | Punct::PathSep
            ),
            Some(TokenKind::Ident) => match tok.kw {
                None => true,
                Some(kw) => {
                    kw.is_path_segment()
                        || matches!(kw, Underscore | Fn | Unsafe | Extern | For | Dyn | Impl)
                }
            },
            Some(TokenKind::RawIdent) => tok.kw.is_none(),
            _ => false,
        }
    }

    fn ty_full(&mut self, allow_plus: bool, style: PathStyle) -> PResult<(NodeId, bool)> {
        self.enter()?;
        let tok = self.tok()?;
        let lo = tok.span.lo;
        if tok.kind == Some(TokenKind::Opaque) {
            use super::Fragment as F;
            let ty = if self.is_opaque_path(&tok) && self.peek(1)?.is(Punct::Not) {
                // A path fragment names a type macro (rustc's
                // `parse_path_start_ty`).
                let path = self.install_opaque(tok)?;
                let mac = self.macro_after_path(lo, path)?;
                self.ast.macro_pos.push((mac.index(), super::MacroPos::Ty));
                mac
            } else {
                // A literal is no type path (course diagnostic).
                let kind = match self.opaque_at(tok) {
                    Some(found) if found.fragment == F::Literal => ErrorKind::ExpectedPathSegment,
                    _ => ErrorKind::OpaqueFragment,
                };
                self.opaque_of(tok, &[F::Ty, F::Path], kind)?
            };
            self.leave();
            return Ok((ty, false));
        }
        let inner_style = if style == PathStyle::Cast {
            PathStyle::Cast
        } else {
            PathStyle::Type
        };
        let ty = if tok.is(Punct::OpenParen) {
            self.bump()?;
            if self.eat(Punct::CloseParen)? {
                (self.type_node(lo, TyFlavor::Tuple, ListId::EMPTY), false)
            } else {
                let first = self.ty()?;
                if self.eat(Punct::CloseParen)? {
                    (self.node(lo, Kind::Group(first)), false)
                } else {
                    self.expect(Punct::Comma)?;
                    let mark = self.mark();
                    self.push_item(first);
                    while !self.eat(Punct::CloseParen)? {
                        let item = self.ty()?;
                        self.push_item(item);
                        if !self.eat(Punct::Comma)? {
                            self.expect(Punct::CloseParen)?;
                            break;
                        }
                    }
                    let children = self.finish_list(mark);
                    (self.type_node(lo, TyFlavor::Tuple, children), false)
                }
            }
        } else if tok.is(Punct::OpenBracket) {
            self.bump()?;
            let mark = self.mark();
            let element = self.ty()?;
            self.push_item(element);
            let flavor = if self.eat(Punct::Semi)? {
                let len = self.expr()?;
                self.push_item(len);
                TyFlavor::Array
            } else {
                TyFlavor::Slice
            };
            self.expect(Punct::CloseBracket)?;
            let children = self.finish_list(mark);
            (self.type_node(lo, flavor, children), false)
        } else if tok.is(Punct::And) || tok.is(Punct::AndAnd) {
            self.bump_and()?;
            let mark = self.mark();
            let lifetime = self.tok()?;
            if lifetime.is_lifetime() {
                self.check_lifetime(lifetime, false)?;
                self.bump()?;
                let name = self.node(lifetime.span.lo, Kind::Name);
                self.push_item(name);
            }
            let flavor = if self.eat_kw(Keyword::Mut)? {
                TyFlavor::RefMut
            } else {
                TyFlavor::Ref
            };
            let (inner, ends_in_path) = self.ty_full(false, inner_style)?;
            self.push_item(inner);
            let children = self.finish_list(mark);
            (self.type_node(lo, flavor, children), ends_in_path)
        } else if tok.is(Punct::Star) {
            self.bump()?;
            let qualifier = self.tok()?;
            let flavor = if qualifier.is_kw(Keyword::Const) {
                TyFlavor::PointerConst
            } else if qualifier.is_kw(Keyword::Mut) {
                TyFlavor::PointerMut
            } else {
                return Err(self.error_at(qualifier, ErrorKind::PointerMutability));
            };
            self.bump()?;
            let mark = self.mark();
            let (inner, ends_in_path) = self.ty_full(false, inner_style)?;
            self.push_item(inner);
            let children = self.finish_list(mark);
            (self.type_node(lo, flavor, children), ends_in_path)
        } else if tok.is_kw(Keyword::Underscore) {
            self.bump()?;
            (self.node(lo, Kind::InferType), false)
        } else if tok.is(Punct::Not) {
            self.bump()?;
            (self.node(lo, Kind::NeverType), false)
        } else if tok.is_kw(Keyword::For) {
            // A binder starts a function pointer type, or else a bare
            // higher-ranked trait object (rustc's `parse_ty_common`, PA41:
            // `for<'a> Fn(&'a u8)`).
            let binders = self.binder()?;
            let next = self.tok()?;
            if next.is_kw(Keyword::Fn) || next.is_kw(Keyword::Unsafe) || next.is_kw(Keyword::Extern)
            {
                (self.fn_type(lo, Some(binders))?, false)
            } else {
                let first = self.bound_after_binder(lo, binders)?;
                (self.bare_object(lo, first, allow_plus)?, false)
            }
        } else if tok.is_kw(Keyword::Fn) || tok.is_kw(Keyword::Unsafe) || tok.is_kw(Keyword::Extern)
        {
            (self.fn_type(lo, None)?, false)
        } else if tok.is_kw(Keyword::Dyn) || tok.is_kw(Keyword::Impl) || self.dyn_2015(&tok)? {
            self.bump()?;
            let bounds = self.bounds(allow_plus)?;
            if bounds == ListId::EMPTY {
                return Err(self.error_at(tok, ErrorKind::TraitTypeBound));
            }
            let is_impl = tok.is_kw(Keyword::Impl);
            (self.node(lo, Kind::TraitType { is_impl, bounds }), false)
        } else if tok.is(Punct::Lt) || tok.is(Punct::Shl) {
            (self.qualified_path(inner_style)?, false)
        } else if tok.is_path_segment() || tok.is(Punct::PathSep) {
            let path = self.path_with(style)?;
            if self.at(Punct::Not)? {
                let mac = self.macro_after_path(lo, path)?;
                self.ast.macro_pos.push((mac.index(), super::MacroPos::Ty));
                (mac, false)
            } else {
                let ends_in_path = match self.kind(path) {
                    Kind::Name => true,
                    Kind::Path { segments, .. } => {
                        let last = *self.ast.list(segments).last().expect("a path has segments");
                        self.ast.nodes()[last as usize].kind == Kind::Name
                    }
                    _ => false,
                };
                if allow_plus && style != PathStyle::Cast && self.at(Punct::Plus)? {
                    // `PATH + BOUNDS` is a bare trait object (rustc's
                    // `parse_remaining_bounds_path`, PA41).
                    let first = self.path_bound(lo, path);
                    (self.bare_object(lo, first, true)?, false)
                } else {
                    (path, ends_in_path)
                }
            }
        } else {
            return Err(self.error_at(tok, ErrorKind::ExpectedPathSegment));
        };
        self.leave();
        Ok(ty)
    }

    /// A trait object written without `dyn` whose first bound is `first`
    /// (PA41), which [`super::Ast::bare_objects`] records.
    fn bare_object(&mut self, lo: u32, first: NodeId, allow_plus: bool) -> PResult<NodeId> {
        let bounds = self.remaining_bounds(first, allow_plus)?;
        let ty = self.node(
            lo,
            Kind::TraitType {
                is_impl: false,
                bounds,
            },
        );
        self.ast.bare_objects.push(ty.index());
        Ok(ty)
    }

    fn type_node(&mut self, lo: u32, flavor: TyFlavor, children: ListId) -> NodeId {
        self.node(lo, Kind::Type { flavor, children })
    }

    /// A builtin `pattern_type!`'s input (PA31, rustc's
    /// `pattern_type::parse_pat_ty`): `TYPE is !null`, a
    /// [`TyFlavor::NotNull`] type node over the base, or `TYPE is RANGES`
    /// (PA32), a [`TyFlavor::PatRange`] node over the base and the range
    /// pattern. The reference takes a range or exactly two range
    /// alternatives (a leading `|` makes an alternative of one): another
    /// count is reported at the pattern, then another alternative at
    /// itself, before the pattern's end.
    pub(super) fn pattern_type(&mut self) -> PResult<NodeId> {
        let lo = self.tok()?.span.lo;
        let mark = self.mark();
        let base = self.ty()?;
        self.push_item(base);
        let is = self.tok()?;
        if is.is_eof() {
            return Err(self.error_at(is, ErrorKind::PatternTypeEnd));
        }
        if !(is.kind == Some(TokenKind::Ident) && &self.src[is.span.range()] == "is") {
            return Err(self.error_at(is, ErrorKind::PatternTypeIs));
        }
        self.bump()?;
        let tok = self.tok()?;
        if tok.is_eof() {
            return Err(self.error_at(tok, ErrorKind::PatternTypePattern));
        }
        let flavor = if tok.is(Punct::Not) {
            self.bump()?;
            let null = self.tok()?;
            if !(null.kind == Some(TokenKind::Ident) && &self.src[null.span.range()] == "null") {
                return Err(self.error_at(null, ErrorKind::PatternTypeNull));
            }
            self.bump()?;
            TyFlavor::NotNull
        } else {
            // An alternative missing at the input's end is the reference's
            // "expected pattern" (`T is 1..=2 |`).
            let pat = match self.pattern_top() {
                Err(error)
                    if error.kind == ErrorKind::ExpectedPathSegment && self.tok()?.is_eof() =>
                {
                    return Err(super::ParseError::new(
                        error.offset,
                        ErrorKind::PatternTypePattern,
                    ));
                }
                parsed => parsed?,
            };
            let alternatives = match self.ast.node(pat).kind {
                Kind::Pattern {
                    flavor: PatFlavor::Or,
                    children,
                    ..
                } => Some(children),
                _ => None,
            };
            let count = alternatives.map_or(1, |children| self.ast.list(children).len());
            if (tok.is(Punct::Or) || alternatives.is_some()) && count != 2 {
                return Err(super::ParseError::new(
                    self.lo(pat),
                    ErrorKind::PatternTypeAlternatives,
                ));
            }
            let alts = alternatives.map_or_else(
                || vec![pat.index()],
                |children| self.ast.list(children).to_vec(),
            );
            let ranges = |raw: &u32| {
                matches!(
                    self.ast.node(NodeId::from_index(*raw)).kind,
                    Kind::PatternRange { .. }
                )
            };
            if let Some(&bad) = alts.iter().find(|raw| !ranges(raw)) {
                return Err(super::ParseError::new(
                    self.lo(NodeId::from_index(bad)),
                    ErrorKind::PatternTypeRanges,
                ));
            }
            self.push_item(pat);
            TyFlavor::PatRange
        };
        let end = self.tok()?;
        if !end.is_eof() {
            return Err(self.error_at(end, ErrorKind::PatternTypeTrailing));
        }
        let children = self.finish_list(mark);
        Ok(self.type_node(lo, flavor, children))
    }

    /// `[for<...>] [unsafe] [extern [ABI]] fn(PARAMS) [-> TYPE]`.
    /// `binder`: the `for<...>` already read at `lo`.
    fn fn_type(&mut self, lo: u32, binder: Option<ListId>) -> PResult<NodeId> {
        let (has_binder, binders) = match binder {
            Some(binders) => (true, binders),
            None => (false, ListId::EMPTY),
        };
        let is_unsafe = self.eat_kw(Keyword::Unsafe)?;
        let mut is_extern = false;
        let mut abi = None;
        if self.eat_kw(Keyword::Extern)? {
            is_extern = true;
            if self.at_abi()? {
                abi = Some(self.literal()?);
            }
        }
        let tok = self.tok()?;
        if !tok.is_kw(Keyword::Fn) {
            return Err(self.error_at(tok, ErrorKind::FnPointerFn));
        }
        self.bump()?;
        self.expect(Punct::OpenParen)?;
        let mark = self.mark();
        loop {
            if self.eat(Punct::CloseParen)? {
                break;
            }
            let attrs = self.outer_attributes()?;
            let start = self.next_id();
            let tok = self.tok()?;
            if tok.is(Punct::DotDotDot) {
                self.bump()?;
                let variadic = self.node(tok.span.lo, Kind::Variadic);
                let variadic = self.attributed(attrs, start, variadic);
                self.push_item(variadic);
                self.eat(Punct::Comma)?;
                self.expect(Punct::CloseParen)?;
                break;
            }
            let name = if self.peek(1)?.is(Punct::Colon) {
                if !(tok.is_name() || tok.is_kw(Keyword::Underscore)) {
                    return Err(self.error_at(tok, ErrorKind::ExpectedIdentifier));
                }
                self.bump()?;
                self.bump()?;
                OptSpan::some(tok.span)
            } else {
                OptSpan::NONE
            };
            let ty = self.ty()?;
            let field = self.ast.push_field(FieldDef {
                name,
                vis: Vis::PRIVATE,
                ty,
            });
            let param = self.node(tok.span.lo, Kind::FieldDef(field));
            let param = self.attributed(attrs, start, param);
            self.push_item(param);
            if !self.eat(Punct::Comma)? {
                self.expect(Punct::CloseParen)?;
                break;
            }
        }
        let params = self.finish_list(mark);
        let result = if self.eat(Punct::RArrow)? {
            Some(self.ty_no_plus()?)
        } else {
            None
        };
        let ty = self.ast.push_fn_type(FnType {
            is_unsafe,
            is_extern,
            has_binder,
            abi,
            binders,
            params,
            result,
        });
        Ok(self.node(lo, Kind::FunctionType(ty)))
    }

    /// Whether the current token is an ABI string.
    pub(super) fn at_abi(&mut self) -> PResult<bool> {
        Ok(matches!(
            self.tok()?.kind,
            Some(TokenKind::Str | TokenKind::RawStr)
        ))
    }

    /// The macro invocation `path!(...)` at `!` after its path.
    pub(super) fn macro_after_path(&mut self, lo: u32, path: NodeId) -> PResult<NodeId> {
        self.expect(Punct::Not)?;
        let delim = self.tok()?;
        if !(delim.is(Punct::OpenParen)
            || delim.is(Punct::OpenBracket)
            || delim.is(Punct::OpenBrace))
        {
            return Err(self.error_at(delim, ErrorKind::MacroDelimiter));
        }
        let capture = self.capture()?;
        Ok(self.node(lo, Kind::Macro { path, capture }))
    }
}
