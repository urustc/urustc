//! Translation of dev/src/sema/floating/binary128_internal.h.

pub(super) type Wide = u128;

#[derive(Clone, Copy)]
pub(super) struct Decoded {
    pub negative: bool,
    pub magnitude: Wide,
    pub exponent: i64,
}

pub(super) use super::binary128_cpp::{decode, length, rounded, rounded_shift, shift_jam};
pub(super) use super::binary128_wide_cpp::{product, quotient};
