//! Translation of dev/src/lex/interchange_float.h.

/// IEEE interchange precision (including the hidden bit) and maximum exponent.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct InterchangeFormat {
    pub precision: u32,
    pub max_exponent: i32,
}

pub use super::interchange_float_cpp::{
    RoundInterchangeValue, ScanInterchangeValue, kBFloat16, kBinary16, kBinary128, kExtended80,
};
