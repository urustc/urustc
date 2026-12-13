//! Translation of dev/src/sema/floating/binary128_host.cpp.

use super::binary128_h::{Bits, finite, nan, negative};
use super::binary128_internal_h::{Decoded, Wide, decode, length, rounded, rounded_shift};
use crate::compat::{BadAlloc, long_double::LongDouble};
use std::cmp::Ordering;

fn host_payload(value: LongDouble) -> Wide {
    let precision = LongDouble::PRECISION;
    let (low, high) = value.raw_words();
    if precision == 113 {
        return (Wide::from(high & 0xffffffffffff) << 64) | Wide::from(low);
    }
    if precision == 64 {
        return Wide::from(low & 0x7fffffffffffffff) << 49;
    }
    if precision == 53 {
        return Wide::from(low & 0xfffffffffffff) << 60;
    }
    Wide::from(1u8) << 111
}

fn host_nan(value: Bits, precision: u32) -> LongDouble {
    let host = LongDouble::PRECISION;
    let mut payload = ((Wide::from(value.high & 0xffffffffffff) << 64) | Wide::from(value.low))
        >> (113 - precision);
    payload |= Wide::from(1u8) << (precision - 2);
    payload <<= host - precision;
    let mut low = payload as u64;
    let mut high = 0;
    if host == 113 {
        high = (payload >> 64) as u64 | (0x7fff << 48) | (u64::from(negative(value)) << 63);
    } else if host == 64 {
        low |= 1 << 63;
        high = if negative(value) { 0xffff } else { 0x7fff };
    } else {
        low |= (0x7ff << 52) | (u64::from(negative(value)) << 63);
    }
    LongDouble::from_raw_words(low, high)
}

#[inline(never)]
pub fn from_host(value: LongDouble, result: &mut Bits) -> Result<bool, BadAlloc> {
    let sign = value.is_sign_negative();
    if value.compare(value).is_none() || value.is_infinite() {
        let payload = if value.compare(value).is_none() {
            host_payload(value) | (1 << 111)
        } else {
            0
        };
        *result = Bits {
            low: payload as u64,
            high: (payload >> 64) as u64 | (u64::from(sign) << 63) | (0x7fff << 48),
        };
        return Ok(true);
    }
    if value.compare(LongDouble::ZERO) == Some(Ordering::Equal) {
        *result = Bits {
            low: 0,
            high: u64::from(sign) << 63,
        };
        return Ok(true);
    }
    let mut exponent = 0;
    let fraction = value.abs().frexp(&mut exponent);
    let upper = fraction.ldexp(64);
    let high = upper.to_unsigned();
    let low = upper
        .sub_extended(LongDouble::from_unsigned(high))
        .ldexp(64)
        .to_unsigned();
    rounded(
        &Decoded {
            negative: sign,
            magnitude: (Wide::from(high) << 64) | Wide::from(low),
            exponent: i64::from(exponent) - 128,
        },
        result,
    )
}

#[inline(never)]
pub fn to_host(
    value: Bits,
    precision: u32,
    maximum_exponent: i32,
    result: &mut LongDouble,
) -> bool {
    if !(2..=LongDouble::PRECISION).contains(&precision) {
        return false;
    }
    if !finite(value) {
        *result = if nan(value) {
            host_nan(value, precision)
        } else {
            LongDouble::infinity(negative(value))
        };
        return true;
    }
    let mut decoded = decode(value);
    if decoded.magnitude == 0 {
        *result = if decoded.negative {
            LongDouble::ZERO.negated()
        } else {
            LongDouble::ZERO
        };
        return true;
    }
    let top = decoded.exponent + i64::from(length(decoded.magnitude)) - 1;
    let minimum = 1 - i64::from(maximum_exponent);
    let normal = if top > minimum { top } else { minimum };
    let quantum = normal - i64::from(precision - 1);
    if quantum > decoded.exponent {
        decoded.magnitude = rounded_shift(decoded.magnitude, (quantum - decoded.exponent) as u32);
    } else {
        decoded.magnitude <<= decoded.exponent - quantum;
    }
    if decoded.magnitude != 0
        && quantum + i64::from(length(decoded.magnitude)) - 1 > i64::from(maximum_exponent)
    {
        return false;
    }
    let magnitude = LongDouble::from_unsigned((decoded.magnitude >> 64) as u64)
        .ldexp(64)
        .add_extended(LongDouble::from_unsigned(decoded.magnitude as u64));
    *result = magnitude.ldexp(quantum as i32);
    if decoded.negative {
        *result = result.negated();
    }
    true
}
