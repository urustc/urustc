//! Generated syntax: macro transcriptions, eager builtin argument lists
//! and installed opaque fragments.
//!
//! A transcription is a list of classified tokens whose spellings are in
//! the receiving unit's expansion image. The ordinary grammar parses it in
//! crate mode straight into that unit's arena, so generated nodes extend
//! the unit's postorder log and its attribute forest. An opaque fragment
//! substituted into the transcription is one [`TokenKind::Opaque`] token;
//! where the grammar accepts its fragment kind, the parser installs the
//! fragment's typed syntax ([`super::copy`]) instead of reparsing it.

use super::copy::{CopySource, Shift, copy_range};
use super::cursor::{Cursor, Tok};
use super::error::{ErrorKind, ParseError};
use super::expr::Res;
use super::item::ItemOwner;
use super::parser::{PResult, Parser};
use super::{Ast, Fragment, Kind, ListId, NodeId, Vis};
use crate::lexer::{Keyword, Punct, Span, TokenKind};
use crate::tree::{Forest, TreeBuilder};

/// What a generated token list must parse as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grammar {
    /// Items of a module, trait, impl or external block.
    Items(ItemContext),
    /// Block statements with an optional final expression.
    Stmts,
    Expr,
    /// Expression-position macro output where a single trailing `;` is
    /// permitted (rustc's `semicolon_in_expressions_from_macros` when
    /// suppressed by external-macro origin, `--cap-lints`, or lint levels).
    ExprAllowSemi,
    Ty,
    Pat,
    /// The comma-separated expressions of an eager builtin.
    Args,
    /// A builtin `pattern_type!`'s `TYPE is PATTERN`.
    PatternTy,
}

/// The owner of generated items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemContext {
    Module,
    Trait,
    Impl,
    Extern,
}

impl ItemContext {
    fn owner(self) -> ItemOwner {
        match self {
            ItemContext::Module => ItemOwner::Module,
            ItemContext::Trait => ItemOwner::Trait,
            ItemContext::Impl => ItemOwner::Impl,
            ItemContext::Extern => ItemOwner::Extern,
        }
    }
}

/// The parsed syntax of a substituted opaque fragment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpaqueRoot {
    /// The contiguous node range `first..=last`; `last` is the root.
    Nodes { first: u32, last: u32 },
    /// A visibility; a restricted one owns the path nodes `first..=last`.
    Vis { vis: Vis, first: u32, last: u32 },
    /// A `meta` fragment without a value expression.
    None,
    /// A `meta` fragment's tokens: the sibling nodes `first..end` of the
    /// invocation input capture `input` of the receiving unit, and the
    /// range `toks` of [`Opaques::meta_toks`] that lists them relative to
    /// the fragment's spelling.
    Meta {
        input: u32,
        first: u32,
        end: u32,
        toks: (u32, u32),
    },
}

/// One opaque token of a generated token list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpaqueRef {
    /// The token's start in the image.
    pub lo: u32,
    pub fragment: Fragment,
    pub root: OpaqueRoot,
    /// Where the fragment's own spelling starts in the source arena's
    /// coordinates, so installed spans move by `lo - spelling_lo`.
    pub spelling_lo: u32,
    /// The capture this token substitutes, for the session's records.
    pub capture: u32,
}

/// Whether node `index` of `ast` is a literal, or with `negated` also a
/// negated literal: the expressions rustc's literal grammar takes from an
/// `expr` fragment.
pub fn literal_root(ast: &Ast, index: u32, negated: bool) -> bool {
    let literal = |kind| matches!(kind, Kind::Literal(_) | Kind::DeferredLiteral(_));
    match ast.node(NodeId::from_index(index)).kind {
        Kind::Unary {
            op: super::UnOp::Negate,
            operand,
        } => negated && literal(ast.node(operand).kind),
        kind => literal(kind),
    }
}

/// A statement an opaque fragment installs.
pub(super) enum OpaqueStmt {
    Stmt(NodeId),
    /// An expression statement that ends its block: the block's value.
    Tail(NodeId),
}

/// The opaque fragments a generated or fragment parse may install.
pub struct Opaques<'a> {
    /// The arena that holds their syntax, or `None` when it is the arena
    /// being parsed into (a fragment parse).
    pub source: Option<CopySource<'a>>,
    /// Sorted by `lo`.
    pub refs: &'a [OpaqueRef],
    /// The tokens of `meta` fragments, as kinds and spans relative to the
    /// start of a fragment's spelling.
    pub meta_toks: &'a [(Span, TokenKind)],
    /// The parse is only listed (`--emit-expanded-crate`): a `stmt`
    /// fragment that ends its block stays a statement. rustc's lowering
    /// makes such an expression the block's value, as the other views do
    /// here.
    pub whole_statements: bool,
    /// What `clobber_abi`'s names are read for.
    pub platform: crate::configuration::Platform,
}

impl Opaques<'_> {
    pub fn find(&self, lo: u32) -> Option<&OpaqueRef> {
        let at = self.refs.partition_point(|r| r.lo < lo);
        self.refs.get(at).filter(|r| r.lo == lo)
    }
}

/// Parses `list` (spelled in `src`, ending at `eof`) as `grammar` into
/// `ast` and returns the root it adds. `lo` is where the generated text
/// starts, the span start of an empty item or statement list.
#[allow(clippy::too_many_arguments)]
pub fn parse_generated<'a>(
    src: &'a str,
    list: &'a [Tok],
    lo: u32,
    eof: u32,
    ast: &mut Ast,
    grammar: Grammar,
    opaques: Option<&'a Opaques<'a>>,
    edition: crate::edition::Edition,
    skip_docs: bool,
) -> Result<NodeId, ParseError> {
    let mut owned = std::mem::replace(ast, Ast::empty());
    let forest = std::mem::replace(&mut owned.attr_forest, Forest::empty());
    let first = list.first().copied().unwrap_or(Cursor::eof_tok(eof));
    let mut cursor = Cursor::over_tokens(src, list, 0, first, eof);
    cursor.set_edition(edition);
    let mut parser = Parser::generated(src, cursor, owned, TreeBuilder::resume(forest), opaques);
    parser.skip_docs = skip_docs;
    let result = parser.generated_body(grammar, lo);
    *ast = parser.finish_generated(eof);
    result
}

/// Where the expression that starts `list` (spelled in `src`, ending at
/// `eof`) ends and what follows its comma starts: a `cfg_select!` branch
/// without braces is an expression as a match arm's is, and needs a comma
/// after it unless it ends in a block or ends the input. Its syntax goes
/// into the arena `scratch`.
pub fn after_branch<'a>(
    src: &'a str,
    list: &'a [Tok],
    eof: u32,
    scratch: &mut Ast,
    opaques: Option<&'a Opaques<'a>>,
    edition: crate::edition::Edition,
) -> Result<(u32, u32), ParseError> {
    let mut owned = std::mem::replace(scratch, Ast::empty());
    let forest = std::mem::replace(&mut owned.attr_forest, Forest::empty());
    let first = list.first().copied().unwrap_or(Cursor::eof_tok(eof));
    let mut cursor = Cursor::over_tokens(src, list, 0, first, eof);
    cursor.set_edition(edition);
    let mut parser = Parser::generated(src, cursor, owned, TreeBuilder::resume(forest), opaques);
    let result = parser.select_branch();
    *scratch = parser.finish_generated(eof);
    result
}

/// What an included source supplies: the grammar context of its
/// `include!` and the key of its cached syntax.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IncludeGrammar {
    Items,
    Expression,
    /// Statement position, which still requires one expression.
    Statements,
}

impl IncludeGrammar {
    pub fn name(self) -> &'static str {
        match self {
            IncludeGrammar::Items => "Items(Module)",
            IncludeGrammar::Expression => "Expression",
            IncludeGrammar::Statements => "Statements",
        }
    }
}

/// Parses an included source (normalized text) as `grammar` into its own
/// arena. Items skip a BOM and a shebang; an expression keeps a shebang.
pub fn parse_included(
    src: &str,
    grammar: IncludeGrammar,
    edition: crate::edition::Edition,
    skip_docs: bool,
) -> Result<Ast, ParseError> {
    let start = match grammar {
        IncludeGrammar::Items => crate::lexer::content_start(src),
        _ if src.starts_with('\u{feff}') => '\u{feff}'.len_utf8(),
        _ => 0,
    };
    let mut parser = Parser::new_crate_at(src, start);
    parser.cursor.set_edition(edition);
    parser.skip_docs = skip_docs;
    if skip_docs {
        parser.has_cr = crate::source::find_byte(src.as_bytes(), 0, b'\r').is_some();
    }
    let root = parser.included_body(grammar)?;
    parser.finish_attributes();
    let mut ast = parser.ast;
    ast.root = Some(root);
    Ok(ast)
}

/// Installs a copy of the whole parsed `template` into `to`, its spans
/// moved by `delta`, and returns the copy of its root. The receiving
/// attribute forest ends at `eof`.
pub fn install_template(template: &Ast, to: &mut Ast, delta: i64, eof: u32) -> NodeId {
    let source = CopySource {
        ast: template,
        attr_nodes: template.attr_forest().nodes(),
    };
    let forest = std::mem::replace(&mut to.attr_forest, Forest::empty());
    let mut builder = TreeBuilder::resume(forest);
    let last = template.root().index();
    let root = copy_range(&source, 0, last, to, &mut builder, Shift::By(delta));
    to.attr_forest = builder
        .finish(eof)
        .expect("copied attribute captures are closed");
    root
}

impl Parser<'_> {
    fn included_body(&mut self, grammar: IncludeGrammar) -> PResult<NodeId> {
        if grammar == IncludeGrammar::Items {
            return self.generated_body(Grammar::Items(ItemContext::Module), 0);
        }
        let expr = self.expr()?;
        let tok = self.tok()?;
        if !tok.is_eof() {
            return Err(self.error_at(tok, ErrorKind::IncludeTrailing));
        }
        if grammar == IncludeGrammar::Statements {
            let span = self.ast.node(expr).span;
            return Ok(self.node_span(
                span,
                Kind::Expansion {
                    items: ListId::EMPTY,
                    tail: Some(expr),
                },
            ));
        }
        Ok(expr)
    }

    fn generated_body(&mut self, grammar: Grammar, lo: u32) -> PResult<NodeId> {
        match grammar {
            Grammar::Items(context) => {
                let mark = self.mark();
                loop {
                    let attrs = self.outer_attributes()?;
                    let tok = self.tok()?;
                    if tok.is_eof() {
                        if !attrs.is_empty() {
                            return Err(self.error_at(tok, ErrorKind::ExpectedItem));
                        }
                        break;
                    }
                    let item = self.item(context.owner(), attrs)?;
                    self.push_item(item);
                }
                let items = self.finish_list(mark);
                Ok(self.expansion_node(lo, items, None))
            }
            Grammar::Stmts => {
                let (items, tail) = self.statements_to_eof()?;
                Ok(self.expansion_node(lo, items, tail))
            }
            Grammar::Expr | Grammar::ExprAllowSemi => {
                let expr = self.expr()?;
                if grammar == Grammar::ExprAllowSemi
                    && self.tok()?.is(Punct::Semi)
                    && self.peek(1)?.is_eof()
                {
                    self.bump()?;
                }
                self.expect_generated_end()?;
                Ok(expr)
            }
            Grammar::Ty => {
                let ty = self.ty()?;
                self.expect_generated_end()?;
                Ok(ty)
            }
            Grammar::Pat => {
                let pat = self.pattern_top()?;
                self.expect_generated_end()?;
                Ok(pat)
            }
            Grammar::PatternTy => self.pattern_type(),
            Grammar::Args => {
                let mark = self.mark();
                let mut start = None;
                while !self.tok()?.is_eof() {
                    start.get_or_insert(self.tok()?.span.lo);
                    let arg = self.expr()?;
                    self.push_item(arg);
                    if self.tok()?.is_eof() {
                        break;
                    }
                    self.expect(Punct::Comma)?;
                }
                let items = self.finish_list(mark);
                Ok(self.expansion_node(start.unwrap_or(lo), items, None))
            }
        }
    }

    /// The expression of a `cfg_select!` branch with its comma: its end and
    /// the start of what follows.
    fn select_branch(&mut self) -> PResult<(u32, u32)> {
        let res = Res {
            stmt: true,
            ..Res::NONE
        };
        // It takes no attributes.
        let body = self.statement_expr(res, super::attrs::Attrs::NONE)?.id;
        let end = self.prev_hi();
        let next = self.tok()?;
        if !self.eat(Punct::Comma)? && !next.is_eof() && !self.is_complete(body, res) {
            return Err(self.error_at(next, ErrorKind::SelectArmComma));
        }
        Ok((end, self.tok()?.span.lo))
    }

    fn expansion_node(&mut self, lo: u32, items: ListId, tail: Option<NodeId>) -> NodeId {
        let hi = if items == ListId::EMPTY && tail.is_none() {
            lo
        } else {
            self.prev_hi()
        };
        self.node_span(Span { lo, hi }, Kind::Expansion { items, tail })
    }

    fn expect_generated_end(&mut self) -> PResult<()> {
        let tok = self.tok()?;
        if tok.is_eof() {
            Ok(())
        } else {
            Err(self.error_at(tok, ErrorKind::ExpansionTrailing))
        }
    }

    /// Statements up to the end of input, as a block body: an expression
    /// that ends the input without `;` is the final expression.
    fn statements_to_eof(&mut self) -> PResult<(ListId, Option<NodeId>)> {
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
            if tok.is_eof() {
                if !attrs.is_empty() {
                    return Err(self.error_at(tok, ErrorKind::ExpectedStatement));
                }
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
                && let Some(stmt) = self.opaque_statement(tok, attrs, None)?
            {
                match stmt {
                    OpaqueStmt::Stmt(stmt) => self.push_item(stmt),
                    OpaqueStmt::Tail(expr) => {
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
            if self.at_block_item()? {
                let item = self.item(ItemOwner::Block, attrs)?;
                self.push_item(item);
                continue;
            }
            let res = Res::statement(tok.span.lo);
            let expr = self.statement_expr(res, attrs)?.id;
            let next = self.tok()?;
            if next.is(Punct::Semi) {
                self.bump()?;
                let stmt = self.node(stmt_lo, Kind::Statement { expr, semi: true });
                self.push_item(stmt);
            } else if next.is_eof() {
                tail = Some(expr);
                break;
            } else if self.is_complete(expr, res) {
                let span = self.ast.node(expr).span;
                let stmt = self.node_span(span, Kind::Statement { expr, semi: false });
                self.push_item(stmt);
            } else {
                return Err(self.error_at(next, ErrorKind::ExpansionTrailing));
            }
        }
        Ok((self.finish_list(mark), tail))
    }

    /// The opaque `stmt` or `item` fragment at `tok`, which starts a
    /// statement after the outer attributes `attrs`, or `None` for another
    /// fragment, which the expression grammar takes. rustc installs the
    /// statement whole and prepends the attributes; an expression
    /// statement before `close` (`}`, or `None` for the end of input) is
    /// the block's final expression.
    pub(super) fn opaque_statement(
        &mut self,
        tok: Tok,
        attrs: super::attrs::Attrs,
        close: Option<Punct>,
    ) -> PResult<Option<OpaqueStmt>> {
        let Some(found) = self.opaque_at(tok) else {
            return Err(self.error_at(tok, ErrorKind::OpaqueFragment));
        };
        match found.fragment {
            // A visibility starts an item, as rustc's `parse_item_common`
            // parses a `vis` fragment (std's `thread_local!` in a body).
            Fragment::Item | Fragment::Vis => {
                let item = self.item(ItemOwner::Block, attrs)?;
                Ok(Some(OpaqueStmt::Stmt(item)))
            }
            Fragment::Stmt => self.opaque_stmt(tok, found, attrs, close).map(Some),
            _ => Ok(None),
        }
    }

    #[cold]
    #[inline(never)]
    fn opaque_stmt(
        &mut self,
        tok: Tok,
        found: OpaqueRef,
        attrs: super::attrs::Attrs,
        close: Option<Punct>,
    ) -> PResult<OpaqueStmt> {
        let OpaqueRoot::Nodes { first, last } = found.root else {
            return Err(self.error_at(tok, ErrorKind::OpaqueFragment));
        };
        let whole = self.opaques.is_some_and(|opaques| opaques.whole_statements);
        let start = self.next_id();
        let closes = |next: &Tok| match close {
            Some(close) => next.is(close),
            None => next.is_eof(),
        };
        // An expression statement: install the expression without its
        // statement node, which the fragment parse adds last.
        if let Kind::Statement { expr, .. } = self.opaque_node(last).kind
            && expr.index() + 1 == last
            && !whole
        {
            self.bump()?;
            let delta = i64::from(found.lo) - i64::from(found.spelling_lo);
            let expr = self.copy_opaque(first, last - 1, delta);
            let expr = self.attributed(attrs, start, expr);
            let next = self.tok()?;
            // After attributes, rustc's statement rules take a `;` and
            // require one after an expression that is not block-like.
            if !attrs.is_empty() {
                if next.is(Punct::Semi) {
                    self.bump()?;
                    let span = self.ast.node(expr).span;
                    return Ok(OpaqueStmt::Stmt(
                        self.node_span(span, Kind::Statement { expr, semi: true }),
                    ));
                }
                let res = Res::statement(self.ast.node(expr).span.lo);
                if !closes(&next) && !self.is_complete(expr, res) {
                    return Err(self.error_at(next, ErrorKind::StatementEnd));
                }
            }
            if closes(&next) {
                return Ok(OpaqueStmt::Tail(expr));
            }
            let span = self.ast.node(expr).span;
            return Ok(OpaqueStmt::Stmt(
                self.node_span(span, Kind::Statement { expr, semi: false }),
            ));
        }
        let stmt = self.install_opaque(tok)?;
        if !attrs.is_empty() {
            let mut node = stmt;
            while let Kind::Attributed { owned, .. } = self.kind(node) {
                node = owned;
            }
            match self.kind(node) {
                Kind::EmptyStatement => {
                    return Err(ParseError::new(
                        attrs.first_lo,
                        ErrorKind::ExpectedStatement,
                    ));
                }
                Kind::Let(_) => {
                    self.expect(Punct::Semi)?;
                }
                _ => {}
            }
        }
        Ok(OpaqueStmt::Stmt(self.attributed(attrs, start, stmt)))
    }

    /// Whether the opaque fragment `found` is a literal, or with `negated`
    /// also a negated literal.
    pub(super) fn opaque_literal(&self, found: &OpaqueRef, negated: bool) -> bool {
        let OpaqueRoot::Nodes { last, .. } = found.root else {
            return false;
        };
        match self.opaques.and_then(|opaques| opaques.source.as_ref()) {
            Some(source) => literal_root(source.ast, last, negated),
            None => literal_root(&self.ast, last, negated),
        }
    }

    /// The arena that holds the opaque fragments.
    pub(super) fn opaque_ast(&self) -> &Ast {
        match self.opaques.and_then(|opaques| opaques.source.as_ref()) {
            Some(source) => source.ast,
            None => &self.ast,
        }
    }

    /// Node `index` of the arena that holds the opaque fragments.
    pub(super) fn opaque_node(&self, index: u32) -> super::Node {
        *self.opaque_ast().node(NodeId::from_index(index))
    }

    /// Whether `tok` is an opaque `path` fragment or a `ty` fragment whose
    /// syntax is a plain path without generic arguments or a qualified self.
    pub(super) fn is_opaque_plain_path(&self, tok: &Tok) -> bool {
        if tok.kind != Some(TokenKind::Opaque) {
            return false;
        }
        let Some(found) = self.opaque_at(*tok) else {
            return false;
        };
        let OpaqueRoot::Nodes { last, .. } = found.root else {
            return false;
        };
        if !matches!(found.fragment, Fragment::Path | Fragment::Ty) {
            return false;
        }
        let ast = self.opaque_ast();
        match ast.node(NodeId::from_index(last)).kind {
            Kind::Name => true,
            Kind::Path { segments, .. } => ast
                .list(segments)
                .iter()
                .all(|&seg| ast.nodes()[seg as usize].kind == Kind::Name),
            _ => false,
        }
    }

    /// The opaque fragment of token `tok`.
    pub(super) fn opaque_at(&self, tok: Tok) -> Option<OpaqueRef> {
        self.opaques?.find(tok.span.lo).copied()
    }

    fn copy_opaque(&mut self, first: u32, last: u32, delta: i64) -> NodeId {
        let opaques = self.opaques.expect("an opaque token has a table");
        if let Some(source) = &opaques.source {
            return copy_range(
                source,
                first,
                last,
                &mut self.ast,
                &mut self.attr_builder,
                Shift::By(delta),
            );
        }
        // A fragment parse copies within its own arena, through a scratch
        // arena that holds the moved copy.
        let mut scratch = Ast::with_capacity(0);
        let mut scratch_attrs = TreeBuilder::new();
        let source = CopySource {
            ast: &self.ast,
            attr_nodes: self.attr_builder.nodes(),
        };
        let root = copy_range(
            &source,
            first,
            last,
            &mut scratch,
            &mut scratch_attrs,
            Shift::By(delta),
        );
        let source = CopySource {
            ast: &scratch,
            attr_nodes: scratch_attrs.nodes(),
        };
        copy_range(
            &source,
            0,
            root.index(),
            &mut self.ast,
            &mut self.attr_builder,
            Shift::By(0),
        )
    }

    /// Pushes the tokens of the opaque `meta` fragment at `tok` into the
    /// open attribute capture, as rustc's attribute parser enters a `meta`
    /// fragment. They are spelled in the fragment's verbatim image.
    pub(super) fn attr_meta(&mut self, tok: Tok) -> PResult<bool> {
        let Some(opaques) = self.opaques else {
            return Ok(false);
        };
        let Some(&OpaqueRef {
            lo,
            fragment: Fragment::Meta,
            root: OpaqueRoot::Meta { toks, .. },
            ..
        }) = opaques.find(tok.span.lo)
        else {
            return Ok(false);
        };
        if toks.0 == toks.1 {
            return Ok(false);
        }
        let slice = &opaques.meta_toks[toks.0 as usize..toks.1 as usize];
        for (index, &(span, kind)) in slice.iter().enumerate() {
            let token = crate::lexer::Token {
                span: Span {
                    lo: lo + span.lo,
                    hi: lo + span.hi,
                },
                kind,
            };
            let at_path_start = index == 0
                || (index == 2
                    && slice[1].1 == TokenKind::Punct(Punct::OpenParen)
                    && &self.src[(lo + slice[0].0.lo) as usize..(lo + slice[0].0.hi) as usize]
                        == "unsafe");
            let next_is_sep = slice
                .get(index + 1)
                .is_some_and(|&(_, next)| next == TokenKind::Punct(Punct::PathSep));
            if at_path_start && kind == TokenKind::Opaque && !next_is_sep {
                self.push_plain_path(token.span)?;
                continue;
            }
            self.attr_builder.push(self.src, token)?;
        }
        Ok(true)
    }

    /// Pushes the tokens of the opaque `path` fragment (or a plain-path `ty`
    /// fragment) at `tok` into the open attribute capture, whose first node
    /// is `first`, where an attribute's path starts: after the opening
    /// bracket, or inside `cfg_attr(..)`, `cfg(..)`, `unsafe(..)`,
    /// `derive(..)` and `derive_const(..)`. rustc's attribute parser takes
    /// the fragment as that path. Elsewhere it stays opaque.
    #[cold]
    pub(super) fn attr_path(&mut self, tok: Tok, first: u32) -> PResult<bool> {
        if !self.is_opaque_plain_path(&tok) || self.tok()?.is(Punct::PathSep) {
            return Ok(false);
        }
        let nodes = &self.attr_builder.nodes()[first as usize..];
        let last = nodes.last().expect("the attribute's introducer");
        if last.is_punct(Punct::PathSep) || last.is_punct(Punct::Eq) {
            return Ok(false);
        }
        let body_start = nodes
            .iter()
            .position(|node| matches!(node.kind, crate::tree::NodeKind::Group(_)))
            .map_or(nodes.len(), |index| index + 1);
        let body = &nodes[body_start..];
        let first_group = body
            .iter()
            .position(|node| matches!(node.kind, crate::tree::NodeKind::Group(_)));
        let starts = match first_group {
            None => body.is_empty(),
            Some(group) => body[..group]
                .iter()
                .rev()
                .find(|node| {
                    matches!(node.kind, crate::tree::NodeKind::Token(kind)
                        if !matches!(kind, TokenKind::Punct(_)))
                })
                .is_some_and(|node| {
                    matches!(
                        &self.src[node.span.range()],
                        "cfg_attr" | "cfg" | "unsafe" | "derive" | "derive_const"
                    )
                }),
        };
        if !starts {
            return Ok(false);
        }
        self.push_plain_path(tok.span)?;
        Ok(true)
    }

    /// Re-lexes a plain-path fragment's span into the open attribute capture,
    /// combining `$` and `crate` back into one `$crate` token.
    fn push_plain_path(&mut self, span: Span) -> PResult<()> {
        let mut lexer = crate::lexer::Lexer::at(self.src, span.lo as usize);
        let mut dollar = None;
        while let Some(token) = lexer.next_token() {
            let mut token = token?;
            if token.span.lo >= span.hi {
                break;
            }
            // `$crate` is one token of a generated image.
            if token.kind == TokenKind::Punct(Punct::Dollar) {
                dollar = Some(token.span.lo);
                continue;
            }
            if let Some(lo) = dollar.take() {
                token.span.lo = lo;
            }
            self.attr_builder.push(self.src, token)?;
        }
        Ok(())
    }

    /// Installs the opaque fragment at `tok` when it is one of `kinds`,
    /// else reports `kind` there.
    pub(super) fn opaque_of(
        &mut self,
        tok: Tok,
        kinds: &[Fragment],
        kind: ErrorKind,
    ) -> PResult<NodeId> {
        match self.opaque_at(tok) {
            Some(found) if kinds.contains(&found.fragment) => self.install_opaque(tok),
            _ => Err(self.error_at(tok, kind)),
        }
    }

    /// Installs the opaque fragment at the current token and consumes the
    /// token.
    pub(super) fn install_opaque(&mut self, tok: Tok) -> PResult<NodeId> {
        let Some(found) = self.opaque_at(tok) else {
            return Err(self.error_at(tok, ErrorKind::OpaqueFragment));
        };
        let OpaqueRoot::Nodes { first, last } = found.root else {
            return Err(self.error_at(tok, ErrorKind::OpaqueFragment));
        };
        self.bump()?;
        let delta = i64::from(found.lo) - i64::from(found.spelling_lo);
        let id = self.copy_opaque(first, last, delta);
        if found.fragment == Fragment::Expr
            && matches!(self.ast.node(id).kind, Kind::Macro { .. })
            && self.ast.macro_pos(id).is_none()
        {
            self.ast.macro_pos.push((id.index(), super::MacroPos::Expr));
        }
        Ok(id)
    }

    /// Installs an opaque visibility at the current token.
    pub(super) fn install_opaque_vis(&mut self, tok: Tok) -> PResult<Vis> {
        let Some(found) = self.opaque_at(tok) else {
            return Err(self.error_at(tok, ErrorKind::OpaqueFragment));
        };
        let OpaqueRoot::Vis { vis, first, last } = found.root else {
            return Err(self.error_at(tok, ErrorKind::OpaqueFragment));
        };
        self.bump()?;
        match vis.get() {
            Some(Some(_)) => {
                let delta = i64::from(found.lo) - i64::from(found.spelling_lo);
                let path = self.copy_opaque(first, last, delta);
                Ok(Vis::restricted(path))
            }
            _ => Ok(vis),
        }
    }
}
