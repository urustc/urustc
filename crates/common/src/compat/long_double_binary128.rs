//! WASI and Linux AArch64 C long double, carried in Rust as two binary128 words.

use super::BadAlloc;
use crate::binary128_h::Bits;
use crate::extended_float_h::{LoadExtended80, StoreExtended80};
use abi::Quad;
pub use abi::{
    ExtendedFormat, format_double_hex, format_payload, scan_double_value, scan_float_value,
};
use std::cmp::Ordering;
use std::ffi::{CStr, c_int};
#[cfg(target_os = "linux")]
use urc_host::binary128 as abi;
#[cfg(target_os = "wasi")]
use urc_host::host_float::wasi as abi;

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug)]
pub struct LongDouble {
    low: u64,
    high: u64,
}

impl LongDouble {
    #[inline(always)]
    const fn abi(self) -> Quad {
        Quad {
            low: self.low,
            high: self.high,
        }
    }

    #[inline(always)]
    const fn from_abi(words: Quad) -> Self {
        Self::from_raw_words(words.low, words.high)
    }

    pub const PRECISION: u32 = 113;
    pub const ZERO: Self = Self::from_raw_words(0, 0);
    pub const MIN_POSITIVE: Self = Self::from_raw_words(0, 1 << 48);

    pub const fn from_raw_words(low: u64, high: u64) -> Self {
        Self { low, high }
    }

    pub fn raw_words(self) -> (u64, u64) {
        (self.low, self.high)
    }

    pub fn from_bits(bits: Bits) -> Self {
        Self::from_raw_words(bits.low, bits.high)
    }

    pub fn bits(self) -> Bits {
        Bits {
            low: self.low,
            high: self.high,
        }
    }

    pub fn from_words(significand: u64, sign_exponent: u16) -> Self {
        let mut bytes = [0; 16];
        bytes[..8].copy_from_slice(&significand.to_le_bytes());
        bytes[8..10].copy_from_slice(&sign_exponent.to_le_bytes());
        Self::from_bits(LoadExtended80(&bytes))
    }

    pub fn load_extended80(low: u64, high: u16) -> Result<Self, BadAlloc> {
        Ok(Self::from_words(low, high))
    }

    pub fn store_extended80(self) -> Result<(u64, u16), BadAlloc> {
        let mut bytes = [0; 16];
        StoreExtended80(self.bits(), &mut bytes)?;
        Ok((
            u64::from_le_bytes(bytes[..8].try_into().unwrap()),
            u16::from_le_bytes(bytes[8..10].try_into().unwrap()),
        ))
    }

    pub fn infinity(negative: bool) -> Self {
        Self::from_raw_words(0, 0x7fff000000000000 | (u64::from(negative) << 63))
    }

    #[inline(always)]
    pub fn sin(self) -> Self {
        Self::from_abi(self.abi().sin())
    }

    pub fn is_infinite(self) -> bool {
        self.high & 0x7fffffffffffffff == 0x7fff000000000000 && self.low == 0
    }

    pub fn is_sign_negative(self) -> bool {
        self.high >> 63 != 0
    }

    pub fn abs(self) -> Self {
        Self::from_raw_words(self.low, self.high & 0x7fffffffffffffff)
    }

    pub fn negated(self) -> Self {
        Self::from_raw_words(self.low, self.high ^ (1 << 63))
    }

    pub fn compare(self, rhs: Self) -> Option<Ordering> {
        use crate::binary128_h::compare;
        match compare(self.bits(), rhs.bits()) {
            -1 => Some(Ordering::Less),
            0 => Some(Ordering::Equal),
            1 => Some(Ordering::Greater),
            _ => None,
        }
    }

    #[inline(always)]
    pub fn from_float(value: f32) -> Self {
        Self::from_abi(Quad::from_float(value))
    }

    #[inline(always)]
    pub fn from_double(value: f64) -> Self {
        Self::from_abi(Quad::from_double(value))
    }

    #[inline(always)]
    pub fn to_float(self) -> f32 {
        self.abi().to_float()
    }

    #[inline(always)]
    pub fn to_double(self) -> f64 {
        self.abi().to_double()
    }

    #[inline(always)]
    pub fn from_unsigned(value: u64) -> Self {
        Self::from_abi(Quad::from_unsigned(value))
    }

    #[inline(always)]
    pub fn from_signed128(value: i128) -> Self {
        Self::from_abi(Quad::from_signed128(value))
    }

    #[inline(always)]
    pub fn from_signed(value: i64) -> Self {
        Self::from_abi(Quad::from_signed(value))
    }

    #[inline(always)]
    pub fn to_signed(self) -> i64 {
        self.abi().to_signed()
    }

    #[inline(always)]
    pub fn to_unsigned(self) -> u64 {
        self.abi().to_unsigned()
    }

    #[inline(always)]
    pub fn add_extended(self, rhs: Self) -> Self {
        Self::from_abi(self.abi().add_extended(rhs.abi()))
    }

    #[inline(always)]
    pub fn sub_extended(self, rhs: Self) -> Self {
        Self::from_abi(self.abi().sub_extended(rhs.abi()))
    }

    #[inline(always)]
    pub fn mul_extended(self, rhs: Self) -> Self {
        Self::from_abi(self.abi().mul_extended(rhs.abi()))
    }

    #[inline(always)]
    pub fn frexp(self, exponent: &mut i32) -> Self {
        Self::from_abi(self.abi().frexp(exponent))
    }

    #[inline(always)]
    pub fn ldexp(self, exponent: i32) -> Self {
        Self::from_abi(self.abi().ldexp(exponent))
    }

    #[inline(always)]
    pub fn trunc(self) -> Self {
        Self::from_abi(self.abi().trunc())
    }

    #[inline(always)]
    pub fn floor(self) -> Self {
        Self::from_abi(self.abi().floor())
    }

    #[inline(always)]
    pub fn nearby_int(self) -> Self {
        Self::from_abi(self.abi().nearby_int())
    }

    #[inline(always)]
    pub fn copy_sign(self, rhs: Self) -> Self {
        Self::from_abi(self.abi().copy_sign(rhs.abi()))
    }

    #[inline(always)]
    pub fn maximum(self, rhs: Self) -> Self {
        Self::from_abi(self.abi().maximum(rhs.abi()))
    }

    #[inline(always)]
    pub fn minimum(self, rhs: Self) -> Self {
        Self::from_abi(self.abi().minimum(rhs.abi()))
    }
}

pub fn scan_float(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_float_value(text);
    (LongDouble::from_float(value), end)
}

pub fn scan_double(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = scan_double_value(text);
    (LongDouble::from_double(value), end)
}

#[inline(always)]
pub fn scan_long_double(text: &CStr) -> (LongDouble, usize) {
    let (value, end) = abi::scan_long_double(text);
    (LongDouble::from_abi(value), end)
}

#[inline(always)]
pub fn format_extended(buffer: &mut [u8; 64], value: LongDouble, format: ExtendedFormat) -> usize {
    abi::format_extended(buffer, value.abi(), format)
}

#[inline(always)]
pub fn format_extended_precision(buffer: &mut [u8; 64], value: LongDouble, digits: c_int) -> usize {
    abi::format_extended_precision(buffer, value.abi(), digits)
}
