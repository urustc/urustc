use super::binary128_h::Bits;
pub use super::interchange_float_cpp::{
    CalculateExtended80, IntegerExtended80, LoadExtended80, LoadExtended80Binary64,
    RoundExtended80, StoreExtended80, StoreExtended80Binary64,
};

use std::ops::{Add, Div, Mul, Sub};

// Rust has no C++ template instantiation over the two IEEE scalar types.
// Keep the arithmetic in T and widen its result to the WASI host encoding.
pub trait IeeeFloat:
    Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
{
    const ZERO: Self;
    const FRACTION_BITS: u32;
    const BIAS: u64;
    #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
    fn from_extended(value: crate::compat::long_double::LongDouble) -> Self;
    fn is_nan(self) -> bool;
    fn bits(self) -> u64;
    fn negative_quiet_nan() -> Self;

    fn widen(self) -> Bits {
        let mut width = Self::FRACTION_BITS;
        let all_ones = Self::BIAS * 2 + 1;
        let bits = self.bits();
        let sign = bits >> (width + all_ones.count_ones()) != 0;
        let exponent = (bits >> width) & all_ones;
        let mut fraction = bits & ((1 << width) - 1);
        let high_exponent = if exponent == all_ones {
            0x7fff
        } else if exponent != 0 {
            exponent + (16383 - Self::BIAS)
        } else if fraction != 0 {
            let top = 63 - fraction.leading_zeros();
            fraction ^= 1 << top;
            let biased = 16384 - Self::BIAS - u64::from(width - top);
            width = top;
            biased
        } else {
            0
        };
        let payload = u128::from(fraction) << (112 - width);
        Bits {
            low: payload as u64,
            high: (u64::from(sign) << 63) | (high_exponent << 48) | (payload >> 64) as u64,
        }
    }
}

macro_rules! ieee_float {
    ($ty:ty, $fraction:expr, $bias:expr, $cast:ident) => {
        impl IeeeFloat for $ty {
            const ZERO: Self = 0.0;
            const FRACTION_BITS: u32 = $fraction;
            const BIAS: u64 = $bias;

            #[cfg(any(target_os = "wasi", all(target_arch = "aarch64", target_os = "linux")))]
            fn from_extended(value: crate::compat::long_double::LongDouble) -> Self {
                value.$cast()
            }

            fn is_nan(self) -> bool {
                self.is_nan()
            }

            fn bits(self) -> u64 {
                u64::from(self.to_bits())
            }

            fn negative_quiet_nan() -> Self {
                -Self::NAN
            }
        }
    };
}

ieee_float!(f32, 23, 127, to_float);
ieee_float!(f64, 52, 1023, to_double);

pub fn CalculateIeeeFloat<T: IeeeFloat>(operation: u8, left: T, right: T) -> Bits {
    if left.is_nan() {
        return (left + T::ZERO).widen();
    }
    if right.is_nan() {
        return (right + T::ZERO).widen();
    }
    let result = match operation {
        b'+' => left + right,
        b'-' => left - right,
        b'*' => left * right,
        _ => left / right,
    };
    if result.is_nan() {
        T::negative_quiet_nan().widen()
    } else {
        result.widen()
    }
}
