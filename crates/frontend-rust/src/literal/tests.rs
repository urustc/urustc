use super::LiteralErrorKind as E;
use super::*;
use crate::configuration::Platform;
use crate::lexer::Lexer;

/// Decodes the single token of `src`.
fn one(src: &str) -> Result<Option<String>, E> {
    let mut tokens = Lexer::new(src);
    let token = tokens.next().expect("a token").expect("lexes");
    assert!(tokens.next().is_none(), "{src:?} is one token");
    let mut scratch = Vec::new();
    decode(src, token, &mut scratch)
        .map(|value| value.map(|value| format!("{value:?}")))
        .map_err(|error| {
            assert_eq!(error.offset, 0);
            error.kind
        })
}

fn ok(src: &str) -> String {
    one(src)
        .unwrap()
        .unwrap_or_else(|| panic!("{src:?} is a literal"))
}

fn err(src: &str) -> E {
    one(src).unwrap_err()
}

fn int(magnitude: u128, ty: Option<IntTy>) -> String {
    format!("{:?}", Literal::Int(IntLit { magnitude, ty }))
}

fn float(decimal: &str, ty: Option<FloatTy>) -> String {
    format!("{:?}", Literal::Float(FloatLit { decimal, ty }))
}

#[test]
fn integers() {
    assert_eq!(ok("0"), int(0, None));
    assert_eq!(ok("0_u8"), int(0, Some(IntTy::U8)));
    assert_eq!(ok("1_000_i64"), int(1000, Some(IntTy::I64)));
    assert_eq!(ok("0b_1010usize"), int(10, Some(IntTy::Usize)));
    assert_eq!(ok("0o777"), int(511, None));
    assert_eq!(ok("0xfF_u128"), int(255, Some(IntTy::U128)));
    assert_eq!(ok("0x01_f32"), int(0x1f32, None));
    assert_eq!(ok("0x1e5"), int(0x1e5, None));
    assert_eq!(ok("18446744073709551615"), int(u64::MAX.into(), None));
    assert_eq!(ok("18446744073709551616"), int(1 << 64, None));
    assert_eq!(
        ok("0xffff_ffff_ffff_ffff_ffff_ffff_ffff_ffff"),
        int(u128::MAX, None)
    );
    assert_eq!(
        ok(
            "0b1111111111111111111111111111111111111111111111111111111111111111\
            1111111111111111111111111111111111111111111111111111111111111111"
        ),
        int(u128::MAX, None)
    );
    assert_eq!(ok("300u8"), int(300, Some(IntTy::U8)));
}

#[test]
fn integer_errors_in_rustc_order() {
    assert_eq!(err("0x"), E::NoDigits);
    assert_eq!(err("0x_"), E::NoDigits);
    assert_eq!(err("0b_u8"), E::NoDigits);
    assert_eq!(err("0b2"), E::DigitOutsideRadix);
    assert_eq!(err("0o8u8"), E::DigitOutsideRadix);
    // Digits come before the suffix, the suffix before the magnitude.
    assert_eq!(err("0b12wat"), E::DigitOutsideRadix);
    assert_eq!(
        err("340282366920938463463374607431768211456wat"),
        E::InvalidIntegerSuffix
    );
    assert_eq!(
        err("340282366920938463463374607431768211456"),
        E::IntegerTooLarge
    );
    assert_eq!(
        err("0x1_0000_0000_0000_0000_0000_0000_0000_0000"),
        E::IntegerTooLarge
    );
    assert_eq!(
        err("0o4000000000000000000000000000000000000000000"),
        E::IntegerTooLarge
    );
    assert_eq!(err("1u7"), E::InvalidIntegerSuffix);
    assert_eq!(err("1U8"), E::InvalidIntegerSuffix);
    assert_eq!(err("1é"), E::InvalidIntegerSuffix);
    assert_eq!(err("0xau8x"), E::InvalidIntegerSuffix);
    // A suffix starting with `f` is a float suffix.
    assert_eq!(err("1f"), E::InvalidFloatSuffix);
    assert_eq!(err("1f8"), E::InvalidFloatSuffix);
    assert_eq!(err("0b1f32"), E::NonDecimalFloat);
    assert_eq!(err("0o7fxx"), E::NonDecimalFloat);
    // Reserved forms: a period continuation, an exponent.
    assert_eq!(err("0x80.0"), E::NonDecimalFloat);
    assert_eq!(err("0b1."), E::NonDecimalFloat);
    assert_eq!(err("0o9.0"), E::NonDecimalFloat);
    assert_eq!(err("0o1e2"), E::InvalidIntegerSuffix);
    assert_eq!(err("0b1E+2"), E::InvalidIntegerSuffix);
    assert_eq!(err("0o9e2"), E::DigitOutsideRadix);
    // The exponent is never examined: rustc would report an empty exponent.
    assert_eq!(err("0o1e"), E::InvalidIntegerSuffix);
    assert_eq!(err("0o1.0e"), E::NonDecimalFloat);
}

#[test]
fn floats() {
    assert_eq!(ok("1.5"), float("1.5", None));
    assert_eq!(ok("2."), float("2.", None));
    assert_eq!(ok("1_2.3_4E+5_6"), float("12.34E+56", None));
    assert_eq!(ok("1e-7"), float("1e-7", None));
    assert_eq!(ok("1.0f32"), float("1.0", Some(FloatTy::F32)));
    assert_eq!(ok("1e+__2f32"), float("1e+2", Some(FloatTy::F32)));
    assert_eq!(ok("5f64"), float("5", Some(FloatTy::F64)));
    assert_eq!(ok("0_0_f16"), float("00", Some(FloatTy::F16)));
    assert_eq!(ok("1e1_f128"), float("1e1", Some(FloatTy::F128)));
    // `NaN` and `inf` are identifiers.
    assert_eq!(one("inf"), Ok(None));
    assert_eq!(one("NaN"), Ok(None));
}

#[test]
fn float_errors() {
    assert_eq!(err("1e"), E::EmptyExponent);
    assert_eq!(err("1E-"), E::EmptyExponent);
    assert_eq!(err("1.5e_"), E::EmptyExponent);
    // The exponent is checked before the suffix.
    assert_eq!(err("1ef32"), E::EmptyExponent);
    assert_eq!(err("1.0u8"), E::InvalidFloatSuffix);
    assert_eq!(err("1e5i32"), E::InvalidFloatSuffix);
    assert_eq!(err("1.0f80"), E::InvalidFloatSuffix);
    assert_eq!(err("1.0F32"), E::InvalidFloatSuffix);
}

#[test]
fn float_bits() {
    let bits = |decimal, ty| FloatLit { decimal, ty: None }.bits(ty);
    assert_eq!(bits("0.1", FloatTy::F32), 0x3dcc_cccd);
    assert_eq!(bits("0.1", FloatTy::F64), 0x3fb9_9999_9999_999a);
    assert_eq!(bits("0.1", FloatTy::F16), 0x2e66);
    assert_eq!(bits("2.", FloatTy::F32), 0x4000_0000);
    assert_eq!(bits("12.34E+56", FloatTy::F64), 0x4bc9_29c7_d37d_0d30);
    assert_eq!(bits("1e999", FloatTy::F32), 0x7f80_0000);
    assert_eq!(bits("1e-999", FloatTy::F64), 0);
    assert_eq!(bits("0e10", FloatTy::F128), 0);
}

#[test]
fn booleans_and_other_tokens() {
    assert_eq!(ok("true"), "Bool(true)");
    assert_eq!(ok("false"), "Bool(false)");
    for src in [
        "r#true", "r#false", "True", "x", "'a", "+", "//c", " ", "b", "c",
    ] {
        assert_eq!(one(src), Ok(None), "{src}");
    }
}

#[test]
fn characters_and_bytes() {
    assert_eq!(ok("'a'"), "Char('a')");
    assert_eq!(ok("'\\''"), "Char('\\'')");
    assert_eq!(ok("'\"'"), "Char('\"')");
    assert_eq!(ok("'\\\"'"), "Char('\"')");
    assert_eq!(ok("'\\x7f'"), "Char('\\u{7f}')");
    assert_eq!(ok("'\\u{10FFFF}'"), "Char('\\u{10ffff}')");
    assert_eq!(ok("'\\u{0_0_0_0_4_1}'"), "Char('A')");
    assert_eq!(ok("'\\u{000041}'"), "Char('A')");
    assert_eq!(ok("'\u{2028}'"), "Char('\\u{2028}')");
    assert_eq!(ok("b'\\0'"), "Byte(0)");
    assert_eq!(ok("b'\\x80'"), "Byte(128)");
    assert_eq!(ok("b'\"'"), "Byte(34)");
    assert_eq!(ok("b'\\\\'"), "Byte(92)");
}

#[test]
fn character_and_byte_errors() {
    assert_eq!(err("''"), E::CharCount);
    assert_eq!(err("'ab'"), E::CharCount);
    assert_eq!(err("'\\nx'"), E::CharCount);
    assert_eq!(err("'\t'"), E::MustEscape);
    assert_eq!(err("'''"), E::MustEscape);
    assert_eq!(err("'\r'"), E::BareCarriageReturn);
    // The first unit's error comes before the count.
    assert_eq!(err("'\\qx'"), E::InvalidEscape);
    assert_eq!(err("'\\x'"), E::ShortHexEscape);
    assert_eq!(err("'\\x1'"), E::ShortHexEscape);
    assert_eq!(err("'\\xg1'"), E::InvalidHexDigit);
    assert_eq!(err("'\\x1g'"), E::InvalidHexDigit);
    assert_eq!(err("'\\x80'"), E::HexEscapeNotAscii);
    assert_eq!(err("'\\u41'"), E::UnicodeNoBrace);
    assert_eq!(err("'\\u{'"), E::UnterminatedUnicodeEscape);
    assert_eq!(err("'\\u{41'"), E::UnterminatedUnicodeEscape);
    assert_eq!(err("'\\u{}'"), E::EmptyUnicodeEscape);
    assert_eq!(err("'\\u{_1}'"), E::InvalidUnicodeDigit);
    assert_eq!(err("'\\u{1g}'"), E::InvalidUnicodeDigit);
    assert_eq!(err("'\\u{é}'"), E::InvalidUnicodeDigit);
    assert_eq!(err("'\\u{1234567}'"), E::OverlongUnicodeEscape);
    // Syntax errors come before value errors.
    assert_eq!(err("'\\u{FFFFFFF'"), E::UnterminatedUnicodeEscape);
    assert_eq!(err("'\\u{dfff}'"), E::UnicodeNotScalar);
    assert_eq!(err("'\\u{110000}'"), E::UnicodeNotScalar);
    assert_eq!(err("'a'x"), E::NonNumericSuffix);
    assert_eq!(err("'\\q'x"), E::InvalidEscape);
    assert_eq!(err("b''"), E::ByteCount);
    assert_eq!(err("b'ab'"), E::ByteCount);
    assert_eq!(err("b'é'"), E::NonAsciiInByte);
    assert_eq!(err("b'éa'"), E::NonAsciiInByte);
    assert_eq!(err("b'\t'"), E::MustEscape);
    assert_eq!(err("b'\\u{41}'"), E::UnicodeEscapeInByte);
    // In bytes, Unicode escape syntax is checked, its value is not.
    assert_eq!(err("b'\\u{dfff}'"), E::UnicodeEscapeInByte);
    assert_eq!(err("b'\\u{x}'"), E::InvalidUnicodeDigit);
    assert_eq!(err("b'a'u8"), E::NonNumericSuffix);
}

#[test]
fn strings() {
    assert_eq!(ok("\"\""), "Str(\"\")");
    assert_eq!(ok("\"a\\tb\""), "Str(\"a\\tb\")");
    assert_eq!(ok("\"\\u{1F980}\\x41\\0\""), "Str(\"🦀A\\0\")");
    assert_eq!(ok("\"a\\\n \t\n\r b\""), "Str(\"ab\")");
    // Form feed and other Unicode whitespace survive a continuation.
    assert_eq!(ok("\"a\\\n\u{c}b\""), "Str(\"a\\u{c}b\")");
    assert_eq!(ok("\"a\\\n\u{a0}b\""), "Str(\"a\\u{a0}b\")");
    assert_eq!(ok("\"\\\n\""), "Str(\"\")");
    assert_eq!(ok("r\"\\n\""), "Str(\"\\\\n\")");
    assert_eq!(ok("r##\"a\"#b\"##"), "Str(\"a\\\"#b\")");
    assert_eq!(ok("b\"\\xff\\0\\\"\""), "ByteStr([255, 0, 34])");
    assert_eq!(ok("br#\"\\x\"#"), "ByteStr([92, 120])");
    assert_eq!(ok("c\"\\xff\\u{e9}é\""), "CStr([255, 195, 169, 195, 169])");
    assert_eq!(ok("cr\"\\0\""), "CStr([92, 48])");
}

#[test]
fn string_errors() {
    assert_eq!(err("\"\\q\""), E::InvalidEscape);
    assert_eq!(err("\"\\\r\""), E::InvalidEscape);
    assert_eq!(err("\"a\rb\""), E::BareCarriageReturn);
    assert_eq!(err("\"\\x80\""), E::HexEscapeNotAscii);
    assert_eq!(err("\"\\x1\""), E::ShortHexEscape);
    assert_eq!(err("\"\\x1é\""), E::InvalidHexDigit);
    assert_eq!(err("\"x\"s"), E::NonNumericSuffix);
    assert_eq!(err("\"\\q\"s"), E::InvalidEscape);
    assert_eq!(err("r\"\r\""), E::BareCarriageReturn);
    assert_eq!(err("r#\"x\"#s"), E::NonNumericSuffix);
    assert_eq!(err("r#\"\r\"#s"), E::BareCarriageReturn);
    assert_eq!(err("b\"é\""), E::NonAsciiInByte);
    assert_eq!(err("b\"\\u{41}\""), E::UnicodeEscapeInByte);
    assert_eq!(err("br\"é\r\""), E::NonAsciiInByte);
    assert_eq!(err("br\"\ré\""), E::BareCarriageReturn);
    assert_eq!(err("c\"\0\""), E::NulInCStr);
    assert_eq!(err("c\"\\0\""), E::NulInCStr);
    assert_eq!(err("c\"\\x00\""), E::NulInCStr);
    assert_eq!(err("c\"\\u{0}\""), E::NulInCStr);
    assert_eq!(err("c\"\\u{d800}\""), E::UnicodeNotScalar);
    assert_eq!(err("cr\"\0\""), E::NulInCStr);
    assert_eq!(err("c\"x\"y"), E::NonNumericSuffix);
    // Left to right: the first invalid unit wins.
    assert_eq!(err("\"\\x80\\q\""), E::HexEscapeNotAscii);
    assert_eq!(err("\"\\q\\x80\""), E::InvalidEscape);
    assert_eq!(err("c\"\r\0\""), E::BareCarriageReturn);
}

#[test]
fn text_borrows_unless_escapes_change_it() {
    let src = "\"plain é\" r#\"raw \\n\"# b\"bytes\" c\"c\" \"esc\\n\" 1_0.5 1.5";
    let mut scratch = Vec::new();
    let mut borrowed = Vec::new();
    for token in Lexer::new(src) {
        let token = token.unwrap();
        let range = token.span.range();
        let source = src.as_ptr() as usize..src.as_ptr() as usize + src.len();
        let address = match decode(src, token, &mut scratch).unwrap() {
            None => continue,
            Some(Literal::Str(text)) => text.as_ptr(),
            Some(Literal::ByteStr(bytes) | Literal::CStr(bytes)) => bytes.as_ptr(),
            Some(Literal::Float(value)) => value.decimal.as_ptr(),
            Some(other) => panic!("{other:?}"),
        } as usize;
        borrowed.push((&src[range], source.contains(&address)));
    }
    assert_eq!(
        borrowed,
        [
            ("\"plain é\"", true),
            ("r#\"raw \\n\"#", true),
            ("b\"bytes\"", true),
            ("c\"c\"", true),
            ("\"esc\\n\"", false),
            ("1_0.5", false),
            ("1.5", true),
        ]
    );
}

#[test]
fn converts_integers_to_types() {
    let bits = |magnitude, ty, negative| convert_int(magnitude, ty, negative, Platform::default());
    let value = |bits, overflow| Ok(IntBits { bits, overflow });
    assert_eq!(bits(127, IntTy::I8, false), value(0x7f, false));
    assert_eq!(bits(128, IntTy::I8, false), value(0x80, true));
    assert_eq!(bits(128, IntTy::I8, true), value(0x80, false));
    assert_eq!(bits(129, IntTy::I8, true), value(0x7f, true));
    assert_eq!(bits(300, IntTy::I8, true), value(0xd4, true));
    assert_eq!(bits(0, IntTy::I8, true), value(0, false));
    assert_eq!(bits(255, IntTy::U8, false), value(0xff, false));
    assert_eq!(bits(256, IntTy::U8, false), value(0, true));
    assert_eq!(bits(0, IntTy::U8, true), Err(UnsignedNegation));
    assert_eq!(bits(1, IntTy::Usize, true), Err(UnsignedNegation));
    assert_eq!(bits(1 << 63, IntTy::Isize, true), value(1 << 63, false));
    assert_eq!(bits(1 << 63, IntTy::Isize, false), value(1 << 63, true));
    assert_eq!(bits(1 << 64, IntTy::Usize, false), value(0, true));
    assert_eq!(bits(u128::MAX, IntTy::U128, false), value(u128::MAX, false));
    assert_eq!(bits(1 << 127, IntTy::I128, true), value(1 << 127, false));
    assert_eq!(bits(1 << 127, IntTy::I128, false), value(1 << 127, true));
    assert_eq!(bits(u128::MAX, IntTy::I128, true), value(1, true));
    assert_eq!(bits(5, IntTy::I32, true), value(0xffff_fffb, false));
}
