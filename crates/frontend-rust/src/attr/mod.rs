//! Attribute syntax.
//!
//! Attributes are read from a token [`Forest`] at a position the syntax
//! owner chooses: the root siblings for the token trees dump, and later
//! the attributes a parser demands on items, fields, statements or
//! parameters. An attribute is a simple path and one input. The input
//! stays typed tokens: a delimited group, or the expression tokens after
//! `=`. Documentation comments become [`AttrKind::Doc`] with a borrowed
//! body range, so no synthetic `doc = "..."` string is printed or relexed.
//!
//! Errors are reported where the missing or unexpected element begins. A
//! sequence that runs out reports the offset of the node after it (see
//! [`Forest::offset`]).

use std::ops::Range;

use crate::diagnostics::SourceError;
use crate::lexer::{Keyword, Punct, Span, keyword};
use crate::tree::{Delim, Forest, Node, NodeKind, Style, doc_comment, ident_name};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Safety {
    Safe,
    /// `#[unsafe(...)]`.
    Unsafe,
}

impl Safety {
    pub fn name(self) -> &'static str {
        match self {
            Safety::Safe => "safe",
            Safety::Unsafe => "unsafe",
        }
    }
}

/// One attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attr {
    /// The whole source attribute (`#` through `]`, or the doc comment).
    /// Attributes expanded from a `cfg_attr` keep that attribute's span.
    pub span: Span,
    pub style: Style,
    pub kind: AttrKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrKind {
    Normal(AttrItem),
    /// A documentation comment: the `doc` attribute whose value is the
    /// comment body.
    Doc(Span),
}

/// The contents of `#[...]` or of one attribute listed in a `cfg_attr`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrItem {
    pub safety: Safety,
    pub path: AttrPath,
    pub input: AttrInput,
}

/// The nodes `lo..hi` of a simple path: an optional leading `::`, then
/// segments separated by `::`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrPath {
    pub lo: u32,
    pub hi: u32,
}

impl AttrPath {
    pub fn is_absolute(self, forest: &Forest) -> bool {
        forest.node(self.lo).is_punct(Punct::PathSep)
    }

    /// The segment names, without raw-identifier prefixes.
    pub fn segments<'a>(self, forest: &'a Forest, src: &'a str) -> impl Iterator<Item = &'a str> {
        (self.lo..self.hi)
            .filter_map(move |id| ident_name(src, forest.node(id)).map(|(name, _)| name))
    }

    /// The path's single relative segment (raw or not), when it is one.
    pub fn word<'s>(self, forest: &Forest, src: &'s str) -> Option<&'s str> {
        (self.hi == self.lo + 1)
            .then(|| ident_name(src, forest.node(self.lo)))
            .flatten()
            .map(|(segment, _)| segment)
    }

    /// Whether the path is the single relative segment `name` (raw or not).
    pub fn is_word(self, forest: &Forest, src: &str, name: &str) -> bool {
        self.word(forest, src) == Some(name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrInput {
    /// No input: `#[test]`.
    Word,
    /// One delimited group, of any delimiter: `#[allow(x)]`, `#[x[y]]`.
    Group(u32),
    /// `= tokens`: the expression token nodes `first..after`.
    Value { first: u32, after: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttrError {
    pub offset: u32,
    pub kind: AttrErrorKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttrErrorKind {
    /// `#` (or `#!`) not followed by a bracket group.
    ExpectedBracket,
    /// A missing path segment, or a keyword that cannot be one.
    ExpectedPathSegment,
    /// The attribute's tokens end where a path segment must stand;
    /// reported at the next token ([`AttrError::ends_at`]).
    MissingPathSegment,
    /// Something after the path other than nothing, one group or `=`;
    /// reported where the input begins.
    ExpectedInput,
    /// `=` without tokens after it; reported at the `=`.
    ExpectedValue,
    /// `unsafe` not followed by exactly one parenthesized attribute;
    /// reported at the attribute.
    UnsafeWithoutParens,
    /// `unsafe(unsafe(...))`; reported at the attribute.
    NestedUnsafe,
}

impl AttrErrorKind {
    pub fn message(self) -> &'static str {
        match self {
            AttrErrorKind::ExpectedBracket => "expected attribute bracket",
            AttrErrorKind::ExpectedPathSegment | AttrErrorKind::MissingPathSegment => {
                "expected attribute path segment"
            }
            AttrErrorKind::ExpectedInput => "expected one attribute input",
            AttrErrorKind::ExpectedValue => "expected attribute value",
            AttrErrorKind::UnsafeWithoutParens => {
                "unsafe attribute requires one parenthesized attribute"
            }
            AttrErrorKind::NestedUnsafe => "nested unsafe attribute wrapper",
        }
    }
}

impl From<AttrError> for SourceError {
    fn from(error: AttrError) -> SourceError {
        SourceError::new(error.offset, error.kind.message())
    }
}

impl AttrError {
    /// This error of an attribute the syntax holds, which ends at `end`:
    /// what its tokens lack is reported there, not at the next token.
    pub fn ends_at(self, end: u32) -> AttrError {
        match self.kind {
            AttrErrorKind::MissingPathSegment => error(end, self.kind),
            _ => self,
        }
    }
}

fn error(offset: u32, kind: AttrErrorKind) -> AttrError {
    AttrError { offset, kind }
}

/// Reads the attribute at sibling `at` of a sequence ending at `end`: a
/// documentation comment, or `#` and an optional `!` before a bracket
/// group. Returns `None` if the node starts no attribute, otherwise the
/// attribute and the sibling after it.
pub fn parse_attribute(
    forest: &Forest,
    src: &str,
    at: u32,
    end: u32,
) -> Result<Option<(Attr, u32)>, AttrError> {
    let node = forest.node(at);
    if let NodeKind::Token(kind) = node.kind
        && let Some((style, body)) = doc_comment(kind, node.span)
    {
        let attr = Attr {
            span: node.span,
            style,
            kind: AttrKind::Doc(body),
        };
        return Ok(Some((attr, at + 1)));
    }
    if !node.is_punct(Punct::Pound) {
        return Ok(None);
    }
    let sequence = at..end;
    let (style, bracket) = if forest.is_punct_in(at + 1, &sequence, Punct::Not) {
        (Style::Inner, at + 2)
    } else {
        (Style::Outer, at + 1)
    };
    if !(sequence.contains(&bracket) && forest.node(bracket).group() == Some(Delim::Bracket)) {
        return Err(error(
            forest.offset(bracket),
            AttrErrorKind::ExpectedBracket,
        ));
    }
    let span = Span {
        lo: node.span.lo,
        hi: forest.node(bracket).span.hi,
    };
    let item = parse_item(forest, src, forest.children(bracket), span.lo)?;
    let attr = Attr {
        span,
        style,
        kind: AttrKind::Normal(item),
    };
    Ok(Some((attr, forest.node(bracket).after)))
}

/// Reads the attribute item that fills the sibling nodes `range`: a path
/// and its input, optionally wrapped in `unsafe(...)`. `attr_start` is the
/// offset of the whole attribute, where wrapper errors are reported.
pub fn parse_item(
    forest: &Forest,
    src: &str,
    range: Range<u32>,
    attr_start: u32,
) -> Result<AttrItem, AttrError> {
    if !(range.start < range.end && is_keyword(forest, src, range.start, Keyword::Unsafe)) {
        let (path, input) = path_and_input(forest, src, range)?;
        return Ok(AttrItem {
            safety: Safety::Safe,
            path,
            input,
        });
    }
    let group = range.start + 1;
    let wrapped = group < range.end
        && forest.node(group).group() == Some(Delim::Paren)
        && forest.node(group).after == range.end;
    if !wrapped {
        return Err(error(attr_start, AttrErrorKind::UnsafeWithoutParens));
    }
    let inner = forest.children(group);
    if inner.start < inner.end && is_keyword(forest, src, inner.start, Keyword::Unsafe) {
        return Err(error(attr_start, AttrErrorKind::NestedUnsafe));
    }
    let (path, input) = path_and_input(forest, src, inner)?;
    Ok(AttrItem {
        safety: Safety::Unsafe,
        path,
        input,
    })
}

fn path_and_input(
    forest: &Forest,
    src: &str,
    range: Range<u32>,
) -> Result<(AttrPath, AttrInput), AttrError> {
    let mut at = range.start;
    if forest.is_punct_in(at, &range, Punct::PathSep) {
        at += 1;
    }
    loop {
        if !range.contains(&at) {
            return Err(error(forest.offset(at), AttrErrorKind::MissingPathSegment));
        }
        if !is_path_segment(src, forest.node(at)) {
            return Err(error(forest.offset(at), AttrErrorKind::ExpectedPathSegment));
        }
        at += 1;
        if !forest.is_punct_in(at, &range, Punct::PathSep) {
            break;
        }
        at += 1;
    }
    let path = AttrPath {
        lo: range.start,
        hi: at,
    };
    if at == range.end {
        return Ok((path, AttrInput::Word));
    }
    let node = forest.node(at);
    let input = if node.group().is_some() && node.after == range.end {
        AttrInput::Group(at)
    } else if node.is_punct(Punct::Eq) {
        if at + 1 == range.end {
            return Err(error(node.span.lo, AttrErrorKind::ExpectedValue));
        }
        AttrInput::Value {
            first: at + 1,
            after: range.end,
        }
    } else {
        return Err(error(node.span.lo, AttrErrorKind::ExpectedInput));
    };
    Ok((path, input))
}

/// Whether a non-raw identifier node spells keyword `kw`.
fn is_keyword(forest: &Forest, src: &str, id: u32, kw: Keyword) -> bool {
    matches!(ident_name(src, forest.node(id)), Some((name, false)) if keyword(name.as_bytes()) == Some(kw))
}

/// An identifier that can be a simple-path segment under edition-2024
/// keyword rules: not a keyword, a path-segment keyword (`crate`, `self`,
/// `Self`, `super`), or a raw identifier other than those and `_`.
fn is_path_segment(src: &str, node: &Node) -> bool {
    match ident_name(src, node) {
        Some((name, raw)) => match keyword(name.as_bytes()) {
            None => true,
            Some(kw) if raw => kw.can_be_raw(),
            Some(kw) => kw.is_path_segment(),
        },
        None => false,
    }
}

#[cfg(test)]
mod tests;
