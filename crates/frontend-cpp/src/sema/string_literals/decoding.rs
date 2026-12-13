//! Translation of dev/src/sema/string_literals.cpp.
#![forbid(unsafe_code)]

pub use super::analyzer_literals_cpp::literal_views::{
    AnalyzeLiteralExprString, AnalyzeStringLiteral, AnalyzeStringLiteralWithMode, BuiltinNan,
    BuiltinNanPayload, BuiltinNanText, BuiltinSignalingNan, DecodeStringLiteral,
    ReadStringCodeUnits, StringLiteralUnits,
};
use super::analyzer_literals_cpp::literal_views::{LiteralInput, NanSyntax};
use super::ast_expressions_h::LiteralExpr;
use super::fundamental_type_h::FundamentalType;
use super::semantic_types_h::{Type, TypeKind};
use super::string_literals_h::{StringCodeUnits, StringLiteralFacts};
use super::text_literal_h::{
    DecodeLiteralCharacterWithOptions, EncodingPrefix, LiteralCharacter, SplitTextLiteral,
    StringElementType, TextLiteralParts, TextLiteralPieceEnd,
};
use super::utf8_h::{AppendUtf8, DecodeUtf8, Utf8DecodeStatus, Utf8EncodedLength};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::long_double::LongDouble;
use crate::compat::vector;

pub fn IsCharacterArrayElement(mut r#type: &Type) -> bool {
    r#type = r#type.unqualified_type();
    if r#type.kind != TypeKind::Fundamental {
        return false;
    }
    matches!(
        r#type.fundamental,
        FundamentalType::Char
            | FundamentalType::SignedChar
            | FundamentalType::UnsignedChar
            | FundamentalType::Char8T
            | FundamentalType::Int
            | FundamentalType::UnsignedShortInt
            | FundamentalType::UnsignedInt
            | FundamentalType::Char16T
            | FundamentalType::Char32T
            | FundamentalType::WcharT
    )
}

fn AppendUnits(
    code_point: u64,
    prefix: EncodingPrefix,
    units: &mut Vec<u64>,
) -> Result<(), StringError> {
    match prefix {
        EncodingPrefix::Utf16 => {
            if code_point > 0xFFFF {
                let offset = code_point.wrapping_sub(0x10000);
                crate::compat::cpp_try!(vector::push(units, 0xD800u64.wrapping_add(offset >> 10),));
                crate::compat::cpp_try!(vector::push(units, 0xDC00 + (offset & 0x3FF)));
            } else {
                crate::compat::cpp_try!(vector::push(units, code_point));
            }
            Ok(())
        }
        EncodingPrefix::Utf32 | EncodingPrefix::Wide => {
            crate::compat::cpp_try!(vector::push(units, code_point));
            Ok(())
        }
        _ => {
            let mut bytes = ByteString::new();
            crate::compat::cpp_try!(AppendUtf8(&mut bytes, code_point as u32));
            for &byte in bytes.as_bytes() {
                crate::compat::cpp_try!(vector::push(units, byte as u64));
            }
            Ok(())
        }
    }
}

fn UnitsOf(code_point: u64, prefix: EncodingPrefix) -> u64 {
    match prefix {
        EncodingPrefix::Utf16 => {
            if code_point > 0xFFFF {
                2
            } else {
                1
            }
        }
        EncodingPrefix::Utf32 | EncodingPrefix::Wide => 1,
        _ => Utf8EncodedLength(code_point as u32) as u64,
    }
}

/// Decode namespace asm directly from its linked token spelling.
pub(super) fn ReadLinkedAsmCodeUnits<'a>(
    asm: crate::compat::node::Node<'a, super::ast_declarations_h::AsmDecl>,
    units: &mut Vec<u64>,
) -> Result<Option<StringLiteralFacts<'a>>, StringError> {
    units.clear();
    decode_literal(asm.get().text.bytes(), Some(units), false)
}

/// Read code units with their decoder facts, lending no uninitialized facts
/// or scratch view on a failed decode.
pub(super) fn ReadLinkedStringCodeUnits<'a>(
    literal: crate::compat::node::Node<'a, LiteralExpr>,
    scratch: &'a mut Vec<u64>,
) -> Result<Option<(StringCodeUnits<'a>, StringLiteralFacts<'a>)>, StringError> {
    read_literal_units(LiteralInput::linked(literal), scratch)
}

fn read_literal_units<'a>(
    literal: LiteralInput<'a>,
    scratch: &'a mut Vec<u64>,
) -> Result<Option<(StringCodeUnits<'a>, StringLiteralFacts<'a>)>, StringError> {
    if let Some(encoded) = literal.encoded() {
        let facts = encoded.facts();
        let units = encoded.units();
        return Ok(units.has_units().then_some((units, facts)));
    }
    scratch.clear();
    let decoded = crate::compat::cpp_try!(decode_literal(literal.spelling(), Some(scratch), false));
    Ok(decoded.map(|facts| (StringCodeUnits::from_scratch(scratch), facts)))
}

pub(super) fn builtin_nan(
    r#type: FundamentalType,
    text: NanSyntax<'_>,
) -> Result<LongDouble, StringError> {
    let payload = crate::compat::cpp_try!(builtin_nan_payload(text));
    let bits = if r#type == FundamentalType::Float {
        22
    } else if r#type == FundamentalType::Double {
        51
    } else {
        62
    };
    let significand = 0xC000000000000000 | ((payload & ((1u64 << bits) - 1)) << (62 - bits));
    Ok(LongDouble::from_words(significand, 0x7fff))
}

pub(super) fn builtin_signaling_nan(
    r#type: FundamentalType,
    text: NanSyntax<'_>,
) -> Result<LongDouble, StringError> {
    let bits = if r#type == FundamentalType::Float {
        22
    } else if r#type == FundamentalType::Double {
        51
    } else {
        62
    };
    let payload = crate::compat::cpp_try!(builtin_nan_payload(text)) & ((1u64 << bits) - 1);
    let significand = 0x8000000000000000
        | if payload != 0 {
            payload << (62 - bits)
        } else {
            1u64 << 61
        };
    Ok(LongDouble::from_words(significand, 0x7fff))
}

pub(super) fn builtin_nan_payload(text: NanSyntax<'_>) -> Result<u64, StringError> {
    let mut payload = 0;
    Ok(
        if crate::compat::cpp_try!(builtin_nan_text(text, &mut payload)) {
            payload
        } else {
            0
        },
    )
}

#[inline(never)]
pub(super) fn builtin_nan_text(
    mut text: NanSyntax<'_>,
    payload: &mut u64,
) -> Result<bool, StringError> {
    while let Some(inner) = text.parenthesized() {
        text = inner;
    }
    *payload = 0;
    let Some(literal) = text.literal() else {
        return Ok(false);
    };
    let mut scratch = Vec::new();
    let Some((units, facts)) = crate::compat::cpp_try!(read_literal_units(literal, &mut scratch))
    else {
        return Ok(false);
    };
    if facts.element != FundamentalType::Char {
        return Ok(false);
    }
    let length = units.size() - 1;
    let mut at = 0;
    while at < length
        && (units.unit(at) == b' ' as u64
            || (units.unit(at) >= b'\t' as u64 && units.unit(at) <= b'\r' as u64))
    {
        at += 1;
    }
    if at < length && (units.unit(at) == b'-' as u64 || units.unit(at) == b'+' as u64) {
        at += 1;
    }
    let mut base = 10u32;
    if at < length && units.unit(at) == b'0' as u64 {
        at += 1;
        base = 8;
        if at < length && (units.unit(at) == b'x' as u64 || units.unit(at) == b'X' as u64) {
            at += 1;
            base = 16;
        }
    }
    while at < length {
        let c = units.unit(at);
        let digit = if c >= b'0' as u64 && c <= b'9' as u64 {
            (c - b'0' as u64) as u32
        } else if c >= b'a' as u64 && c <= b'f' as u64 {
            (c - b'a' as u64 + 10) as u32
        } else if c >= b'A' as u64 && c <= b'F' as u64 {
            (c - b'A' as u64 + 10) as u32
        } else {
            16
        };
        if digit >= base {
            *payload = 0;
            return Ok(false);
        }
        *payload = payload.wrapping_mul(base as u64).wrapping_add(digit as u64);
        at += 1;
    }
    Ok(true)
}

pub(super) fn decode_literal<'s>(
    bytes: &'s [u8],
    mut values: Option<&mut Vec<u64>>,
    cxx20: bool,
) -> Result<Option<StringLiteralFacts<'s>>, StringError> {
    let length = bytes.len() as u32;
    let mut prefix = EncodingPrefix::None;
    let mut units = 1u64;
    let mut numeric_escapes = false;
    let mut saved_suffix: Option<&'s [u8]> = None;
    let mut begin;
    struct Piece {
        begin: u32,
        end: u32,
    }
    for pass in 0..2 {
        begin = 0;
        while begin < length {
            let end = TextLiteralPieceEnd(bytes, length, begin);
            let piece = Piece { begin, end };
            begin = end.wrapping_add(1);
            // Rust requires valid locals; these seeds are never observed
            // before the corresponding successful source helper writes.
            let mut parts = TextLiteralParts {
                prefix: EncodingPrefix::None,
                raw: false,
                quote: 0,
                body_begin: 0,
                body_end: 0,
                suffix_begin: 0,
            };
            if !SplitTextLiteral(
                &bytes[piece.begin as usize..],
                piece.end - piece.begin,
                &mut parts,
            ) || parts.quote != b'"' as i8
            {
                return Ok(None);
            }
            if pass == 0 && parts.suffix_begin != piece.end - piece.begin {
                let suffix_length = piece.end - piece.begin - parts.suffix_begin;
                let offset = (piece.begin + parts.suffix_begin) as usize;
                let suffix = &bytes[offset..offset + suffix_length as usize];
                if let Some(previous) = saved_suffix
                    && (previous.len() != suffix.len() || {
                        // The right comparison string is built first. Keep both
                        // alive through equality and destroy left before right.
                        let right = crate::compat::cpp_try!(ByteString::from_bytes(suffix));
                        let left = crate::compat::cpp_try!(ByteString::from_bytes(previous));
                        left.as_bytes() != right.as_bytes()
                    })
                {
                    return Ok(None);
                }
                saved_suffix = Some(suffix);
            }
            if pass == 0 {
                if parts.prefix != EncodingPrefix::None
                    && prefix != EncodingPrefix::None
                    && parts.prefix != prefix
                {
                    return Ok(None);
                }
                if parts.prefix != EncodingPrefix::None {
                    prefix = parts.prefix;
                }
                continue;
            }
            let body = &bytes[piece.begin as usize..];
            let mut position = parts.body_begin;
            while position < parts.body_end {
                if parts.raw {
                    let decoded = DecodeUtf8(
                        &body[position as usize..],
                        (parts.body_end - position) as usize,
                    );
                    if decoded.status != Utf8DecodeStatus::Ok {
                        return Ok(None);
                    }
                    units = units.wrapping_add(UnitsOf(decoded.code_point as u64, prefix));
                    if let Some(values) = values.as_deref_mut() {
                        crate::compat::cpp_try!(AppendUnits(
                            decoded.code_point as u64,
                            prefix,
                            values,
                        ));
                    }
                    position += decoded.length;
                    continue;
                }
                let mut character = LiteralCharacter {
                    value: 0,
                    numeric: false,
                };
                if !DecodeLiteralCharacterWithOptions(
                    body,
                    parts.body_end,
                    &mut position,
                    &mut character,
                    true,
                ) {
                    return Ok(None);
                }
                if character.numeric {
                    numeric_escapes = true;
                    units = units.wrapping_add(1);
                    if let Some(values) = values.as_deref_mut() {
                        crate::compat::cpp_try!(vector::push(values, character.value));
                    }
                } else {
                    units = units.wrapping_add(UnitsOf(character.value, prefix));
                    if let Some(values) = values.as_deref_mut() {
                        crate::compat::cpp_try!(AppendUnits(character.value, prefix, values));
                    }
                }
            }
        }
    }
    let element = if cxx20 && prefix == EncodingPrefix::Utf8 {
        FundamentalType::Char8T
    } else {
        StringElementType(prefix)
    };
    let facts = StringLiteralFacts {
        element,
        numeric_escapes,
        units,
        suffix: saved_suffix.unwrap_or(&[]),
    };
    if let Some(values) = values {
        crate::compat::cpp_try!(vector::push(values, 0));
    }
    Ok(Some(facts))
}
