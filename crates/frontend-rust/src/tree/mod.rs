//! Token trees (PA3).
//!
//! A [`Forest`] is one flat preorder array of [`Node`]s. A group node spans
//! its opening and closing delimiters and records `after`, the index of the
//! first node past its subtree, so siblings are reached by jumping over
//! subtrees and no node owns another. Whitespace and ordinary comments are
//! dropped; documentation comments stay as tokens of their doc kind.
//! Literal tokens are not decoded: macro consumers decide when a token
//! denotes a literal expression.
//!
//! [`TreeBuilder`] groups tokens one at a time with an explicit stack of
//! open groups, so nesting depth costs no recursion. A whole source file
//! uses [`Forest::build`]. A later parser that captures one delimited macro
//! input feeds the builder tokens from its own cursor and stops when
//! [`TreeBuilder::depth`] returns to zero.

use std::ops::Range;

use crate::diag::SourceError;
use crate::lexer::{LexError, LexErrorKind, Lexer, Punct, Span, Token, TokenKind};

/// A delimiter pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Delim {
    Paren,
    Bracket,
    Brace,
}

impl Delim {
    pub fn name(self) -> &'static str {
        match self {
            Delim::Paren => "paren",
            Delim::Bracket => "bracket",
            Delim::Brace => "brace",
        }
    }

    fn opened_by(punct: Punct) -> Option<Delim> {
        match punct {
            Punct::OpenParen => Some(Delim::Paren),
            Punct::OpenBracket => Some(Delim::Bracket),
            Punct::OpenBrace => Some(Delim::Brace),
            _ => None,
        }
    }

    fn closed_by(punct: Punct) -> Option<Delim> {
        match punct {
            Punct::CloseParen => Some(Delim::Paren),
            Punct::CloseBracket => Some(Delim::Bracket),
            Punct::CloseBrace => Some(Delim::Brace),
            _ => None,
        }
    }
}

/// Whether a documentation comment or attribute is outer (`///`, `#[`) or
/// inner (`//!`, `#![`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Outer,
    Inner,
}

impl Style {
    pub fn name(self) -> &'static str {
        match self {
            Style::Outer => "outer",
            Style::Inner => "inner",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// A delimited group; its children follow it.
    Group(Delim),
    /// A token that is not a delimiter, whitespace or ordinary comment.
    /// Documentation comments keep their doc kinds.
    Token(TokenKind),
}

/// One forest node: 16 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    /// A group spans both delimiters.
    pub span: Span,
    /// The index of the first node after this node's subtree (`id + 1` for
    /// a token).
    pub after: u32,
    pub kind: NodeKind,
}

impl Node {
    pub fn is_punct(&self, punct: Punct) -> bool {
        self.kind == NodeKind::Token(TokenKind::Punct(punct))
    }

    pub fn group(&self) -> Option<Delim> {
        match self.kind {
            NodeKind::Group(delim) => Some(delim),
            NodeKind::Token(_) => None,
        }
    }
}

/// The style and body of a documentation comment token: the bytes after
/// the three-byte introducer, without a block comment's final `*/`.
pub fn doc_comment(kind: TokenKind, span: Span) -> Option<(Style, Span)> {
    let (style, close) = match kind {
        TokenKind::OuterLineDoc => (Style::Outer, 0),
        TokenKind::InnerLineDoc => (Style::Inner, 0),
        TokenKind::OuterBlockDoc => (Style::Outer, 2),
        TokenKind::InnerBlockDoc => (Style::Inner, 2),
        _ => return None,
    };
    Some((
        style,
        Span {
            lo: span.lo + 3,
            hi: span.hi - close,
        },
    ))
}

/// The name of an identifier token without a raw prefix, and whether it
/// was raw.
#[inline]
pub fn ident_name<'a>(src: &'a str, node: &Node) -> Option<(&'a str, bool)> {
    match node.kind {
        NodeKind::Token(TokenKind::Ident) => Some((&src[node.span.range()], false)),
        NodeKind::Token(TokenKind::RawIdent) => {
            Some((&src[node.span.lo as usize + 2..node.span.hi as usize], true))
        }
        _ => None,
    }
}

/// A token-tree error at a normalized source offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeError {
    pub offset: u32,
    pub kind: TreeErrorKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeErrorKind {
    Lex(LexErrorKind),
    /// A closing delimiter without an open group; reported at it.
    UnexpectedClose,
    /// A closing delimiter of another kind than the innermost open group;
    /// reported at it.
    MismatchedClose,
    /// End of input inside a group; reported at the innermost open
    /// delimiter.
    Unclosed,
    /// A CR in a documentation comment body; reported at the comment.
    BareCrInDoc,
}

impl TreeErrorKind {
    pub fn message(self) -> &'static str {
        match self {
            TreeErrorKind::Lex(kind) => kind.message(),
            TreeErrorKind::UnexpectedClose => "unexpected closing delimiter",
            TreeErrorKind::MismatchedClose => "mismatched closing delimiter",
            TreeErrorKind::Unclosed => "unclosed delimiter",
            TreeErrorKind::BareCrInDoc => "bare carriage return in documentation comment",
        }
    }
}

impl From<LexError> for TreeError {
    fn from(error: LexError) -> TreeError {
        TreeError {
            offset: error.offset,
            kind: TreeErrorKind::Lex(error.kind),
        }
    }
}

impl From<TreeError> for SourceError {
    fn from(error: TreeError) -> SourceError {
        SourceError::new(error.offset, error.kind.message())
    }
}

/// Groups tokens into a forest.
#[derive(Default)]
pub struct TreeBuilder {
    nodes: Vec<Node>,
    /// Indices of the open groups, innermost last.
    open: Vec<u32>,
}

impl TreeBuilder {
    pub fn new() -> TreeBuilder {
        TreeBuilder::default()
    }

    /// A builder that continues a finished forest (PA8 generated
    /// attribute captures append to a unit's attribute forest).
    pub fn resume(forest: Forest) -> TreeBuilder {
        TreeBuilder {
            nodes: forest.nodes,
            open: Vec::new(),
        }
    }

    /// The nodes pushed so far.
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// Appends a node copied from another forest; its `after` is already
    /// relative to this builder.
    pub fn push_node(&mut self, node: Node) {
        debug_assert!(self.open.is_empty());
        self.nodes.push(node);
    }

    /// A builder whose node array starts with room for `nodes` nodes.
    pub fn with_capacity(nodes: usize) -> TreeBuilder {
        TreeBuilder {
            nodes: Vec::with_capacity(nodes),
            open: Vec::new(),
        }
    }

    /// The number of open groups. A capture of one delimited input ends
    /// when this returns to zero.
    pub fn depth(&self) -> usize {
        self.open.len()
    }

    /// The number of nodes pushed so far: the index of the next node.
    pub fn len(&self) -> u32 {
        self.nodes.len() as u32
    }

    /// Ends a sequence of root siblings that an accumulating forest keeps
    /// (PA5 attribute captures): an empty boundary node at `offset`, the
    /// position of the source token after the sequence. A sequence that
    /// runs out reports its missing element there, as it would in a forest
    /// of the whole file. Boundary nodes are never part of a sequence.
    pub fn push_boundary(&mut self, offset: u32) {
        debug_assert!(self.open.is_empty());
        let index = self.nodes.len() as u32;
        self.nodes.push(Node {
            span: Span {
                lo: offset,
                hi: offset,
            },
            after: index + 1,
            kind: NodeKind::Token(TokenKind::Whitespace),
        });
    }

    /// Runs `f` on the closed forest pushed so far, without copying it.
    pub fn with_forest<R>(&mut self, eof: u32, f: impl FnOnce(&Forest) -> R) -> R {
        debug_assert!(self.open.is_empty());
        let forest = Forest {
            nodes: std::mem::take(&mut self.nodes),
            eof,
        };
        let result = f(&forest);
        self.nodes = forest.nodes;
        result
    }

    /// Adds the next token of `src`. Whitespace and ordinary comments are
    /// skipped.
    pub fn push(&mut self, src: &str, token: Token) -> Result<(), TreeError> {
        let index = self.nodes.len() as u32;
        let kind = match token.kind {
            TokenKind::Whitespace | TokenKind::LineComment | TokenKind::BlockComment => {
                return Ok(());
            }
            TokenKind::Punct(punct) => {
                if let Some(delim) = Delim::opened_by(punct) {
                    self.open.push(index);
                    NodeKind::Group(delim)
                } else if let Some(delim) = Delim::closed_by(punct) {
                    return self.close(delim, token.span);
                } else {
                    NodeKind::Token(token.kind)
                }
            }
            kind => {
                if let Some((_, body)) = doc_comment(kind, token.span)
                    && src.as_bytes()[body.range()].contains(&b'\r')
                {
                    return Err(TreeError {
                        offset: token.span.lo,
                        kind: TreeErrorKind::BareCrInDoc,
                    });
                }
                NodeKind::Token(kind)
            }
        };
        self.nodes.push(Node {
            span: token.span,
            after: index + 1,
            kind,
        });
        Ok(())
    }

    fn close(&mut self, delim: Delim, span: Span) -> Result<(), TreeError> {
        let error = |kind| TreeError {
            offset: span.lo,
            kind,
        };
        let open = self
            .open
            .pop()
            .ok_or_else(|| error(TreeErrorKind::UnexpectedClose))?;
        let after = self.nodes.len() as u32;
        let group = &mut self.nodes[open as usize];
        if group.kind != NodeKind::Group(delim) {
            return Err(error(TreeErrorKind::MismatchedClose));
        }
        group.span.hi = span.hi;
        group.after = after;
        Ok(())
    }

    /// The finished forest. `eof` is the offset just past the input, where
    /// a sequence that runs out reports its missing element.
    pub fn finish(self, eof: u32) -> Result<Forest, TreeError> {
        self.check_closed()?;
        Ok(Forest {
            nodes: self.nodes,
            eof,
        })
    }

    /// Finishes the forest pushed since the builder was last empty and
    /// empties the builder for the next forest (PA4 macro captures). A
    /// small forest is copied out at its exact size, so the builder keeps
    /// its capacity and a capture costs one allocation; a large one takes
    /// the builder's array itself, trimmed, instead of doubling the peak
    /// footprint with a copy.
    pub fn finish_reusing(&mut self, eof: u32) -> Result<Forest, TreeError> {
        /// Forests of at least this many nodes (64 KiB) are not copied.
        const COPY_LIMIT: usize = 4096;
        let closed = self.check_closed();
        self.open.clear();
        if let Err(error) = closed {
            self.nodes.clear();
            return Err(error);
        }
        let nodes = if self.nodes.len() < COPY_LIMIT {
            let nodes = self.nodes.as_slice().to_vec();
            self.nodes.clear();
            nodes
        } else {
            let mut nodes = std::mem::take(&mut self.nodes);
            nodes.shrink_to_fit();
            nodes
        };
        Ok(Forest { nodes, eof })
    }

    fn check_closed(&self) -> Result<(), TreeError> {
        match self.open.last() {
            Some(&open) => Err(TreeError {
                offset: self.nodes[open as usize].span.lo,
                kind: TreeErrorKind::Unclosed,
            }),
            None => Ok(()),
        }
    }
}

/// A token forest in preorder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forest {
    nodes: Vec<Node>,
    eof: u32,
}

impl Forest {
    pub(crate) fn nodes_mut(&mut self) -> &mut [Node] {
        &mut self.nodes
    }

    pub(crate) fn eof(&self) -> u32 {
        self.eof
    }

    pub(crate) fn set_eof(&mut self, eof: u32) {
        self.eof = eof;
    }

    /// A forest without nodes.
    pub fn empty() -> Forest {
        Forest {
            nodes: Vec::new(),
            eof: 0,
        }
    }

    /// Groups the tokens of a whole source file (normalized text).
    pub fn build(src: &str) -> Result<Forest, TreeError> {
        // Real Rust source has roughly one non-trivia token per 8 bytes, so
        // one up-front reservation usually avoids growing the array.
        let mut builder = TreeBuilder::with_capacity(src.len() / 8 + 16);
        for token in Lexer::new(src) {
            builder.push(src, token?)?;
        }
        builder.finish(src.len() as u32)
    }

    /// Groups the tokens of `range` of `src`, which starts and ends
    /// between tokens; the spans are `src`'s.
    pub fn build_range(src: &str, range: Range<u32>) -> Result<Forest, TreeError> {
        let src = &src[..range.end as usize];
        let mut builder = TreeBuilder::new();
        for token in Lexer::at(src, range.start as usize) {
            builder.push(src, token?)?;
        }
        builder.finish(range.end)
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    pub fn len(&self) -> u32 {
        self.nodes.len() as u32
    }

    pub fn node(&self, id: u32) -> &Node {
        &self.nodes[id as usize]
    }

    /// The offset of node `id`, or the end offset past the last node. A
    /// sequence that ends before `id` reports a missing element here.
    pub fn offset(&self, id: u32) -> u32 {
        self.nodes
            .get(id as usize)
            .map_or(self.eof, |node| node.span.lo)
    }

    /// The node range of the root siblings.
    pub fn roots(&self) -> Range<u32> {
        0..self.len()
    }

    /// The node range of a group's children.
    pub fn children(&self, group: u32) -> Range<u32> {
        group + 1..self.node(group).after
    }

    /// Whether node `id` lies in `range` and is the punctuation `punct`.
    pub fn is_punct_in(&self, id: u32, range: &Range<u32>, punct: Punct) -> bool {
        range.contains(&id) && self.node(id).is_punct(punct)
    }

    /// The first sibling in `from..end` that is the punctuation `punct`,
    /// or `end`. Groups are skipped whole.
    pub fn find_sibling(&self, from: u32, end: u32, punct: Punct) -> u32 {
        let mut id = from;
        while id < end && !self.node(id).is_punct(punct) {
            id = self.node(id).after;
        }
        id
    }
}

#[cfg(test)]
mod tests;
