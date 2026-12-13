//! Translation of dev/src/support/unicode/utf8.h.

/// A scoped C++ enum without an enum-base has fixed underlying type int.
/// Every i32 value is valid, including negative and unnamed status values.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Utf8DecodeStatus(pub i32);

impl Utf8DecodeStatus {
    pub const Ok: Self = Self(0);
    pub const InvalidLeadingByte: Self = Self(1);
    pub const InvalidContinuationByte: Self = Self(2);
    pub const Truncated: Self = Self(3);
    pub const InvalidScalarValue: Self = Self(4);
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Utf8Decoded {
    pub status: Utf8DecodeStatus,
    pub code_point: u32,
    pub length: u32,
}

pub use super::utf8_cpp::{AppendUtf8, DecodeUtf8, DescribeUtf8DecodeStatus};

pub fn Utf8EncodedLength(code_point: u32) -> u32 {
    if code_point < 0x80 {
        return 1;
    }
    if code_point < 0x800 {
        return 2;
    }
    if code_point < 0x10000 {
        return 3;
    }
    4
}
