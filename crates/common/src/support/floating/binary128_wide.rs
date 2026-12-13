//! Translation of dev/src/sema/floating/binary128_wide.cpp.

use super::binary128_h::{Bits, finite};
use super::binary128_internal_h::{Decoded, Wide, decode, length, shift_jam};
use super::interchange_float_h::{InterchangeFormat, RoundInterchangeValue};
use crate::compat::BadAlloc;

#[derive(Clone, Copy)]
struct DoubleWide {
    low: Wide,
    high: Wide,
}

fn wide_length(value: DoubleWide) -> u32 {
    if value.high != 0 {
        128 + length(value.high)
    } else {
        length(value.low)
    }
}

fn shift_left(value: DoubleWide, count: u32) -> DoubleWide {
    if count == 0 {
        return value;
    }
    if count >= 128 {
        return DoubleWide {
            low: 0,
            high: value.low << (count - 128),
        };
    }
    DoubleWide {
        low: value.low << count,
        high: (value.high << count) | (value.low >> (128 - count)),
    }
}

fn shift_right_jam(value: DoubleWide, count: u32) -> DoubleWide {
    if count == 0 {
        return value;
    }
    if count >= 128 {
        return DoubleWide {
            low: shift_jam(value.high, count - 128) | Wide::from(value.low != 0),
            high: 0,
        };
    }
    let discarded = value.low << (128 - count);
    DoubleWide {
        low: (value.low >> count) | (value.high << (128 - count)) | Wide::from(discarded != 0),
        high: value.high >> count,
    }
}

fn less(left: DoubleWide, right: DoubleWide) -> bool {
    if left.high != right.high {
        left.high < right.high
    } else {
        left.low < right.low
    }
}

fn add(left: DoubleWide, right: DoubleWide) -> DoubleWide {
    let low = left.low.wrapping_add(right.low);
    DoubleWide {
        low,
        high: left
            .high
            .wrapping_add(right.high)
            .wrapping_add(Wide::from(low < left.low)),
    }
}

fn subtract(left: DoubleWide, right: DoubleWide) -> DoubleWide {
    DoubleWide {
        low: left.low.wrapping_sub(right.low),
        high: left
            .high
            .wrapping_sub(right.high)
            .wrapping_sub(Wide::from(left.low < right.low)),
    }
}

fn shortened(negative: bool, value: DoubleWide, exponent: i64) -> Decoded {
    let bits = wide_length(value);
    let shift = bits.saturating_sub(126);
    Decoded {
        negative,
        magnitude: shift_right_jam(value, shift).low,
        exponent: exponent + i64::from(shift),
    }
}

fn normalize(value: &mut Decoded) {
    let shift = 113 - length(value.magnitude);
    value.magnitude <<= shift;
    value.exponent -= i64::from(shift);
}

fn multiply(left: Wide, right: Wide) -> DoubleWide {
    let a = [left as u64, (left >> 64) as u64];
    let b = [right as u64, (right >> 64) as u64];
    let mut words = [0u64; 4];
    for i in 0..2 {
        let mut carry = 0;
        for j in 0..2 {
            let next = Wide::from(a[i]) * Wide::from(b[j]) + Wide::from(words[i + j]) + carry;
            words[i + j] = next as u64;
            carry = next >> 64;
        }
        words[i + 2] = carry as u64;
    }
    DoubleWide {
        low: (Wide::from(words[1]) << 64) | Wide::from(words[0]),
        high: (Wide::from(words[3]) << 64) | Wide::from(words[2]),
    }
}

fn fused(left: &Decoded, right: &Decoded, addend: &Decoded) -> Decoded {
    let negative = left.negative != right.negative;
    if left.magnitude == 0 || right.magnitude == 0 {
        if addend.magnitude != 0 {
            return *addend;
        }
        return Decoded {
            negative: negative && addend.negative,
            magnitude: 0,
            exponent: 0,
        };
    }
    let mut product = multiply(left.magnitude, right.magnitude);
    let product_exponent = left.exponent + right.exponent;
    if addend.magnitude == 0 {
        return shortened(negative, product, product_exponent);
    }

    // Align the full product and addend with one carry bit. When alignment
    // discards bits, the sticky bit still participates in final rounding.
    let product_shift = 255 - wide_length(product);
    let addend_shift = 255 - length(addend.magnitude);
    let product_scale = product_exponent - i64::from(product_shift);
    let addend_scale = addend.exponent - i64::from(addend_shift);
    let scale = if product_scale > addend_scale {
        product_scale
    } else {
        addend_scale
    };
    product = shift_right_jam(
        shift_left(product, product_shift),
        (scale - product_scale) as u32,
    );
    let tail = shift_right_jam(
        shift_left(
            DoubleWide {
                low: addend.magnitude,
                high: 0,
            },
            addend_shift,
        ),
        (scale - addend_scale) as u32,
    );
    if negative == addend.negative {
        return shortened(negative, add(product, tail), scale);
    }
    if less(product, tail) {
        return shortened(addend.negative, subtract(tail, product), scale);
    }
    let mut result = shortened(negative, subtract(product, tail), scale);
    result.negative = result.magnitude != 0 && result.negative;
    result
}

fn inexact_subnormal(value: &Decoded, format: &InterchangeFormat) -> bool {
    let minimum_exponent = i64::from(1 - format.max_exponent);
    if value.magnitude == 0
        || value.exponent + i64::from(length(value.magnitude)) > minimum_exponent
    {
        return false;
    }
    let shift = minimum_exponent - i64::from(format.precision - 1) - value.exponent;
    shift >= 128 || (shift > 0 && (value.magnitude << (128 - shift)) != 0)
}

pub(super) fn product(left: &Decoded, right: &Decoded) -> Decoded {
    shortened(
        left.negative != right.negative,
        multiply(left.magnitude, right.magnitude),
        left.exponent + right.exponent,
    )
}

#[inline(never)]
pub fn fused_multiply_add(
    left: Bits,
    right: Bits,
    addend: Bits,
    format: &InterchangeFormat,
    result: &mut Bits,
) -> Result<bool, BadAlloc> {
    if !finite(left) || !finite(right) || !finite(addend) {
        return Ok(false);
    }
    let value = fused(&decode(left), &decode(right), &decode(addend));
    if inexact_subnormal(&value, format) {
        return Ok(false);
    }
    RoundInterchangeValue(
        value.negative,
        value.magnitude as u64,
        (value.magnitude >> 64) as u64,
        value.exponent,
        format,
        &mut result.low,
        &mut result.high,
    )
}

#[inline(never)]
pub(super) fn quotient(mut left: Decoded, mut right: Decoded) -> Decoded {
    normalize(&mut left);
    normalize(&mut right);
    let mut remainder = left.magnitude;
    let mut value = Wide::from(remainder >= right.magnitude);
    if value != 0 {
        remainder -= right.magnitude;
    }
    for _ in 0..116 {
        value <<= 1;
        remainder <<= 1;
        if remainder >= right.magnitude {
            remainder -= right.magnitude;
            value |= 1;
        }
    }
    if remainder != 0 {
        value |= 1;
    }
    Decoded {
        negative: left.negative != right.negative,
        magnitude: value,
        exponent: left.exponent - right.exponent - 116,
    }
}
