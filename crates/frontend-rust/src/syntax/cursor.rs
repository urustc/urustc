//! A bounded cursor over PA1 tokens.
//!
//! The cursor pulls tokens from the lexer on demand, drops whitespace and
//! ordinary comments, classifies keywords once, and buffers at most eight
//! significant tokens (the current one and seven more: a trait's
//! `impl(self) const unsafe auto trait` front matter is the longest
//! look-ahead). The parser splits a
//! compound token in place (`&&` into two `&`, a float `0.` into `0` and
//! `.`) by narrowing the current token's span; nothing is lexed twice.
//!
//! A macro fragment (PA7) reads pre-classified tokens from a list instead
//! of the lexer: the invocation's flat tokens, including generated
//! documentation tokens whose spelling lives in an appended image that is
//! never lexed. The list mode only changes [`Cursor::fill`] at the lexer's
//! end of input.

use super::error::ParseError;
use crate::lexer::{
    Keyword, LexError, LexErrorKind, Lexer, Punct, Span, Token, TokenKind, content_start, keyword,
};

/// The most tokens the cursor buffers, a power of two.
pub const LOOKAHEAD: usize = 8;

/// A significant token. `kind` is `None` at the end of input, which is
/// positioned at the end of the last significant token (or where the
/// content starts), so a missing element is reported right after what
/// precedes it rather than after trailing whitespace and comments.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tok {
    pub span: Span,
    pub kind: Option<TokenKind>,
    /// For an identifier, its keyword. For a raw identifier, the keyword
    /// it names when that keyword cannot be raw (`r#self`): such a token
    /// is not a name.
    pub kw: Option<Keyword>,
}

impl Tok {
    pub fn is(&self, punct: Punct) -> bool {
        self.kind == Some(TokenKind::Punct(punct))
    }

    pub fn is_kw(&self, kw: Keyword) -> bool {
        self.kind == Some(TokenKind::Ident) && self.kw == Some(kw)
    }

    pub fn is_eof(&self) -> bool {
        self.kind.is_none()
    }

    /// An identifier that is a name: not a keyword, or a valid raw
    /// identifier.
    pub fn is_name(&self) -> bool {
        matches!(self.kind, Some(TokenKind::Ident | TokenKind::RawIdent)) && self.kw.is_none()
    }

    /// A name or a path-segment keyword (`self`, `Self`, `super`, `crate`).
    pub fn is_path_segment(&self) -> bool {
        self.is_name()
            || (self.kind == Some(TokenKind::Ident)
                && self.kw.is_some_and(Keyword::is_path_segment))
    }

    pub fn is_lifetime(&self) -> bool {
        matches!(
            self.kind,
            Some(TokenKind::Lifetime | TokenKind::RawLifetime)
        )
    }

    /// A literal token, including `true` and `false`.
    pub fn is_literal(&self) -> bool {
        use TokenKind::*;
        match self.kind {
            Some(
                Integer | Float | Char | Byte | Str | ByteStr | CStr | RawStr | RawByteStr
                | RawCStr,
            ) => true,
            Some(Ident) => matches!(self.kw, Some(Keyword::True | Keyword::False)),
            _ => false,
        }
    }

    pub fn token(&self) -> Option<Token> {
        self.kind.map(|kind| Token {
            span: self.span,
            kind,
        })
    }
}

pub struct Cursor<'src> {
    src: &'src str,
    lexer: Lexer<'src>,
    /// Pre-classified tokens read instead of the lexer when `from_list`.
    list: &'src [Tok],
    /// The list index of the next token [`Cursor::fill`] reads. Past the
    /// end it keeps counting end-of-input tokens.
    next: usize,
    from_list: bool,
    /// A ring of buffered tokens starting at `head`.
    buf: [Tok; LOOKAHEAD],
    head: usize,
    len: usize,
    /// The lexical error that ended the token stream after the buffered
    /// tokens.
    error: Option<LexError>,
    /// The end of the last consumed token (or token part).
    prev_hi: u32,
    /// The end of the last significant token lexed: the end-of-input
    /// position.
    last_hi: u32,
    /// `gen` is an identifier (before edition 2024).
    gen_ident: bool,
    /// `async`, `await`, `dyn` and `try` are identifiers (edition 2015,
    /// PA41; a `dyn` type is the type parser's, [`Cursor::dyn_2015`]).
    idents_2015: bool,
}

/// The keywords edition 2015 reads as identifiers (PA41).
fn ident_in_2015(kw: Option<Keyword>) -> bool {
    matches!(
        kw,
        Some(Keyword::Async | Keyword::Await | Keyword::Dyn | Keyword::Try)
    )
}

impl<'src> Cursor<'src> {
    pub fn new(src: &'src str) -> Cursor<'src> {
        Cursor::at(src, content_start(src))
    }

    /// A cursor lexing `src` from byte offset `start` (PA8 includes: an
    /// expression keeps a shebang).
    pub fn at(src: &'src str, start: usize) -> Cursor<'src> {
        Cursor {
            src,
            lexer: Lexer::at(src, start),
            list: &[],
            next: 0,
            from_list: false,
            buf: [Cursor::eof_tok(start as u32); LOOKAHEAD],
            head: 0,
            len: 0,
            error: None,
            prev_hi: start as u32,
            last_hi: start as u32,
            gen_ident: false,
            idents_2015: false,
        }
    }

    /// Reads keywords and prefixes by the rules of `edition` (a new cursor
    /// reads them as edition 2024 does). rustc asks each token's span;
    /// the tokens a cursor reads share one unit's edition.
    pub fn set_edition(&mut self, edition: crate::edition::Edition) {
        self.gen_ident = !edition.at_least_2024();
        self.idents_2015 = edition == crate::edition::Edition::E2015;
        self.lexer.set_legacy(!edition.at_least_2021());
        if self.gen_ident {
            for tok in &mut self.buf[..] {
                if tok.kw == Some(Keyword::Gen) || (self.idents_2015 && ident_in_2015(tok.kw)) {
                    tok.kw = None;
                }
            }
        }
    }

    /// A cursor over the pre-classified tokens `list`, whose current token
    /// is `first`: `list[index]`, or the rest of it after a split. The end
    /// of input is at `eof`.
    pub fn over_tokens(
        src: &'src str,
        list: &'src [Tok],
        index: usize,
        first: Tok,
        eof: u32,
    ) -> Self {
        let mut buf = [Cursor::eof_tok(eof); LOOKAHEAD];
        let len = if first.is_eof() {
            0
        } else {
            buf[0] = first;
            1
        };
        Cursor {
            src,
            lexer: Lexer::at(src, src.len()),
            list,
            next: index + len,
            from_list: true,
            buf,
            head: 0,
            len,
            error: None,
            prev_hi: first.span.lo,
            last_hi: eof,
            gen_ident: false,
            idents_2015: false,
        }
    }

    /// Whether the cursor reads a macro invocation's classified tokens.
    pub fn idents_2015(&self) -> bool {
        self.idents_2015
    }

    /// Whether `kw` is a keyword in the cursor's edition (PA41: a
    /// lifetime or label may be named `'gen` before 2024 and `'async`
    /// in 2015).
    pub fn reserves(&self, kw: Keyword) -> bool {
        !(self.gen_ident && kw == Keyword::Gen || self.idents_2015 && ident_in_2015(Some(kw)))
    }

    pub fn is_list(&self) -> bool {
        self.from_list
    }

    /// The list index of the current token in list mode (the list length
    /// at the end of input) and the current token, which may be the rest
    /// of a split one.
    pub fn list_position(&mut self) -> Result<(usize, Tok), ParseError> {
        let tok = self.peek(0)?;
        let index = (self.next - self.len).min(self.list.len());
        Ok((index, tok))
    }

    pub(super) fn eof_tok(at: u32) -> Tok {
        Tok {
            span: Span { lo: at, hi: at },
            kind: None,
            kw: None,
        }
    }

    /// The token `n` places ahead (`n < LOOKAHEAD`), lexing on demand.
    #[inline]
    pub fn peek(&mut self, n: usize) -> Result<Tok, ParseError> {
        debug_assert!(n < LOOKAHEAD);
        while self.len <= n {
            self.fill()?;
        }
        Ok(self.buf[(self.head + n) % LOOKAHEAD])
    }

    /// Consumes and returns the current token.
    #[inline]
    pub fn bump(&mut self) -> Result<Tok, ParseError> {
        let tok = self.peek(0)?;
        if !tok.is_eof() {
            self.head = (self.head + 1) % LOOKAHEAD;
            self.len -= 1;
            self.prev_hi = tok.span.hi;
        }
        Ok(tok)
    }

    /// The end of the last consumed token.
    pub fn prev_hi(&self) -> u32 {
        self.prev_hi
    }

    /// Consumes the part of the current token before `at` and makes the
    /// rest the current token, of kind `rest`.
    pub fn split(&mut self, at: u32, rest: TokenKind) {
        debug_assert!(self.len > 0);
        let tok = &mut self.buf[self.head];
        debug_assert!(tok.span.lo < at && at < tok.span.hi);
        tok.span.lo = at;
        tok.kind = Some(rest);
        tok.kw = None;
        self.prev_hi = at;
    }

    /// Batch-refills the lookahead ring up to `LOOKAHEAD` tokens. Kept out of
    /// line so [`Cursor::peek`]'s buffered path stays small enough to
    /// inline (a build that inlined this into `peek` outlined `peek`,
    /// +20% parse instructions, loop 85).
    #[inline(never)]
    fn fill(&mut self) -> Result<(), ParseError> {
        debug_assert!(self.len < LOOKAHEAD);
        if self.from_list {
            self.fill_from_list();
            return Ok(());
        }
        if let Some(error) = self.error {
            return Err(error.into());
        }
        if self.len == 0 {
            self.head = 0;
        }
        let adjust = self.gen_ident | self.idents_2015;
        let head = self.head;
        let mut len = self.len;
        let start_len = len;
        while len < LOOKAHEAD {
            let tok = match self.lexer.next_significant_token() {
                None => {
                    self.buf[(head + len) & (LOOKAHEAD - 1)] = Cursor::eof_tok(self.last_hi);
                    len += 1;
                    break;
                }
                Some(Err(error)) => {
                    self.error = Some(error);
                    if len == start_len {
                        return Err(error.into());
                    }
                    break;
                }
                Some(Ok(token)) => match token.kind {
                    // A reserved prefix (edition 2021 on) is no token of the
                    // language, not even for a `tt` (PA4, PA7).
                    TokenKind::UnknownPrefix | TokenKind::UnknownPrefixLifetime => {
                        let error = self.reserved_prefix(token.span.lo);
                        if len == start_len {
                            return Err(error);
                        }
                        break;
                    }
                    kind => {
                        self.last_hi = token.span.hi;
                        let mut tok = self.classify(token.span, kind);
                        if adjust {
                            if self.gen_ident && tok.kw == Some(Keyword::Gen) {
                                tok.kw = None;
                            }
                            if self.idents_2015 && ident_in_2015(tok.kw) {
                                tok.kw = None;
                            }
                        }
                        tok
                    }
                },
            };
            self.buf[(head + len) & (LOOKAHEAD - 1)] = tok;
            len += 1;
        }
        self.len = len;
        Ok(())
    }

    /// The error of the reserved prefix at `offset`, which every later
    /// token request repeats.
    #[cold]
    #[inline(never)]
    fn reserved_prefix(&mut self, offset: u32) -> ParseError {
        let error = LexError {
            offset,
            kind: LexErrorKind::ReservedPrefix,
        };
        self.error = Some(error);
        error.into()
    }

    /// Batch-buffers listed tokens up to `LOOKAHEAD`, stopping at end of input.
    #[inline(never)]
    fn fill_from_list(&mut self) {
        if self.len == 0 {
            self.head = 0;
        }
        let adjust = self.gen_ident | self.idents_2015;
        let list = self.list;
        let head = self.head;
        let mut next = self.next;
        let mut len = self.len;
        while len < LOOKAHEAD {
            let Some(&listed) = list.get(next) else {
                self.buf[(head + len) & (LOOKAHEAD - 1)] = Cursor::eof_tok(self.last_hi);
                next += 1;
                len += 1;
                break;
            };
            let mut tok = listed;
            if adjust {
                if self.gen_ident && tok.kw == Some(Keyword::Gen) {
                    tok.kw = None;
                }
                if self.idents_2015 && ident_in_2015(tok.kw) {
                    tok.kw = None;
                }
            }
            self.buf[(head + len) & (LOOKAHEAD - 1)] = tok;
            next += 1;
            len += 1;
        }
        self.next = next;
        self.len = len;
    }

    fn classify(&self, span: Span, kind: TokenKind) -> Tok {
        classify(self.src, span, kind)
    }
}

/// The significant token of `kind` at `span` with spelling `bytes`.
#[inline(always)]
pub fn classify_bytes(bytes: &[u8], span: Span, kind: TokenKind) -> Tok {
    let kw = match kind {
        TokenKind::Ident => keyword(bytes),
        TokenKind::RawIdent => keyword(&bytes[2..]).filter(|kw| !kw.can_be_raw()),
        _ => None,
    };
    Tok {
        span,
        kind: Some(kind),
        kw,
    }
}

/// The significant token of `kind` at `span` of `src`, with its keyword.
#[inline]
pub fn classify(src: &str, span: Span, kind: TokenKind) -> Tok {
    classify_bytes(&src.as_bytes()[span.range()], span, kind)
}
