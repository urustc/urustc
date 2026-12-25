//! The parser state shared by the item, expression, statement, pattern and
//! type grammars: the token cursor, the arena under construction, the
//! reused list scratch stack and the recursion budget.

use super::cursor::{Cursor, Tok};
use super::error::{ErrorKind, ParseError};
use super::expr::Outer;
use super::{Ast, Capture, CaptureId, Kind, ListId, NodeId};
use crate::lexer::{Keyword, Punct, Span, TokenKind, keyword};
use crate::tree::TreeBuilder;

pub type PResult<T> = Result<T, ParseError>;

/// The number of nested grammar calls an expression fragment may have
/// active. Reaching it is a diagnosed error, so input cannot exhaust the
/// stack.
pub const NESTING_BUDGET: u32 = 256;

/// The nesting budget of a crate. Generated Rust code (such as ISLE decision
/// trees in cranelift-codegen) can nest >170 `if`/`while` blocks (~350 parser
/// frames), well within the compiler's 256 MiB stack while still diagnosing
/// runaway recursive inputs.
pub const CRATE_NESTING_BUDGET: u32 = 1024;

/// What the parser is reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// A standalone expression fragment: literals are decoded as they are
    /// parsed, and there are no attributes or items.
    Fragment,
    /// A crate: attributes attach to their owners, blocks hold items,
    /// and literals stay deferred until configuration.
    Crate,
}

pub struct Parser<'src> {
    pub(super) src: &'src str,
    pub(super) cursor: Cursor<'src>,
    pub(super) ast: Ast,
    /// Child IDs of the lists under construction, innermost last.
    scratch: Vec<u32>,
    /// Literal decoding decode scratch for literal text that escapes
    /// change.
    lit_scratch: Vec<u8>,
    /// Pending `if` heads of an `else if` chain: start, condition, block.
    pub(super) if_chain: Vec<(u32, NodeId, NodeId)>,
    /// Grouping scratch reused by every macro capture.
    capture_builder: TreeBuilder,
    /// What the innermost open block's statements inherit.
    pub(super) outer: Outer,
    pub(super) mode: Mode,
    /// The tokens of every attribute capture so far (crate mode).
    pub(super) attr_builder: TreeBuilder,
    depth: u32,
    budget: u32,
    /// The opaque fragments a generated parse may install.
    pub(super) opaques: Option<&'src super::generated::Opaques<'src>>,
    /// Whether the item being parsed is a trait's (edition 2015's
    /// anonymous trait parameters).
    pub(super) trait_item: bool,
    /// What an external type's grammar rule refuses about the one just
    /// parsed.
    pub(super) foreign_type: Option<ErrorKind>,
    /// Skip capturing doc-comment attributes into the attribute forest
    /// (preserving bare-CR validation and attribute-placement syntax errors).
    pub(super) skip_docs: bool,
    /// Whether `src` may contain a bare `\r` byte (when `false`, skipped doc
    /// comments need no per-comment CR scan).
    pub(super) has_cr: bool,
    /// The whole text `src` is the start of, with its edition, when a
    /// crate's root goes on in it ([`super::parse_crate_appended`]).
    pub(super) appended: Option<(&'src str, crate::edition::Edition)>,
}

impl<'src> Parser<'src> {
    pub fn new(src: &'src str) -> Parser<'src> {
        Parser {
            src,
            cursor: Cursor::new(src),
            ast: Ast::with_capacity(src.len()),
            scratch: Vec::new(),
            lit_scratch: Vec::new(),
            if_chain: Vec::new(),
            capture_builder: TreeBuilder::new(),
            outer: Outer::NONE,
            mode: Mode::Fragment,
            attr_builder: TreeBuilder::new(),
            depth: 0,
            budget: NESTING_BUDGET,
            opaques: None,
            trait_item: false,
            foreign_type: None,
            skip_docs: false,
            has_cr: true,
            appended: None,
        }
    }

    /// A crate-mode parser lexing `src` from `start` (includes).
    pub(super) fn new_crate_at(src: &'src str, start: usize) -> Parser<'src> {
        Parser {
            cursor: super::cursor::Cursor::at(src, start),
            ..Parser::new_crate(src)
        }
    }

    pub fn new_crate(src: &'src str) -> Parser<'src> {
        Parser {
            mode: Mode::Crate,
            budget: CRATE_NESTING_BUDGET,
            ..Parser::new(src)
        }
    }

    /// A crate-mode parser over a macro fragment's tokens. Its nodes and
    /// attribute captures go into the shared `arena`; hand them back with
    /// [`Parser::into_arena`].
    pub(super) fn fragment(
        src: &'src str,
        cursor: Cursor<'src>,
        arena: &mut super::FragmentArena,
    ) -> Parser<'src> {
        Parser {
            src,
            cursor,
            ast: arena.ast.take().expect("the fragment arena is not in use"),
            scratch: std::mem::take(&mut arena.scratch),
            lit_scratch: std::mem::take(&mut arena.lit_scratch),
            if_chain: std::mem::take(&mut arena.if_chain),
            capture_builder: std::mem::take(&mut arena.capture_builder),
            outer: Outer::NONE,
            mode: Mode::Crate,
            attr_builder: std::mem::take(&mut arena.attr_builder),
            depth: 0,
            budget: CRATE_NESTING_BUDGET,
            opaques: None,
            trait_item: false,
            foreign_type: None,
            skip_docs: false,
            has_cr: true,
            appended: None,
        }
    }

    /// A crate-mode parser that appends generated syntax to `ast`, whose
    /// attribute forest continues in `attr_builder`.
    pub(super) fn generated(
        src: &'src str,
        cursor: Cursor<'src>,
        ast: Ast,
        attr_builder: TreeBuilder,
        opaques: Option<&'src super::generated::Opaques<'src>>,
    ) -> Parser<'src> {
        Parser {
            src,
            cursor,
            ast,
            scratch: Vec::new(),
            lit_scratch: Vec::new(),
            if_chain: Vec::new(),
            capture_builder: TreeBuilder::new(),
            outer: Outer::NONE,
            mode: Mode::Crate,
            attr_builder,
            depth: 0,
            budget: CRATE_NESTING_BUDGET,
            opaques,
            trait_item: false,
            foreign_type: None,
            skip_docs: false,
            has_cr: true,
            appended: None,
        }
    }

    /// Returns the arena of a generated parse with its attribute forest
    /// finished at `eof`.
    pub(super) fn finish_generated(self, eof: u32) -> Ast {
        let mut ast = self.ast;
        let mut builder = self.attr_builder;
        // A failed parse may leave an attribute capture open; the arena is
        // discarded with the error, so close nothing and keep the nodes.
        ast.attr_forest = match std::mem::take(&mut builder).finish(eof) {
            Ok(forest) => forest,
            Err(_) => crate::tree::Forest::empty(),
        };
        ast
    }

    /// Returns the arenas and scratch buffers a fragment parser borrowed.
    /// A failed parse may leave list scratch behind; the next one starts
    /// empty.
    pub(super) fn into_arena(mut self, arena: &mut super::FragmentArena) {
        arena.ast = Some(self.ast);
        arena.capture_builder = self.capture_builder;
        arena.attr_builder = self.attr_builder;
        self.scratch.clear();
        self.if_chain.clear();
        arena.scratch = self.scratch;
        arena.lit_scratch = self.lit_scratch;
        arena.if_chain = self.if_chain;
    }

    pub(super) fn is_crate(&self) -> bool {
        self.mode == Mode::Crate
    }

    /// Parses the whole input as one expression.
    pub fn expression_fragment(mut self) -> PResult<Ast> {
        let expr = self.expr()?;
        let next = self.tok()?;
        if !next.is_eof() {
            return Err(self.error_at(next, ErrorKind::TrailingToken));
        }
        self.ast.root = Some(expr);
        Ok(self.ast)
    }

    // ----- tokens -----------------------------------------------------------

    #[inline]
    pub(super) fn tok(&mut self) -> PResult<Tok> {
        self.cursor.peek(0)
    }

    #[inline]
    pub(super) fn peek(&mut self, n: usize) -> PResult<Tok> {
        self.cursor.peek(n)
    }

    #[inline]
    pub(super) fn bump(&mut self) -> PResult<Tok> {
        self.cursor.bump()
    }

    pub(super) fn at(&mut self, punct: Punct) -> PResult<bool> {
        Ok(self.tok()?.is(punct))
    }

    pub(super) fn eat(&mut self, punct: Punct) -> PResult<bool> {
        let found = self.at(punct)?;
        if found {
            self.bump()?;
        }
        Ok(found)
    }

    pub(super) fn at_kw(&mut self, kw: Keyword) -> PResult<bool> {
        Ok(self.tok()?.is_kw(kw))
    }

    pub(super) fn eat_kw(&mut self, kw: Keyword) -> PResult<bool> {
        let found = self.tok()?.is_kw(kw);
        if found {
            self.bump()?;
        }
        Ok(found)
    }

    /// Consumes `punct` or reports "expected punctuation" at the current
    /// token.
    pub(super) fn expect(&mut self, punct: Punct) -> PResult<Tok> {
        let tok = self.tok()?;
        if tok.is(punct) {
            self.bump()
        } else {
            Err(self.error_at(tok, ErrorKind::ExpectedPunctuation))
        }
    }

    /// Consumes the first `&` of a `&` or `&&` token.
    pub(super) fn bump_and(&mut self) -> PResult<Tok> {
        let tok = self.tok()?;
        if tok.is(Punct::AndAnd) {
            self.cursor
                .split(tok.span.lo + 1, TokenKind::Punct(Punct::And));
            Ok(tok)
        } else {
            self.bump()
        }
    }

    /// Checks the name of a lifetime token used as a label (`'a: loop`,
    /// `break 'a`) or, when `label` is false, as a reference type's
    /// lifetime. A keyword name is rejected (rustc's `KeywordLabel` and
    /// `KeywordLifetime`), except `'static` and `'_` as lifetimes, and so
    /// is a raw name that cannot be raw (`'r#self`, `'r#_`). The cursor
    /// leaves lifetimes unclassified, since only these positions need it
    /// and each consumes its lifetime once.
    pub(super) fn check_lifetime(&self, tok: Tok, label: bool) -> PResult<()> {
        self.check_lifetime_use(tok, label, false)
    }

    /// Checks the name of a lifetime parameter (`<'a>`, `for<'a>`): no
    /// keyword can name one, `'static` and `'_` included.
    pub(super) fn check_lifetime_param(&self, tok: Tok) -> PResult<()> {
        self.check_lifetime_use(tok, true, true)
    }

    fn check_lifetime_use(&self, tok: Tok, label: bool, param: bool) -> PResult<()> {
        let spelling = self.spelling(tok);
        let raw = tok.kind == Some(TokenKind::RawLifetime);
        let name = if raw { &spelling[3..] } else { &spelling[1..] };
        let Some(kw) = keyword(name).filter(|&kw| self.cursor.reserves(kw)) else {
            return Ok(());
        };
        let kind = if raw {
            if kw.can_be_raw() {
                return Ok(());
            }
            ErrorKind::RawLifetime
        } else if param {
            ErrorKind::KeywordLifetime
        } else if label {
            ErrorKind::KeywordLabel
        } else if matches!(kw, Keyword::Static | Keyword::Underscore) {
            return Ok(());
        } else {
            ErrorKind::KeywordLifetime
        };
        Err(self.error_at(tok, kind))
    }

    /// The source bytes of a token.
    pub(super) fn spelling(&self, tok: Tok) -> &'src [u8] {
        &self.src.as_bytes()[tok.span.range()]
    }

    pub(super) fn error_at(&self, tok: Tok, kind: ErrorKind) -> ParseError {
        ParseError::new(tok.span.lo, kind)
    }

    pub(super) fn prev_hi(&self) -> u32 {
        self.cursor.prev_hi()
    }

    // ----- recursion budget -------------------------------------------------

    /// Enters a recursive grammar call.
    #[inline]
    pub(super) fn enter(&mut self) -> PResult<()> {
        self.depth += 1;
        if self.depth >= self.budget {
            let tok = self.tok()?;
            let kind = if self.is_crate() {
                ErrorKind::CrateNesting
            } else {
                ErrorKind::Nesting
            };
            return Err(self.error_at(tok, kind));
        }
        Ok(())
    }

    #[inline]
    pub(super) fn leave(&mut self) {
        self.depth -= 1;
    }

    // ----- nodes and lists --------------------------------------------------

    /// Adds a node spanning `lo` to the end of the last consumed token.
    pub(super) fn node(&mut self, lo: u32, kind: Kind) -> NodeId {
        let hi = self.prev_hi();
        self.ast.push(Span { lo, hi }, kind)
    }

    pub(super) fn node_span(&mut self, span: Span, kind: Kind) -> NodeId {
        self.ast.push(span, kind)
    }

    pub(super) fn lo(&self, id: NodeId) -> u32 {
        self.ast.node(id).span.lo
    }

    pub(super) fn hi(&self, id: NodeId) -> u32 {
        self.ast.node(id).span.hi
    }

    pub(super) fn kind(&self, id: NodeId) -> Kind {
        self.ast.node(id).kind
    }

    /// The kind of `id`, looking through attribute owners to the syntax
    /// they own.
    pub(super) fn owned_kind(&self, mut id: NodeId) -> Kind {
        loop {
            match self.kind(id) {
                Kind::Attributed { owned, .. } => id = owned,
                kind => return kind,
            }
        }
    }

    /// The number of nodes built so far: the ID of the next node.
    pub(super) fn next_id(&self) -> u32 {
        self.ast.nodes.len() as u32
    }

    /// Starts a list; items pushed after this belong to it.
    pub(super) fn mark(&self) -> usize {
        self.scratch.len()
    }

    pub(super) fn push_item(&mut self, id: NodeId) {
        self.scratch.push(id.index());
    }

    /// Removes the last item pushed.
    pub(super) fn pop_item(&mut self) -> NodeId {
        let index = self.scratch.pop().expect("a pushed item");
        NodeId::new(index as usize)
    }

    /// Moves the items since `mark` into the list arena.
    pub(super) fn finish_list(&mut self, mark: usize) -> ListId {
        let list = self.ast.push_list(&self.scratch[mark..]);
        self.scratch.truncate(mark);
        list
    }

    // ----- shared atoms -----------------------------------------------------

    /// Adds the literal node of the current literal token. A fragment
    /// decodes it now; a crate defers it to configuration, which decodes
    /// only active literals.
    pub(super) fn literal(&mut self) -> PResult<NodeId> {
        let tok = self.bump()?;
        let token = tok.token().expect("literal tokens are not EOF");
        if self.is_crate() {
            let id = self.node_span(tok.span, Kind::DeferredLiteral(token.kind));
            self.ast.deferred.push(id.index());
            return Ok(id);
        }
        let id = self
            .ast
            .decode_literal(self.src, token, &mut self.lit_scratch)?;
        Ok(self.node_span(tok.span, Kind::Literal(id)))
    }

    /// Captures the delimited group at the current token as a token trees
    /// forest. The capture ends where the opening delimiter's group
    /// closes; nesting inside it costs no recursion. The forest is the
    /// capture's only allocation: grouping runs in the reused
    /// `capture_builder`.
    pub(super) fn capture(&mut self) -> PResult<CaptureId> {
        let open = self.tok()?;
        let builder = &mut self.capture_builder;
        loop {
            let tok = self.cursor.bump()?;
            let Some(token) = tok.token() else {
                return Err(builder
                    .finish_reusing(tok.span.lo)
                    .expect_err("an open capture is unclosed at EOF")
                    .into());
            };
            if let Err(error) = builder.push(self.src, token) {
                builder.finish_reusing(0).ok();
                return Err(error.into());
            }
            if builder.depth() == 0 {
                break;
            }
        }
        let close = self.cursor.prev_hi();
        let forest = builder.finish_reusing(close - 1)?;
        Ok(self.ast.push_capture(Capture {
            span: Span {
                lo: open.span.lo,
                hi: close,
            },
            forest,
        }))
    }
}

/// Whether `spelling` is a canonical tuple index: `0` or a decimal number
/// without a leading zero, separators or suffix.
pub fn is_canonical_index(spelling: &[u8]) -> bool {
    match spelling {
        [b'0'] => true,
        [b'1'..=b'9', rest @ ..] => rest.iter().all(u8::is_ascii_digit),
        _ => false,
    }
}
