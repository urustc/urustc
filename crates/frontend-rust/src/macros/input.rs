//! Invocation input: the captured forest as one flat list of classified
//! tokens.
//!
//! Inner delimiters become tokens, with each opening delimiter knowing its
//! closing partner so a `tt` fragment spans a group in one step. A
//! documentation comment becomes the tokens of `#[doc = r"BODY"]` (or
//! `#![...]`), as rustc desugars it. Their spellings are appended to the
//! shared text after the source as one image per comment, which the
//! parser reads through the classified tokens and never lexes; each image
//! remembers its comment's span so diagnostics report source offsets.

use super::Macros;
use crate::lexer::{Punct, Span, TokenKind};
use crate::syntax::{Capture, Tok, classify};
use crate::tree::{self, NodeKind, Style};

/// The generated tokens of one documentation comment.
#[derive(Clone, Copy, Debug)]
pub(super) struct DocGroup {
    /// The token index range.
    pub tokens: (u32, u32),
    /// The image span in the text.
    pub image: Span,
    /// The comment's source span.
    pub origin: Span,
}

#[derive(Default)]
pub(super) struct Input {
    pub toks: Vec<Tok>,
    /// For an opening delimiter, the index of its closing delimiter;
    /// otherwise the token's own index.
    pub close: Vec<u32>,
    /// Generated documentation tokens, in token order.
    pub docs: Vec<DocGroup>,
    /// The end-of-input offset for fragment parsing: the invocation's
    /// closing delimiter.
    pub eof: u32,
    /// Where an unmatched invocation is reported: its first token's source
    /// offset, or 0 without tokens.
    pub first_offset: u32,
    open: Vec<(u32, u32, u32)>,
    body: String,
    /// The edition fragments of this input parse by (its unit's, PA34).
    pub edition: crate::edition::Edition,
}

impl Input {
    /// Flattens the invocation input `capture` (delimiters included).
    pub fn build(&mut self, macros: &mut Macros, capture: &Capture) {
        self.toks.clear();
        self.close.clear();
        self.docs.clear();
        self.open.clear();
        let forest = &capture.forest;
        let children = forest.children(0);
        for id in children.clone() {
            while let Some(&(after, open, hi)) = self.open.last()
                && after <= id
            {
                self.open.pop();
                self.close_group(open, hi);
            }
            let node = *forest.node(id);
            match node.kind {
                NodeKind::Group(delim) => {
                    let punct = match delim {
                        tree::Delim::Paren => Punct::OpenParen,
                        tree::Delim::Bracket => Punct::OpenBracket,
                        tree::Delim::Brace => Punct::OpenBrace,
                    };
                    let index = self.toks.len() as u32;
                    self.push(punct_tok(punct, node.span.lo));
                    self.open.push((node.after, index, node.span.hi));
                }
                NodeKind::Token(kind) => match tree::doc_comment(kind, node.span) {
                    Some((style, body)) => self.push_doc(macros, node.span, style, body),
                    None => {
                        let tok = classify(&macros.text, node.span, kind);
                        self.push(tok);
                    }
                },
            }
        }
        while let Some((_, open, hi)) = self.open.pop() {
            self.close_group(open, hi);
        }
        // The input ends at the invocation's closing delimiter.
        self.eof = capture.span.hi - 1;
        self.first_offset = match self.toks.first() {
            None => 0,
            Some(tok) => self.origin(tok.span.lo, macros.src_len),
        };
    }

    fn push(&mut self, tok: Tok) {
        self.close.push(self.toks.len() as u32);
        self.toks.push(tok);
    }

    /// Ends the group opened at token `open` with the delimiter before
    /// `hi`.
    fn close_group(&mut self, open: u32, hi: u32) {
        let punct = match self.toks[open as usize].kind {
            Some(TokenKind::Punct(Punct::OpenParen)) => Punct::CloseParen,
            Some(TokenKind::Punct(Punct::OpenBracket)) => Punct::CloseBracket,
            _ => Punct::CloseBrace,
        };
        let index = self.toks.len() as u32;
        self.push(punct_tok(punct, hi - 1));
        self.close[open as usize] = index;
    }

    /// Appends the tokens of `#[doc = r"BODY"]` (`#![...]` when inner) for
    /// the comment at `origin`, spelled in a new image.
    #[cold]
    fn push_doc(&mut self, macros: &mut Macros, origin: Span, style: Style, body: Span) {
        self.body.clear();
        self.body.push_str(&macros.text[body.range()]);
        // rustc's raw-string hash count: one more than the longest run of
        // `#` after a quote.
        let mut hashes = 0;
        let mut run = 0;
        for c in self.body.chars() {
            run = match c {
                '"' => 1,
                '#' if run > 0 => run + 1,
                _ => 0,
            };
            hashes = hashes.max(run);
        }
        let text = &mut macros.text;
        let first = self.toks.len() as u32;
        let image_lo = text.len() as u32;
        let token = |toks: &mut Self, text: &mut String, spelling: &str, kind: TokenKind| {
            let lo = text.len() as u32;
            text.push_str(spelling);
            let span = Span {
                lo,
                hi: text.len() as u32,
            };
            toks.push(classify(text, span, kind));
        };
        token(self, text, "#", TokenKind::Punct(Punct::Pound));
        if style == Style::Inner {
            token(self, text, "!", TokenKind::Punct(Punct::Not));
        }
        let open = self.toks.len() as u32;
        token(self, text, "[", TokenKind::Punct(Punct::OpenBracket));
        token(self, text, "doc", TokenKind::Ident);
        token(self, text, "=", TokenKind::Punct(Punct::Eq));
        let mut literal = String::with_capacity(self.body.len() + 2 * hashes + 3);
        literal.push('r');
        literal.extend(std::iter::repeat_n('#', hashes));
        literal.push('"');
        literal.push_str(&self.body);
        literal.push('"');
        literal.extend(std::iter::repeat_n('#', hashes));
        token(self, text, &literal, TokenKind::RawStr);
        let close = self.toks.len() as u32;
        token(self, text, "]", TokenKind::Punct(Punct::CloseBracket));
        self.close[open as usize] = close;
        let image = Span {
            lo: image_lo,
            hi: text.len() as u32,
        };
        // A space keeps adjacent images apart, so an image end is never
        // the next image's start.
        text.push(' ');
        self.docs.push(DocGroup {
            tokens: (first, self.toks.len() as u32),
            image,
            origin,
        });
    }

    /// The source offset of text offset `offset`: itself in the source,
    /// or the start of the comment whose image contains it (the comment's
    /// end at the image end).
    pub fn origin(&self, offset: u32, src_len: usize) -> u32 {
        if (offset as usize) < src_len {
            return offset;
        }
        let at = self.docs.partition_point(|doc| doc.image.hi < offset);
        match self.docs.get(at) {
            Some(doc) if doc.image.lo <= offset => {
                if offset == doc.image.hi {
                    doc.origin.hi
                } else {
                    doc.origin.lo
                }
            }
            _ => offset,
        }
    }

    /// Whether the tokens `start..end` include generated ones.
    pub fn has_docs(&self, start: u32, end: u32) -> bool {
        let at = self.docs.partition_point(|doc| doc.tokens.1 <= start);
        self.docs.get(at).is_some_and(|doc| doc.tokens.0 < end)
    }
}

fn punct_tok(punct: Punct, lo: u32) -> Tok {
    Tok {
        span: Span { lo, hi: lo + 1 },
        kind: Some(TokenKind::Punct(punct)),
        kw: None,
    }
}
