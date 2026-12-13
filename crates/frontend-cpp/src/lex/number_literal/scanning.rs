//! Translation of dev/src/lex/number_literal.cpp.
use super::char_classes_h::{HexDigitValue, IsAsciiDigit, IsHexDigit, IsOctalDigit};
use super::fundamental_type_h::{FloatingRepresentationForTarget, FundamentalType};
use super::interchange_float_h::{
    InterchangeFormat, ScanInterchangeValue, kBFloat16, kBinary16, kBinary128,
};
use super::number_literal_h::{
    BitIntLiteral, HasNumberSyntax, NumberDialect, NumberLiteral, NumberLiteralKind, number_syntax,
};
pub use super::number_literal_h::{ClassifyNumber, ScanFloatingValue};
use super::target_model_h::{self as target_model, Target};
use super::ud_suffix_h::IsUserDefinedSuffix;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::{BadAlloc, host_float};

// strtof/strtod use Rust's identical IEEE types. x87's ten value bytes are
// captured by compat::host_float; its six padding bytes are zeroed below.
const kLongDoubleValueBytes: usize = 10;
struct IntegerSuffix {
    is_unsigned: bool,
    longs: u32,
}

fn TakeUnsignedSuffix(text: &[u8], length: u32, pos: &mut u32) -> bool {
    if *pos < length && (text[*pos as usize] == b'u' || text[*pos as usize] == b'U') {
        *pos += 1;
        return true;
    }
    false
}

fn TakeLongSuffix(text: &[u8], length: u32, pos: &mut u32) -> u32 {
    if *pos >= length || (text[*pos as usize] != b'l' && text[*pos as usize] != b'L') {
        return 0;
    }
    if pos.wrapping_add(1) < length && text[(*pos + 1) as usize] == text[*pos as usize] {
        *pos += 2;
        return 2;
    }
    *pos += 1;
    1
}

fn ParseIntegerSuffix(text: &[u8], length: u32, suffix: &mut IntegerSuffix) -> bool {
    let mut pos = 0;
    suffix.is_unsigned = TakeUnsignedSuffix(text, length, &mut pos);
    suffix.longs = TakeLongSuffix(text, length, &mut pos);
    if !suffix.is_unsigned {
        suffix.is_unsigned = TakeUnsignedSuffix(text, length, &mut pos);
    }
    pos == length
}

fn IsImaginarySuffix(ch: u8) -> bool {
    matches!(ch, b'i' | b'I' | b'j' | b'J')
}

fn ParseImaginaryIntegerSuffix(text: &[u8], length: u32, suffix: &mut IntegerSuffix) -> bool {
    let mut scalar = [0; 3];
    let length = length as usize;
    if length == 0 || length > scalar.len() + 1 {
        return false;
    }
    let mut marker = 0;
    while marker < length && !IsImaginarySuffix(text[marker]) {
        marker += 1;
    }
    if marker == length {
        return false;
    }
    if marker != 0
        && marker + 1 < length
        && matches!(text[marker - 1], b'l' | b'L')
        && matches!(text[marker + 1], b'l' | b'L')
    {
        return false;
    }
    scalar[..marker].copy_from_slice(&text[..marker]);
    scalar[marker..length - 1].copy_from_slice(&text[marker + 1..length]);
    ParseIntegerSuffix(&scalar, (length - 1) as u32, suffix)
}

struct TypeList {
    types: &'static [FundamentalType],
    count: u32,
}

fn MakeTypeList<const N: usize>(types: &'static [FundamentalType; N]) -> TypeList {
    TypeList {
        types,
        count: N as u32,
    }
}

fn CandidateTypes(suffix: &IntegerSuffix, decimal: bool) -> TypeList {
    use FundamentalType as T;
    static kDecimal: [T; 3] = [T::Int, T::LongInt, T::LongLongInt];
    static kOctalOrHex: [T; 6] = [
        T::Int,
        T::UnsignedInt,
        T::LongInt,
        T::UnsignedLongInt,
        T::LongLongInt,
        T::UnsignedLongLongInt,
    ];
    static kUnsigned: [T; 3] = [T::UnsignedInt, T::UnsignedLongInt, T::UnsignedLongLongInt];
    static kDecimalLong: [T; 2] = [T::LongInt, T::LongLongInt];
    static kOctalOrHexLong: [T; 4] = [
        T::LongInt,
        T::UnsignedLongInt,
        T::LongLongInt,
        T::UnsignedLongLongInt,
    ];
    static kUnsignedLong: [T; 2] = [T::UnsignedLongInt, T::UnsignedLongLongInt];
    static kDecimalLongLong: [T; 1] = [T::LongLongInt];
    static kOctalOrHexLongLong: [T; 2] = [T::LongLongInt, T::UnsignedLongLongInt];
    static kUnsignedLongLong: [T; 1] = [T::UnsignedLongLongInt];
    match suffix.longs {
        0 => {
            if suffix.is_unsigned {
                return MakeTypeList(&kUnsigned);
            }
            if decimal {
                MakeTypeList(&kDecimal)
            } else {
                MakeTypeList(&kOctalOrHex)
            }
        }
        1 => {
            if suffix.is_unsigned {
                return MakeTypeList(&kUnsignedLong);
            }
            if decimal {
                MakeTypeList(&kDecimalLong)
            } else {
                MakeTypeList(&kOctalOrHexLong)
            }
        }
        _ => {
            if suffix.is_unsigned {
                return MakeTypeList(&kUnsignedLongLong);
            }
            if decimal {
                MakeTypeList(&kDecimalLongLong)
            } else {
                MakeTypeList(&kOctalOrHexLongLong)
            }
        }
    }
}

fn MaxIntegerValue(r#type: FundamentalType, target: Target) -> u64 {
    match r#type {
        FundamentalType::Int => 0x7FFFFFFF,
        FundamentalType::UnsignedInt => 0xFFFFFFFF,
        FundamentalType::LongInt => {
            if target_model::data_layout(target).long_bytes == 4 {
                0x7FFFFFFF
            } else {
                0x7FFFFFFFFFFFFFFF
            }
        }
        FundamentalType::UnsignedLongInt => {
            if target_model::data_layout(target).long_bytes == 4 {
                0xFFFFFFFF
            } else {
                0xFFFFFFFFFFFFFFFF
            }
        }
        FundamentalType::LongLongInt => 0x7FFFFFFFFFFFFFFF,
        _ => 0xFFFFFFFFFFFFFFFF,
    }
}

fn AccumulateDigits(text: &[u8], begin: u32, end: u32, radix: u32, value: &mut u64) -> bool {
    *value = 0;
    for i in begin..end {
        if text[i as usize] == b'\'' {
            continue;
        }
        let digit = HexDigitValue(text[i as usize] as i8 as i32) as u32;
        if *value > (u64::MAX - digit as u64) / radix as u64 {
            return false;
        }
        *value = *value * radix as u64 + digit as u64;
    }
    true
}

fn DigitsEnd(text: &[u8], length: u32, begin: u32, radix: u32, dialect: NumberDialect) -> u32 {
    let mut end = begin;
    while end < length {
        if IsHexDigit(text[end as usize] as i8 as i32)
            && (HexDigitValue(text[end as usize] as i8 as i32) as u32) < radix
        {
            end += 1;
            continue;
        }
        if text[end as usize] == b'\''
            && HasNumberSyntax(dialect, number_syntax::Separators)
            && end != begin
            && end + 1 < length
            && IsHexDigit(text[(end + 1) as usize] as i8 as i32)
            && (HexDigitValue(text[(end + 1) as usize] as i8 as i32) as u32) < radix
        {
            end += 1;
            continue;
        }
        break;
    }
    end
}

fn ClassifyInteger(
    text: &[u8],
    length: u32,
    digits_begin: u32,
    digits_end: u32,
    radix: u32,
    dialect: NumberDialect,
    target: Target,
) -> NumberLiteral {
    let mut result = NumberLiteral {
        kind: NumberLiteralKind::Invalid,
        r#type: FundamentalType::Int,
        binary: false,
        suffix_begin: length,
        integer: 0,
    };
    let mut suffix = IntegerSuffix {
        is_unsigned: false,
        longs: 0,
    };
    let mut kind = NumberLiteralKind::Integer;
    if !ParseIntegerSuffix(
        &text[digits_end as usize..],
        length - digits_end,
        &mut suffix,
    ) {
        kind = if HasNumberSyntax(dialect, number_syntax::Imaginary)
            && ParseImaginaryIntegerSuffix(
                &text[digits_end as usize..],
                length - digits_end,
                &mut suffix,
            ) {
            NumberLiteralKind::ImaginaryInteger
        } else {
            NumberLiteralKind::Invalid
        };
    }
    if kind == NumberLiteralKind::Invalid {
        if IsUserDefinedSuffix(
            &text[digits_end as usize..],
            length - digits_end,
            HasNumberSyntax(dialect, number_syntax::ReservedSuffix),
        ) {
            result.kind = NumberLiteralKind::UserDefinedInteger;
            result.suffix_begin = digits_end;
        }
        return result;
    }
    let mut value = 0;
    if !AccumulateDigits(text, digits_begin, digits_end, radix, &mut value) {
        return result;
    }
    let candidates = CandidateTypes(&suffix, radix == 10);
    for i in 0..candidates.count {
        if value <= MaxIntegerValue(candidates.types[i as usize], target) {
            result.kind = kind;
            result.r#type = candidates.types[i as usize];
            result.integer = value;
            return result;
        }
    }
    result
}

fn ClassifyBinary(
    text: &[u8],
    length: u32,
    dialect: NumberDialect,
    target: Target,
) -> NumberLiteral {
    let end = DigitsEnd(text, length, 2, 2, dialect);
    if end == 2 {
        return NumberLiteral {
            kind: NumberLiteralKind::Invalid,
            r#type: FundamentalType::Int,
            binary: false,
            suffix_begin: length,
            integer: 0,
        };
    }
    let mut result = ClassifyInteger(text, length, 2, end, 2, dialect, target);
    result.binary = true;
    result
}

fn ClassifyHexadecimal(
    text: &[u8],
    length: u32,
    dialect: NumberDialect,
    target: Target,
) -> NumberLiteral {
    let mut end = DigitsEnd(text, length, 2, 16, dialect);
    let integer_digits = end - 2;
    let mut fraction_digits: u32 = 0;
    let point = end < length && text[end as usize] == b'.';
    if point {
        end += 1;
        let begin = end;
        end = DigitsEnd(text, length, begin, 16, dialect);
        fraction_digits = end - begin;
    }
    if end < length
        && HasNumberSyntax(dialect, number_syntax::HexFloat)
        && (text[end as usize] == b'p' || text[end as usize] == b'P')
        && integer_digits.wrapping_add(fraction_digits) != 0
    {
        let mut exponent = end + 1;
        if exponent < length && (text[exponent as usize] == b'+' || text[exponent as usize] == b'-')
        {
            exponent += 1;
        }
        let digits = exponent;
        exponent = DigitsEnd(text, length, exponent, 10, dialect);
        if exponent != digits {
            return ClassifyFloating(text, length, exponent, dialect);
        }
    }
    if point || integer_digits == 0 {
        return NumberLiteral {
            kind: NumberLiteralKind::Invalid,
            r#type: FundamentalType::Int,
            binary: false,
            suffix_begin: length,
            integer: 0,
        };
    }
    ClassifyInteger(text, length, 2, end, 16, dialect, target)
}

fn ExponentEnd(text: &[u8], length: u32, pos: u32, dialect: NumberDialect) -> u32 {
    if pos >= length || (text[pos as usize] != b'e' && text[pos as usize] != b'E') {
        return pos;
    }
    let mut end = pos + 1;
    if end < length && (text[end as usize] == b'+' || text[end as usize] == b'-') {
        end += 1;
    }
    if end >= length || !IsAsciiDigit(text[end as usize] as i8 as i32) {
        return pos;
    }
    DigitsEnd(text, length, end, 10, dialect)
}

fn ExtendedFloatingSuffix(suffix: &[u8], length: u32, r#type: &mut FundamentalType) -> bool {
    if !(3..=4).contains(&length) || (suffix[0] != b'f' && suffix[0] != b'F') {
        return false;
    }
    struct Entry {
        spelling: [u8; 4],
        r#type: FundamentalType,
    }
    static kSuffixes: [Entry; 6] = [
        Entry {
            spelling: *b"16\0\0",
            r#type: FundamentalType::Float16,
        },
        Entry {
            spelling: *b"32\0\0",
            r#type: FundamentalType::Float32,
        },
        Entry {
            spelling: *b"64\0\0",
            r#type: FundamentalType::Float64,
        },
        Entry {
            spelling: *b"128\0",
            r#type: FundamentalType::Float128,
        },
        Entry {
            spelling: *b"32x\0",
            r#type: FundamentalType::Float32x,
        },
        Entry {
            spelling: *b"64x\0",
            r#type: FundamentalType::Float64x,
        },
    ];
    let length = length as usize;
    for entry in &kSuffixes {
        if entry.spelling[length - 1] == 0 && suffix[1..length] == entry.spelling[..length - 1] {
            *r#type = entry.r#type;
            return true;
        }
    }
    false
}

fn ParseFloatingSuffix(
    suffix: &[u8],
    length: u32,
    dialect: NumberDialect,
    r#type: &mut FundamentalType,
) -> bool {
    if length == 0 {
        *r#type = FundamentalType::Double;
    } else if length == 1 && (suffix[0] == b'f' || suffix[0] == b'F') {
        *r#type = FundamentalType::Float;
    } else if length == 1 && (suffix[0] == b'l' || suffix[0] == b'L') {
        *r#type = FundamentalType::LongDouble;
    } else if length == 1
        && (suffix[0] == b'q' || suffix[0] == b'Q')
        && HasNumberSyntax(dialect, number_syntax::QuadSuffix)
    {
        *r#type = FundamentalType::GnuFloat128;
    } else {
        return HasNumberSyntax(dialect, number_syntax::ExtendedFloat)
            && ExtendedFloatingSuffix(suffix, length, r#type);
    }
    true
}

fn ClassifyFloating(
    text: &[u8],
    length: u32,
    value_end: u32,
    dialect: NumberDialect,
) -> NumberLiteral {
    let mut result = NumberLiteral {
        kind: NumberLiteralKind::Invalid,
        r#type: FundamentalType::Double,
        binary: false,
        suffix_begin: value_end,
        integer: 0,
    };
    let suffix = &text[value_end as usize..];
    let suffix_length = length - value_end;
    if ParseFloatingSuffix(suffix, suffix_length, dialect, &mut result.r#type) {
        result.kind = NumberLiteralKind::Floating;
    } else if HasNumberSyntax(dialect, number_syntax::Imaginary)
        && ((IsImaginarySuffix(suffix[0])
            && ParseFloatingSuffix(&suffix[1..], suffix_length - 1, dialect, &mut result.r#type))
            || (IsImaginarySuffix(suffix[suffix_length as usize - 1])
                && ParseFloatingSuffix(suffix, suffix_length - 1, dialect, &mut result.r#type)))
    {
        result.kind = NumberLiteralKind::ImaginaryFloating;
    } else if IsUserDefinedSuffix(
        suffix,
        suffix_length,
        HasNumberSyntax(dialect, number_syntax::ReservedSuffix),
    ) {
        result.kind = NumberLiteralKind::UserDefinedFloating;
    }
    result
}

pub fn ClassifyBitInt(
    text: &[u8],
    end: u32,
    suffix_length: u32,
    dialect: NumberDialect,
) -> BitIntLiteral {
    if end == 0 {
        return BitIntLiteral::default();
    }
    let mut radix = if text[0] == b'0' { 8 } else { 10 };
    let mut begin = 0;
    if end >= 2 && text[0] == b'0' {
        if matches!(text[1], b'x' | b'X') {
            radix = 16;
        } else if matches!(text[1], b'b' | b'B') {
            radix = 2;
        }
        if radix != 8 {
            begin = 2;
        }
    }
    if begin == end || DigitsEnd(text, end, begin, radix, dialect) != end {
        return BitIntLiteral::default();
    }
    let mut low = 0;
    let mut high = 0;
    let radix = u64::from(radix);
    let limit = u64::MAX / radix;
    let remainder = u64::MAX % radix;
    for &ch in &text[begin as usize..end as usize] {
        if ch == b'\'' {
            continue;
        }
        let digit = HexDigitValue(ch as i8 as i32) as u64;
        if high == 0 && (low < limit || (low == limit && digit <= remainder)) {
            low = low * radix + digit;
            continue;
        }
        if high > limit {
            return BitIntLiteral::default();
        }
        let carry = u128::from(low) * u128::from(radix) + u128::from(digit);
        let upper = high * radix;
        let extra = (carry >> 64) as u64;
        if extra > u64::MAX - upper {
            return BitIntLiteral::default();
        }
        high = upper + extra;
        low = carry as u64;
    }
    let is_unsigned = suffix_length == 3;
    let value_bits = if high != 0 {
        128 - high.leading_zeros()
    } else if low != 0 {
        64 - low.leading_zeros()
    } else {
        1
    };
    let width = value_bits + u32::from(!is_unsigned);
    if width > target_model::bit_int_max_width {
        return BitIntLiteral::default();
    }
    BitIntLiteral {
        low,
        high,
        width: width as u8,
        is_unsigned,
    }
}

pub fn ClassifyNumberForTarget(
    text: &[u8],
    length: u32,
    dialect: NumberDialect,
    target: Target,
) -> Result<NumberLiteral, StringError> {
    if length >= 2 && text[0] == b'0' && (text[1] == b'x' || text[1] == b'X') {
        return Ok(ClassifyHexadecimal(text, length, dialect, target));
    }
    if length >= 2
        && text[0] == b'0'
        && (text[1] == b'b' || text[1] == b'B')
        && HasNumberSyntax(dialect, number_syntax::Binary)
    {
        return Ok(ClassifyBinary(text, length, dialect, target));
    }
    let mut pos = DigitsEnd(text, length, 0, 10, dialect);
    let integer_digits = pos;
    let mut fraction_digits: u32 = 0;
    let mut floating = false;
    if pos < length && text[pos as usize] == b'.' {
        floating = true;
        pos += 1;
        let begin = pos;
        pos = DigitsEnd(text, length, begin, 10, dialect);
        fraction_digits = pos - begin;
    }
    if integer_digits.wrapping_add(fraction_digits) == 0 {
        return Ok(NumberLiteral {
            kind: NumberLiteralKind::Invalid,
            r#type: FundamentalType::Int,
            binary: false,
            suffix_begin: length,
            integer: 0,
        });
    }
    let exponent_end = ExponentEnd(text, length, pos, dialect);
    if floating || exponent_end != pos {
        return Ok(ClassifyFloating(text, length, exponent_end, dialect));
    }
    if text[0] != b'0' {
        return Ok(ClassifyInteger(
            text,
            length,
            0,
            integer_digits,
            10,
            dialect,
            target,
        ));
    }
    for i in 1..integer_digits {
        if text[i as usize] != b'\'' && !IsOctalDigit(text[i as usize] as i8 as i32) {
            return Ok(NumberLiteral {
                kind: NumberLiteralKind::Invalid,
                r#type: FundamentalType::Int,
                binary: false,
                suffix_begin: length,
                integer: 0,
            });
        }
    }
    Ok(ClassifyInteger(
        text,
        length,
        0,
        integer_digits,
        8,
        dialect,
        target,
    ))
}

pub fn UserIntegerValue(spelling: &[u8], suffix_begin: u32, value: &mut u64) -> bool {
    if suffix_begin >= 2 && spelling[0] == b'0' && (spelling[1] == b'x' || spelling[1] == b'X') {
        return AccumulateDigits(spelling, 2, suffix_begin, 16, value);
    }
    if suffix_begin >= 2 && spelling[0] == b'0' && (spelling[1] == b'b' || spelling[1] == b'B') {
        return AccumulateDigits(spelling, 2, suffix_begin, 2, value);
    }
    AccumulateDigits(
        spelling,
        0,
        suffix_begin,
        if spelling[0] == b'0' { 8 } else { 10 },
        value,
    )
}

fn ScanInterchangeLiteral(
    text: &ByteString,
    format: &InterchangeFormat,
    low: &mut u64,
    high: &mut u64,
) -> Result<bool, StringError> {
    if crate::compat::cpp_try!(
        ScanInterchangeValue(text.as_bytes(), text.len() as u32, format, low, high)
            .map_err(StringError::Allocation)
    ) {
        return Ok(true);
    }
    let exponent = (2 * format.max_exponent + 1) as u64;
    let fraction = format.precision - 1;
    *low = 0;
    *high = 0;
    if format.precision == 64 {
        *low = 1 << 63;
        *high = exponent;
    } else if fraction < 64 {
        *low = exponent << fraction;
    } else {
        *high = exponent << (fraction - 64);
    }
    Ok(false)
}

pub fn ScanFloatingValueForTarget(
    text: &[u8],
    length: u32,
    r#type: FundamentalType,
    scratch: &mut ByteString,
    bytes: &mut [u8],
    target: Target,
) -> Result<bool, StringError> {
    crate::compat::cpp_try!(scratch.assign(&text[..length as usize]));
    if text[..length as usize].contains(&b'\'') {
        let mut out = 0;
        for text_byte in text[..length as usize].iter() {
            if *text_byte != b'\'' {
                scratch.as_mut_bytes()[out] = *text_byte;
                out += 1;
            }
        }
        crate::compat::cpp_try!(scratch.resize(out, 0));
    }
    match FloatingRepresentationForTarget(r#type, target) {
        FundamentalType::Float16
        | FundamentalType::BFloat16
        | FundamentalType::Float128
        | FundamentalType::GnuFloat128 => {
            let representation = FloatingRepresentationForTarget(r#type, target);
            let half = representation == FundamentalType::Float16
                || representation == FundamentalType::BFloat16;
            let mut low = 0;
            let mut high = 0;
            let finite = crate::compat::cpp_try!(ScanInterchangeLiteral(
                scratch,
                if representation == FundamentalType::BFloat16 {
                    &kBFloat16
                } else if half {
                    &kBinary16
                } else {
                    &kBinary128
                },
                &mut low,
                &mut high,
            ));
            let count = if half { 2 } else { 8 };
            bytes[..count].copy_from_slice(&low.to_ne_bytes()[..count]);
            if !half {
                bytes[8..16].copy_from_slice(&high.to_ne_bytes());
            }
            Ok(finite)
        }
        FundamentalType::Float => {
            let text = std::ffi::CStr::from_bytes_until_nul(scratch.as_bytes_with_nul()).unwrap();
            let value = host_float::scan_float(text);
            bytes[..4].copy_from_slice(&value.to_ne_bytes());
            Ok(!value.is_infinite())
        }
        FundamentalType::LongDouble => {
            #[cfg(target_os = "wasi")]
            {
                let mut low = 0;
                let mut high = 0;
                let finite = crate::compat::cpp_try!(ScanInterchangeLiteral(
                    scratch,
                    &super::interchange_float_h::kExtended80,
                    &mut low,
                    &mut high,
                ));
                bytes[..16].fill(0);
                bytes[..8].copy_from_slice(&low.to_ne_bytes());
                bytes[8..10].copy_from_slice(&high.to_ne_bytes()[..2]);
                return Ok(finite);
            }
            #[cfg(not(target_os = "wasi"))]
            let text = std::ffi::CStr::from_bytes_until_nul(scratch.as_bytes_with_nul()).unwrap();
            #[cfg(not(target_os = "wasi"))]
            let value = host_float::scan_long_double(text);
            #[cfg(not(target_os = "wasi"))]
            {
                bytes[..16].fill(0);
                bytes[..kLongDoubleValueBytes].copy_from_slice(&value);
                let significand = u64::from_ne_bytes(value[..8].try_into().unwrap());
                let exponent = u16::from_ne_bytes(value[8..10].try_into().unwrap());
                Ok(!(exponent & 0x7FFF == 0x7FFF && significand == 0x8000000000000000))
            }
        }
        _ => {
            let text = std::ffi::CStr::from_bytes_until_nul(scratch.as_bytes_with_nul()).unwrap();
            let value = host_float::scan_double(text);
            bytes[..8].copy_from_slice(&value.to_ne_bytes());
            Ok(!value.is_infinite())
        }
    }
}
