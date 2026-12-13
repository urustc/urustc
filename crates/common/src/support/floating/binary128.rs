//! Translation of dev/src/sema/floating/binary128.h.

#[derive(Clone, Copy, Default)]
pub struct Bits {
    pub low: u64,
    pub high: u64,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

pub use super::binary128_cpp::{
    calculate, compare, finite, from_integer, infinity, nan, negate, negative, normal, quiet_nan,
    signaling_nan, to_integer, zero,
};
pub use super::binary128_host_cpp::{from_host, to_host};
pub use super::binary128_wide_cpp::fused_multiply_add;
