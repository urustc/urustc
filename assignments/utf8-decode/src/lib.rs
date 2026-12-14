#![forbid(unsafe_code)]
#![allow(non_snake_case, non_upper_case_globals)]

mod decode;
pub use decode::DecodeUtf8;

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

#[cfg(test)]
mod cases;
