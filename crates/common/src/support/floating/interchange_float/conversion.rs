//! Translation of dev/src/lex/interchange_float.cpp.

use super::binary128_h::{Bits, finite, infinity, nan, negate, negative, quiet_nan, zero};
use super::char_classes_h::{IsAsciiDigit, IsHexDigit};
use super::interchange_float_h::InterchangeFormat;
use crate::compat::{BadAlloc, vector};

pub static kBinary16: InterchangeFormat = InterchangeFormat {
    precision: 11,
    max_exponent: 15,
};
pub static kBinary128: InterchangeFormat = InterchangeFormat {
    precision: 113,
    max_exponent: 16383,
};
pub static kBFloat16: InterchangeFormat = InterchangeFormat {
    precision: 8,
    max_exponent: 127,
};

pub const kExtended80: InterchangeFormat = InterchangeFormat {
    precision: 64,
    max_exponent: 16383,
};

// Nonnegative integers, least significant word first; zero is empty.
type Big = Vec<u32>;

// Rust's Vec::clone aborts on OOM. This is the fallible C++ vector copy
// constructor, retaining its exact-size allocation and independent ownership.
fn CopyBig(a: &Big) -> Result<Big, BadAlloc> {
    let mut result = Big::new();
    crate::compat::cpp_try!(result.try_reserve_exact(a.len()).map_err(|_| BadAlloc));
    result.extend_from_slice(a);
    Ok(result)
}

fn Trim(a: &mut Big) {
    while !a.is_empty() && *a.last().unwrap() == 0 {
        a.pop();
    }
}

fn MultiplyAdd(a: &mut Big, factor: u32, addend: u32) -> Result<(), BadAlloc> {
    let mut carry = addend as u64;
    for word in a.iter_mut() {
        let product = (*word as u64) * (factor as u64) + carry;
        *word = product as u32;
        carry = product >> 32;
    }
    if carry != 0 {
        crate::compat::cpp_try!(vector::push(a, carry as u32));
    }
    Ok(())
}

fn MultiplyPowerOfTen(a: &mut Big, mut count: i64) -> Result<(), BadAlloc> {
    while count >= 9 {
        crate::compat::cpp_try!(MultiplyAdd(a, 1000000000, 0));
        count -= 9;
    }
    let mut factor: u32 = 1;
    loop {
        let old = count;
        count -= 1;
        if old <= 0 {
            break;
        }
        factor *= 10;
    }
    MultiplyAdd(a, factor, 0)
}

fn ShiftLeft(a: &mut Big, bits: i64) -> Result<(), BadAlloc> {
    if a.is_empty() || bits == 0 {
        return Ok(());
    }
    let rest = (bits % 32) as u32;
    if rest != 0 {
        let mut carry = 0u32;
        for word in a.iter_mut() {
            let next = *word >> (32 - rest);
            *word = (*word << rest) | carry;
            carry = next;
        }
        if carry != 0 {
            crate::compat::cpp_try!(vector::push(a, carry));
        }
    }
    // u32 fill-insert at begin: resize has the same libstdc++ growth rule
    // and failure boundary; rotation relocates the old words after the zeros.
    let count = (bits / 32) as usize;
    crate::compat::cpp_try!(vector::resize(a, a.len() + count, 0));
    a.rotate_right(count);
    Ok(())
}

fn ShiftRightOne(a: &mut Big) {
    for i in 0..a.len() {
        a[i] = (a[i] >> 1) | if i + 1 < a.len() { a[i + 1] << 31 } else { 0 };
    }
    Trim(a);
}

fn BitLength(a: &Big) -> i64 {
    if a.is_empty() {
        return 0;
    }
    let mut bits = 32 * ((a.len() - 1) as i64);
    let mut top = *a.last().unwrap();
    while top != 0 {
        bits += 1;
        top >>= 1;
    }
    bits
}

fn Compare(a: &Big, b: &Big) -> i32 {
    if a.len() != b.len() {
        return if a.len() < b.len() { -1 } else { 1 };
    }
    for i in (0..a.len()).rev() {
        if a[i] != b[i] {
            return if a[i] < b[i] { -1 } else { 1 };
        }
    }
    0
}

fn Subtract(a: &mut Big, b: &Big) {
    let mut borrow = 0u32;
    for i in 0..a.len() {
        let subtrahend = (if i < b.len() { b[i] } else { 0 }) as u64 + borrow as u64;
        borrow = if (a[i] as u64) < subtrahend { 1 } else { 0 };
        a[i] = ((a[i] as u64 + ((borrow as u64) << 32)) - subtrahend) as u32;
    }
    Trim(a);
}

struct Wide {
    low: u64,
    high: u64,
}

impl Wide {
    fn set(&mut self, bit: u32) {
        if bit < 64 {
            self.low |= 1u64 << bit;
        } else {
            self.high |= 1u64 << (bit - 64);
        }
    }
    fn test(&self, bit: u32) -> bool {
        if bit < 64 {
            ((self.low >> bit) & 1) != 0
        } else {
            ((self.high >> (bit - 64)) & 1) != 0
        }
    }
}

fn RoundToFormat(
    num: &Big,
    den: &Big,
    shift: i64,
    format: &InterchangeFormat,
    low: &mut u64,
    high: &mut u64,
) -> Result<bool, BadAlloc> {
    let p = format.precision as i64;
    let emax = format.max_exponent as i64;
    let emin = 1 - emax;
    let t = BitLength(num) - BitLength(den);

    let at_least = if t >= 0 {
        let mut scaled = crate::compat::cpp_try!(CopyBig(den));
        crate::compat::cpp_try!(ShiftLeft(&mut scaled, t));
        Compare(num, &scaled) >= 0
    } else {
        let mut scaled = crate::compat::cpp_try!(CopyBig(num));
        crate::compat::cpp_try!(ShiftLeft(&mut scaled, -t));
        Compare(&scaled, den) >= 0
    };
    let e = (if at_least { t } else { t - 1 }) + shift;
    let mut q = (if e > emin { e } else { emin }) - (p - 1);
    let mut n = crate::compat::cpp_try!(CopyBig(num));
    let mut d = crate::compat::cpp_try!(CopyBig(den));
    if shift - q >= 0 {
        crate::compat::cpp_try!(ShiftLeft(&mut n, shift - q));
    } else {
        crate::compat::cpp_try!(ShiftLeft(&mut d, q - shift));
    }
    let divisor = crate::compat::cpp_try!(CopyBig(&d));
    crate::compat::cpp_try!(ShiftLeft(&mut d, p));
    let mut m = Wide { low: 0, high: 0 };
    for bit in (0..=p).rev() {
        if Compare(&n, &d) >= 0 {
            Subtract(&mut n, &d);
            m.set(bit as u32);
        }
        ShiftRightOne(&mut d);
    }
    crate::compat::cpp_try!(ShiftLeft(&mut n, 1));
    let half = Compare(&n, &divisor);
    if half > 0 || (half == 0 && (m.low & 1) != 0) {
        m.low = m.low.wrapping_add(1);
        if m.low == 0 {
            m.high = m.high.wrapping_add(1);
        }
    }
    if m.test(p as u32) {
        m.low = (m.low >> 1) | (m.high << 63);
        m.high >>= 1;
        q += 1;
    }
    let normal = m.test((p - 1) as u32);
    let biased = if normal { q + (p - 1) + emax } else { 0 };
    if biased > 2 * emax {
        return Ok(false);
    }
    let fraction = (p - 1) as u32;
    if p == 64 {
        *low = m.low;
        *high = biased as u64;
        return Ok(true);
    }
    if fraction < 64 {
        *low = (m.low & ((1u64 << fraction) - 1)) | ((biased as u64) << fraction);
        *high = 0;
    } else {
        *low = m.low;
        *high = (m.high & ((1u64 << (fraction - 64)) - 1)) | ((biased as u64) << (fraction - 64));
    }
    Ok(true)
}

fn Negate(format: &InterchangeFormat, low: &mut u64, high: &mut u64) {
    let mut exponent = format.max_exponent as u32;
    let mut exponent_bits = 1;
    while exponent != 0 {
        exponent_bits += 1;
        exponent >>= 1;
    }
    let sign = if format.precision == 64 {
        79
    } else {
        format.precision - 1 + exponent_bits
    };
    if sign < 64 {
        *low |= 1u64 << sign;
    } else {
        *high |= 1u64 << (sign - 64);
    }
}

pub fn RoundInterchangeValue(
    negative: bool,
    magnitude_low: u64,
    magnitude_high: u64,
    exponent: i64,
    format: &InterchangeFormat,
    low: &mut u64,
    high: &mut u64,
) -> Result<bool, BadAlloc> {
    *high = 0;
    *low = 0;
    let mut num = Big::new();
    crate::compat::cpp_try!(vector::push(&mut num, magnitude_low as u32));
    crate::compat::cpp_try!(vector::push(&mut num, (magnitude_low >> 32) as u32));
    crate::compat::cpp_try!(vector::push(&mut num, magnitude_high as u32));
    crate::compat::cpp_try!(vector::push(&mut num, (magnitude_high >> 32) as u32));
    Trim(&mut num);
    if !num.is_empty() {
        let top = BitLength(&num) + exponent;
        if top > (format.max_exponent + 1) as i64 {
            return Ok(false);
        }
        if top >= (1 - format.max_exponent) as i64 - format.precision as i64 {
            let mut den = Big::new();
            crate::compat::cpp_try!(vector::assign(&mut den, 1, 1));
            if !crate::compat::cpp_try!(RoundToFormat(&num, &den, exponent, format, low, high,)) {
                return Ok(false);
            }
        }
    }
    if negative {
        Negate(format, low, high);
    }
    Ok(true)
}

pub fn ScanInterchangeValue(
    text: &[u8],
    length: u32,
    format: &InterchangeFormat,
    low: &mut u64,
    high: &mut u64,
) -> Result<bool, BadAlloc> {
    *high = 0;
    *low = 0;
    let hex = length >= 2 && text[0] == b'0' && (text[1] == b'x' || text[1] == b'X');
    let p = format.precision as i64;
    let emax = format.max_exponent as i64;
    let emin = 1 - emax;
    let kept = if hex {
        (p + 3) / 4 + 2
    } else {
        (p * 30103 + (emax - 1 + p) * 69897) / 100000 + 3
    };
    let base: u32 = if hex { 16 } else { 10 };
    let step: i64 = if hex { 4 } else { 1 };
    let chunk_limit = if hex { 7 } else { 9 };
    let mut pos: u32 = if hex { 2 } else { 0 };
    let mut digits = Big::new();
    let mut exponent: i64 = 0;
    let mut significant: i64 = 0;
    let mut point = false;
    let mut sticky = false;
    let mut chunk: u32 = 0;
    let mut chunk_digits: u32 = 0;
    let mut chunk_scale: u32 = 1;
    while pos < length {
        let c = text[pos as usize];
        if c == b'.' {
            point = true;
            pos += 1;
            continue;
        }

        let value = if IsAsciiDigit(c as i8 as i32) {
            (c - b'0') as u32
        } else if hex && IsHexDigit(c as i8 as i32) {
            ((c | 0x20) - b'a' + 10) as u32
        } else {
            break;
        };
        if significant >= kept {
            sticky = sticky || value != 0;
            if !point {
                exponent += step;
            }
            pos += 1;
            continue;
        }
        if point {
            exponent -= step;
        }
        if significant == 0 && value == 0 {
            pos += 1;
            continue;
        }
        chunk = chunk * base + value;
        chunk_scale *= base;
        significant += 1;
        chunk_digits += 1;
        if chunk_digits == chunk_limit {
            crate::compat::cpp_try!(MultiplyAdd(&mut digits, chunk_scale, chunk));
            chunk_digits = 0;
            chunk = 0;
            chunk_scale = 1;
        }
        pos += 1;
    }
    if chunk_digits != 0 {
        crate::compat::cpp_try!(MultiplyAdd(&mut digits, chunk_scale, chunk));
    }
    if sticky {
        crate::compat::cpp_try!(MultiplyAdd(&mut digits, base, 1));
        exponent -= step;
        significant += 1;
    }
    if pos < length && matches!(text[pos as usize], b'e' | b'E' | b'p' | b'P') {
        pos += 1;
        let mut negative = false;
        if pos < length && matches!(text[pos as usize], b'+' | b'-') {
            negative = text[pos as usize] == b'-';
            pos += 1;
        }
        let mut written: i64 = 0;
        while pos < length && IsAsciiDigit(text[pos as usize] as i8 as i32) {
            if written < 1000000000 {
                written = written * 10 + (text[pos as usize] as i64 - b'0' as i64);
            }
            pos += 1;
        }
        exponent += if negative { -written } else { written };
    }
    if digits.is_empty() {
        return Ok(true);
    }
    if hex {
        let top = BitLength(&digits) + exponent;
        if top > emax + 1 {
            return Ok(false);
        }
        if top < emin - p {
            return Ok(true);
        }
    } else {
        let m = significant + exponent;
        if (m - 1) * 33219 >= (emax + 1) * 10000 {
            return Ok(false);
        }
        if m * 33220 < (emin - p) * 10000 {
            return Ok(true);
        }
    }
    let mut num = crate::compat::cpp_try!(CopyBig(&digits));
    let mut den = Big::new();
    crate::compat::cpp_try!(vector::assign(&mut den, 1, 1));
    let mut shift: i64 = 0;
    if hex {
        shift = exponent;
    } else if exponent >= 0 {
        crate::compat::cpp_try!(MultiplyPowerOfTen(&mut num, exponent));
    } else {
        crate::compat::cpp_try!(MultiplyPowerOfTen(&mut den, -exponent));
    }
    RoundToFormat(&num, &den, shift, format, low, high)
}

const kDoubleSign: u64 = 1 << 63;
const kDoubleInfinity: u64 = 0x7ff << 52;
const kDoubleFraction: u64 = (1 << 52) - 1;
const kExtendedBias: i32 = 16383;
const kBinary64: InterchangeFormat = InterchangeFormat {
    precision: 53,
    max_exponent: 1023,
};

// The binary64 host variant uses f64 for its long double representation.
pub fn LoadExtended80Binary64(bytes: &[u8; 16]) -> Result<f64, BadAlloc> {
    let significand = u64::from_ne_bytes(bytes[..8].try_into().unwrap());
    let sign_exponent = u16::from_ne_bytes(bytes[8..10].try_into().unwrap());
    let negative = sign_exponent & 0x8000 != 0;
    let exponent = sign_exponent & 0x7fff;
    let sign = if negative { kDoubleSign } else { 0 };
    let mut result = sign;
    if exponent == 0x7fff {
        let payload = significand & !kExtendedInteger;
        let mut fraction = payload >> 11;
        if payload != 0 && fraction == 0 {
            fraction = 1;
        }
        result |= kDoubleInfinity | fraction;
    } else if significand != 0 {
        let mut high = 0;
        let scale = i32::from(if exponent != 0 { exponent } else { 1 }) - kExtendedBias - 63;
        if !crate::compat::cpp_try!(RoundInterchangeValue(
            negative,
            significand,
            0,
            i64::from(scale),
            &kBinary64,
            &mut result,
            &mut high,
        )) {
            result = sign | kDoubleInfinity;
        }
    }
    Ok(f64::from_bits(result))
}

pub fn StoreExtended80Binary64(value: f64, bytes: &mut [u8; 16]) {
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & kDoubleFraction;
    let mut sign_exponent: u16 = if bits & kDoubleSign != 0 { 0x8000 } else { 0 };
    let mut significand = 0;
    if exponent == 0x7ff {
        sign_exponent |= 0x7fff;
        significand = kExtendedInteger | (fraction << 11);
    } else if exponent != 0 {
        sign_exponent |= (exponent + kExtendedBias - 1023) as u16;
        significand = kExtendedInteger | (fraction << 11);
    } else if fraction != 0 {
        let shift = fraction.leading_zeros();
        sign_exponent |= (kExtendedBias - 1074 + 63 - shift as i32) as u16;
        significand = fraction << shift;
    }
    bytes.fill(0);
    bytes[..8].copy_from_slice(&significand.to_ne_bytes());
    bytes[8..10].copy_from_slice(&sign_exponent.to_ne_bytes());
}

type ExtendedWide = u128;
const kExtendedInteger: u64 = 1 << 63;

fn ExtendedBits(low: u64, high: u64) -> Bits {
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(&low.to_le_bytes());
    bytes[8..].copy_from_slice(&high.to_le_bytes());
    LoadExtended80(&bytes)
}

fn ExtendedRounded(
    negative: bool,
    magnitude: ExtendedWide,
    exponent: i64,
) -> Result<Bits, BadAlloc> {
    let (mut low, mut high) = (0, 0);
    if !crate::compat::cpp_try!(RoundInterchangeValue(
        negative,
        magnitude as u64,
        (magnitude >> 64) as u64,
        exponent,
        &kExtended80,
        &mut low,
        &mut high,
    )) {
        low = kExtendedInteger;
        high = (if negative { 0x8000 } else { 0 }) | 0x7fff;
    }
    Ok(ExtendedBits(low, high))
}

fn ExtendedShiftJam(value: ExtendedWide, shift: u32) -> ExtendedWide {
    if shift == 0 {
        return value;
    }
    if shift >= 128 {
        return ExtendedWide::from(value != 0);
    }
    (value >> shift) | ExtendedWide::from(value & ((1 << shift) - 1) != 0)
}

fn ExtendedNaN(left: Bits, right: Bits) -> Result<Bits, BadAlloc> {
    let mut significand = [0; 2];
    let mut exponent = [0; 2];
    let mut is_nan = [false; 2];
    let mut bytes = [0; 16];
    for i in 0..2 {
        crate::compat::cpp_try!(StoreExtended80(
            if i == 0 { left } else { right },
            &mut bytes
        ));
        significand[i] = u64::from_le_bytes(bytes[..8].try_into().unwrap());
        exponent[i] = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
        is_nan[i] = exponent[i] & 0x7fff == 0x7fff && (significand[i] << 1) != 0;
    }
    let chosen = if !is_nan[0] {
        1
    } else if !is_nan[1] {
        0
    } else if significand[0] != significand[1] {
        usize::from(significand[1] > significand[0])
    } else {
        usize::from(exponent[1] < exponent[0])
    };
    Ok(ExtendedBits(
        significand[chosen] | (kExtendedInteger >> 1),
        u64::from(exponent[chosen]),
    ))
}

/// Decode x87 target bits into the WASI host's binary128 representation.
pub fn LoadExtended80(bytes: &[u8; 16]) -> Bits {
    let significand = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let sign_exponent = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
    Bits {
        low: significand << 49,
        high: (u64::from(sign_exponent) << 48) | ((significand & !kExtendedInteger) >> 15),
    }
}

pub fn StoreExtended80(value: Bits, bytes: &mut [u8; 16]) -> Result<(), BadAlloc> {
    let Bits { mut low, mut high } = value;
    let negative = high >> 63 != 0;
    let exponent = ((high >> 48) & 0x7fff) as u32;
    let mut magnitude = (ExtendedWide::from(high & 0xffffffffffff) << 64) | ExtendedWide::from(low);
    if exponent == 0x7fff {
        low = kExtendedInteger | (magnitude >> 49) as u64;
        if magnitude != 0 && low == kExtendedInteger {
            low |= kExtendedInteger >> 1;
        }
        high = (if negative { 0x8000 } else { 0 }) | 0x7fff;
    } else {
        if exponent != 0 {
            magnitude |= 1 << 112;
        }
        let unbiased = if exponent != 0 {
            i64::from(exponent)
        } else {
            1
        };
        if !crate::compat::cpp_try!(RoundInterchangeValue(
            negative,
            magnitude as u64,
            (magnitude >> 64) as u64,
            unbiased - 16383 - 112,
            &kExtended80,
            &mut low,
            &mut high,
        )) {
            low = kExtendedInteger;
            high = (if negative { 0x8000 } else { 0 }) | 0x7fff;
        }
    }
    bytes.fill(0);
    bytes[..8].copy_from_slice(&low.to_le_bytes());
    bytes[8..10].copy_from_slice(&(high as u16).to_le_bytes());
    Ok(())
}

pub fn RoundExtended80(value: Bits) -> Result<Bits, BadAlloc> {
    let mut bytes = [0; 16];
    crate::compat::cpp_try!(StoreExtended80(value, &mut bytes));
    Ok(LoadExtended80(&bytes))
}

pub fn IntegerExtended80(low: u64, high: u64, negative: bool) -> Result<Bits, BadAlloc> {
    ExtendedRounded(
        negative,
        (ExtendedWide::from(high) << 64) | ExtendedWide::from(low),
        0,
    )
}

pub fn CalculateExtended80(operation: u8, left: Bits, mut right: Bits) -> Result<Bits, BadAlloc> {
    if nan(left) || nan(right) {
        return ExtendedNaN(left, right);
    }
    if operation == b'-' {
        right = negate(right);
    }
    if !finite(left) || !finite(right) || (operation == b'/' && zero(right)) {
        // Rust has no binary128 scalar. This branch of the host operation can
        // only return a signed zero, infinity or NaN, without host allocation.
        let opposite_signs = negative(left) != negative(right);
        let mut result = if operation == b'*' {
            if zero(left) || zero(right) {
                quiet_nan(0)
            } else {
                infinity()
            }
        } else if operation == b'/' {
            if (zero(left) && zero(right)) || (!finite(left) && !finite(right)) {
                quiet_nan(0)
            } else if !finite(right) {
                Bits { low: 0, high: 0 }
            } else {
                infinity()
            }
        } else if !finite(left) && !finite(right) && opposite_signs {
            quiet_nan(0)
        } else if !finite(left) {
            left
        } else {
            right
        };
        if (operation == b'*' || operation == b'/') && opposite_signs {
            result = negate(result);
        }
        if nan(result) && !nan(left) && !nan(right) {
            return Ok(ExtendedBits(0xc000000000000000, 0xffff));
        }
        return RoundExtended80(result);
    }
    let mut bytes = [0; 16];
    crate::compat::cpp_try!(StoreExtended80(left, &mut bytes));
    let mut a = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let ae = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
    crate::compat::cpp_try!(StoreExtended80(right, &mut bytes));
    let mut b = u64::from_le_bytes(bytes[..8].try_into().unwrap());
    let be = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
    let mut sign_a = ae >> 15 != 0;
    let mut sign_b = be >> 15 != 0;
    let mut exp_a = i64::from(if ae & 0x7fff != 0 { ae & 0x7fff } else { 1 });
    let mut exp_b = i64::from(if be & 0x7fff != 0 { be & 0x7fff } else { 1 });
    exp_a -= 16383 + 63;
    exp_b -= 16383 + 63;
    if operation == b'*' {
        return ExtendedRounded(
            sign_a != sign_b,
            ExtendedWide::from(a) * ExtendedWide::from(b),
            exp_a + exp_b,
        );
    }
    if operation == b'/' {
        if a == 0 {
            return ExtendedRounded(sign_a != sign_b, 0, 0);
        }
        while a & kExtendedInteger == 0 {
            a <<= 1;
            exp_a -= 1;
        }
        while b & kExtendedInteger == 0 {
            b <<= 1;
            exp_b -= 1;
        }
        let numerator = ExtendedWide::from(a) << 64;
        let b = ExtendedWide::from(b);
        let remainder = (numerator % b) << 2;
        let mut quotient = ((numerator / b) << 2) | (remainder / b);
        if remainder % b != 0 {
            quotient |= 1;
        }
        return ExtendedRounded(sign_a != sign_b, quotient, exp_a - exp_b - 66);
    }
    if exp_a < exp_b {
        std::mem::swap(&mut a, &mut b);
        std::mem::swap(&mut exp_a, &mut exp_b);
        std::mem::swap(&mut sign_a, &mut sign_b);
    }
    let mut x = ExtendedWide::from(a) << 3;
    let y = ExtendedShiftJam(ExtendedWide::from(b) << 3, (exp_a - exp_b) as u32);
    if sign_a == sign_b {
        x += y;
    } else if x >= y {
        x -= y;
    } else {
        x = y - x;
        sign_a = sign_b;
    }
    if x == 0 {
        sign_a = sign_a && sign_b;
    }
    ExtendedRounded(sign_a, x, exp_a - 3)
}
