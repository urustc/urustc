//! Integer and floating-point literal spellings, and the typed integer
//! conversion.
//!
//! Checks follow rustc 1.98.0's order (`rustc_parse` lexer, then
//! `rustc_ast::util::literal`): missing digits, digits outside the radix,
//! the suffix, then the `u128` magnitude. For a decimal float, the exponent
//! digits come before the suffix.
//!
//! The lexer lexes `0o1.0` and `0o1e2` as float tokens, as rustc does. Both
//! are reserved forms in the Reference. A non-decimal digit run followed by
//! `.` is reported as a non-decimal float. A non-decimal digit run followed
//! by an exponent is decoded as an integer whose suffix starts at the `e`,
//! so `0o1e2` reports an invalid integer suffix, as the course fixture
//! `reserved-octal-exponent` requires.

use super::{FloatLit, FloatTy, IntLit, IntTy, Literal, LiteralErrorKind as E};
use crate::configuration::Platform;
use crate::lexer::TokenKind;

pub fn decode<'a>(
    spelling: &'a str,
    kind: TokenKind,
    scratch: &'a mut Vec<u8>,
) -> Result<Literal<'a>, E> {
    match spelling.as_bytes() {
        [b'0', b'b', ..] => non_decimal(spelling, 2),
        [b'0', b'o', ..] => non_decimal(spelling, 8),
        [b'0', b'x', ..] => non_decimal(spelling, 16),
        _ => decimal(spelling, kind, scratch),
    }
}

/// A binary, octal or hexadecimal literal.
fn non_decimal(spelling: &str, radix: u32) -> Result<Literal<'_>, E> {
    let bytes = spelling.as_bytes();
    let in_run = |b: u8| {
        b == b'_'
            || if radix == 16 {
                b.is_ascii_hexdigit()
            } else {
                // The lexer lexes every decimal digit into binary and octal
                // runs.
                b.is_ascii_digit()
            }
    };
    let end = 2 + bytes[2..]
        .iter()
        .position(|&b| !in_run(b))
        .unwrap_or(bytes.len() - 2);
    let digits = &bytes[2..end];
    if bytes.get(end) == Some(&b'.') {
        return Err(E::NonDecimalFloat);
    }
    if digits.iter().all(|&b| b == b'_') {
        return Err(E::NoDigits);
    }
    if radix < 10
        && digits
            .iter()
            .any(|&b| b != b'_' && u32::from(b - b'0') >= radix)
    {
        return Err(E::DigitOutsideRadix);
    }
    let ty = match Suffix::parse(&spelling[end..])? {
        Suffix::None => None,
        Suffix::Int(ty) => Some(ty),
        // Like rustc, the radix is checked before the float suffix.
        Suffix::Float(_) => return Err(E::NonDecimalFloat),
    };
    Ok(Literal::Int(IntLit {
        magnitude: magnitude(digits, radix)?,
        ty,
    }))
}

/// A decimal integer or float literal.
fn decimal<'a>(
    spelling: &'a str,
    kind: TokenKind,
    scratch: &'a mut Vec<u8>,
) -> Result<Literal<'a>, E> {
    let bytes = spelling.as_bytes();
    let mut end = digits_end(bytes, 0);
    if kind == TokenKind::Float {
        if bytes.get(end) == Some(&b'.') {
            end = digits_end(bytes, end + 1);
        }
        if matches!(bytes.get(end), Some(b'e' | b'E')) {
            let mut digits = end + 1;
            if matches!(bytes.get(digits), Some(b'+' | b'-')) {
                digits += 1;
            }
            end = digits_end(bytes, digits);
            if !bytes[digits..end].iter().any(u8::is_ascii_digit) {
                return Err(E::EmptyExponent);
            }
        }
        let ty = match &spelling[end..] {
            "" => None,
            suffix => Some(FloatTy::from_suffix(suffix).ok_or(E::InvalidFloatSuffix)?),
        };
        return Ok(Literal::Float(FloatLit {
            decimal: without_separators(&spelling[..end], scratch),
            ty,
        }));
    }
    let ty = match Suffix::parse(&spelling[end..])? {
        Suffix::None => None,
        Suffix::Int(ty) => Some(ty),
        // `5f32` is a float with integer syntax.
        Suffix::Float(ty) => {
            return Ok(Literal::Float(FloatLit {
                decimal: without_separators(&spelling[..end], scratch),
                ty: Some(ty.ok_or(E::InvalidFloatSuffix)?),
            }));
        }
    };
    Ok(Literal::Int(IntLit {
        magnitude: magnitude(&bytes[..end], 10)?,
        ty,
    }))
}

/// The suffix of an integer spelling.
enum Suffix {
    None,
    Int(IntTy),
    /// A suffix starting with `f`, and its type if it names one.
    Float(Option<FloatTy>),
}

impl Suffix {
    fn parse(suffix: &str) -> Result<Suffix, E> {
        if suffix.is_empty() {
            return Ok(Suffix::None);
        }
        if let Some(ty) = IntTy::named(suffix) {
            return Ok(Suffix::Int(ty));
        }
        // Like rustc, a suffix starting with `f` makes an integer spelling a
        // float, so `1fxx` is an invalid float suffix.
        if suffix.starts_with('f') {
            return Ok(Suffix::Float(FloatTy::from_suffix(suffix)));
        }
        Err(E::InvalidIntegerSuffix)
    }
}

/// The end of a run of decimal digits and underscores starting at `i`.
fn digits_end(bytes: &[u8], i: usize) -> usize {
    i + bytes[i..]
        .iter()
        .position(|&b| !(b.is_ascii_digit() || b == b'_'))
        .unwrap_or(bytes.len() - i)
}

/// `spelling` without `_`. Only a spelling with separators is copied, into
/// `scratch`.
fn without_separators<'a>(spelling: &'a str, scratch: &'a mut Vec<u8>) -> &'a str {
    if !spelling.contains('_') {
        return spelling;
    }
    scratch.clear();
    scratch.extend(spelling.bytes().filter(|&b| b != b'_'));
    std::str::from_utf8(scratch).expect("numeric spellings are ASCII")
}

/// The value of validated `digits` (with separators) in `radix`, with
/// checked arithmetic. Up to 64 bits accumulate in a `u64`.
fn magnitude(digits: &[u8], radix: u32) -> Result<u128, E> {
    let value = |b: u8| u64::from(char::from(b).to_digit(radix).expect("validated digit"));
    let radix = u64::from(radix);
    let mut digits = digits.iter().filter(|&&b| b != b'_');
    let mut small: u64 = 0;
    for &b in digits.by_ref() {
        let digit = value(b);
        match small.checked_mul(radix).and_then(|v| v.checked_add(digit)) {
            Some(next) => small = next,
            None => {
                // Cannot overflow: small <= u64::MAX and radix <= 16.
                let mut big = u128::from(small) * u128::from(radix) + u128::from(digit);
                for &b in digits {
                    big = big
                        .checked_mul(u128::from(radix))
                        .and_then(|v| v.checked_add(u128::from(value(b))))
                        .ok_or(E::IntegerTooLarge)?;
                }
                return Ok(big);
            }
        }
    }
    Ok(u128::from(small))
}

/// An integer literal's value in a target type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntBits {
    /// The two's-complement bits, masked to the type's width.
    pub bits: u128,
    /// Whether the (possibly negated) magnitude is outside the type's range.
    pub overflow: bool,
}

/// Negation of an unsigned integer type, which has no negative values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsignedNegation;

/// Converts an integer literal `magnitude` to `ty`, negated when the literal
/// is the operand of unary `-`. A signed negative may reach the type's
/// minimum (`-128i8`). Overflow wraps the bits and is reported rather than
/// lost; the `overflowing_literals` lint that rejects it belongs to later
/// phases.
#[allow(dead_code)]
pub fn convert_int(
    magnitude: u128,
    ty: IntTy,
    negative: bool,
    on: Platform,
) -> Result<IntBits, UnsignedNegation> {
    let mask = u128::MAX >> (128 - ty.bits(on));
    let (limit, value) = match (ty.is_signed(), negative) {
        (true, false) => (mask >> 1, magnitude),
        (true, true) => ((mask >> 1) + 1, magnitude.wrapping_neg()),
        (false, false) => (mask, magnitude),
        (false, true) => return Err(UnsignedNegation),
    };
    Ok(IntBits {
        bits: value & mask,
        overflow: magnitude > limit,
    })
}
