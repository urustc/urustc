//! Exact-behavior validation only; compiler tools do not use this executable.
use std::io::{self, Read, Write};
use std::mem::{align_of, offset_of, size_of};
use urc_driver::fundamental_type_h::*;
use urc_driver::target_model_h as target_model;
use urc_driver::text_literal_h::*;
use urc_driver::ud_suffix_h::IsUserDefinedSuffix;

fn unhex(s: &str) -> Vec<u8> {
    if s == "-" {
        return Vec::new();
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in input.lines() {
        let mut words = line.split_whitespace();
        let op = words.next().unwrap();
        match op {
            "M" => {
                let t = target_model::Target(words.next().unwrap().parse().unwrap());
                let d = target_model::describe(t);
                let l = target_model::data_layout(t);
                let o = target_model::optimization_model(t);
                let a = target_model::cxx_abi(t);
                let fields = [
                    target_model::kTargetCount,
                    u32::from(target_model::is_wasm(t)),
                    d.architecture.0 as u32,
                    d.environment.0 as u32,
                    d.object_format.0 as u32,
                    d.calling_convention.0 as u32,
                    l.pointer_bytes as u32,
                    l.long_bytes as u32,
                    l.long_double_bytes as u32,
                    l.long_double_alignment as u32,
                    l.long_double_format.0 as u32,
                    l.byte_order.0 as u32,
                    d.layout.pointer_bytes as u32,
                    d.layout.long_bytes as u32,
                    d.layout.long_double_bytes as u32,
                    d.layout.long_double_alignment as u32,
                    d.layout.long_double_format.0 as u32,
                    d.layout.byte_order.0 as u32,
                    u32::from(o.scaled_memory_operands),
                    u32::from(o.locals_survive_calls),
                    u32::from(o.floating_literal_loads),
                    u32::from(o.packed_i32_multiply),
                    a.word_bytes as u32,
                    a.member_function_tag.0 as u32,
                    u32::from(a.indirect_member_function),
                    u32::from(a.structor_returns_this),
                    a.guard_bytes as u32,
                    target_model::default_new_alignment(t),
                    u32::from(target_model::has_gnu_sincos(t)),
                    u32::from(target_model::aggregate_integer_carriers(t)),
                ];
                write!(out, "M").unwrap();
                for f in fields {
                    write!(out, " {}", f).unwrap();
                }
                writeln!(
                    out,
                    " {} {}",
                    target_model::spelling(t).to_str().unwrap(),
                    if (t.0 as u32) < target_model::kTargetCount {
                        target_model::lowir_spelling(t).to_str().unwrap()
                    } else {
                        "invalid"
                    }
                )
                .unwrap();
            }
            "G" => {
                let ty = FundamentalType(words.next().unwrap().parse().unwrap());
                let t = target_model::Target(words.next().unwrap().parse().unwrap());
                writeln!(
                    out,
                    "G {} {}",
                    FundamentalTypeSizeForTarget(ty, t),
                    FloatingRepresentationForTarget(ty, t).0
                )
                .unwrap();
            }
            "A" => {
                let text = unhex(words.next().unwrap());
                writeln!(
                    out,
                    "A {}",
                    target_model::wasm_function_attribute(&text, text.len()).0
                )
                .unwrap();
            }
            "W" => {
                // calloc-backed zero pages keep this u32 boundary control sparse.
                // The source memcmp may read beyond its logical spelling length,
                // so retain actual backing storage for that entire pointer range.
                let length = u32::MAX;
                let begin = length - 10;
                let mut text = vec![0u8; length as usize + 16];
                text[0] = b'"';
                text[1] = b' ';
                let at = begin as usize;
                text[at..at + 6].copy_from_slice(b"R\"abc(");
                text[at + 7..at + 11].copy_from_slice(b")abc");
                writeln!(out, "W {}", TextLiteralPieceEnd(&text, length, begin)).unwrap();
            }
            "L" => {
                let fields = [
                    kFundamentalTypeCount as usize,
                    kNumericEscapeTooLarge as usize,
                    size_of::<FundamentalType>(),
                    align_of::<FundamentalType>(),
                    size_of::<EncodingPrefix>(),
                    align_of::<EncodingPrefix>(),
                    size_of::<TextLiteralParts>(),
                    align_of::<TextLiteralParts>(),
                    offset_of!(TextLiteralParts, prefix),
                    offset_of!(TextLiteralParts, raw),
                    offset_of!(TextLiteralParts, quote),
                    offset_of!(TextLiteralParts, body_begin),
                    offset_of!(TextLiteralParts, body_end),
                    offset_of!(TextLiteralParts, suffix_begin),
                    size_of::<LiteralCharacter>(),
                    align_of::<LiteralCharacter>(),
                    offset_of!(LiteralCharacter, value),
                    offset_of!(LiteralCharacter, numeric),
                    size_of::<CharacterLiteralValue>(),
                    align_of::<CharacterLiteralValue>(),
                    offset_of!(CharacterLiteralValue, valid),
                    offset_of!(CharacterLiteralValue, multicharacter),
                    offset_of!(CharacterLiteralValue, r#type),
                    offset_of!(CharacterLiteralValue, code_point),
                    offset_of!(CharacterLiteralValue, suffix_begin),
                ];
                write!(out, "L").unwrap();
                for value in fields {
                    write!(out, " {value}").unwrap();
                }
                writeln!(out).unwrap();
            }
            "F" => {
                let ty = FundamentalType(words.next().unwrap().parse().unwrap());
                writeln!(
                    out,
                    "F {} {} {} {} {}",
                    FundamentalTypeName(ty).to_str().unwrap(),
                    FundamentalTypeSize(ty),
                    u8::from(IsFloatingFundamental(ty)),
                    FloatingRepresentation(ty).0,
                    FloatingRank(ty)
                )
                .unwrap();
            }
            "P" => {
                let prefix = EncodingPrefix(words.next().unwrap().parse().unwrap());
                writeln!(
                    out,
                    "P {} {}",
                    CodeUnitWidth(prefix),
                    StringElementType(prefix).0
                )
                .unwrap();
            }
            op if op.starts_with('T') || op.starts_with('C') => {
                let length: u32 = words.next().unwrap().parse().unwrap();
                let seed: u32 = words.next().unwrap().parse().unwrap();
                let text = unhex(words.next().unwrap());
                let mut parts = TextLiteralParts {
                    prefix: EncodingPrefix((seed & 255) as u8),
                    raw: seed & 1 != 0,
                    quote: ((seed >> 8) & 255) as i8,
                    body_begin: 0xaabbccdd ^ seed,
                    body_end: 0x12345678 ^ seed,
                    suffix_begin: 0x87654321 ^ seed,
                };
                let split = SplitTextLiteral(&text, length, &mut parts);
                let options: u8 = if op.len() > 1 {
                    op[1..].parse().unwrap()
                } else {
                    0
                };
                let value = EvaluateCharacterLiteralForEdition(
                    &text,
                    length,
                    if op.starts_with('C') {
                        CharacterDialect::Course
                    } else {
                        CharacterDialect::Gnu
                    },
                    options & 1 != 0,
                    if options & 2 != 0 {
                        20
                    } else if options & 4 != 0 {
                        17
                    } else {
                        11
                    },
                    options & 8 != 0,
                );
                write!(
                    out,
                    "T {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
                    u8::from(split),
                    parts.prefix.0,
                    u8::from(parts.raw),
                    parts.quote as u8,
                    parts.body_begin,
                    parts.body_end,
                    parts.suffix_begin,
                    u8::from(value.valid),
                    u8::from(value.multicharacter),
                    value.r#type.0,
                    value.code_point,
                    value.suffix_begin,
                    u8::from(IsUserDefinedSuffix(&text, length, false)),
                    u8::from(IsUserDefinedSuffix(&text, length, true))
                )
                .unwrap();
                for begin in 0..=length.min(16) {
                    write!(out, " {}", TextLiteralPieceEnd(&text, length, begin)).unwrap();
                }
                for begin in [length / 2, length, length + 1, u32::MAX] {
                    write!(out, " {}", TextLiteralPieceEnd(&text, length, begin)).unwrap();
                }
                writeln!(out).unwrap();
            }
            "D" | "D0" | "D1" => {
                let end = words.next().unwrap().parse().unwrap();
                let mut pos = words.next().unwrap().parse().unwrap();
                let seed: u32 = words.next().unwrap().parse().unwrap();
                let text = unhex(words.next().unwrap());
                let mut c = LiteralCharacter {
                    value: 0xfedcba9876543210 ^ seed as u64,
                    numeric: seed & 1 != 0,
                };
                let ok =
                    DecodeLiteralCharacterWithOptions(&text, end, &mut pos, &mut c, op == "D1");
                writeln!(
                    out,
                    "D {} {} {} {}",
                    u8::from(ok),
                    pos,
                    c.value,
                    u8::from(c.numeric)
                )
                .unwrap();
            }
            _ => panic!("unknown probe operation"),
        }
    }
}
