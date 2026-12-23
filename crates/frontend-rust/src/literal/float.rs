//! Decimal to IEEE 754 binary conversion, rounding to nearest with ties to
//! even.
//!
//! `f32` and `f64` use the standard library's correctly rounded `from_str`.
//! `f16` and `f128` use [`convert`], exact big-integer arithmetic whose size
//! is bounded per format:
//!
//! - A decimal exponent beyond the format's range is infinity or zero
//!   without any arithmetic.
//! - At most [`Format::max_digits`] significant digits are used. Every
//!   rounding boundary (a midpoint between adjacent values) has fewer
//!   significant digits than that, so replacing the dropped digits, which
//!   are nonzero after trailing zeros are trimmed, by one sticky `1` digit
//!   keeps the value strictly between the same two boundaries.
//!
//! The value `D * 10^E` is then the ratio `num / den * 2^E` with
//! `num = D * 5^E` or `den = 5^-E`. The result is that ratio scaled to the
//! target precision and divided, with the remainder deciding the rounding.

use std::cmp::Ordering;

use super::FloatTy;

/// The bits of validated decimal spelling `decimal` (digits, an optional
/// `.` and fraction, an optional exponent; no separators) in `ty`.
pub fn decimal_bits(decimal: &str, ty: FloatTy) -> u128 {
    // A spelling too long for `from_str` goes straight to the exact
    // conversion, which is only a fallback for shorter ones: a validated
    // spelling is in `from_str`'s grammar.
    if decimal.len() < STD_EXACT_LEN {
        let parsed = match ty {
            FloatTy::F32 => decimal.parse::<f32>().ok().map(|v| u128::from(v.to_bits())),
            FloatTy::F64 => decimal.parse::<f64>().ok().map(|v| u128::from(v.to_bits())),
            FloatTy::F16 | FloatTy::F128 => None,
        };
        if let Some(bits) = parsed {
            return bits;
        }
    }
    let format = match ty {
        FloatTy::F16 => &F16,
        FloatTy::F32 => &F32,
        FloatTy::F64 => &F64,
        FloatTy::F128 => &F128,
    };
    convert(decimal, format)
}

/// The spelling length below which the standard parser is exact. It stops
/// accumulating an explicit exponent at 0x10000 (`core::num::dec2flt`), so
/// `1{70000 zeros}e-70000` parses as infinity. With fewer than
/// `0x10000 - 1000` digits, though, an exponent that large puts the value
/// at least 10^1000 out of range in the same direction, capped or not.
const STD_EXACT_LEN: usize = 0x10000 - 1000;

/// An IEEE 754 binary interchange format.
#[derive(Debug)]
pub struct Format {
    /// Significand precision `p`, including the implicit leading bit.
    pub(super) precision: u32,
    pub(super) exponent_bits: u32,
}

pub const F16: Format = Format {
    precision: 11,
    exponent_bits: 5,
};
pub const F32: Format = Format {
    precision: 24,
    exponent_bits: 8,
};
pub const F64: Format = Format {
    precision: 53,
    exponent_bits: 11,
};
pub const F128: Format = Format {
    precision: 113,
    exponent_bits: 15,
};

// Rational bounds: LOG10_2_UP >= log10(2), LOG10_5_UP >= log10(5).
const LOG_SCALE: i64 = 100_000;
const LOG10_2_UP: i64 = 30_103;
const LOG10_5_UP: i64 = 69_898;

impl Format {
    pub(super) fn p(&self) -> i64 {
        i64::from(self.precision)
    }

    /// The largest unbiased exponent; also the bias.
    pub(super) fn emax(&self) -> i64 {
        (1 << (self.exponent_bits - 1)) - 1
    }

    pub(super) fn emin(&self) -> i64 {
        1 - self.emax()
    }

    pub(super) fn infinity(&self) -> u128 {
        ((1u128 << self.exponent_bits) - 1) << (self.precision - 1)
    }

    /// A bound on the significant digits of any midpoint between adjacent
    /// values, `(2m + 1) * 2^-t` with `m < 2^p` and `t <= p - emin`, which
    /// has at most `(p + 1) log10 2 + t log10 5` digits. Midpoints with a
    /// positive binary exponent are integers below `2^(emax + 1)` and have
    /// fewer. (Rust's `f64` parser uses the same bound, 768 digits.)
    fn max_digits(&self) -> i64 {
        ((self.p() + 1) * LOG10_2_UP + (self.p() - self.emin()) * LOG10_5_UP) / LOG_SCALE + 2
    }

    /// For a value in `[10^(x-1), 10^x)`: whether `x` makes it overflow to
    /// infinity outright, since `10^(x-1) >= 2^(emax+1)`.
    fn overflows(&self, x: i64) -> bool {
        // x - 1 >= ceil((emax + 1) log10 2); the product is positive, so the
        // ceiling is (n + d - 1) / d.
        x > ((self.emax() + 1) * LOG10_2_UP + LOG_SCALE - 1) / LOG_SCALE
    }

    /// Whether `x` makes the value round to zero outright, since
    /// `10^x <= 2^(emin - p)`, half the smallest subnormal.
    fn underflows(&self, x: i64) -> bool {
        x <= ((self.emin() - self.p()) * LOG10_2_UP).div_euclid(LOG_SCALE)
    }
}

/// The largest exponent magnitude kept while parsing; any larger exponent
/// is already outside every format's range, whatever the digit count.
const EXPONENT_CAP: i64 = 1 << 50;

/// Converts validated `decimal` to `format` exactly.
pub fn convert(decimal: &str, format: &Format) -> u128 {
    let bytes = decimal.as_bytes();
    let (mantissa, exponent) = match bytes.iter().position(|&b| b == b'e' || b == b'E') {
        Some(e) => (&bytes[..e], parse_exponent(&bytes[e + 1..])),
        None => (bytes, 0),
    };
    let point = mantissa
        .iter()
        .position(|&b| b == b'.')
        .unwrap_or(mantissa.len());
    let nonzero = |b: &u8| matches!(b, b'1'..=b'9');
    let Some(first) = mantissa.iter().position(nonzero) else {
        return 0;
    };
    let last = mantissa.iter().rposition(nonzero).expect("a nonzero digit");
    // The decimal weight of the digit at `k`: the digit is `d * 10^weight`.
    let weight = |k: usize| -> i64 {
        if k < point {
            (point - 1 - k) as i64
        } else {
            point as i64 - k as i64
        }
    };
    let significant = weight(first) - weight(last) + 1;
    // The value is in [10^(x-1), 10^x).
    let x = weight(first) + 1 + exponent;
    if format.overflows(x) {
        return format.infinity();
    }
    if format.underflows(x) {
        return 0;
    }
    let limit = format.max_digits();
    let mut digits = mantissa[first..=last]
        .iter()
        .filter(|b| b.is_ascii_digit())
        .map(|b| u64::from(b - b'0'));
    let mut num = Big::zero();
    let count = if significant > limit {
        num.push_digits(digits.by_ref().take(limit as usize));
        num.push_digits(std::iter::once(1));
        limit + 1
    } else {
        num.push_digits(digits);
        significant
    };
    round(num, x - count, format)
}

/// The exponent after `e`: an optional sign and digits, saturated at
/// [`EXPONENT_CAP`].
fn parse_exponent(bytes: &[u8]) -> i64 {
    let (negative, digits) = match bytes.first() {
        Some(b'-') => (true, &bytes[1..]),
        Some(b'+') => (false, &bytes[1..]),
        _ => (false, bytes),
    };
    let mut value: i64 = 0;
    for &b in digits {
        value = (value * 10 + i64::from(b - b'0')).min(EXPONENT_CAP);
    }
    if negative { -value } else { value }
}

/// Rounds `num * 10^e10` (nonzero) to `format`.
fn round(mut num: Big, e10: i64, format: &Format) -> u128 {
    let mut den = Big::small(1);
    if e10 >= 0 {
        num.mul_pow5(e10 as u64);
    } else {
        den.mul_pow5(e10.unsigned_abs());
    }
    round_ratio(num, den, e10, format)
}

/// Rounds the magnitude `num / den * 2^e2` (`num` nonzero) to `format`'s
/// bits, to nearest with ties to even: an exact operation's result
/// ([`super::softfloat`]).
pub(super) fn round_ratio(mut num: Big, mut den: Big, e2: i64, format: &Format) -> u128 {
    // Find floor(log2(num / den)).
    let k = num.bit_len() as i64 - den.bit_len() as i64;
    let log2 = if ge_scaled(&num, &den, k) { k } else { k - 1 } + e2;
    let p = format.p();
    // The result is q * 2^unit with q < 2^p; subnormals share the minimum
    // unit.
    let mut unit = (log2 - (p - 1)).max(format.emin() - (p - 1));
    // A value past twice the largest finite one is infinite outright.
    if log2 > format.emax() + 1 {
        return format.infinity();
    }
    let scale = e2 - unit;
    if scale >= 0 {
        num.shl(scale as u64);
    } else {
        den.shl(scale.unsigned_abs());
    }
    let (mut q, remainder) = divide(num, &den, format.precision);
    let round_up = match remainder {
        Ordering::Greater => true,
        Ordering::Equal => q & 1 == 1,
        Ordering::Less => false,
    };
    if round_up {
        q += 1;
        if q == 1 << format.precision {
            q >>= 1;
            unit += 1;
        }
    }
    let hidden = 1u128 << (format.precision - 1);
    if q < hidden {
        // Subnormal: the biased exponent is zero.
        return q;
    }
    let biased = unit + (p - 1) + format.emax();
    if biased >= (1 << format.exponent_bits) - 1 {
        return format.infinity();
    }
    ((biased as u128) << (format.precision - 1)) | (q - hidden)
}

/// Whether `num >= den * 2^k`.
fn ge_scaled(num: &Big, den: &Big, k: i64) -> bool {
    if k >= 0 {
        let mut scaled = den.clone();
        scaled.shl(k as u64);
        num.cmp(&scaled) != Ordering::Less
    } else {
        let mut scaled = num.clone();
        scaled.shl(k.unsigned_abs());
        scaled.cmp(den) != Ordering::Less
    }
}

/// `num / den` for a quotient below `2^bits` (at most 128), and how twice
/// the remainder compares with `den`.
fn divide(mut num: Big, den: &Big, bits: u32) -> (u128, Ordering) {
    let mut q = 0u128;
    let mut shifted = den.clone();
    shifted.shl(u64::from(bits - 1));
    for bit in (0..bits).rev() {
        if num.cmp(&shifted) != Ordering::Less {
            num.sub_assign(&shifted);
            q |= 1 << bit;
        }
        shifted.shr1();
    }
    debug_assert!(
        num.cmp(den) == Ordering::Less,
        "quotient fits in {bits} bits"
    );
    num.shl(1);
    (q, num.cmp(den))
}

/// A nonnegative big integer: little-endian 64-bit limbs without high zero
/// limbs.
#[derive(Clone, Debug)]
pub(super) struct Big(Vec<u64>);

impl Big {
    pub(super) fn zero() -> Big {
        Big(Vec::new())
    }

    /// `value` as a big integer.
    pub(super) fn wide(value: u128) -> Big {
        let mut big = Big(vec![value as u64, (value >> 64) as u64]);
        while big.0.last() == Some(&0) {
            big.0.pop();
        }
        big
    }

    /// The product of `a` and `b`.
    pub(super) fn product(a: u128, b: u128) -> Big {
        let (a, b) = ([a as u64, (a >> 64) as u64], [b as u64, (b >> 64) as u64]);
        let mut limbs = vec![0u64; 4];
        for (i, &x) in a.iter().enumerate() {
            let mut carry = 0u128;
            for (j, &y) in b.iter().enumerate() {
                let t = u128::from(x) * u128::from(y) + u128::from(limbs[i + j]) + carry;
                limbs[i + j] = t as u64;
                carry = t >> 64;
            }
            limbs[i + 2] = carry as u64;
        }
        let mut big = Big(limbs);
        while big.0.last() == Some(&0) {
            big.0.pop();
        }
        big
    }

    pub(super) fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// `self += other`.
    pub(super) fn add_assign(&mut self, other: &Big) {
        if self.0.len() < other.0.len() {
            self.0.resize(other.0.len(), 0);
        }
        let mut carry = false;
        for (i, limb) in self.0.iter_mut().enumerate() {
            let addend = other.0.get(i).copied().unwrap_or(0);
            if i >= other.0.len() && !carry {
                break;
            }
            let (value, c1) = limb.overflowing_add(addend);
            let (value, c2) = value.overflowing_add(u64::from(carry));
            *limb = value;
            carry = c1 || c2;
        }
        if carry {
            self.0.push(1);
        }
    }

    fn small(value: u64) -> Big {
        let mut big = Big::zero();
        big.mul_add(1, value);
        big
    }

    /// `self = self * m + a`.
    fn mul_add(&mut self, m: u64, a: u64) {
        let mut carry = u128::from(a);
        for limb in &mut self.0 {
            let product = u128::from(*limb) * u128::from(m) + carry;
            *limb = product as u64;
            carry = product >> 64;
        }
        if carry != 0 {
            self.0.push(carry as u64);
        }
    }

    /// Appends decimal digits, 19 at a time.
    fn push_digits(&mut self, digits: impl Iterator<Item = u64>) {
        let (mut chunk, mut scale) = (0u64, 1u64);
        for digit in digits {
            chunk = chunk * 10 + digit;
            scale *= 10;
            if scale == 10_000_000_000_000_000_000 {
                self.mul_add(scale, chunk);
                (chunk, scale) = (0, 1);
            }
        }
        if scale > 1 {
            self.mul_add(scale, chunk);
        }
    }

    /// `self *= 5^k`, 27 factors at a time (5^27 < 2^64).
    fn mul_pow5(&mut self, mut k: u64) {
        const POW5_27: u64 = 7_450_580_596_923_828_125;
        while k >= 27 {
            self.mul_add(POW5_27, 0);
            k -= 27;
        }
        if k > 0 {
            self.mul_add(5u64.pow(k as u32), 0);
        }
    }

    fn bit_len(&self) -> u64 {
        match self.0.last() {
            Some(top) => 64 * self.0.len() as u64 - u64::from(top.leading_zeros()),
            None => 0,
        }
    }

    pub(super) fn shl(&mut self, bits: u64) {
        if self.0.is_empty() {
            return;
        }
        let (limbs, bits) = ((bits / 64) as usize, (bits % 64) as u32);
        if bits > 0 {
            let mut carry = 0;
            for limb in &mut self.0 {
                let next = *limb >> (64 - bits);
                *limb = *limb << bits | carry;
                carry = next;
            }
            if carry != 0 {
                self.0.push(carry);
            }
        }
        self.0.splice(0..0, std::iter::repeat_n(0, limbs));
    }

    fn shr1(&mut self) {
        let mut carry = 0;
        for limb in self.0.iter_mut().rev() {
            let next = *limb << 63;
            *limb = *limb >> 1 | carry;
            carry = next;
        }
        if self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    pub(super) fn cmp(&self, other: &Big) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }

    /// `self -= other`, for `self >= other`.
    pub(super) fn sub_assign(&mut self, other: &Big) {
        let mut borrow = false;
        for (i, limb) in self.0.iter_mut().enumerate() {
            let subtrahend = other.0.get(i).copied().unwrap_or(0);
            if i >= other.0.len() && !borrow {
                break;
            }
            let (value, b1) = limb.overflowing_sub(subtrahend);
            let (value, b2) = value.overflowing_sub(u64::from(borrow));
            *limb = value;
            borrow = b1 || b2;
        }
        debug_assert!(!borrow, "subtrahend exceeds minuend");
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits16(decimal: &str) -> u128 {
        convert(decimal, &F16)
    }

    #[test]
    fn half_precision() {
        assert_eq!(bits16("1"), 0x3c00);
        assert_eq!(bits16("65504"), 0x7bff);
        // 65520 is the midpoint between 65504 and 2^16: ties to even
        // rounds to infinity.
        assert_eq!(bits16("65519.99"), 0x7bff);
        assert_eq!(bits16("65520"), 0x7c00);
        assert_eq!(bits16("1.00146484375"), 0x3c02);
        assert_eq!(bits16("0.1"), 0x2e66);
        assert_eq!(bits16("6.103515625e-5"), 0x0400); // smallest normal
        assert_eq!(bits16("5.960464477539063e-8"), 0x0001); // smallest subnormal
        assert_eq!(bits16("2.98023223876953125e-8"), 0x0000); // half of it: even
        assert_eq!(bits16("2.98023223876953126e-8"), 0x0001);
        assert_eq!(bits16("1e-9"), 0);
        assert_eq!(bits16("1e9"), 0x7c00);
        assert_eq!(bits16("0.0"), 0);
        assert_eq!(bits16("0e999999999999999999999"), 0);
        assert_eq!(bits16("1e999999999999999999999"), 0x7c00);
        assert_eq!(bits16("1e-999999999999999999999"), 0);
    }

    #[test]
    fn quad_precision() {
        let quad = |s| convert(s, &F128);
        assert_eq!(quad("1"), 0x3fff_0000_0000_0000_0000_0000_0000_0000);
        assert_eq!(
            quad("3.14159265358979323846264338327950288419716939937510582097494"),
            0x4000_921f_b544_42d1_8469_898c_c517_01b8
        );
        // Largest finite, smallest normal and smallest subnormal.
        assert_eq!(
            quad("1.18973149535723176508575932662800702e4932"),
            0x7ffe_ffff_ffff_ffff_ffff_ffff_ffff_ffff
        );
        assert_eq!(quad("1.2e4932"), 0x7fff_0000_0000_0000_0000_0000_0000_0000);
        assert_eq!(
            quad("3.36210314311209350626267781732175260e-4932"),
            0x0001_0000_0000_0000_0000_0000_0000_0000
        );
        assert_eq!(quad("6.475175119438025110924438958227646552e-4966"), 1);
        assert_eq!(quad("3e-4966"), 0);
        assert_eq!(quad("4e-4966"), 1);
    }

    #[test]
    fn truncates_long_spellings_with_a_sticky_digit() {
        // Exactly the f16 midpoint between 1 and 1 + 2^-10, then the same
        // with a nonzero digit far past the digit limit.
        let midpoint = "1.00048828125";
        assert_eq!(bits16(midpoint), 0x3c00);
        let above = format!("{midpoint}{}1", "0".repeat(100));
        assert_eq!(bits16(&above), 0x3c01);
        let below = format!("1.00048828124{}", "9".repeat(100));
        assert_eq!(bits16(&below), 0x3c00);
        // Leading and trailing zeros do not count toward the limit.
        let padded = format!("{}1.5{}", "0".repeat(200), "0".repeat(200));
        assert_eq!(bits16(&padded), 0x3e00);
    }

    /// The exact conversion agrees with the standard library's on `f32` and
    /// `f64`, including midpoints, subnormals and the range limits.
    #[test]
    fn matches_from_str_for_single_and_double() {
        let mut cases: Vec<String> = [
            "1",
            "0.1",
            "16777217",
            "16777219",
            "1.000000059604644775390625",
            "1.0000000596046447753906250000000000000000001",
            "1.401298464324817e-45",
            "7.006492321624085e-46",
            "7.006492321624086e-46",
            "3.4028234663852886e38",
            "3.4028235677973366e38",
            "3.4028235677973367e38",
            "5e-324",
            "2.4703282292062327e-324",
            "2.4703282292062328e-324",
            "1.7976931348623157e308",
            "1.7976931348623158e308",
            "1.7976931348623159e308",
            "9007199254740993",
            "12345678901234567890123456789012345678901234567890",
            "2.2250738585072011e-308",
            "2.2250738585072012e-308",
            "123456789e-20",
            "1e23",
            "8.589973e9",
            "4.9406564584124654e-324",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        // A deterministic pseudo-random sweep of digit counts and exponents.
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..4000 {
            let len = 1 + (next() % 40) as usize;
            let mut digits: String = (0..len)
                .map(|_| char::from(b'0' + (next() % 10) as u8))
                .collect();
            if next() % 3 == 0 {
                let point = (next() as usize) % (len + 1);
                digits.insert(point, '.');
                if digits.starts_with('.') {
                    digits.insert(0, '0');
                }
            }
            let exponent = (next() % 700) as i64 - 350;
            cases.push(format!("{digits}e{exponent}"));
        }
        for case in &cases {
            let single = case.parse::<f32>().unwrap().to_bits();
            assert_eq!(convert(case, &F32), u128::from(single), "f32 {case}");
            let double = case.parse::<f64>().unwrap().to_bits();
            assert_eq!(convert(case, &F64), u128::from(double), "f64 {case}");
        }
    }

    /// Long spellings whose exponent offsets their digit count, where the
    /// standard parser's exponent cap would lose the value.
    #[test]
    fn long_spellings_with_offsetting_exponents() {
        let one = format!("1{}e-70000", "0".repeat(70_000));
        let small = format!("0.{}1e70000", "0".repeat(69_999));
        let nines = format!("{}e-299990", "9".repeat(300_000));
        for (ty, one_bits, ten_bits) in [
            (FloatTy::F32, 0x3f80_0000, 0x5015_02f9),
            (FloatTy::F64, 0x3ff0_0000_0000_0000, 0x4202_a05f_2000_0000),
        ] {
            assert_eq!(decimal_bits(&one, ty), one_bits, "{ty:?}");
            assert_eq!(decimal_bits(&small, ty), one_bits, "{ty:?}");
            assert_eq!(decimal_bits(&nines, ty), ten_bits, "{ty:?}");
        }
        // Short spellings still overflow or underflow.
        assert_eq!(decimal_bits("1e70000", FloatTy::F64), 0x7ff0_0000_0000_0000);
        assert_eq!(decimal_bits("1e-70000", FloatTy::F32), 0);
    }

    #[test]
    fn digit_bounds() {
        assert_eq!(F64.max_digits(), 769);
        assert!(F16.max_digits() >= 22);
        assert!(F128.max_digits() >= 11_564);
    }
}
