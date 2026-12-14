//! C long double on a binary64 host. F80 storage stays in the target format.

use super::{BadAlloc, host_float};
use crate::extended_float_h::{LoadExtended80Binary64, StoreExtended80Binary64};
use std::cmp::Ordering;
use std::ffi::{CStr, c_int};

#[derive(Clone, Copy, Debug)]
pub struct LongDouble(f64);

impl LongDouble {
    pub const PRECISION: u32 = 53;
    pub const ZERO: Self = Self(0.0);
    pub const MIN_POSITIVE: Self = Self(f64::MIN_POSITIVE);
    pub const TWO_TO_64: Self = Self(18446744073709551616.0);

    pub fn raw_words(self) -> (u64, u64) {
        (self.0.to_bits(), 0)
    }
    pub fn from_raw_words(low: u64, _: u64) -> Self {
        Self(f64::from_bits(low))
    }
    pub fn infinity(negative: bool) -> Self {
        Self(if negative {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        })
    }
    pub fn frexp(self, exponent: &mut i32) -> Self {
        Self(host_float::split_double(self.0, exponent))
    }
    pub fn sin(self) -> Self {
        Self(self.0.sin())
    }
    pub fn floor(self) -> Self {
        Self(self.0.floor())
    }
    pub fn trunc(self) -> Self {
        Self(self.0.trunc())
    }
    pub fn nearby_int(self) -> Self {
        Self(self.0.round_ties_even())
    }
    pub fn copy_sign(self, sign: Self) -> Self {
        Self(self.0.copysign(sign.0))
    }
    pub fn minimum(self, rhs: Self) -> Self {
        Self(self.0.min(rhs.0))
    }
    pub fn maximum(self, rhs: Self) -> Self {
        Self(self.0.max(rhs.0))
    }

    pub fn from_words(low: u64, high: u16) -> Self {
        // Infallible callers supply only representable constants, zeros or non-finite values.
        Self::load_extended80(low, high).expect("binary64 constant")
    }

    pub fn words(self) -> (u64, u16) {
        self.store_extended80()
            .expect("binary64 fits in extended80")
    }

    pub fn load_extended80(low: u64, high: u16) -> Result<Self, BadAlloc> {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&low.to_ne_bytes());
        bytes[8..10].copy_from_slice(&high.to_ne_bytes());
        Ok(Self(crate::compat::cpp_try!(LoadExtended80Binary64(
            &bytes
        ))))
    }

    pub fn store_extended80(self) -> Result<(u64, u16), BadAlloc> {
        let mut bytes = [0; 16];
        StoreExtended80Binary64(self.0, &mut bytes);
        Ok((
            u64::from_ne_bytes(bytes[..8].try_into().unwrap()),
            u16::from_ne_bytes(bytes[8..10].try_into().unwrap()),
        ))
    }

    pub fn from_float(value: f32) -> Self {
        Self(value as f64)
    }

    pub fn from_double(value: f64) -> Self {
        Self(value)
    }

    pub fn from_unsigned(value: u64) -> Self {
        Self(value as f64)
    }

    pub fn from_signed(value: i64) -> Self {
        Self(value as f64)
    }

    pub fn from_signed128(value: i128) -> Self {
        Self(value as f64)
    }

    pub fn to_float(self) -> f32 {
        self.0 as f32
    }

    pub fn to_double(self) -> f64 {
        self.0
    }

    pub fn to_signed(self) -> i64 {
        self.0 as i64
    }

    pub fn to_unsigned(self) -> u64 {
        self.0 as u64
    }

    pub fn compare(self, other: Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }

    pub fn is_infinite(self) -> bool {
        self.0.is_infinite()
    }

    pub fn is_sign_negative(self) -> bool {
        self.0.is_sign_negative()
    }

    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }

    pub fn negated(self) -> Self {
        Self(-self.0)
    }

    pub fn mul_extended(self, other: Self) -> Self {
        Self(self.0 * other.0)
    }

    pub fn add_extended(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }

    pub fn sub_extended(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }

    pub fn div_extended(self, other: Self) -> Self {
        Self(self.0 / other.0)
    }

    pub fn ldexp(self, exponent: i32) -> Self {
        Self(host_float::scale_double(self.0, exponent))
    }
}

pub use host_float::{
    scan_double_with_end as scan_double_value, scan_float_with_end as scan_float_value,
};

pub fn scan_float(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_float_value(text);
    (LongDouble::from_float(value), end)
}

pub fn scan_double(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_double_value(text);
    (LongDouble::from_double(value), end)
}

pub fn scan_long_double(text: &CStr) -> (LongDouble, usize) {
    scan_double(text)
}

pub use host_float::DoubleFormat as ExtendedFormat;

pub fn format_extended(buffer: &mut [u8; 64], value: LongDouble, format: ExtendedFormat) -> usize {
    host_float::format_double(buffer, value.0, format)
}

pub fn format_double_hex(buffer: &mut [u8; 64], value: f64) -> usize {
    format_extended(buffer, LongDouble(value), ExtendedFormat::Hex)
}

pub fn format_extended_precision(buffer: &mut [u8; 64], value: LongDouble, digits: c_int) -> usize {
    host_float::format_double_precision(buffer, value.0, digits)
}

pub use host_float::format_payload;
