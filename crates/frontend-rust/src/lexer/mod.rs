//! Source tokens.
//!
//! [`Lexer`] is a pull lexer over immutable, newline-normalized source text.
//! Each [`Token`] records its kind and a byte [`Span`] into that text; the
//! spelling is always `&src[span]`, so tokens never own strings. The lexer
//! retains no token stream: callers pull one token at a time.
//!
//! Token boundaries follow the Rust 1.98.0 lexer. Literal contents, suffixes,
//! reserved prefixes and edition rules are validated by later phases, so
//! spellings such as `0b9`, `'ab'` or `'9abc` are tokens here.

mod chars;
mod keyword;
mod xid_tables;

#[allow(unused_imports)]
pub use chars::{is_id_continue, is_id_start, is_whitespace};
#[allow(unused_imports)]
pub use keyword::{Keyword, keyword};

/// Half-open byte range `lo..hi` in the normalized source.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Span {
    pub lo: u32,
    pub hi: u32,
}

impl Span {
    fn new(lo: usize, hi: usize) -> Span {
        // `Lexer::at` rejects sources whose offsets do not fit in `u32`.
        Span {
            lo: lo as u32,
            hi: hi as u32,
        }
    }

    pub fn range(self) -> std::ops::Range<usize> {
        self.lo as usize..self.hi as usize
    }
}

/// A token: its kind and its span. The spelling is `&src[span.range()]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub span: Span,
    pub kind: TokenKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// A run of `Pattern_White_Space` characters.
    Whitespace,
    /// `//` comment that is not documentation (including `////...`).
    LineComment,
    /// `/* */` comment that is not documentation (including `/**/`, `/***`).
    BlockComment,
    /// `///` documentation comment.
    OuterLineDoc,
    /// `//!` documentation comment.
    InnerLineDoc,
    /// `/** */` documentation comment.
    OuterBlockDoc,
    /// `/*! */` documentation comment.
    InnerBlockDoc,
    /// Identifier or keyword, including `_`.
    Ident,
    /// `r#ident`.
    RawIdent,
    /// `'ident`, also `'9abc`, which later phases reject.
    Lifetime,
    /// `'r#ident`.
    RawLifetime,
    /// An identifier immediately followed by `#`, `"` or `'`.
    UnknownPrefix,
    /// A lifetime immediately followed by `#`.
    UnknownPrefixLifetime,
    Integer,
    Float,
    /// `'c'`, also multi-character forms such as `'ab'`.
    Char,
    /// `b'c'`.
    Byte,
    Str,
    ByteStr,
    CStr,
    RawStr,
    RawByteStr,
    RawCStr,
    Punct(Punct),
    /// An opaque macro fragment substituted into generated syntax,
    /// spelled by its span of the expansion image. The lexer never
    /// produces it.
    Opaque,
}

/// Punctuation tokens, always the longest available compound.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Punct {
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Caret,
    Not,
    And,
    Or,
    AndAnd,
    OrOr,
    Shl,
    Shr,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    CaretEq,
    AndEq,
    OrEq,
    ShlEq,
    ShrEq,
    Eq,
    EqEq,
    Ne,
    Gt,
    Lt,
    Ge,
    Le,
    At,
    Dot,
    DotDot,
    DotDotDot,
    DotDotEq,
    Comma,
    Semi,
    Colon,
    PathSep,
    RArrow,
    FatArrow,
    LArrow,
    Pound,
    Dollar,
    Question,
    Tilde,
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    OpenBrace,
    CloseBrace,
}

impl Punct {
    #[allow(dead_code)]
    pub fn spelling(self) -> &'static str {
        use Punct::*;
        match self {
            Plus => "+",
            Minus => "-",
            Star => "*",
            Slash => "/",
            Percent => "%",
            Caret => "^",
            Not => "!",
            And => "&",
            Or => "|",
            AndAnd => "&&",
            OrOr => "||",
            Shl => "<<",
            Shr => ">>",
            PlusEq => "+=",
            MinusEq => "-=",
            StarEq => "*=",
            SlashEq => "/=",
            PercentEq => "%=",
            CaretEq => "^=",
            AndEq => "&=",
            OrEq => "|=",
            ShlEq => "<<=",
            ShrEq => ">>=",
            Eq => "=",
            EqEq => "==",
            Ne => "!=",
            Gt => ">",
            Lt => "<",
            Ge => ">=",
            Le => "<=",
            At => "@",
            Dot => ".",
            DotDot => "..",
            DotDotDot => "...",
            DotDotEq => "..=",
            Comma => ",",
            Semi => ";",
            Colon => ":",
            PathSep => "::",
            RArrow => "->",
            FatArrow => "=>",
            LArrow => "<-",
            Pound => "#",
            Dollar => "$",
            Question => "?",
            Tilde => "~",
            OpenParen => "(",
            CloseParen => ")",
            OpenBracket => "[",
            CloseBracket => "]",
            OpenBrace => "{",
            CloseBrace => "}",
        }
    }
}

/// A lexical error at a normalized source offset. Lexing stops at the first
/// error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LexError {
    pub offset: u32,
    pub kind: LexErrorKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LexErrorKind {
    /// Reported at the comment's `/*`.
    UnterminatedBlockComment,
    /// Character, byte, string, byte-string or C-string literal without its
    /// closing quote; reported at the opening quote.
    UnterminatedQuotedLiteral,
    /// Raw string without its closing quote and hashes; reported at the
    /// literal's start.
    UnterminatedRawString,
    /// Raw string hashes followed by something other than `"`; reported at
    /// the literal's start.
    InvalidRawStringDelimiter,
    /// Reported at the literal's start.
    TooManyRawStringHashes,
    /// A character that cannot begin any token.
    UnknownTokenStart,
    /// An identifier or lifetime directly before a quote or `#` that no
    /// literal prefix explains (edition 2021 on). The lexer keeps it as a
    /// token; a parser's cursor reports it at the prefix's start.
    ReservedPrefix,
}

impl LexErrorKind {
    pub fn message(self) -> &'static str {
        match self {
            LexErrorKind::UnterminatedBlockComment => "unterminated block comment",
            LexErrorKind::UnterminatedQuotedLiteral => "unterminated quoted literal",
            LexErrorKind::UnterminatedRawString => "unterminated raw string",
            LexErrorKind::InvalidRawStringDelimiter => {
                "raw string delimiter must end with a double quote"
            }
            LexErrorKind::TooManyRawStringHashes => "raw string has more than 255 delimiter hashes",
            LexErrorKind::UnknownTokenStart => "unknown token start",
            LexErrorKind::ReservedPrefix => "reserved prefix",
        }
    }
}

/// Whether `text` is one identifier: an identifier start, then
/// identifier continues (the bridge's identifier check).
pub fn is_identifier(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(chars::is_id_start) && chars.all(chars::is_id_continue)
}

const UTF8_BOM: &str = "\u{FEFF}";

/// The offset where tokenization of a whole source file begins: after a
/// leading UTF-8 BOM and a qualifying shebang line.
///
/// After the optional BOM, `#!` starts a shebang unless the next token after
/// whitespace and ordinary (non-doc) comments is `[`, as in `#![attr]` or
/// `#! /* c */ [attr]`. The shebang ends before the line's LF (and before a
/// CR that immediately precedes that LF).
pub fn content_start(src: &str) -> usize {
    let start = if src.starts_with(UTF8_BOM) {
        UTF8_BOM.len()
    } else {
        0
    };
    if !src[start..].starts_with("#!") {
        return start;
    }
    let tail = start + 2;
    let next = Lexer::at(src, tail)
        .map(|token| token.map(|token| token.kind))
        .find(|kind| {
            !matches!(
                kind,
                Ok(TokenKind::Whitespace | TokenKind::LineComment | TokenKind::BlockComment)
            )
        });
    if next == Some(Ok(TokenKind::Punct(Punct::OpenBracket))) {
        return start;
    }
    match src[tail..].find('\n') {
        Some(line) => {
            let end = tail + line;
            if end > tail && src.as_bytes()[end - 1] == b'\r' {
                end - 1
            } else {
                end
            }
        }
        None => src.len(),
    }
}

/// Pull lexer over normalized source text.
pub struct Lexer<'src> {
    src: &'src str,
    pos: usize,
    done: bool,
    /// Lexes as editions before 2021 do: no reserved prefixes, C strings
    /// or raw lifetimes (`c"x"` is `c` and `"x"`, `'r#a` is `'r`, `#` and
    /// `a`).
    legacy: bool,
}

type Scan = Result<TokenKind, LexError>;

/// Single 256-byte ASCII character class table (urustc `pp_lexer` pattern).
const CL_WS: u8 = 1 << 0;
const CL_ID_CONT: u8 = 1 << 1;

const ASCII_CLASS: [u8; 256] = {
    let mut t = [0u8; 256];
    t[b'\t' as usize] |= CL_WS;
    t[b'\n' as usize] |= CL_WS;
    t[0x0B] |= CL_WS;
    t[0x0C] |= CL_WS;
    t[b'\r' as usize] |= CL_WS;
    t[b' ' as usize] |= CL_WS;
    let mut b = b'a';
    while b <= b'z' {
        t[b as usize] |= CL_ID_CONT;
        b += 1;
    }
    b = b'A';
    while b <= b'Z' {
        t[b as usize] |= CL_ID_CONT;
        b += 1;
    }
    b = b'0';
    while b <= b'9' {
        t[b as usize] |= CL_ID_CONT;
        b += 1;
    }
    t[b'_' as usize] |= CL_ID_CONT;
    t
};

impl<'src> Lexer<'src> {
    /// Lexes a whole source file, skipping its BOM and shebang.
    pub fn new(src: &'src str) -> Lexer<'src> {
        Lexer::at(src, content_start(src))
    }

    /// Lexes `src` from byte offset `pos`, which must be a character boundary.
    ///
    /// # Panics
    ///
    /// Panics if `src` is longer than `u32::MAX` bytes; callers bound source
    /// sizes before lexing.
    pub fn at(src: &'src str, pos: usize) -> Lexer<'src> {
        assert!(
            u32::try_from(src.len()).is_ok(),
            "source offsets must fit in u32"
        );
        debug_assert!(src.is_char_boundary(pos));
        Lexer {
            src,
            pos,
            done: false,
            legacy: false,
        }
    }

    /// Lexes by the rules of editions before 2021 when `legacy`.
    pub fn set_legacy(&mut self, legacy: bool) {
        self.legacy = legacy;
    }

    /// The next token, `None` at end of input, or the first lexical error.
    /// After an error the lexer yields `None`.
    pub fn next_token(&mut self) -> Option<Result<Token, LexError>> {
        if self.done || self.pos >= self.src.len() {
            self.done = true;
            return None;
        }
        let start = self.pos;
        match self.scan(start) {
            Ok(kind) => {
                // Every token consumes at least one character.
                debug_assert!(self.pos > start, "empty token at {start}");
                Some(Ok(Token {
                    span: Span::new(start, self.pos),
                    kind,
                }))
            }
            Err(error) => {
                self.done = true;
                Some(Err(error))
            }
        }
    }

    /// The next non-trivia token (skipping whitespace, ordinary `//` line
    /// comments, and ordinary `/* ... */` block comments directly inside the
    /// lexer loop without round-tripping trivia tokens to the parser cursor).
    ///
    /// It is part of the cursor's own loop, which every token passes; a
    /// second, rare caller would make it a call there.
    #[inline(always)]
    pub fn next_significant_token(&mut self) -> Option<Result<Token, LexError>> {
        if self.done {
            return None;
        }
        let bytes = self.bytes();
        let len = bytes.len();
        let mut i = self.pos;
        loop {
            if i >= len {
                self.pos = len;
                self.done = true;
                return None;
            }
            let b = bytes[i];
            if b == b' ' {
                i += 1;
                if i < len
                    && (ASCII_CLASS[bytes[i] as usize] & CL_WS) == 0
                    && bytes[i] != b'/'
                    && bytes[i] < 0x80
                {
                    break;
                }
                while let Some(b"    ") = bytes.get(i..i + 4) {
                    i += 4;
                }
                while i < len && (ASCII_CLASS[bytes[i] as usize] & CL_WS) != 0 {
                    i += 1;
                }
                continue;
            }
            if (ASCII_CLASS[b as usize] & CL_WS) != 0 {
                i += 1;
                while let Some(b"    ") = bytes.get(i..i + 4) {
                    i += 4;
                }
                while i < len && (ASCII_CLASS[bytes[i] as usize] & CL_WS) != 0 {
                    i += 1;
                }
                continue;
            }
            if b == b'/' {
                let next = bytes.get(i + 1).copied().unwrap_or(0);
                if next == b'/' {
                    let b2 = bytes.get(i + 2).copied().unwrap_or(0);
                    let is_doc = b2 == b'!'
                        || (b2 == b'/' && bytes.get(i + 3).copied().unwrap_or(0) != b'/');
                    if !is_doc {
                        i = crate::source::find_byte(bytes, i + 2, b'\n').unwrap_or(len);
                        continue;
                    }
                    break;
                }
                if next == b'*' {
                    let b2 = bytes.get(i + 2).copied().unwrap_or(0);
                    let is_doc = b2 == b'!'
                        || (b2 == b'*'
                            && !matches!(bytes.get(i + 3).copied().unwrap_or(0), b'*' | b'/'));
                    if !is_doc {
                        self.pos = i;
                        match self.block_comment(i) {
                            Ok(_) => {
                                i = self.pos;
                                continue;
                            }
                            Err(error) => {
                                self.done = true;
                                return Some(Err(error));
                            }
                        }
                    }
                    break;
                }
                break;
            }
            if b >= 0x80
                && let Some(next_i) = self.skip_non_ascii_ws(i)
            {
                i = next_i;
                continue;
            }
            break;
        }
        self.pos = i;
        match self.scan(i) {
            Ok(kind) => {
                debug_assert!(self.pos > i, "empty token at {i}");
                Some(Ok(Token {
                    span: Span::new(i, self.pos),
                    kind,
                }))
            }
            Err(error) => {
                self.done = true;
                Some(Err(error))
            }
        }
    }

    #[cold]
    #[inline(never)]
    fn skip_non_ascii_ws(&self, start: usize) -> Option<usize> {
        let c = self.char_at(start)?;
        if !is_whitespace(c) {
            return None;
        }
        let bytes = self.bytes();
        let mut i = start + c.len_utf8();
        while i < bytes.len() {
            let b = bytes[i];
            if (ASCII_CLASS[b as usize] & CL_WS) != 0 {
                i += 1;
            } else if b >= 0x80 {
                match self.char_at(i) {
                    Some(ch) if is_whitespace(ch) => i += ch.len_utf8(),
                    _ => break,
                }
            } else {
                break;
            }
        }
        Some(i)
    }

    // ----- character access -------------------------------------------------

    fn bytes(&self) -> &'src [u8] {
        self.src.as_bytes()
    }

    /// The byte at `i`, or 0 past the end. Only compare the result with
    /// non-NUL bytes.
    #[inline]
    fn byte(&self, i: usize) -> u8 {
        self.bytes().get(i).copied().unwrap_or(0)
    }

    /// The character starting at byte offset `i` (a character boundary).
    #[inline]
    fn char_at(&self, i: usize) -> Option<char> {
        let b = *self.bytes().get(i)?;
        if b < 0x80 {
            Some(char::from(b))
        } else {
            self.src[i..].chars().next()
        }
    }

    /// The character after the one starting at `i`.
    #[inline]
    fn char_after(&self, i: usize) -> Option<char> {
        let c = self.char_at(i)?;
        self.char_at(i + c.len_utf8())
    }

    fn error(&self, offset: usize, kind: LexErrorKind) -> LexError {
        LexError {
            offset: offset as u32,
            kind,
        }
    }

    // ----- token dispatch ---------------------------------------------------

    fn scan(&mut self, start: usize) -> Scan {
        let b = self.bytes()[start];
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let end = self.id_continue_end(start + 1);
                let stop = self.byte(end);
                if matches!(stop, b'#' | b'"' | b'\'') {
                    return self.ident_prefix_or_unknown(start, end);
                }
                self.pos = end;
                Ok(TokenKind::Ident)
            }
            b'/' => match self.byte(start + 1) {
                b'/' => Ok(self.line_comment(start)),
                b'*' => self.block_comment(start),
                _ => Ok(self.punct(start)),
            },
            b'\t' | b'\n' | 0x0B | 0x0C | b'\r' | b' ' => Ok(self.whitespace(start)),
            b'0'..=b'9' => Ok(self.number(start)),
            b'\'' => self.lifetime_or_char(start),
            b'"' => {
                self.pos = self
                    .double_quoted_end(start + 1)
                    .ok_or_else(|| self.error(start, LexErrorKind::UnterminatedQuotedLiteral))?;
                self.pos = self.suffix_end(self.pos);
                Ok(TokenKind::Str)
            }
            0x80.. => self.scan_non_ascii(start),
            _ => match self.punct_at(start) {
                Some((punct, len)) => {
                    self.pos = start + len;
                    Ok(TokenKind::Punct(punct))
                }
                None => Err(self.error(start, LexErrorKind::UnknownTokenStart)),
            },
        }
    }

    #[cold]
    #[inline(never)]
    fn scan_non_ascii(&mut self, start: usize) -> Scan {
        let c = self
            .char_at(start)
            .expect("token start is a character boundary");
        if is_whitespace(c) {
            Ok(self.whitespace(start))
        } else if is_id_start(c) {
            Ok(self.ident_or_unknown_prefix(start + c.len_utf8()))
        } else {
            Err(self.error(start, LexErrorKind::UnknownTokenStart))
        }
    }

    #[cold]
    #[inline(never)]
    fn ident_prefix_or_unknown(&mut self, start: usize, end: usize) -> Scan {
        let bytes = self.bytes();
        let len = end - start;
        if len == 1 {
            match bytes[start] {
                b'r' => return self.after_r(start),
                b'b' => return self.byte_or_c_prefix(start, true),
                b'c' => return self.byte_or_c_prefix(start, false),
                _ => {}
            }
        } else if len == 2 && bytes[start + 1] == b'r' {
            let stop = self.byte(end);
            if matches!(stop, b'"' | b'#') {
                match bytes[start] {
                    b'b' => {
                        self.raw_string(start, start + 2)?;
                        return Ok(TokenKind::RawByteStr);
                    }
                    b'c' if !self.legacy => {
                        self.raw_string(start, start + 2)?;
                        return Ok(TokenKind::RawCStr);
                    }
                    _ => {}
                }
            }
        }
        self.pos = end;
        Ok(if !self.legacy {
            TokenKind::UnknownPrefix
        } else {
            TokenKind::Ident
        })
    }

    // ----- trivia -----------------------------------------------------------

    /// A whitespace run. Non-ASCII characters are classified by
    /// [`is_whitespace`], the same predicate that dispatches here.
    fn whitespace(&mut self, start: usize) -> TokenKind {
        let bytes = self.bytes();
        let mut i = start;
        while i < bytes.len() {
            let b = bytes[i];
            if (ASCII_CLASS[b as usize] & CL_WS) != 0 {
                i += 1;
            } else if b >= 0x80 {
                match self.char_at(i) {
                    Some(c) if is_whitespace(c) => i += c.len_utf8(),
                    _ => break,
                }
            } else {
                break;
            }
        }
        self.pos = i;
        TokenKind::Whitespace
    }

    fn line_comment(&mut self, start: usize) -> TokenKind {
        let kind = match self.byte(start + 2) {
            b'!' => TokenKind::InnerLineDoc,
            b'/' if self.byte(start + 3) != b'/' => TokenKind::OuterLineDoc,
            _ => TokenKind::LineComment,
        };
        self.pos =
            crate::source::find_byte(self.bytes(), start + 2, b'\n').unwrap_or(self.src.len());
        kind
    }

    /// Nested block comments, scanned iteratively with a depth counter.
    fn block_comment(&mut self, start: usize) -> Scan {
        let kind = match self.byte(start + 2) {
            b'!' => TokenKind::InnerBlockDoc,
            b'*' if !matches!(self.byte(start + 3), b'*' | b'/') => TokenKind::OuterBlockDoc,
            _ => TokenKind::BlockComment,
        };
        let bytes = self.bytes();
        let mut depth = 1usize;
        let mut i = start + 2;
        while i < bytes.len() {
            match (bytes[i], self.byte(i + 1)) {
                (b'/', b'*') => {
                    depth += 1;
                    i += 2;
                }
                (b'*', b'/') => {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        self.pos = i;
                        return Ok(kind);
                    }
                }
                _ => i += 1,
            }
        }
        Err(self.error(start, LexErrorKind::UnterminatedBlockComment))
    }

    // ----- identifiers and prefixes -------------------------------------------

    /// The end of a run of `XID_Continue` characters starting at `i`.
    #[inline]
    fn id_continue_end(&self, mut i: usize) -> usize {
        let bytes = self.bytes();
        while i < bytes.len() && (ASCII_CLASS[bytes[i] as usize] & CL_ID_CONT) != 0 {
            i += 1;
        }
        if i < bytes.len() && bytes[i] >= 0x80 {
            return self.id_continue_end_non_ascii(i);
        }
        i
    }

    #[cold]
    #[inline(never)]
    fn id_continue_end_non_ascii(&self, mut i: usize) -> usize {
        let bytes = self.bytes();
        while i < bytes.len() {
            let b = bytes[i];
            if b < 0x80 {
                if (ASCII_CLASS[b as usize] & CL_ID_CONT) == 0 {
                    break;
                }
                i += 1;
            } else {
                let c = self.char_at(i).expect("character boundary");
                if !is_id_continue(c) {
                    break;
                }
                i += c.len_utf8();
            }
        }
        i
    }

    /// The end of an optional identifier (a literal suffix) starting at `i`.
    fn suffix_end(&self, i: usize) -> usize {
        match self.char_at(i) {
            Some(c) if is_id_start(c) => self.id_continue_end(i + c.len_utf8()),
            _ => i,
        }
    }

    /// An identifier whose first character ends at `rest`.
    fn ident_or_unknown_prefix(&mut self, rest: usize) -> TokenKind {
        self.pos = self.id_continue_end(rest);
        match self.byte(self.pos) {
            b'#' | b'"' | b'\'' if !self.legacy => TokenKind::UnknownPrefix,
            _ => TokenKind::Ident,
        }
    }

    /// Raw identifier, raw string or identifier starting with `r`.
    fn after_r(&mut self, start: usize) -> Scan {
        match self.byte(start + 1) {
            b'#' if self.char_at(start + 2).is_some_and(is_id_start) => {
                let c = self.char_at(start + 2).expect("checked above");
                self.pos = self.id_continue_end(start + 2 + c.len_utf8());
                Ok(TokenKind::RawIdent)
            }
            b'#' | b'"' => {
                self.raw_string(start, start + 1)?;
                Ok(TokenKind::RawStr)
            }
            _ => Ok(self.ident_or_unknown_prefix(start + 1)),
        }
    }

    /// Byte, byte-string, C-string and raw forms, or an identifier starting
    /// with `b` or `c`.
    fn byte_or_c_prefix(&mut self, start: usize, byte: bool) -> Scan {
        let quote = start + 1;
        if !byte && self.legacy {
            return Ok(self.ident_or_unknown_prefix(quote));
        }
        match self.byte(quote) {
            b'\'' if byte => {
                self.pos = self
                    .single_quoted_end(quote + 1)
                    .ok_or_else(|| self.error(quote, LexErrorKind::UnterminatedQuotedLiteral))?;
                self.pos = self.suffix_end(self.pos);
                Ok(TokenKind::Byte)
            }
            b'"' => {
                self.pos = self
                    .double_quoted_end(quote + 1)
                    .ok_or_else(|| self.error(quote, LexErrorKind::UnterminatedQuotedLiteral))?;
                self.pos = self.suffix_end(self.pos);
                Ok(if byte {
                    TokenKind::ByteStr
                } else {
                    TokenKind::CStr
                })
            }
            b'r' if matches!(self.byte(start + 2), b'"' | b'#') => {
                self.raw_string(start, start + 2)?;
                Ok(if byte {
                    TokenKind::RawByteStr
                } else {
                    TokenKind::RawCStr
                })
            }
            _ => Ok(self.ident_or_unknown_prefix(start + 1)),
        }
    }

    // ----- quoted literals ----------------------------------------------------

    /// The end of a double-quoted body that starts at `i` (after the opening
    /// quote), just past the closing quote. `\\` and `\"` are skipped as pairs.
    fn double_quoted_end(&self, mut i: usize) -> Option<usize> {
        let bytes = self.bytes();
        while i < bytes.len() {
            match bytes[i] {
                b'"' => return Some(i + 1),
                b'\\' if matches!(self.byte(i + 1), b'\\' | b'"') => i += 2,
                _ => i += 1,
            }
        }
        None
    }

    /// The end of a single-quoted body that starts at `i` (after the opening
    /// quote), just past the closing quote. Like rustc, an unterminated
    /// literal stops at `/`, at a newline not followed by `'`, or at the end.
    fn single_quoted_end(&self, mut i: usize) -> Option<usize> {
        let first = self.char_at(i)?;
        if first != '\\' && self.char_after(i) == Some('\'') {
            return Some(i + first.len_utf8() + 1);
        }
        loop {
            let c = self.char_at(i)?;
            match c {
                '\'' => return Some(i + 1),
                '/' => return None,
                '\n' if self.byte(i + 1) != b'\'' => return None,
                '\\' => {
                    i += 1;
                    if let Some(escaped) = self.char_at(i) {
                        i += escaped.len_utf8();
                    }
                }
                _ => i += c.len_utf8(),
            }
        }
    }

    /// A raw string whose `r` prefix ends at `hashes`. Sets the position past
    /// the closing delimiter and suffix.
    fn raw_string(&mut self, start: usize, hashes: usize) -> Result<(), LexError> {
        let bytes = self.bytes();
        let mut i = hashes;
        while self.byte(i) == b'#' {
            i += 1;
        }
        let count = i - hashes;
        match bytes.get(i) {
            Some(b'"') => i += 1,
            Some(_) => return Err(self.error(start, LexErrorKind::InvalidRawStringDelimiter)),
            None => return Err(self.error(start, LexErrorKind::UnterminatedRawString)),
        }
        loop {
            let quote = match self.src[i..].find('"') {
                Some(offset) => i + offset,
                None => return Err(self.error(start, LexErrorKind::UnterminatedRawString)),
            };
            i = quote + 1;
            let closing = bytes[i..]
                .iter()
                .take(count)
                .take_while(|&&b| b == b'#')
                .count();
            i += closing;
            if closing == count {
                break;
            }
        }
        if count > 255 {
            return Err(self.error(start, LexErrorKind::TooManyRawStringHashes));
        }
        self.pos = self.suffix_end(i);
        Ok(())
    }

    /// Lifetime, raw lifetime or character literal starting at the quote.
    fn lifetime_or_char(&mut self, start: usize) -> Scan {
        let body = start + 1;
        let first = self.char_at(body);
        let can_be_lifetime = self.char_after(body) != Some('\'')
            && first.is_some_and(|c| is_id_start(c) || c.is_ascii_digit());
        if !can_be_lifetime {
            self.pos = self
                .single_quoted_end(body)
                .ok_or_else(|| self.error(start, LexErrorKind::UnterminatedQuotedLiteral))?;
            self.pos = self.suffix_end(self.pos);
            return Ok(TokenKind::Char);
        }
        let first = first.expect("checked above");
        if first == 'r'
            && !self.legacy
            && self.byte(body + 1) == b'#'
            && self.char_at(body + 2).is_some_and(is_id_start)
        {
            let c = self.char_at(body + 2).expect("checked above");
            self.pos = self.id_continue_end(body + 2 + c.len_utf8());
            return Ok(TokenKind::RawLifetime);
        }
        // A lifetime, or a character literal of more than one character such
        // as `'ab'`, which later phases reject.
        let starts_with_digit = first.is_ascii_digit();
        self.pos = self.id_continue_end(body + first.len_utf8());
        match self.byte(self.pos) {
            b'\'' => {
                self.pos += 1;
                Ok(TokenKind::Char)
            }
            b'#' if !starts_with_digit && !self.legacy => Ok(TokenKind::UnknownPrefixLifetime),
            _ => Ok(TokenKind::Lifetime),
        }
    }

    // ----- numbers ------------------------------------------------------------

    /// The end of a run of decimal digits and underscores, and whether it
    /// contained a digit.
    fn decimal_digits_end(&self, mut i: usize) -> (usize, bool) {
        let mut digits = false;
        loop {
            match self.byte(i) {
                b'_' => {}
                b'0'..=b'9' => digits = true,
                _ => return (i, digits),
            }
            i += 1;
        }
    }

    fn hex_digits_end(&self, mut i: usize) -> (usize, bool) {
        let mut digits = false;
        loop {
            match self.byte(i) {
                b'_' => {}
                b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F' => digits = true,
                _ => return (i, digits),
            }
            i += 1;
        }
    }

    /// The end of an exponent whose `e` or `E` ends at `i`.
    fn exponent_end(&self, mut i: usize) -> usize {
        if matches!(self.byte(i), b'+' | b'-') {
            i += 1;
        }
        self.decimal_digits_end(i).0
    }

    /// Integer or float literal, including its suffix. Digits are not checked
    /// against the radix here.
    fn number(&mut self, start: usize) -> TokenKind {
        let (kind, end) = self.number_body(start);
        self.pos = self.suffix_end(end);
        kind
    }

    fn number_body(&self, start: usize) -> (TokenKind, usize) {
        let mut i = start + 1;
        if self.byte(start) == b'0' {
            match self.byte(i) {
                b'b' | b'o' => {
                    let (end, digits) = self.decimal_digits_end(i + 1);
                    if !digits {
                        return (TokenKind::Integer, end);
                    }
                    i = end;
                }
                b'x' => {
                    let (end, digits) = self.hex_digits_end(i + 1);
                    if !digits {
                        return (TokenKind::Integer, end);
                    }
                    i = end;
                }
                b'0'..=b'9' | b'_' => i = self.decimal_digits_end(i).0,
                b'.' | b'e' | b'E' => {}
                _ => return (TokenKind::Integer, i),
            }
        } else {
            i = self.decimal_digits_end(i).0;
        }
        match self.byte(i) {
            // `1.` is a float unless it starts a range (`1..2`) or a field or
            // method access (`1.foo`).
            b'.' if self
                .char_at(i + 1)
                .is_none_or(|c| c != '.' && !is_id_start(c)) =>
            {
                i += 1;
                if self.byte(i).is_ascii_digit() {
                    i = self.decimal_digits_end(i).0;
                    if matches!(self.byte(i), b'e' | b'E') {
                        i = self.exponent_end(i + 1);
                    }
                }
                (TokenKind::Float, i)
            }
            b'e' | b'E' => (TokenKind::Float, self.exponent_end(i + 1)),
            _ => (TokenKind::Integer, i),
        }
    }

    // ----- punctuation --------------------------------------------------------

    fn punct(&mut self, start: usize) -> TokenKind {
        let (punct, len) = self
            .punct_at(start)
            .expect("caller checked a punctuation byte");
        self.pos = start + len;
        TokenKind::Punct(punct)
    }

    /// The longest punctuation token at `start`, and its length.
    /// Single-character punctuation returns without any lookahead bounds check.
    #[inline]
    fn punct_at(&self, start: usize) -> Option<(Punct, usize)> {
        use Punct::*;
        Some(match self.byte(start) {
            b'(' => (OpenParen, 1),
            b')' => (CloseParen, 1),
            b',' => (Comma, 1),
            b';' => (Semi, 1),
            b'{' => (OpenBrace, 1),
            b'}' => (CloseBrace, 1),
            b'[' => (OpenBracket, 1),
            b']' => (CloseBracket, 1),
            b'#' => (Pound, 1),
            b'$' => (Dollar, 1),
            b'?' => (Question, 1),
            b'@' => (At, 1),
            b'~' => (Tilde, 1),
            b':' => {
                if self.byte(start + 1) == b':' {
                    (PathSep, 2)
                } else {
                    (Colon, 1)
                }
            }
            b'.' => match self.byte(start + 1) {
                b'.' => match self.byte(start + 2) {
                    b'.' => (DotDotDot, 3),
                    b'=' => (DotDotEq, 3),
                    _ => (DotDot, 2),
                },
                _ => (Dot, 1),
            },
            b'=' => match self.byte(start + 1) {
                b'=' => (EqEq, 2),
                b'>' => (FatArrow, 2),
                _ => (Eq, 1),
            },
            b'&' => match self.byte(start + 1) {
                b'&' => (AndAnd, 2),
                b'=' => (AndEq, 2),
                _ => (And, 1),
            },
            b'-' => match self.byte(start + 1) {
                b'>' => (RArrow, 2),
                b'=' => (MinusEq, 2),
                _ => (Minus, 1),
            },
            b'<' => match self.byte(start + 1) {
                b'<' => {
                    if self.byte(start + 2) == b'=' {
                        (ShlEq, 3)
                    } else {
                        (Shl, 2)
                    }
                }
                b'=' => (Le, 2),
                b'-' => (LArrow, 2),
                _ => (Lt, 1),
            },
            b'>' => match self.byte(start + 1) {
                b'>' => {
                    if self.byte(start + 2) == b'=' {
                        (ShrEq, 3)
                    } else {
                        (Shr, 2)
                    }
                }
                b'=' => (Ge, 2),
                _ => (Gt, 1),
            },
            b'|' => match self.byte(start + 1) {
                b'|' => (OrOr, 2),
                b'=' => (OrEq, 2),
                _ => (Or, 1),
            },
            b'+' => {
                if self.byte(start + 1) == b'=' {
                    (PlusEq, 2)
                } else {
                    (Plus, 1)
                }
            }
            b'*' => {
                if self.byte(start + 1) == b'=' {
                    (StarEq, 2)
                } else {
                    (Star, 1)
                }
            }
            b'/' => {
                if self.byte(start + 1) == b'=' {
                    (SlashEq, 2)
                } else {
                    (Slash, 1)
                }
            }
            b'%' => {
                if self.byte(start + 1) == b'=' {
                    (PercentEq, 2)
                } else {
                    (Percent, 1)
                }
            }
            b'^' => {
                if self.byte(start + 1) == b'=' {
                    (CaretEq, 2)
                } else {
                    (Caret, 1)
                }
            }
            b'!' => {
                if self.byte(start + 1) == b'=' {
                    (Ne, 2)
                } else {
                    (Not, 1)
                }
            }
            _ => return None,
        })
    }
}

impl Iterator for Lexer<'_> {
    type Item = Result<Token, LexError>;

    fn next(&mut self) -> Option<Self::Item> {
        self.next_token()
    }
}

impl std::iter::FusedIterator for Lexer<'_> {}

#[cfg(test)]
mod tests;
