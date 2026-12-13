//! Translation of dev/src/lex/text_literal.cpp.

use super::char_classes_h::{HexDigitValue, IsHexDigit, IsOctalDigit, IsUniversalCharacterValue};
use super::fundamental_type_h::FundamentalType;
use super::text_literal_h::{
    CharacterDialect, CharacterLiteralValue, EncodingPrefix, LiteralCharacter, TextLiteralParts,
    kNumericEscapeTooLarge,
};
use super::ud_suffix_h::IsUserDefinedSuffix;
use super::utf8_h::{DecodeUtf8, Utf8DecodeStatus};

fn TakeEncodingPrefix(text: &[u8], length: u32, pos: &mut u32) -> EncodingPrefix {
    if length >= 2 && text[0] == b'u' && text[1] == b'8' {
        *pos = 2;
        return EncodingPrefix::Utf8;
    }
    *pos = 1;
    match if length == 0 { 0 } else { text[0] } {
        b'u' => EncodingPrefix::Utf16,
        b'U' => EncodingPrefix::Utf32,
        b'L' => EncodingPrefix::Wide,
        _ => {
            *pos = 0;
            EncodingPrefix::None
        }
    }
}

fn SplitRawBody(text: &[u8], quote: u32, close: u32, parts: &mut TextLiteralParts) -> bool {
    let mut open = quote + 1;
    while open < close && text[open as usize] != b'(' {
        open += 1;
    }
    let delimiter_length = open - (quote + 1);
    if open == close || close - open < delimiter_length + 2 {
        return false;
    }
    parts.body_begin = open + 1;
    parts.body_end = close - delimiter_length - 1;
    text[parts.body_end as usize] == b')'
        && text[(parts.body_end + 1) as usize..(parts.body_end + 1 + delimiter_length) as usize]
            == text[(quote + 1) as usize..(quote + 1 + delimiter_length) as usize]
}

fn DecodeHexQuads(text: &[u8], end: u32, pos: &mut u32, digits: u32, value: &mut u64) -> bool {
    if end.wrapping_sub(*pos) < digits {
        return false;
    }
    *value = 0;
    for _ in 0..digits {
        if !IsHexDigit(text[*pos as usize] as i8 as i32) {
            return false;
        }
        *value = *value << 4 | HexDigitValue(text[*pos as usize] as i8 as i32) as u32 as u64;
        *pos = pos.wrapping_add(1);
    }
    true
}

fn DecodeHexEscape(text: &[u8], end: u32, pos: &mut u32, value: &mut u64) -> bool {
    let first = *pos;
    *value = 0;
    while *pos < end && IsHexDigit(text[*pos as usize] as i8 as i32) {
        *value = *value << 4 | HexDigitValue(text[*pos as usize] as i8 as i32) as u32 as u64;
        if *value >= kNumericEscapeTooLarge {
            *value = kNumericEscapeTooLarge;
        }
        *pos += 1;
    }
    *pos != first
}

fn SimpleEscapeValue(c: i8) -> i32 {
    match c as u8 {
        b'\'' | b'"' | b'?' | b'\\' => c as i32,
        b'a' => 0x07,
        b'b' => 0x08,
        b'e' | b'E' => 0x1B,
        b'f' => 0x0C,
        b'n' => 0x0A,
        b'r' => 0x0D,
        b't' => 0x09,
        b'v' => 0x0B,
        _ => -1,
    }
}

fn DecodeEscapeSequence(
    text: &[u8],
    end: u32,
    pos: &mut u32,
    c: &mut LiteralCharacter,
    conditional_escapes: bool,
) -> bool {
    if end.wrapping_sub(*pos) < 2 {
        return false;
    }
    let introducer = text[(*pos + 1) as usize] as i8;
    *pos = pos.wrapping_add(2);
    c.numeric = false;
    let simple = SimpleEscapeValue(introducer);
    if simple >= 0 {
        c.value = simple as u64;
        return true;
    }
    if introducer == b'u' as i8 || introducer == b'U' as i8 {
        return DecodeHexQuads(
            text,
            end,
            pos,
            if introducer == b'u' as i8 { 4 } else { 8 },
            &mut c.value,
        ) && IsUniversalCharacterValue(c.value as u32);
    }
    c.numeric = true;
    if introducer == b'x' as i8 {
        return DecodeHexEscape(text, end, pos, &mut c.value);
    }
    if !IsOctalDigit(introducer as i32) {
        c.numeric = false;
        c.value = introducer as u8 as u64;
        return conditional_escapes;
    }
    c.value = (introducer as i32 - b'0' as i32) as u64;
    let mut digits = 1;
    while digits < 3 && *pos < end && IsOctalDigit(text[*pos as usize] as i8 as i32) {
        c.value = c.value * 8 + (text[*pos as usize] as i8 as i32 - b'0' as i32) as u64;
        digits += 1;
        *pos += 1;
    }
    true
}

/// text supplies length readable bytes. Failed calls retain partial output writes.
pub fn SplitTextLiteral(text: &[u8], length: u32, parts: &mut TextLiteralParts) -> bool {
    let mut quote = 0;
    parts.prefix = TakeEncodingPrefix(text, length, &mut quote);
    parts.raw = quote < length && text[quote as usize] == b'R';
    if parts.raw {
        quote += 1;
    }
    if quote >= length || (text[quote as usize] != b'"' && text[quote as usize] != b'\'') {
        return false;
    }
    parts.quote = text[quote as usize] as i8;
    if parts.raw && parts.quote != b'"' as i8 {
        return false;
    }
    let mut close = length - 1;
    while close > quote && text[close as usize] as i8 != parts.quote {
        close -= 1;
    }
    if close == quote {
        return false;
    }
    parts.suffix_begin = close + 1;
    if parts.raw {
        let mut own = TextLiteralPieceEnd(text, length, 0);
        while own > quote + 1 && text[(own - 1) as usize] != b'"' {
            own -= 1;
        }
        return own > quote + 1 && SplitRawBody(text, quote, own - 1, parts);
    }
    parts.body_begin = quote + 1;
    parts.body_end = close;
    true
}

/// text supplies length readable bytes; begin is a source spelling offset.
pub fn TextLiteralPieceEnd(text: &[u8], length: u32, begin: u32) -> u32 {
    let mut at = begin;
    while at < length
        && text[at as usize] != b'"'
        && text[at as usize] != b'\''
        && text[at as usize] != b' '
    {
        at += 1;
    }
    if at >= length || text[at as usize] == b' ' {
        return at;
    }
    let quote = text[at as usize];
    let raw = at > begin && text[(at - 1) as usize] == b'R';
    at += 1;
    if raw {
        let delimiter = at;
        while at < length && text[at as usize] != b'(' {
            at += 1;
        }
        let size = at - delimiter;
        while at < length {
            if text[at as usize] == b')'
                && at.wrapping_add(size).wrapping_add(1) < length
                && text[at.wrapping_add(size).wrapping_add(1) as usize] == b'"'
                // C++ text + at + 1 is pointer arithmetic at host width;
                // only the preceding at + size + 1 index wraps as uint32_t.
                && text[at as usize + 1..at as usize + 1 + size as usize]
                    == text[delimiter as usize..delimiter as usize + size as usize]
            {
                at = at.wrapping_add(size).wrapping_add(2);
                break;
            }
            at += 1;
        }
    } else {
        while at < length && text[at as usize] != quote {
            at = at.wrapping_add(if text[at as usize] == b'\\' { 2 } else { 1 });
        }
        at = at.wrapping_add(1);
    }
    while at < length && text[at as usize] != b' ' {
        at += 1;
    }
    if at < length { at } else { length }
}

/// text supplies end readable bytes, and pos < end. Failed calls retain pos/c writes.
pub fn DecodeLiteralCharacterWithOptions(
    text: &[u8],
    end: u32,
    pos: &mut u32,
    c: &mut LiteralCharacter,
    conditional_escapes: bool,
) -> bool {
    let lead = text[*pos as usize];
    if lead == b'\\' {
        return DecodeEscapeSequence(text, end, pos, c, conditional_escapes);
    }
    c.numeric = false;
    if lead < 0x80 {
        c.value = lead as u64;
        *pos += 1;
        return true;
    }
    let decoded = DecodeUtf8(&text[*pos as usize..], end.wrapping_sub(*pos) as usize);
    if decoded.status != Utf8DecodeStatus::Ok {
        return false;
    }
    c.value = decoded.code_point as u64;
    *pos += decoded.length;
    true
}

pub fn CodeUnitWidth(prefix: EncodingPrefix) -> u32 {
    match prefix {
        EncodingPrefix::Utf16 => 2,
        EncodingPrefix::Utf32 | EncodingPrefix::Wide => 4,
        _ => 1,
    }
}

pub fn StringElementType(prefix: EncodingPrefix) -> FundamentalType {
    match prefix {
        EncodingPrefix::Utf16 => FundamentalType::Char16T,
        EncodingPrefix::Utf32 => FundamentalType::Char32T,
        EncodingPrefix::Wide => FundamentalType::WcharT,
        _ => FundamentalType::Char,
    }
}

fn EvaluateMulticharacterLiteral(
    text: &[u8],
    parts: &TextLiteralParts,
    mut c: LiteralCharacter,
    mut pos: u32,
    mut result: CharacterLiteralValue,
    conditional_escapes: bool,
) -> CharacterLiteralValue {
    if parts.prefix != EncodingPrefix::None || c.value > 0xFF {
        return result;
    }
    let mut value = c.value as u32;
    while pos != parts.body_end {
        if !DecodeLiteralCharacterWithOptions(
            text,
            parts.body_end,
            &mut pos,
            &mut c,
            conditional_escapes,
        ) || c.value > 0xFF
        {
            return result;
        }
        value = (value << 8) | c.value as u32;
    }
    result.code_point = value;
    result.r#type = FundamentalType::Int;
    result.multicharacter = true;
    result.valid = true;
    result
}

pub fn EvaluateCharacterLiteralWithOptions(
    text: &[u8],
    length: u32,
    dialect: CharacterDialect,
    conditional_escapes: bool,
    cxx20: bool,
) -> CharacterLiteralValue {
    EvaluateCharacterLiteralForEdition(
        text,
        length,
        dialect,
        conditional_escapes,
        if cxx20 { 20 } else { 11 },
        false,
    )
}

pub fn EvaluateCharacterLiteralForEdition(
    text: &[u8],
    length: u32,
    dialect: CharacterDialect,
    conditional_escapes: bool,
    cxx_edition: u8,
    short_wchar: bool,
) -> CharacterLiteralValue {
    let mut result = CharacterLiteralValue {
        valid: false,
        multicharacter: false,
        r#type: FundamentalType::Int,
        code_point: 0,
        suffix_begin: length,
    };
    // Rust requires valid local values. Every field read below is assigned by
    // the successful source operation first; these inert seeds are unobserved.
    let mut parts = TextLiteralParts {
        prefix: EncodingPrefix::None,
        raw: false,
        quote: 0,
        body_begin: 0,
        body_end: 0,
        suffix_begin: 0,
    };
    if !SplitTextLiteral(text, length, &mut parts)
        || parts.quote != b'\'' as i8
        || (parts.prefix == EncodingPrefix::Utf8 && cxx_edition < 17)
    {
        return result;
    }
    result.suffix_begin = parts.suffix_begin;
    if parts.suffix_begin != length
        && !IsUserDefinedSuffix(
            &text[parts.suffix_begin as usize..],
            length - parts.suffix_begin,
            false,
        )
    {
        return result;
    }
    let mut pos = parts.body_begin;
    let mut c = LiteralCharacter {
        value: 0,
        numeric: false,
    };
    if pos == parts.body_end
        || !DecodeLiteralCharacterWithOptions(
            text,
            parts.body_end,
            &mut pos,
            &mut c,
            conditional_escapes,
        )
    {
        return result;
    }
    if pos != parts.body_end {
        return if parts.suffix_begin == length {
            EvaluateMulticharacterLiteral(text, &parts, c, pos, result, conditional_escapes)
        } else {
            result
        };
    }
    if c.value > 0x10FFFF || !IsUniversalCharacterValue(c.value as u32) {
        return result;
    }
    result.code_point = c.value as u32;
    match parts.prefix {
        EncodingPrefix::Utf8 => {
            if result.code_point > if c.numeric { 0xFF } else { 0x7F } {
                return result;
            }
            result.r#type = if cxx_edition >= 20 {
                FundamentalType::Char8T
            } else {
                FundamentalType::Char
            };
        }
        EncodingPrefix::None => {
            result.r#type = if result.code_point <= 0x7F
                || (dialect == CharacterDialect::Gnu && c.numeric && result.code_point <= 0xFF)
            {
                FundamentalType::Char
            } else {
                FundamentalType::Int
            };
        }
        EncodingPrefix::Utf16 => {
            if result.code_point > 0xFFFF {
                return result;
            }
            result.r#type = FundamentalType::Char16T;
        }
        EncodingPrefix::Wide => {
            if short_wchar && result.code_point > 0xFFFF {
                return result;
            }
            result.r#type = if short_wchar {
                FundamentalType::UnsignedShortInt
            } else {
                FundamentalType::WcharT
            };
        }
        _ => result.r#type = StringElementType(parts.prefix),
    }
    result.valid = true;
    result
}
