#[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
use super::extended_float_h::{IntegerExtended80, RoundExtended80};
use super::interchange_float_h::{RoundInterchangeValue, ScanInterchangeValue, kExtended80};
use super::lowir_instruction_h::Literal;
use super::lowir_literals_h::SpecialFloat;
use super::lowir_types_h::{TypeKind, float_rank, integer_bits};
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::long_double::{self, ExtendedFormat, LongDouble};
use std::cmp::Ordering;
use std::ffi::CStr;

const kF80QuietBit: u64 = 1 << 62;
const kF80IntegerBit: u64 = 1 << 63;

fn multiply_add(value: &mut Literal, base: u32, digit: u32) {
    let low_part = (value.low & 0xffffffff)
        .wrapping_mul(base as u64)
        .wrapping_add(digit as u64);
    let high_part = (value.low >> 32)
        .wrapping_mul(base as u64)
        .wrapping_add(low_part >> 32);
    value.low = (high_part << 32) | (low_part & 0xffffffff);
    value.high = value
        .high
        .wrapping_mul(base as u64)
        .wrapping_add(high_part >> 32);
}

fn negate(value: &mut Literal) {
    value.low = (!value.low).wrapping_add(1);
    value.high = (!value.high).wrapping_add(if value.low == 0 { 1 } else { 0 });
}

fn divide_by_ten(value: &mut Literal) -> u32 {
    let mut limbs = [
        (value.high >> 32) as u32,
        value.high as u32,
        (value.low >> 32) as u32,
        value.low as u32,
    ];
    let mut remainder = 0u64;
    for limb_entry in limbs.iter_mut() {
        let current = (remainder << 32) | *limb_entry as u64;
        *limb_entry = (current / 10) as u32;
        remainder = current % 10;
    }
    value.high = ((limbs[0] as u64) << 32) | limbs[1] as u64;
    value.low = ((limbs[2] as u64) << 32) | limbs[3] as u64;
    remainder as u32
}

fn digit_value(c: u8) -> i32 {
    if c.is_ascii_digit() {
        return (c - b'0') as i32;
    }
    if (b'a'..=b'f').contains(&c) {
        return (c - b'a' + 10) as i32;
    }
    if (b'A'..=b'F').contains(&c) {
        return (c - b'A' + 10) as i32;
    }
    99
}

fn is_hex_prefix(text: &[u8], length: u32) -> bool {
    length >= 2 && text[0] == b'0' && (text[1] == b'x' || text[1] == b'X')
}

fn suffix_kind(c: u8) -> TypeKind {
    if c == b'f' || c == b'F' {
        return TypeKind::F32;
    }
    if c == b'l' || c == b'L' {
        return TypeKind::F80;
    }
    TypeKind::F64
}

fn set_sign(kind: TypeKind, bits: &mut Literal) {
    if kind == TypeKind::F32 {
        bits.low |= 1u64 << 31;
    } else if kind == TypeKind::F64 {
        bits.low |= 1u64 << 63;
    } else {
        bits.high |= 1 << 15;
    }
}

#[derive(PartialEq, Eq)]
enum FloatClass {
    Finite,
    Infinity,
    QuietNaN,
    SignalingNaN,
}

fn classify(kind: TypeKind, bits: &Literal, negative: &mut bool) -> FloatClass {
    let (exponent, all_ones, mantissa, quiet);
    if kind == TypeKind::F32 {
        *negative = ((bits.low >> 31) & 1) != 0;
        exponent = (bits.low >> 23) & 0xff;
        all_ones = 0xff;
        mantissa = bits.low & 0x7fffff;
        quiet = 1 << 22;
    } else if kind == TypeKind::F64 {
        *negative = bits.low >> 63 != 0;
        exponent = (bits.low >> 52) & 0x7ff;
        all_ones = 0x7ff;
        mantissa = bits.low & ((1u64 << 52) - 1);
        quiet = 1 << 51;
    } else {
        *negative = ((bits.high >> 15) & 1) != 0;
        exponent = bits.high & 0x7fff;
        all_ones = 0x7fff;
        mantissa = bits.low & !kF80IntegerBit;
        quiet = kF80QuietBit;
    }
    if exponent != all_ones {
        return FloatClass::Finite;
    }
    if mantissa == 0 {
        return FloatClass::Infinity;
    }
    if mantissa & quiet != 0 {
        FloatClass::QuietNaN
    } else {
        FloatClass::SignalingNaN
    }
}

fn nan_quiet_bit(kind: TypeKind) -> u64 {
    if kind == TypeKind::F32 {
        1 << 22
    } else if kind == TypeKind::F64 {
        1 << 51
    } else {
        kF80QuietBit
    }
}

fn reads_back(kind: TypeKind, text: &CStr, value: LongDouble) -> Result<bool, BadAlloc> {
    if kind == TypeKind::F32 {
        return Ok(
            long_double::scan_float(text).0.to_float() == value.to_float()
                && long_double::scan_double(text).0.to_double() as f32 == value.to_float(),
        );
    }
    if kind == TypeKind::F64 {
        return Ok(long_double::scan_double(text).0.to_double() == value.to_double());
    }
    let read = long_double::scan_long_double(text).0;
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    let read = LongDouble::from_bits(crate::compat::cpp_try!(RoundExtended80(read.bits())));
    Ok(read.compare(value) == Some(Ordering::Equal))
}

pub fn is_floating_spelling(text: &[u8], length: u32) -> bool {
    let hex = is_hex_prefix(text, length);
    if !hex && length > 1 && suffix_kind(text[(length - 1) as usize]) != TypeKind::F64 {
        return true;
    }
    for i in 0..length {
        let c = text[i as usize];
        if c == b'.'
            || if hex {
                c == b'p' || c == b'P'
            } else {
                c == b'e' || c == b'E'
            }
        {
            return true;
        }
    }
    false
}

pub fn scan_integer_literal(
    text: &[u8],
    length: u32,
    negative: bool,
    wide: bool,
    bits: &mut Literal,
) -> bool {
    let mut base = 10;
    let mut start = 0;
    if is_hex_prefix(text, length) {
        base = 16;
        start = 2;
    } else if length > 1 && text[0] == b'0' {
        base = 8;
        start = 1;
    }
    if start == length {
        return false;
    }
    *bits = Literal { low: 0, high: 0 };
    for i in start..length {
        let digit = digit_value(text[i as usize]);
        if digit >= base as i32 {
            return false;
        }
        multiply_add(bits, base, digit as u32);
    }
    if negative {
        negate(bits);
    }
    if !wide {
        bits.high = if bits.low >> 63 != 0 { !0 } else { 0 };
    }
    true
}

pub fn scan_float_literal(
    text: &[u8],
    length: u32,
    negative: bool,
    context: TypeKind,
    kind: &mut TypeKind,
    bits: &mut Literal,
    scratch: &mut ByteString,
) -> Result<bool, StringError> {
    let mut digits = length;
    let mut written = TypeKind::F64;
    let mut exponent = !is_hex_prefix(text, length);
    let mut i = 0;
    while !exponent && i < length {
        exponent = text[i as usize] == b'p' || text[i as usize] == b'P';
        i += 1;
    }
    if exponent && length > 1 {
        written = suffix_kind(text[(length - 1) as usize]);
        if written != TypeKind::F64 {
            digits -= 1;
        }
    }
    *kind = if float_rank(context) != 0 {
        context
    } else {
        written
    };
    crate::compat::cpp_try!(scratch.assign(&text[..digits as usize]));
    if LongDouble::PRECISION != 64 && *kind == TypeKind::F80 {
        if !crate::compat::cpp_try!(ScanInterchangeValue(
            scratch.as_bytes(),
            scratch.len() as u32,
            &kExtended80,
            &mut bits.low,
            &mut bits.high,
        )) {
            return Ok(false);
        }
        if negative {
            set_sign(*kind, bits);
        }
        return Ok(true);
    }
    // std::string can contain interior NULs: libc sees the first terminator,
    // while the end check below still uses the complete assigned string size.
    let ctext = CStr::from_bytes_until_nul(scratch.as_bytes_with_nul()).unwrap();
    let (value, end) = if *kind == TypeKind::F32 {
        long_double::scan_float(ctext)
    } else if *kind == TypeKind::F64 {
        long_double::scan_double(ctext)
    } else {
        long_double::scan_long_double(ctext)
    };
    if digits == 0 || end != scratch.len() || value.is_infinite() {
        return Ok(false);
    }
    *bits = crate::compat::cpp_try!(float_literal(*kind, value));
    if negative {
        set_sign(*kind, bits);
    }
    Ok(true)
}

pub fn special_float(kind: TypeKind, which: SpecialFloat, negative: bool) -> Literal {
    let mut bits = Literal { low: 0, high: 0 };
    if kind == TypeKind::F32 {
        bits.low = if which == SpecialFloat::Infinity {
            0x7f800000
        } else if which == SpecialFloat::QuietNaN {
            0x7fc00000
        } else {
            0x7fa00000
        };
    } else if kind == TypeKind::F64 {
        bits.low = if which == SpecialFloat::Infinity {
            0x7ff0000000000000
        } else if which == SpecialFloat::QuietNaN {
            0x7ff8000000000000
        } else {
            0x7ff4000000000000
        };
    } else {
        bits.high = 0x7fff;
        bits.low = if which == SpecialFloat::Infinity {
            kF80IntegerBit
        } else if which == SpecialFloat::QuietNaN {
            kF80IntegerBit | kF80QuietBit
        } else {
            kF80IntegerBit | (kF80QuietBit >> 1)
        };
    }
    if negative {
        set_sign(kind, &mut bits);
    }
    bits
}

pub fn nan_with_payload(
    kind: TypeKind,
    which: SpecialFloat,
    negative: bool,
    payload: u64,
    bits: &mut Literal,
) -> bool {
    let quiet = nan_quiet_bit(kind);
    if which == SpecialFloat::Infinity
        || payload >= quiet
        || (which == SpecialFloat::SignalingNaN && payload == 0)
    {
        return false;
    }
    *bits = special_float(kind, which, negative);
    bits.low = (bits.low & !(quiet - 1)) | payload;
    true
}

pub fn float_literal(kind: TypeKind, value: LongDouble) -> Result<Literal, BadAlloc> {
    let mut bits = Literal { low: 0, high: 0 };
    if value.compare(value).is_none() && (kind == TypeKind::F32 || kind == TypeKind::F64) {
        let (significand, sign_exponent) =
            crate::compat::cpp_try!(crate::compat::store_extended80(value));
        let sign = (sign_exponent >> 15) as u64;
        let width = if kind == TypeKind::F32 { 23 } else { 52 };
        let mut fraction = (significand >> (63 - width)) & ((1u64 << width) - 1);
        if fraction == 0 {
            fraction = 1u64 << (width - 1);
        }
        bits.low = if kind == TypeKind::F32 {
            (sign << 31) | 0x7f800000 | fraction
        } else {
            (sign << 63) | 0x7ff0000000000000 | fraction
        };
        return Ok(bits);
    }
    if kind == TypeKind::F32 {
        bits.low = value.to_float().to_bits() as u64;
    } else if kind == TypeKind::F64 {
        bits.low = value.to_double().to_bits();
    } else {
        let (low, high) = crate::compat::cpp_try!(crate::compat::store_extended80(value));
        bits.low = low;
        bits.high = high as u64;
    }
    Ok(bits)
}

pub fn float_value(kind: TypeKind, bits: &Literal) -> Result<LongDouble, BadAlloc> {
    if kind == TypeKind::F32 {
        let word = bits.low as u32;
        let magnitude = word & 0x7fff_ffff;
        if magnitude > 0x7f80_0000 && magnitude < 0x7fc0_0000 {
            return float_value(
                TypeKind::F80,
                &Literal {
                    low: kF80IntegerBit | (u64::from(magnitude & 0x007f_ffff) << 40),
                    high: 0x7fff | u64::from((word >> 31) << 15),
                },
            );
        }
        return Ok(LongDouble::from_float(f32::from_bits(word)));
    }
    if kind == TypeKind::F64 {
        let magnitude = bits.low & 0x7fff_ffff_ffff_ffff;
        if magnitude > 0x7ff0_0000_0000_0000 && magnitude < 0x7ff8_0000_0000_0000 {
            return float_value(
                TypeKind::F80,
                &Literal {
                    low: kF80IntegerBit | ((magnitude & 0x000f_ffff_ffff_ffff) << 11),
                    high: 0x7fff | ((bits.low >> 63) << 15),
                },
            );
        }
        return Ok(LongDouble::from_double(f64::from_bits(bits.low)));
    }
    crate::compat::load_extended80(bits.low, bits.high as u16)
}

pub fn integer_as_float(
    kind: TypeKind,
    bits: &Literal,
    negative_zero: bool,
) -> Result<Literal, BadAlloc> {
    let mut magnitude = *bits;
    let negative = bits.high >> 63 != 0;
    if negative {
        negate(&mut magnitude);
    }
    if LongDouble::PRECISION == 53 && kind == TypeKind::F80 {
        let mut result = Literal { low: 0, high: 0 };
        crate::compat::cpp_try!(RoundInterchangeValue(
            negative || (negative_zero && magnitude.low == 0 && magnitude.high == 0),
            magnitude.low,
            magnitude.high,
            0,
            &kExtended80,
            &mut result.low,
            &mut result.high,
        ));
        return Ok(result);
    }
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    let mut value = LongDouble::from_bits(crate::compat::cpp_try!(IntegerExtended80(
        magnitude.low,
        magnitude.high,
        false
    )));
    #[cfg(not(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux"))))]
    let mut value = if LongDouble::PRECISION == 53 {
        let integer = (u128::from(magnitude.high) << 64) | u128::from(magnitude.low);
        if kind == TypeKind::F32 {
            LongDouble::from_float(integer as f32)
        } else {
            LongDouble::from_double(integer as f64)
        }
    } else {
        LongDouble::from_unsigned(magnitude.high)
            .mul_extended(LongDouble::TWO_TO_64)
            .add_extended(LongDouble::from_unsigned(magnitude.low))
    };
    if negative || (negative_zero && value.compare(LongDouble::ZERO) == Some(Ordering::Equal)) {
        value = value.negated();
    }
    float_literal(kind, value)
}

pub fn append_integer_literal(
    out: &mut ByteString,
    bits: &Literal,
    context: TypeKind,
) -> Result<(), StringError> {
    let mut value = *bits;
    let width = if context == TypeKind::Ptr {
        64
    } else {
        integer_bits(context)
    };
    let is_signed = width > 1
        && context != TypeKind::Ptr
        && context != TypeKind::U8
        && context != TypeKind::U16
        && context != TypeKind::U32;
    if width != 0 && width < 128 && width <= 64 {
        value.high = 0;
        if width < 64 {
            value.low &= (1u64 << width) - 1;
        }
        if is_signed && ((value.low >> (width - 1)) & 1) != 0 {
            if width < 64 {
                value.low |= !((1u64 << width) - 1);
            }
            value.high = !0;
        }
    }
    let mut magnitude = value;
    if (width == 0 || is_signed) && value.high >> 63 != 0 {
        crate::compat::cpp_try!(out.push_back(b'-'));
        negate(&mut magnitude);
    }
    let mut digits = [0u8; 40];
    let mut count = 0;
    loop {
        digits[count] = b'0' + divide_by_ten(&mut magnitude) as u8;
        count += 1;
        if magnitude.low == 0 && magnitude.high == 0 {
            break;
        }
    }
    while count > 0 {
        count -= 1;
        crate::compat::cpp_try!(out.push_back(digits[count]));
    }
    Ok(())
}

pub fn append_float_literal(
    out: &mut ByteString,
    kind: TypeKind,
    bits: &Literal,
    exact: bool,
    marked: bool,
) -> Result<(), StringError> {
    let mut negative = false;
    let category = classify(kind, bits, &mut negative);
    let suffix = if kind == TypeKind::F32 {
        b'f'
    } else if kind == TypeKind::F80 {
        b'L'
    } else {
        0
    };
    if category != FloatClass::Finite {
        if negative {
            crate::compat::cpp_try!(out.push_back(b'-'));
        }
        if category == FloatClass::Infinity {
            crate::compat::cpp_try!(out.append(if kind == TypeKind::F32 {
                b"INFINITYf"
            } else if kind == TypeKind::F80 {
                b"INFINITYL"
            } else {
                b"inf"
            }));
            return Ok(());
        }
        crate::compat::cpp_try!(out.append(if category == FloatClass::QuietNaN {
            b"nan"
        } else {
            b"snan"
        }));
        if suffix != 0 {
            crate::compat::cpp_try!(out.push_back(suffix));
        }
        let quiet = nan_quiet_bit(kind);
        let payload = bits.low & (quiet - 1);
        if exact
            && payload
                != if category == FloatClass::QuietNaN {
                    0
                } else {
                    quiet >> 1
                }
        {
            let mut buffer = [0u8; 24];
            let length = long_double::format_payload(&mut buffer, payload);
            crate::compat::cpp_try!(out.append(&buffer[..length]));
        }
        return Ok(());
    }
    let mut buffer = [0u8; 64];
    if LongDouble::PRECISION == 53 && kind == TypeKind::F80 {
        use std::io::Write;

        let biased = (bits.high & 0x7fff) as i32;
        let exponent = if bits.low == 0 {
            0
        } else {
            (if biased != 0 { biased } else { 1 }) - 16383 - 3
        };
        let mut output = &mut buffer[..];
        write!(
            output,
            "{}0x{:x}.{:015x}p{}L",
            if negative { "-" } else { "" },
            bits.low >> 60,
            bits.low & ((1u64 << 60) - 1),
            exponent,
        )
        .unwrap();
        let length = 64 - output.len();
        return out.append(&buffer[..length]);
    }
    let value = crate::compat::cpp_try!(float_value(kind, bits));
    let mut length;
    if value.compare(LongDouble::ZERO) != Some(Ordering::Equal)
        && value.abs().compare(if kind == TypeKind::F32 {
            LongDouble::from_float(f32::MIN_POSITIVE)
        } else if kind == TypeKind::F64 {
            LongDouble::from_double(f64::MIN_POSITIVE)
        } else {
            LongDouble::MIN_POSITIVE
        }) == Some(Ordering::Less)
    {
        #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
        if kind == TypeKind::F80 {
            use std::io::Write;

            let mut digits = [0; 16];
            write!(&mut digits[..], "{:016x}", bits.low).unwrap();
            let mut count = 16;
            while count > 1 && digits[count - 1] == b'0' {
                count -= 1;
            }
            let mut output = &mut buffer[..];
            write!(
                output,
                "{}0x{}{}{}p-16385L",
                if negative { "-" } else { "" },
                char::from(digits[0]),
                if count > 1 { "." } else { "" },
                std::str::from_utf8(&digits[1..count]).unwrap(),
            )
            .unwrap();
            length = 64 - output.len();
            return out.append(&buffer[..length]);
        }
        length = if kind == TypeKind::F80 {
            long_double::format_extended(&mut buffer, value, ExtendedFormat::Hex)
        } else {
            long_double::format_double_hex(&mut buffer, value.to_double())
        };
    } else {
        length = long_double::format_extended(&mut buffer, value, ExtendedFormat::Decimal20);
        if LongDouble::PRECISION != 53
            && kind == TypeKind::F80
            && !crate::compat::cpp_try!(reads_back(
                kind,
                CStr::from_bytes_until_nul(&buffer).unwrap(),
                value
            ))
        {
            length = long_double::format_extended(&mut buffer, value, ExtendedFormat::Decimal21);
        }
    }
    crate::compat::cpp_try!(out.append(&buffer[..length]));
    if suffix != 0 {
        crate::compat::cpp_try!(out.push_back(suffix));
    } else if marked
        && !buffer[..length]
            .iter()
            .any(|c| *c == b'.' || *c == b'e' || *c == b'p')
    {
        crate::compat::cpp_try!(out.append(b".0"));
    }
    Ok(())
}
