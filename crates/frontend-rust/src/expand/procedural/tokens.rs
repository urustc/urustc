//! The compilation's token streams, as rustc's `TokenStream` holds them:
//! punctuation glued into compound operators, each token with rustc's
//! spacing (`Alone`, `Joint`, `JointHidden`), and groups with the spacing
//! of both delimiters. The host sees bridge trees: one `Punct` per
//! character, and the spacing the compilation recorded as marks it only
//! carries back ([`marks`]).
use std::rc::Rc;

use super::wire::{Delimiter, LitKind, Literal, Spaced, Tree, marks};
use crate::lexer::{Lexer, Punct, TokenKind};
use crate::names::nfc_normalized;

/// rustc's `Spacing` of a token: what immediately follows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    /// Whitespace, a comment or the end.
    Alone,
    /// Punctuation.
    Joint,
    /// Any other token.
    JointHidden,
}

/// One token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    /// Punctuation, glued: `::`, `+=`, `..=`.
    Op(&'static str),
    Ident {
        sym: Rc<str>,
        raw: bool,
        /// An identifier a `$x:ident` substitution made (rustc's `NtIdent`
        /// in a stream the macro has not rebuilt): printing spaces it from
        /// a following `(` or `!`. On the wire, the ident's
        /// [`marks::OPEN`] flag.
        nt: bool,
    },
    /// A lifetime; `sym` lacks the quote.
    Lifetime { sym: Rc<str>, raw: bool },
    Lit {
        kind: LitKind,
        symbol: Rc<str>,
        suffix: Option<Rc<str>>,
    },
    /// A documentation comment; `data` is its text after `///`, `//!`,
    /// `/**` or `/*!` (before `*/`).
    Doc {
        inner: bool,
        block: bool,
        data: String,
    },
}

/// One token tree; spans are handles into the expansion's table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TT {
    Token {
        tok: Tok,
        span: u32,
        spacing: Spacing,
    },
    Group {
        delim: Delimiter,
        open: u32,
        close: u32,
        entire: u32,
        open_spacing: Spacing,
        close_spacing: Spacing,
        stream: Vec<TT>,
        /// The substituted fragment a delimiter-free group stands for.
        capture: Option<u32>,
    },
}

/// Every operator rustc's tokens spell, single characters first.
const OPS: [&str; 47] = [
    "=", "<", ">", "!", "~", "+", "-", "*", "/", "%", "^", "&", "|", "@", ".", ",", ";", ":", "#",
    "$", "?", "'", "<=", "==", "!=", ">=", "&&", "||", "<<", ">>", "+=", "-=", "*=", "/=", "%=",
    "^=", "&=", "|=", "<<=", ">>=", "..", "...", "..=", "::", "->", "<-", "=>",
];

/// The interned spelling of operator `text`.
pub fn op(text: &str) -> Option<&'static str> {
    OPS.iter().copied().find(|&o| o == text)
}

/// rustc's `Token::glue` of two operators.
fn glue(a: &str, b: &str) -> Option<&'static str> {
    let glued = match (a, b) {
        ("=", "=") => "==",
        ("=", ">") => "=>",
        ("<", "=") => "<=",
        ("<", "<") => "<<",
        ("<", "<=") => "<<=",
        ("<", "-") => "<-",
        (">", "=") => ">=",
        (">", ">") => ">>",
        (">", ">=") => ">>=",
        ("!", "=") => "!=",
        ("+" | "-" | "*" | "/" | "%" | "^" | "&" | "|" | "<<" | ">>", "=") => {
            return op(&format!("{a}="));
        }
        ("-", ">") => "->",
        ("&", "&") => "&&",
        ("|", "|") => "||",
        (".", ".") => "..",
        (".", "..") | ("..", ".") => "...",
        ("..", "=") => "..=",
        (":", ":") => "::",
        _ => return None,
    };
    Some(glued)
}

/// Appends `tt`, gluing it to a joint last token (rustc's `push_tree`).
pub fn push_tree(out: &mut Vec<TT>, tt: TT) {
    if let (
        Some(TT::Token {
            tok: last,
            spacing: Spacing::Joint | Spacing::JointHidden,
            ..
        }),
        TT::Token { tok, spacing, .. },
    ) = (out.last(), &tt)
    {
        let glued = match (last, tok) {
            (Tok::Op(a), Tok::Op(b)) => glue(a, b).map(Tok::Op),
            (Tok::Op("'"), Tok::Ident { sym, raw, .. }) => Some(Tok::Lifetime {
                sym: sym.clone(),
                raw: *raw,
            }),
            _ => None,
        };
        if let Some(glued) = glued {
            let spacing = *spacing;
            if let Some(TT::Token {
                tok, spacing: s, ..
            }) = out.last_mut()
            {
                *tok = glued;
                *s = spacing;
            }
            return;
        }
    }
    out.push(tt);
}

fn op_of(ch: u8) -> &'static str {
    let text = [ch];
    std::str::from_utf8(&text).ok().and_then(op).unwrap_or("?")
}

fn joint_mark(spacing: Spacing) -> u8 {
    if spacing == Spacing::Alone {
        0
    } else {
        marks::JOINT
    }
}

fn spacing_of(flag: u8) -> Spacing {
    if flag & marks::JOINT != 0 {
        Spacing::JointHidden
    } else {
        Spacing::Alone
    }
}

/// The compilation's stream of the host's trees.
pub fn from_wire(stream: &[Spaced]) -> Vec<TT> {
    let mut out = Vec::with_capacity(stream.len());
    let mut at = 0;
    while at < stream.len() {
        let spaced = &stream[at];
        if spaced.marks & marks::DOC != 0
            && let Some((doc, used)) = restore_doc(&stream[at..])
        {
            out.push(doc);
            at += used;
            continue;
        }
        at += 1;
        match &spaced.tree {
            Tree::Punct { ch, joint, span } => {
                let spacing = if *joint {
                    Spacing::Joint
                } else {
                    spacing_of(spaced.marks)
                };
                let tok = Tok::Op(op_of(*ch));
                push_tree(
                    &mut out,
                    TT::Token {
                        tok,
                        span: *span,
                        spacing,
                    },
                );
            }
            Tree::Ident { sym, raw, span } => push_tree(
                &mut out,
                TT::Token {
                    tok: Tok::Ident {
                        sym: sym.clone(),
                        raw: *raw,
                        nt: spaced.marks & marks::OPEN != 0,
                    },
                    span: *span,
                    spacing: spacing_of(spaced.marks),
                },
            ),
            Tree::Literal(literal) => literal_trees(&mut out, literal, spacing_of(spaced.marks)),
            Tree::Group {
                delimiter,
                open,
                close,
                entire,
                stream,
            } => out.push(TT::Group {
                delim: *delimiter,
                open: *open,
                close: *close,
                entire: *entire,
                open_spacing: if spaced.marks & marks::OPEN != 0 {
                    Spacing::JointHidden
                } else {
                    Spacing::Alone
                },
                close_spacing: spacing_of(spaced.marks),
                stream: from_wire(stream),
                capture: spaced.capture,
            }),
        }
    }
    out
}

/// A literal tree; a negative number is `-` and the number (rustc's
/// `to_internal`).
fn literal_trees(out: &mut Vec<TT>, literal: &Literal, spacing: Spacing) {
    let numeric = matches!(literal.kind, LitKind::Integer | LitKind::Float);
    let (minus, symbol) = match literal.symbol.strip_prefix('-') {
        Some(rest) if numeric => (true, rest.into()),
        _ => (false, literal.symbol.clone()),
    };
    if minus {
        push_tree(
            out,
            TT::Token {
                tok: Tok::Op("-"),
                span: literal.span,
                spacing: Spacing::JointHidden,
            },
        );
    }
    out.push(TT::Token {
        tok: Tok::Lit {
            kind: literal.kind,
            symbol,
            suffix: literal.suffix.clone(),
        },
        span: literal.span,
        spacing,
    });
}

/// A documentation comment the compilation sent as `#`, `!` and
/// `[doc = "..."]` and the host kept whole.
fn restore_doc(stream: &[Spaced]) -> Option<(TT, usize)> {
    let Tree::Punct { ch: b'#', span, .. } = stream[0].tree else {
        return None;
    };
    let block = stream[0].marks & marks::BLOCK != 0;
    let mut at = 1;
    let inner = matches!(stream.get(1)?.tree, Tree::Punct { ch: b'!', .. });
    if inner {
        at += 1;
    }
    let group = stream.get(at)?;
    let Tree::Group {
        delimiter: Delimiter::Bracket,
        stream: body,
        ..
    } = &group.tree
    else {
        return None;
    };
    let [_, _, value] = body.as_slice() else {
        return None;
    };
    let Tree::Literal(Literal {
        kind: LitKind::Str,
        symbol,
        ..
    }) = &value.tree
    else {
        return None;
    };
    let data = unescape_debug(symbol)?;
    let doc = TT::Token {
        tok: Tok::Doc { inner, block, data },
        span,
        spacing: spacing_of(group.marks),
    };
    Some((doc, at + 1))
}

/// Reverses `char::escape_debug` over a whole string.
fn unescape_debug(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next()? {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            '0' => out.push('\0'),
            '\\' => out.push('\\'),
            '\'' => out.push('\''),
            '"' => out.push('"'),
            'u' => {
                if chars.next()? != '{' {
                    return None;
                }
                let mut value = 0u32;
                loop {
                    let d = chars.next()?;
                    if d == '}' {
                        break;
                    }
                    value = value.checked_mul(16)? + d.to_digit(16)?;
                }
                out.push(char::from_u32(value)?);
            }
            _ => return None,
        }
    }
    Some(out)
}

/// The bridge's trees of `stream`. `split(span, i, len)` names character
/// `i` of a `len`-character operator spelled at `span`.
pub fn to_wire(stream: &[TT], split: &mut dyn FnMut(u32, usize, usize) -> u32) -> Vec<Spaced> {
    let mut out = Vec::with_capacity(stream.len());
    let punct = |ch: u8, joint: bool, span: u32, flag: u8| Spaced {
        tree: Tree::Punct { ch, joint, span },
        marks: flag,
        capture: None,
    };
    for tt in stream {
        match tt {
            TT::Token { tok, span, spacing } => {
                let span = *span;
                let flag = joint_mark(*spacing);
                match tok {
                    Tok::Op(text) => {
                        let len = text.len();
                        for (i, ch) in text.bytes().enumerate() {
                            let last = i + 1 == len;
                            let joint = !last || *spacing == Spacing::Joint;
                            let piece = if len == 1 { span } else { split(span, i, len) };
                            let f = if last { flag } else { marks::JOINT };
                            out.push(punct(ch, joint, piece, f));
                        }
                    }
                    Tok::Ident { sym, raw, nt } => out.push(Spaced {
                        tree: Tree::Ident {
                            sym: sym.clone(),
                            raw: *raw,
                            span,
                        },
                        marks: flag | if *nt { marks::OPEN } else { 0 },
                        capture: None,
                    }),
                    Tok::Lifetime { sym, raw } => {
                        out.push(punct(b'\'', true, span, marks::JOINT));
                        out.push(Spaced {
                            tree: Tree::Ident {
                                sym: sym.clone(),
                                raw: *raw,
                                span,
                            },
                            marks: flag,
                            capture: None,
                        });
                    }
                    Tok::Lit {
                        kind,
                        symbol,
                        suffix,
                    } => out.push(Spaced {
                        tree: Tree::Literal(Literal {
                            kind: *kind,
                            symbol: symbol.clone(),
                            suffix: suffix.clone(),
                            span,
                        }),
                        marks: flag,
                        capture: None,
                    }),
                    Tok::Doc { inner, block, data } => {
                        let doc = marks::DOC | if *block { marks::BLOCK } else { 0 };
                        out.push(punct(b'#', false, span, doc));
                        if *inner {
                            out.push(punct(b'!', false, span, 0));
                        }
                        let alone = |tree| Spaced {
                            tree,
                            marks: 0,
                            capture: None,
                        };
                        let body = vec![
                            alone(Tree::Ident {
                                sym: "doc".into(),
                                raw: false,
                                span,
                            }),
                            alone(Tree::Punct {
                                ch: b'=',
                                joint: false,
                                span,
                            }),
                            alone(Tree::Literal(Literal {
                                kind: LitKind::Str,
                                // Each character escaped on its own, as rustc does:
                                // a combining mark is escaped anywhere.
                                symbol: Rc::from(
                                    data.chars()
                                        .flat_map(char::escape_debug)
                                        .collect::<String>(),
                                ),
                                suffix: None,
                                span,
                            })),
                        ];
                        out.push(Spaced {
                            tree: Tree::Group {
                                delimiter: Delimiter::Bracket,
                                open: span,
                                close: span,
                                entire: span,
                                stream: Rc::new(body),
                            },
                            marks: flag,
                            capture: None,
                        });
                    }
                }
            }
            TT::Group {
                delim,
                open,
                close,
                entire,
                open_spacing,
                close_spacing,
                stream,
                capture,
            } => {
                let open_flag = if *open_spacing == Spacing::Alone {
                    0
                } else {
                    marks::OPEN
                };
                out.push(Spaced {
                    tree: Tree::Group {
                        delimiter: *delim,
                        open: *open,
                        close: *close,
                        entire: *entire,
                        stream: Rc::new(to_wire(stream, split)),
                    },
                    marks: open_flag | joint_mark(*close_spacing),
                    capture: *capture,
                });
            }
        }
    }
    out
}

/// Why text did not lex into a stream.
#[derive(Debug)]
pub struct LexFailure {
    pub message: &'static str,
    /// Whether the compilation reports it. Unbalanced delimiters are only
    /// the caller's to handle.
    pub reported: bool,
}

impl LexFailure {
    fn token(message: &'static str) -> LexFailure {
        LexFailure {
            message,
            reported: true,
        }
    }

    fn delimiter(message: &'static str) -> LexFailure {
        LexFailure {
            message,
            reported: false,
        }
    }
}

/// The first error rustc's lexer reports in `src` (text given to
/// `from_str`): a token that does not lex, or a literal whose spelling the
/// lexer rejects (an escape, a digit, a character count, an exponent).
/// Integer magnitudes, suffixes and binary float suffixes are the parser's
/// errors, which lexing alone does not report.
pub fn lexer_error(src: &str) -> Option<&'static str> {
    use crate::literal::LiteralErrorKind as E;
    let mut scratch = Vec::new();
    for token in Lexer::at(src, 0) {
        let token = match token {
            Ok(token) => token,
            Err(error) => return Some(error.kind.message()),
        };
        if let Err(error) = crate::literal::decode(src, token, &mut scratch) {
            let parser = matches!(
                error.kind,
                E::IntegerTooLarge
                    | E::InvalidIntegerSuffix
                    | E::InvalidFloatSuffix
                    | E::NonNumericSuffix
            ) || (error.kind == E::NonDecimalFloat && token.kind != TokenKind::Float);
            if !parser {
                return Some(error.kind.message());
            }
        }
        scratch.clear();
    }
    None
}

/// One lexed token before grouping: its kind, its byte range and whether
/// trivia follows it.
struct Raw {
    kind: TokenKind,
    lo: usize,
    hi: usize,
    spaced: bool,
}

/// What some spellings are in the text [`lex`] reads.
#[derive(Clone, Copy, Default)]
pub struct Reading {
    /// An unknown prefix is its identifier or lifetime (rustc before
    /// edition 2021), and what follows lexes on its own (`k#x` is `k`, `#`,
    /// `x`); otherwise it fails.
    pub split_prefixes: bool,
    /// `$crate` without a space is one word, as a `macro_rules!` body
    /// transcribed it; in written text it is `$` and `crate`.
    pub transcribed: bool,
}

/// Lexes `src` into a stream, with rustc's spacing; `span(lo, hi)` names
/// the text at `lo..hi`.
pub fn lex(
    src: &str,
    span: &mut dyn FnMut(usize, usize) -> u32,
    reading: Reading,
) -> Result<Vec<TT>, LexFailure> {
    let mut raws: Vec<Raw> = Vec::new();
    for token in Lexer::at(src, 0) {
        let token = token.map_err(|e| LexFailure::token(e.kind.message()))?;
        match token.kind {
            TokenKind::Whitespace | TokenKind::LineComment | TokenKind::BlockComment => {
                if let Some(last) = raws.last_mut() {
                    last.spaced = true;
                }
            }
            TokenKind::UnknownPrefix | TokenKind::UnknownPrefixLifetime
                if !reading.split_prefixes =>
            {
                return Err(LexFailure::token("prefix unknown"));
            }
            TokenKind::Ident
                if reading.transcribed
                    && &src[token.span.range()] == "crate"
                    && let Some(dollar) = raws.last_mut()
                    && dollar.kind == TokenKind::Punct(Punct::Dollar)
                    && dollar.hi == token.span.lo as usize =>
            {
                dollar.kind = TokenKind::Ident;
                dollar.hi = token.span.hi as usize;
            }
            kind => raws.push(Raw {
                kind: match kind {
                    TokenKind::UnknownPrefix => TokenKind::Ident,
                    TokenKind::UnknownPrefixLifetime => TokenKind::Lifetime,
                    kind => kind,
                },
                lo: token.span.lo as usize,
                hi: token.span.hi as usize,
                spaced: false,
            }),
        }
    }
    let spacing = |at: usize| -> Spacing {
        let raw = &raws[at];
        match raws.get(at + 1) {
            _ if raw.spaced => Spacing::Alone,
            None => Spacing::Alone,
            Some(next) if is_op(next.kind) => Spacing::Joint,
            Some(_) => Spacing::JointHidden,
        }
    };
    // Open groups: their trees so far and their opening token.
    let mut stack: Vec<(Vec<TT>, usize)> = Vec::new();
    let mut out: Vec<TT> = Vec::new();
    for at in 0..raws.len() {
        let raw = &raws[at];
        let text = &src[raw.lo..raw.hi];
        match raw.kind {
            TokenKind::Punct(Punct::OpenParen | Punct::OpenBracket | Punct::OpenBrace) => {
                stack.push((std::mem::take(&mut out), at));
            }
            TokenKind::Punct(p @ (Punct::CloseParen | Punct::CloseBracket | Punct::CloseBrace)) => {
                let Some((outer, open_at)) = stack.pop() else {
                    return Err(LexFailure::delimiter("unexpected closing delimiter"));
                };
                let open_raw = &raws[open_at];
                let delim = match (src.as_bytes()[open_raw.lo], p) {
                    (b'(', Punct::CloseParen) => Delimiter::Parenthesis,
                    (b'[', Punct::CloseBracket) => Delimiter::Bracket,
                    (b'{', Punct::CloseBrace) => Delimiter::Brace,
                    _ => {
                        return Err(LexFailure::delimiter("mismatched closing delimiter"));
                    }
                };
                let inner = std::mem::replace(&mut out, outer);
                out.push(TT::Group {
                    delim,
                    open: span(open_raw.lo, open_raw.hi),
                    close: span(raw.lo, raw.hi),
                    entire: span(open_raw.lo, raw.hi),
                    open_spacing: spacing(open_at),
                    close_spacing: spacing(at),
                    stream: inner,
                    capture: None,
                });
            }
            kind => {
                let tok = token_of(kind, text).ok_or(LexFailure::token("unknown token"))?;
                let tt = TT::Token {
                    tok,
                    span: span(raw.lo, raw.hi),
                    spacing: spacing(at),
                };
                out.push(tt);
            }
        }
    }
    if !stack.is_empty() {
        return Err(LexFailure::delimiter("unclosed delimiter"));
    }
    Ok(out)
}

/// Whether a token is rustc punctuation (`Token::is_punct`).
pub fn is_op(kind: TokenKind) -> bool {
    matches!(kind, TokenKind::Punct(p) if !matches!(
        p,
        Punct::OpenParen
            | Punct::CloseParen
            | Punct::OpenBracket
            | Punct::CloseBracket
            | Punct::OpenBrace
            | Punct::CloseBrace
    ))
}

/// The token of a lexed non-delimiter `kind` spelled `text`.
pub fn token_of(kind: TokenKind, text: &str) -> Option<Tok> {
    Some(match kind {
        TokenKind::Punct(_) => Tok::Op(op(text)?),
        // Symbols are NFC, as rustc's lexer makes them.
        TokenKind::Ident => Tok::Ident {
            sym: nfc_normalized(text).into(),
            raw: false,
            nt: false,
        },
        TokenKind::RawIdent => Tok::Ident {
            sym: nfc_normalized(&text[2..]).into(),
            raw: true,
            nt: false,
        },
        TokenKind::Lifetime => Tok::Lifetime {
            sym: nfc_normalized(&text[1..]).into(),
            raw: false,
        },
        TokenKind::RawLifetime => Tok::Lifetime {
            sym: nfc_normalized(&text[3..]).into(),
            raw: true,
        },
        TokenKind::OuterLineDoc | TokenKind::InnerLineDoc => Tok::Doc {
            inner: kind == TokenKind::InnerLineDoc,
            block: false,
            data: text[3..].to_owned(),
        },
        TokenKind::OuterBlockDoc | TokenKind::InnerBlockDoc => Tok::Doc {
            inner: kind == TokenKind::InnerBlockDoc,
            block: true,
            data: text[3..text.len() - 2].to_owned(),
        },
        _ => {
            let (kind, symbol, suffix) = literal_parts(kind, text)?;
            Tok::Lit {
                kind,
                symbol: symbol.into(),
                suffix: suffix.map(Rc::from),
            }
        }
    })
}

/// A literal token's kind, symbol and suffix.
pub fn literal_parts(kind: TokenKind, text: &str) -> Option<(LitKind, &str, Option<&str>)> {
    let quoted = |prefix: usize, close: u8| -> (usize, usize) {
        let end = text.rfind(close as char).unwrap_or(text.len() - 1);
        (prefix + 1, end)
    };
    let raw = |prefix: usize| -> (u8, usize, usize) {
        let hashes = text[prefix..].bytes().take_while(|&b| b == b'#').count();
        let start = prefix + hashes + 1;
        let close = format!("\"{}", "#".repeat(hashes));
        let end = text.rfind(&close).unwrap_or(text.len());
        (hashes as u8, start, end)
    };
    let (lit, start, end, after) = match kind {
        TokenKind::Integer | TokenKind::Float => {
            let end = number_end(text, kind == TokenKind::Float);
            let kind = if kind == TokenKind::Float {
                LitKind::Float
            } else {
                LitKind::Integer
            };
            let suffix = (end < text.len()).then(|| &text[end..]);
            return Some((kind, &text[..end], suffix));
        }
        TokenKind::Char => {
            let (s, e) = quoted(0, b'\'');
            (LitKind::Char, s, e, e + 1)
        }
        TokenKind::Byte => {
            let (s, e) = quoted(1, b'\'');
            (LitKind::Byte, s, e, e + 1)
        }
        TokenKind::Str => {
            let (s, e) = quoted(0, b'"');
            (LitKind::Str, s, e, e + 1)
        }
        TokenKind::ByteStr => {
            let (s, e) = quoted(1, b'"');
            (LitKind::ByteStr, s, e, e + 1)
        }
        TokenKind::CStr => {
            let (s, e) = quoted(1, b'"');
            (LitKind::CStr, s, e, e + 1)
        }
        TokenKind::RawStr | TokenKind::RawByteStr | TokenKind::RawCStr => {
            let prefix = if kind == TokenKind::RawStr { 1 } else { 2 };
            let (hashes, s, e) = raw(prefix);
            let lit = match kind {
                TokenKind::RawStr => LitKind::StrRaw(hashes),
                TokenKind::RawByteStr => LitKind::ByteStrRaw(hashes),
                _ => LitKind::CStrRaw(hashes),
            };
            (lit, s, e, e + 1 + hashes as usize)
        }
        _ => return None,
    };
    let suffix = (after < text.len()).then(|| &text[after..]);
    Some((lit, text.get(start..end)?, suffix))
}

/// Where a number literal's digits end and its suffix begins.
fn number_end(text: &str, float: bool) -> usize {
    let b = text.as_bytes();
    let digits = |mut at: usize, hex: bool| {
        while at < b.len()
            && (b[at] == b'_' || b[at].is_ascii_digit() || (hex && b[at].is_ascii_hexdigit()))
        {
            at += 1;
        }
        at
    };
    if !float {
        return match b {
            [b'0', b'x', ..] => digits(2, true),
            [b'0', b'o' | b'b', ..] => digits(2, false),
            _ => digits(0, false),
        };
    }
    let mut at = digits(0, false);
    if b.get(at) == Some(&b'.') && b.get(at + 1).is_some_and(u8::is_ascii_digit) {
        at = digits(at + 1, false);
    } else if b.get(at) == Some(&b'.') {
        at += 1;
    }
    if matches!(b.get(at), Some(b'e' | b'E')) {
        let mut exp = at + 1;
        if matches!(b.get(exp), Some(b'+' | b'-')) {
            exp += 1;
        }
        if b.get(exp).is_some_and(|c| c.is_ascii_digit() || *c == b'_') {
            at = digits(exp, false);
        }
    }
    at
}

/// The text a token spells in source.
pub fn spelling(tok: &Tok) -> String {
    match tok {
        Tok::Op(text) => (*text).to_owned(),
        Tok::Ident { sym, raw: true, .. } => format!("r#{sym}"),
        Tok::Ident { sym, .. } => sym.to_string(),
        Tok::Lifetime { sym, raw: true } => format!("'r#{sym}"),
        Tok::Lifetime { sym, .. } => format!("'{sym}"),
        Tok::Lit {
            kind,
            symbol,
            suffix,
        } => literal_text(*kind, symbol, suffix.as_deref()),
        Tok::Doc { inner, block, data } => match (block, inner) {
            (false, false) => format!("///{data}"),
            (false, true) => format!("//!{data}"),
            (true, false) => format!("/**{data}*/"),
            (true, true) => format!("/*!{data}*/"),
        },
    }
}

/// rustc's `literal_to_string`.
pub fn literal_text(kind: LitKind, symbol: &str, suffix: Option<&str>) -> String {
    let hashes = |n: u8| "#".repeat(n as usize);
    let mut out = match kind {
        LitKind::Byte => format!("b'{symbol}'"),
        LitKind::Char => format!("'{symbol}'"),
        LitKind::Str => format!("\"{symbol}\""),
        LitKind::StrRaw(n) => format!("r{0}\"{symbol}\"{0}", hashes(n)),
        LitKind::ByteStr => format!("b\"{symbol}\""),
        LitKind::ByteStrRaw(n) => format!("br{0}\"{symbol}\"{0}", hashes(n)),
        LitKind::CStr => format!("c\"{symbol}\""),
        LitKind::CStrRaw(n) => format!("cr{0}\"{symbol}\"{0}", hashes(n)),
        LitKind::Integer | LitKind::Float | LitKind::Err => symbol.to_owned(),
    };
    if let Some(suffix) = suffix {
        out.push_str(suffix);
    }
    out
}
