//! Translation of dev/src/preprocess/lexer/char_classes.h.

pub use super::char_classes_cpp::{
    IsAnnexE1Allowed, IsAnnexE2DisallowedInitially, IsBasicSourceCharacter,
    IsC99IdentifierCharacter,
};

#[inline]
pub fn IsAsciiDigit(c: i32) -> bool {
    c >= b'0' as i32 && c <= b'9' as i32
}

#[inline]
pub fn IsOctalDigit(c: i32) -> bool {
    c >= b'0' as i32 && c <= b'7' as i32
}

#[inline]
pub fn IsHexDigit(c: i32) -> bool {
    IsAsciiDigit(c)
        || (c >= b'a' as i32 && c <= b'f' as i32)
        || (c >= b'A' as i32 && c <= b'F' as i32)
}

#[inline]
pub fn HexDigitValue(c: i32) -> i32 {
    if IsAsciiDigit(c) {
        return c - b'0' as i32;
    }
    if c >= b'a' as i32 && c <= b'f' as i32 {
        return c - b'a' as i32 + 10;
    }
    c - b'A' as i32 + 10
}

#[inline]
pub fn IsAsciiNondigit(c: i32) -> bool {
    (c >= b'a' as i32 && c <= b'z' as i32)
        || (c >= b'A' as i32 && c <= b'Z' as i32)
        || c == b'_' as i32
}

#[inline]
pub fn IsHorizontalWhitespace(c: i32) -> bool {
    c == b' ' as i32 || c == b'\t' as i32 || c == 0x0B || c == 0x0C || c == b'\r' as i32
}

#[inline]
pub fn IsIdentifierStart(c: i32, c99: bool) -> bool {
    if c < 0x80 {
        return IsAsciiNondigit(c);
    }
    if c99 {
        return IsC99IdentifierCharacter(c, true);
    }
    IsAnnexE1Allowed(c) && !IsAnnexE2DisallowedInitially(c)
}

#[inline]
pub fn IsIdentifierContinue(c: i32, c99: bool) -> bool {
    if c < 0x80 {
        return IsAsciiNondigit(c) || IsAsciiDigit(c);
    }
    if c99 {
        IsC99IdentifierCharacter(c, false)
    } else {
        IsAnnexE1Allowed(c)
    }
}

#[inline]
pub fn IsControlCharacter(c: i32) -> bool {
    (0x00..=0x1F).contains(&c) || (0x7F..=0x9F).contains(&c)
}

#[inline]
pub fn IsUniversalCharacterValue(value: u32) -> bool {
    value <= 0x10FFFF && !(0xD800..=0xDFFF).contains(&value)
}

#[inline]
pub fn IsRawStringDelimiterChar(c: i32) -> bool {
    match c {
        0x20 | 0x28 | 0x29 | 0x5C | 0x09 | 0x0B | 0x0C | 0x0A => false,
        _ => c >= 0,
    }
}
