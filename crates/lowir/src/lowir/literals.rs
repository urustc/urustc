//! Translation of dev/src/lowir/literals.h. Declarations retain their separate
//! mapped header; Rust reexports link the same implementation functions.
// nan_with_payload uses the bits below the quiet bit for its payload. The
// payload must fit and must be nonzero for a signaling NaN.
pub use super::lowir_literals_cpp::{
    append_float_literal, append_integer_literal, float_literal, float_value, integer_as_float,
    is_floating_spelling, nan_with_payload, scan_float_literal, scan_integer_literal,
    special_float,
};

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SpecialFloat(pub u8);

impl SpecialFloat {
    pub const Infinity: Self = Self(0);
    pub const QuietNaN: Self = Self(1);
    pub const SignalingNaN: Self = Self(2);
}
