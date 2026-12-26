//! Typed literal values.
//!
//! [`decode`] interprets one the lexer token as a literal expression:
//! numeric, character, byte, string, byte-string, C-string and boolean
//! literals. It is called only when a literal is interpreted, never over
//! all macro input, because arbitrary suffixes are legal in token trees.
//!
//! Decoded text borrows the source whenever escapes do not change its bytes.
//! Otherwise it is written into a caller-owned scratch buffer that is reused
//! across literals, so decoding allocates only when that buffer has to grow.
//!
//! Numeric literals keep their exact value without committing to a type:
//! integers keep the `u128` magnitude ([`IntLit`]; see [`convert_int`] for
//! the typed two's-complement conversion), and floats keep the validated
//! decimal spelling ([`FloatLit`]; see [`FloatLit::bits`] for IEEE
//! conversion).

mod escape;
mod float;
mod number;
pub mod softfloat;

use crate::configuration::Platform;
use crate::lexer::{Span, Token, TokenKind};

#[allow(unused_imports)]
pub use number::{IntBits, UnsignedNegation, convert_int};

/// A decoded literal. Text borrows from the source or from the scratch
/// buffer passed to [`decode`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Literal<'a> {
    Int(IntLit),
    Float(FloatLit<'a>),
    Bool(bool),
    Char(char),
    Byte(u8),
    /// String contents, raw or cooked.
    Str(&'a str),
    /// Byte-string contents, raw or cooked.
    ByteStr(&'a [u8]),
    /// C-string contents without the implicit trailing NUL, which they never
    /// contain.
    CStr(&'a [u8]),
}

/// An integer literal: its exact magnitude and optional suffix type.
///
/// The magnitude may exceed the suffix type's range: `128i8` is the operand
/// of `-128i8`. The negation context and the overflow lint belong to later
/// phases, which use [`convert_int`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntLit {
    pub magnitude: u128,
    pub ty: Option<IntTy>,
}

/// A decimal floating-point literal: the validated spelling without
/// separators or suffix (`1_2.5e+3_f32` keeps `12.5e+3`) and the optional
/// suffix type. Unsuffixed spellings stay unrounded until inference selects
/// a width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloatLit<'a> {
    pub decimal: &'a str,
    pub ty: Option<FloatTy>,
}

impl FloatLit<'_> {
    /// The IEEE 754 binary interchange bits of the value in `ty`, rounded to
    /// nearest with ties to even. Overflow gives infinity and underflow gives
    /// zero or a subnormal.
    pub fn bits(&self, ty: FloatTy) -> u128 {
        float::decimal_bits(self.decimal, ty)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntTy {
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
}

impl IntTy {
    /// The type that a primitive name, a literal suffix or a representation
    /// hint spells.
    pub fn named(name: &str) -> Option<IntTy> {
        Some(match name {
            "i8" => IntTy::I8,
            "i16" => IntTy::I16,
            "i32" => IntTy::I32,
            "i64" => IntTy::I64,
            "i128" => IntTy::I128,
            "isize" => IntTy::Isize,
            "u8" => IntTy::U8,
            "u16" => IntTy::U16,
            "u32" => IntTy::U32,
            "u64" => IntTy::U64,
            "u128" => IntTy::U128,
            "usize" => IntTy::Usize,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            IntTy::I8 => "i8",
            IntTy::I16 => "i16",
            IntTy::I32 => "i32",
            IntTy::I64 => "i64",
            IntTy::I128 => "i128",
            IntTy::Isize => "isize",
            IntTy::U8 => "u8",
            IntTy::U16 => "u16",
            IntTy::U32 => "u32",
            IntTy::U64 => "u64",
            IntTy::U128 => "u128",
            IntTy::Usize => "usize",
        }
    }

    /// The width in bits on `platform`, which decides that of `isize` and
    /// `usize`.
    pub fn bits(self, platform: Platform) -> u32 {
        match self {
            IntTy::I8 | IntTy::U8 => 8,
            IntTy::I16 | IntTy::U16 => 16,
            IntTy::I32 | IntTy::U32 => 32,
            IntTy::I64 | IntTy::U64 => 64,
            IntTy::Isize | IntTy::Usize => 8 * platform.word() as u32,
            IntTy::I128 | IntTy::U128 => 128,
        }
    }

    pub fn is_signed(self) -> bool {
        matches!(
            self,
            IntTy::I8 | IntTy::I16 | IntTy::I32 | IntTy::I64 | IntTy::I128 | IntTy::Isize
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FloatTy {
    F16,
    F32,
    F64,
    F128,
}

impl FloatTy {
    pub fn from_suffix(suffix: &str) -> Option<FloatTy> {
        Some(match suffix {
            "f16" => FloatTy::F16,
            "f32" => FloatTy::F32,
            "f64" => FloatTy::F64,
            "f128" => FloatTy::F128,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            FloatTy::F16 => "f16",
            FloatTy::F32 => "f32",
            FloatTy::F64 => "f64",
            FloatTy::F128 => "f128",
        }
    }

    /// The width in bits.
    pub fn bits(self) -> u32 {
        match self {
            FloatTy::F16 => 16,
            FloatTy::F32 => 32,
            FloatTy::F64 => 64,
            FloatTy::F128 => 128,
        }
    }
}

/// An invalid literal expression, reported at the literal's start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiteralError {
    pub offset: u32,
    pub kind: LiteralErrorKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralErrorKind {
    // Numbers.
    /// `0x`, `0b__`, `0ou8`.
    NoDigits,
    /// `0b102`, `0o18`.
    DigitOutsideRadix,
    IntegerTooLarge,
    InvalidIntegerSuffix,
    InvalidFloatSuffix,
    /// `0b1f32`, `0x80.0`.
    NonDecimalFloat,
    /// `1e`, `1e+_`.
    EmptyExponent,
    // Text.
    /// A suffix on a character, byte, string or C-string literal.
    NonNumericSuffix,
    /// `''`, `'ab'`.
    CharCount,
    /// `b''`, `b'ab'`.
    ByteCount,
    /// A bare tab, LF or `'` in a character or byte literal.
    MustEscape,
    BareCarriageReturn,
    InvalidEscape,
    /// `\x` with fewer than two following characters.
    ShortHexEscape,
    /// `\x` followed by a non-hexadecimal character.
    InvalidHexDigit,
    /// `\x80`..`\xff` in a character or string literal.
    HexEscapeNotAscii,
    /// `\u` without `{`.
    UnicodeNoBrace,
    /// A non-hexadecimal character or a leading `_` in `\u{...}`.
    InvalidUnicodeDigit,
    /// `\u{}`.
    EmptyUnicodeEscape,
    /// `\u{` without its `}`.
    UnterminatedUnicodeEscape,
    /// More than six hex digits in `\u{...}`.
    OverlongUnicodeEscape,
    /// A surrogate or a value above `10FFFF`.
    UnicodeNotScalar,
    UnicodeEscapeInByte,
    NonAsciiInByte,
    NulInCStr,
}

impl LiteralErrorKind {
    pub fn message(self) -> &'static str {
        use LiteralErrorKind::*;
        match self {
            NoDigits => "numeric literal has no digits",
            DigitOutsideRadix => "digit outside literal radix",
            IntegerTooLarge => "integer magnitude exceeds u128",
            InvalidIntegerSuffix => "invalid integer suffix",
            InvalidFloatSuffix => "invalid floating suffix",
            NonDecimalFloat => "non-decimal floating literal is not supported",
            EmptyExponent => "floating exponent has no digits",
            NonNumericSuffix => "suffix on non-numeric literal",
            CharCount => "character literal must contain exactly one scalar",
            ByteCount => "byte literal must contain exactly one byte",
            MustEscape => "character must be escaped",
            BareCarriageReturn => "bare carriage return in literal",
            InvalidEscape => "invalid escape",
            ShortHexEscape => "hex escape requires two digits",
            InvalidHexDigit => "invalid hex escape digit",
            HexEscapeNotAscii => "hex escape exceeds ASCII in Unicode literal",
            UnicodeNoBrace => "Unicode escape requires braces",
            InvalidUnicodeDigit => "invalid Unicode escape digit",
            EmptyUnicodeEscape => "Unicode escape has no digits",
            UnterminatedUnicodeEscape => "unterminated Unicode escape",
            OverlongUnicodeEscape => "Unicode escape has more than six digits",
            UnicodeNotScalar => "Unicode escape is not a scalar value",
            UnicodeEscapeInByte => "Unicode escape in byte literal",
            NonAsciiInByte => "non-ASCII character in byte literal",
            NulInCStr => "NUL in C string",
        }
    }
}

/// Interprets `token` of the normalized source `src` as a literal
/// expression. Returns `Ok(None)` for tokens that are not literals, which
/// includes raw identifiers such as `r#true`.
///
/// Text that escapes change is decoded into `scratch`; other text borrows
/// `src`.
///
/// Most tokens are not literals, so the kind is dispatched inline before the
/// spelling is sliced: an identifier costs a byte comparison and other
/// tokens nothing.
#[inline(always)]
pub fn decode<'a>(
    src: &'a str,
    token: Token,
    scratch: &'a mut Vec<u8>,
) -> Result<Option<Literal<'a>>, LiteralError> {
    use TokenKind::*;
    match token.kind {
        Ident => Ok(match &src.as_bytes()[token.span.range()] {
            b"true" => Some(Literal::Bool(true)),
            b"false" => Some(Literal::Bool(false)),
            _ => None,
        }),
        Integer | Float | Char | Byte | Str | ByteStr | CStr | RawStr | RawByteStr | RawCStr => {
            decode_literal(&src[token.span.range()], token.kind, scratch)
                .map(Some)
                .map_err(|kind| LiteralError {
                    offset: token.span.lo,
                    kind,
                })
        }
        _ => Ok(None),
    }
}

/// The offset in `src` of what the string literal at `span` writes at
/// byte `decoded` of its text.
#[cold]
pub fn written(src: &str, span: Span, decoded: usize) -> u32 {
    let spelling = &src[span.range()];
    let quote = spelling.bytes().position(|b| b == b'"').unwrap_or(0);
    let at = match spelling.starts_with('r') {
        true => decoded,
        false => escape::written(Quoted::new(spelling, 1, b'"').body, decoded),
    };
    span.lo + (quote + 1 + at) as u32
}

/// Decodes the spelling of a literal token of `kind`.
fn decode_literal<'a>(
    spelling: &'a str,
    kind: TokenKind,
    scratch: &'a mut Vec<u8>,
) -> Result<Literal<'a>, LiteralErrorKind> {
    use escape::Mode;
    Ok(match kind {
        TokenKind::Integer | TokenKind::Float => number::decode(spelling, kind, scratch)?,
        TokenKind::Char => {
            let text = Quoted::new(spelling, 1, b'\'');
            Literal::Char(text.unsuffixed(escape::char_value(text.body))?)
        }
        TokenKind::Byte => {
            let text = Quoted::new(spelling, 2, b'\'');
            Literal::Byte(text.unsuffixed(escape::byte_value(text.body))?)
        }
        TokenKind::Str => {
            let text = Quoted::new(spelling, 1, b'"');
            Literal::Str(text.unsuffixed(escape::cooked_str(text.body, scratch))?)
        }
        TokenKind::ByteStr => {
            let text = Quoted::new(spelling, 2, b'"');
            Literal::ByteStr(text.unsuffixed(escape::cooked(text.body, Mode::Bytes, scratch))?)
        }
        TokenKind::CStr => {
            let text = Quoted::new(spelling, 2, b'"');
            Literal::CStr(text.unsuffixed(escape::cooked(text.body, Mode::C, scratch))?)
        }
        TokenKind::RawStr => {
            let text = Quoted::raw(spelling, 1);
            Literal::Str(text.unsuffixed(escape::check_raw(text.body, Mode::Text))?)
        }
        TokenKind::RawByteStr => {
            let text = Quoted::raw(spelling, 2);
            let body = text.unsuffixed(escape::check_raw(text.body, Mode::Bytes))?;
            Literal::ByteStr(body.as_bytes())
        }
        TokenKind::RawCStr => {
            let text = Quoted::raw(spelling, 2);
            let body = text.unsuffixed(escape::check_raw(text.body, Mode::C))?;
            Literal::CStr(body.as_bytes())
        }
        _ => unreachable!("decode dispatches only literal kinds"),
    })
}

/// The contents of a quoted literal token and whether a suffix follows the
/// closing delimiter.
struct Quoted<'a> {
    body: &'a str,
    suffixed: bool,
}

impl<'a> Quoted<'a> {
    /// A cooked literal whose opening quote ends at `open`. A suffix is an
    /// identifier, so the closing quote is the token's last `quote` byte.
    fn new(spelling: &'a str, open: usize, quote: u8) -> Quoted<'a> {
        let close = closing_quote(spelling, quote);
        Quoted {
            body: &spelling[open..close],
            suffixed: close + 1 != spelling.len(),
        }
    }

    /// A raw literal whose `r` ends at `hashes`.
    fn raw(spelling: &'a str, hashes: usize) -> Quoted<'a> {
        let count = spelling.as_bytes()[hashes..]
            .iter()
            .take_while(|&&b| b == b'#')
            .count();
        let close = closing_quote(spelling, b'"');
        Quoted {
            body: &spelling[hashes + count + 1..close],
            suffixed: close + 1 + count != spelling.len(),
        }
    }

    /// The decoded contents, then the suffix check: like rustc, a content
    /// error takes precedence over the suffix error.
    fn unsuffixed<T>(&self, contents: Result<T, LiteralErrorKind>) -> Result<T, LiteralErrorKind> {
        let value = contents?;
        if self.suffixed {
            Err(LiteralErrorKind::NonNumericSuffix)
        } else {
            Ok(value)
        }
    }
}

fn closing_quote(spelling: &str, quote: u8) -> usize {
    let bytes = spelling.as_bytes();
    if bytes.last() == Some(&quote) {
        bytes.len() - 1
    } else {
        bytes
            .iter()
            .rposition(|&b| b == quote)
            .expect("quoted literals end with a quote and an optional suffix")
    }
}

#[cfg(test)]
mod tests;
