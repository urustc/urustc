//! Macro fragments: the ordinary grammar over pre-classified invocation
//! tokens.
//!
//! A `macro_rules!` matcher asks for one grammar fragment at a token
//! position, possibly inside a compound token that an earlier fragment
//! split (`Vec<$t:ty>` against `Vec<Vec<u8>>`). The parser runs in crate
//! mode over the invocation's flat token list (see
//! [`Cursor::over_tokens`]) and appends its nodes to one shared
//! [`FragmentArena`], so each fragment costs no arena of its own. The
//! result is the fragment's root, the number of nodes it retained and the
//! position where it stopped, with the rest of a split token.

use super::cursor::{Cursor, Tok};
use super::error::{ErrorKind, ParseError};
use super::expr::Outer;
use super::item::ItemOwner;
use super::parser::{PResult, Parser};
use super::path::PathStyle;
use super::{Ast, BlockFlavor, Kind, NodeId, UnOp, Vis};
use crate::lexer::{Keyword, Punct, TokenKind};
use crate::tree::TreeBuilder;

/// The grammar fragments a matcher parses with the ordinary parser.
/// `ident`, `lifetime` and `tt` stay token-level and never reach it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fragment {
    Block,
    /// `expr` and `expr_2021`; they differ only in which tokens may start
    /// them, which the matcher decides.
    Expr,
    Item,
    Literal,
    Meta,
    Pat,
    PatParam,
    Path,
    Stmt,
    Ty,
    Vis,
}

/// The node arena and attribute forest that every fragment parse of a
/// crate shares, with the parser's scratch buffers between parses.
pub struct FragmentArena {
    pub(super) ast: Option<Ast>,
    pub(super) attr_builder: TreeBuilder,
    pub(super) capture_builder: TreeBuilder,
    pub(super) scratch: Vec<u32>,
    pub(super) lit_scratch: Vec<u8>,
    pub(super) if_chain: Vec<(u32, NodeId, NodeId)>,
    /// [`super::generated::Opaques::whole_statements`] of every parse.
    pub whole_statements: bool,
}

impl FragmentArena {
    pub fn new() -> FragmentArena {
        FragmentArena {
            ast: Some(Ast::with_capacity(0)),
            attr_builder: TreeBuilder::new(),
            capture_builder: TreeBuilder::new(),
            scratch: Vec::new(),
            lit_scratch: Vec::new(),
            if_chain: Vec::new(),
            whole_statements: false,
        }
    }
}

impl FragmentArena {
    /// The arena's syntax and attribute tokens, for installing parsed
    /// fragments into a unit.
    pub fn source(&self) -> super::copy::CopySource<'_> {
        super::copy::CopySource {
            ast: self.ast.as_ref().expect("the fragment arena is not in use"),
            attr_nodes: self.attr_builder.nodes(),
        }
    }
}

impl FragmentArena {
    /// Moves the syntax of a finished fragment parse, nodes
    /// `first..=last`, to its capture's re-spelled image (a capture that
    /// holds generated documentation tokens is spelled as its tokens
    /// joined by spaces): the copy's spans follow `pieces` ([`Shift`]),
    /// so installing it later moves them by one delta. Returns the copy
    /// of `last`; the copy has as many nodes as the original.
    pub fn respell(&mut self, first: u32, last: u32, pieces: &[(u32, u32, u32)]) -> NodeId {
        use super::copy::{CopySource, Shift, copy_range};
        let ast = self.ast.as_mut().expect("the fragment arena is not in use");
        let mut scratch = Ast::with_capacity(0);
        let mut scratch_attrs = TreeBuilder::new();
        let source = CopySource {
            ast,
            attr_nodes: self.attr_builder.nodes(),
        };
        let root = copy_range(
            &source,
            first,
            last,
            &mut scratch,
            &mut scratch_attrs,
            Shift::Pieces(pieces),
        );
        let source = CopySource {
            ast: &scratch,
            attr_nodes: scratch_attrs.nodes(),
        };
        copy_range(
            &source,
            0,
            root.index(),
            ast,
            &mut self.attr_builder,
            Shift::By(0),
        )
    }
}

impl Default for FragmentArena {
    fn default() -> Self {
        FragmentArena::new()
    }
}

/// What a fragment parse produced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FragmentRoot {
    /// A syntax node in the arena.
    Node(NodeId),
    /// A visibility, which owns at most its restriction path.
    Vis(Vis),
    /// A `meta` fragment without a value expression.
    None,
}

/// A finished fragment parse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub root: FragmentRoot,
    /// The nodes the fragment added to the arena.
    pub nodes: u32,
    /// The list index of the first token not consumed whole.
    pub end: usize,
    /// The token at `end`: the rest of a split token, or end of input.
    pub rest: Tok,
}

/// Parses `fragment` over `list` (whose spellings are in `src`) starting
/// at `list[index]`, whose unconsumed part is `first`. The end of input is
/// at offset `eof`. Opaque fragments the tokens hold (`refs`, whose syntax
/// is in the arena) are installed from their typed facts.
#[allow(clippy::too_many_arguments)]
pub fn parse_fragment(
    src: &str,
    list: &[Tok],
    index: usize,
    first: Tok,
    eof: u32,
    fragment: Fragment,
    arena: &mut FragmentArena,
    refs: &[super::generated::OpaqueRef],
    meta_toks: &[(crate::lexer::Span, TokenKind)],
    edition: crate::edition::Edition,
) -> Result<Parsed, ParseError> {
    let mut cursor = Cursor::over_tokens(src, list, index, first, eof);
    cursor.set_edition(edition);
    let opaques = super::generated::Opaques {
        source: None,
        refs,
        meta_toks,
        whole_statements: arena.whole_statements,
        // (A block's text comes from a macro's expansion.)
        platform: Default::default(),
    };
    let mut parser = Parser::fragment(src, cursor, arena);
    if !refs.is_empty() {
        parser.opaques = Some(&opaques);
    }
    let before = parser.next_id();
    let result = parser
        .fragment_root(fragment)
        .and_then(|root| Ok((root, parser.cursor.list_position()?)));
    let nodes = parser.next_id() - before;
    parser.into_arena(arena);
    let (root, (end, rest)) = result?;
    Ok(Parsed {
        root,
        nodes,
        end,
        rest,
    })
}

impl Parser<'_> {
    fn fragment_root(&mut self, fragment: Fragment) -> PResult<FragmentRoot> {
        let node = match fragment {
            Fragment::Block => {
                let lo = self.tok()?.span.lo;
                let block = self.block(lo, BlockFlavor::Plain, Outer::NONE)?;
                if let Kind::Attributed { .. } = self.kind(block) {
                    let hi = self.hi(block);
                    return Err(ParseError::new(hi, ErrorKind::BlockFragmentAttribute));
                }
                block
            }
            Fragment::Expr => self.expr()?,
            Fragment::Item => {
                let attrs = self.outer_attributes()?;
                self.item(ItemOwner::Fragment, attrs)?
            }
            Fragment::Literal => self.literal_maybe_minus()?,
            Fragment::Meta => return self.meta_item(),
            Fragment::Pat => self.pattern_top()?,
            Fragment::PatParam => self.pattern_single()?,
            Fragment::Path => self.path_with(PathStyle::Type)?,
            Fragment::Stmt => self.stmt_fragment()?,
            Fragment::Ty => self.ty()?,
            Fragment::Vis => return Ok(FragmentRoot::Vis(self.visibility(true)?)),
        };
        Ok(FragmentRoot::Node(node))
    }

    /// A literal, or `-` and a literal (rustc's
    /// `parse_literal_maybe_minus`).
    fn literal_maybe_minus(&mut self) -> PResult<NodeId> {
        let tok = self.tok()?;
        if !tok.is(Punct::Minus) {
            return self.literal_token();
        }
        self.bump()?;
        let operand = self.literal_token()?;
        Ok(self.node(
            tok.span.lo,
            Kind::Unary {
                op: UnOp::Negate,
                operand,
            },
        ))
    }

    /// A literal token, or an opaque `literal` or `expr` fragment that is
    /// one (rustc's `eat_token_lit`).
    fn literal_token(&mut self) -> PResult<NodeId> {
        let tok = self.tok()?;
        if tok.kind == Some(TokenKind::Opaque)
            && let Some(found) = self.opaque_at(tok)
            && matches!(found.fragment, Fragment::Literal | Fragment::Expr)
            && self.opaque_literal(&found, false)
        {
            return self.install_opaque(tok);
        }
        if !tok.is_literal() {
            return Err(self.error_at(tok, ErrorKind::ExpectedLiteral));
        }
        self.literal()
    }

    /// An attribute's contents (rustc's `parse_attr_item`): an optional
    /// `unsafe(...)` wrapper, a module path, and a delimited token tree or
    /// `= EXPR`. Only the value expression becomes syntax nodes.
    fn meta_item(&mut self) -> PResult<FragmentRoot> {
        let is_unsafe = self.eat_kw(Keyword::Unsafe)?;
        if is_unsafe {
            self.expect(Punct::OpenParen)?;
        }
        let leading = self.eat(Punct::PathSep)?;
        let first = self.tok()?;
        if !leading && self.is_opaque_plain_path(&first) {
            self.bump()?;
        } else {
            loop {
                let segment = self.tok()?;
                if !segment.is_path_segment() {
                    return Err(self.error_at(segment, ErrorKind::ExpectedPathSegment));
                }
                self.bump()?;
                // `::{` and `::*` end the path before the `::` (rustc's
                // `is_import_coupler`).
                if !self.at(Punct::PathSep)?
                    || matches!(self.peek(1)?, next if next.is(Punct::OpenBrace) || next.is(Punct::Star))
                {
                    break;
                }
                self.bump()?;
            }
        }
        let tok = self.tok()?;
        let root = if is_open(&tok) {
            self.skip_token_tree()?;
            FragmentRoot::None
        } else if tok.is(Punct::Eq) {
            self.bump()?;
            FragmentRoot::Node(self.expr()?)
        } else {
            FragmentRoot::None
        };
        if is_unsafe {
            self.expect(Punct::CloseParen)?;
        }
        Ok(root)
    }

    /// Consumes the delimited group at the current opening delimiter. The
    /// listed tokens are balanced.
    fn skip_token_tree(&mut self) -> PResult<()> {
        let mut depth = 0u32;
        loop {
            let tok = self.bump()?;
            if is_open(&tok) {
                depth += 1;
            } else if is_close(&tok) {
                depth -= 1;
                if depth == 0 {
                    return Ok(());
                }
            } else if tok.is_eof() {
                return Err(self.error_at(tok, ErrorKind::CaptureUnclosed));
            }
        }
    }
}

fn is_open(tok: &Tok) -> bool {
    matches!(
        tok.kind,
        Some(TokenKind::Punct(
            Punct::OpenParen | Punct::OpenBracket | Punct::OpenBrace
        ))
    )
}

fn is_close(tok: &Tok) -> bool {
    matches!(
        tok.kind,
        Some(TokenKind::Punct(
            Punct::CloseParen | Punct::CloseBracket | Punct::CloseBrace
        ))
    )
}
