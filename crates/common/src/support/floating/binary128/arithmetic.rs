//! Translation of dev/src/sema/floating/binary128.cpp.

use super::binary128_h::{Bits, Operation};
use super::binary128_internal_h::{Decoded, Wide, product, quotient};
use super::interchange_float_h::{RoundInterchangeValue, kBinary128};
use crate::compat::BadAlloc;

const kSign: u64 = 1 << 63;
const kExponent: u64 = 0x7fff << 48;
const kFraction: u64 = (1 << 48) - 1;

fn sum(mut left: Decoded, mut right: Decoded) -> Decoded {
    if left.exponent < right.exponent {
        std::mem::swap(&mut left, &mut right);
    }
    left.magnitude <<= 3;
    right.magnitude = shift_jam(
        right.magnitude << 3,
        (left.exponent - right.exponent) as u32,
    );
    left.exponent -= 3;
    if left.negative == right.negative {
        left.magnitude += right.magnitude;
    } else if left.magnitude >= right.magnitude {
        left.magnitude -= right.magnitude;
    } else {
        left.magnitude = right.magnitude - left.magnitude;
        left.negative = right.negative;
    }
    if left.magnitude == 0 {
        left.negative = left.negative && right.negative;
    }
    left
}

pub fn zero(value: Bits) -> bool {
    value.low == 0 && (value.high & !kSign) == 0
}
pub fn finite(value: Bits) -> bool {
    (value.high & kExponent) != kExponent
}
pub fn nan(value: Bits) -> bool {
    !finite(value) && ((value.high & kFraction) != 0 || value.low != 0)
}
pub fn normal(value: Bits) -> bool {
    finite(value) && (value.high & kExponent) != 0
}
pub fn negative(value: Bits) -> bool {
    (value.high & kSign) != 0
}
pub fn negate(mut value: Bits) -> Bits {
    value.high ^= kSign;
    value
}
pub fn infinity() -> Bits {
    Bits {
        low: 0,
        high: 0x7fff << 48,
    }
}
pub fn quiet_nan(payload: u64) -> Bits {
    Bits {
        low: payload,
        high: (0x7fff << 48) | (1 << 47),
    }
}
pub fn signaling_nan(payload: u64) -> Bits {
    Bits {
        low: payload,
        high: (0x7fff << 48) | if payload == 0 { 1 << 46 } else { 0 },
    }
}

pub(super) fn length(value: Wide) -> u32 {
    let high = (value >> 64) as u64;
    if high != 0 {
        128 - high.leading_zeros()
    } else if value != 0 {
        64 - (value as u64).leading_zeros()
    } else {
        0
    }
}

pub(super) fn decode(value: Bits) -> Decoded {
    let exponent = ((value.high >> 48) & 0x7fff) as u32;
    let mut magnitude = (Wide::from(value.high & kFraction) << 64) | Wide::from(value.low);
    if exponent != 0 {
        magnitude |= 1 << 112;
    }
    Decoded {
        negative: negative(value),
        magnitude,
        exponent: (if exponent == 0 {
            1
        } else {
            i64::from(exponent)
        }) - 16383
            - 112,
    }
}

#[inline(never)]
pub(super) fn rounded(value: &Decoded, result: &mut Bits) -> Result<bool, BadAlloc> {
    RoundInterchangeValue(
        value.negative,
        value.magnitude as u64,
        (value.magnitude >> 64) as u64,
        value.exponent,
        &kBinary128,
        &mut result.low,
        &mut result.high,
    )
}

pub(super) fn shift_jam(value: Wide, count: u32) -> Wide {
    if count == 0 {
        return value;
    }
    if count >= 128 {
        return Wide::from(value != 0);
    }
    (value >> count) | Wide::from((value & ((1 << count) - 1)) != 0)
}

pub(super) fn rounded_shift(value: Wide, count: u32) -> Wide {
    if count == 0 {
        return value;
    }
    if count > 128 {
        return 0;
    }
    let kept = if count == 128 { 0 } else { value >> count };
    let remainder = if count == 128 {
        value
    } else {
        value & ((1 << count) - 1)
    };
    let half = 1 << (count - 1);
    kept + Wide::from(remainder > half || (remainder == half && (kept & 1) != 0))
}

#[inline(never)]
pub fn compare(left: Bits, right: Bits) -> i32 {
    if nan(left) || nan(right) {
        return 2;
    }
    if zero(left) && zero(right) {
        return 0;
    }
    if negative(left) != negative(right) {
        return if negative(left) { -1 } else { 1 };
    }
    let magnitude = if left.high != right.high {
        if left.high < right.high { -1 } else { 1 }
    } else if left.low == right.low {
        0
    } else if left.low < right.low {
        -1
    } else {
        1
    };
    if negative(left) {
        -magnitude
    } else {
        magnitude
    }
}

#[inline(never)]
pub fn calculate(
    operation: Operation,
    left: Bits,
    mut right: Bits,
    result: &mut Bits,
) -> Result<bool, BadAlloc> {
    if !finite(left) || !finite(right) {
        return Ok(false);
    }
    if operation == Operation::Subtract {
        right = negate(right);
    }
    let a = decode(left);
    let b = decode(right);
    if operation == Operation::Add || operation == Operation::Subtract {
        return rounded(&sum(a, b), result);
    }
    if operation == Operation::Multiply {
        return rounded(&product(&a, &b), result);
    }
    if zero(right) {
        return Ok(false);
    }
    if zero(left) {
        return rounded(
            &Decoded {
                negative: a.negative != b.negative,
                magnitude: 0,
                exponent: 0,
            },
            result,
        );
    }
    rounded(&quotient(a, b), result)
}

pub fn from_integer(sign: bool, magnitude: Bits, result: &mut Bits) -> Result<bool, BadAlloc> {
    rounded(
        &Decoded {
            negative: sign,
            magnitude: (Wide::from(magnitude.high) << 64) | Wide::from(magnitude.low),
            exponent: 0,
        },
        result,
    )
}

pub fn to_integer(value: Bits, width: u32, is_signed: bool, result: &mut Bits) -> bool {
    if !finite(value) || width == 0 || width > 128 {
        return false;
    }
    let decoded = decode(value);
    let mut magnitude = decoded.magnitude;
    if decoded.exponent < 0 {
        magnitude = if decoded.exponent <= -128 {
            0
        } else {
            magnitude >> -decoded.exponent
        };
    } else {
        if decoded.exponent + i64::from(length(magnitude)) > 128 {
            return false;
        }
        magnitude <<= decoded.exponent;
    }
    let maximum = if is_signed {
        (Wide::from(1u8) << (width - 1)) - Wide::from(!decoded.negative)
    } else if width == 128 {
        Wide::MAX
    } else {
        (1 << width) - 1
    };
    if magnitude > maximum || (!is_signed && decoded.negative && magnitude != 0) {
        return false;
    }
    if decoded.negative {
        magnitude = (!magnitude).wrapping_add(1);
    }
    *result = Bits {
        low: magnitude as u64,
        high: (magnitude >> 64) as u64,
    };
    true
}
