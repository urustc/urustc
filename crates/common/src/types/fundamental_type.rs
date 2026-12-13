//! Translation of dev/src/types/fundamental_type.h.

/// A fixed-underlying C++ enum admits every byte, including unnamed values.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FundamentalType(pub u8);

impl FundamentalType {
    pub const SignedChar: Self = Self(0);
    pub const ShortInt: Self = Self(1);
    pub const Int: Self = Self(2);
    pub const LongInt: Self = Self(3);
    pub const LongLongInt: Self = Self(4);
    pub const UnsignedChar: Self = Self(5);
    pub const UnsignedShortInt: Self = Self(6);
    pub const UnsignedInt: Self = Self(7);
    pub const UnsignedLongInt: Self = Self(8);
    pub const UnsignedLongLongInt: Self = Self(9);
    pub const WcharT: Self = Self(10);
    pub const Char: Self = Self(11);
    pub const Char16T: Self = Self(12);
    pub const Char32T: Self = Self(13);
    pub const Bool: Self = Self(14);
    pub const Float: Self = Self(15);
    pub const Double: Self = Self(16);
    pub const LongDouble: Self = Self(17);
    pub const Void: Self = Self(18);
    pub const NullptrT: Self = Self(19);
    pub const Int128: Self = Self(20);
    pub const UnsignedInt128: Self = Self(21);
    pub const Float16: Self = Self(22);
    pub const Float32: Self = Self(23);
    pub const Float64: Self = Self(24);
    pub const Float128: Self = Self(25);
    pub const Float32x: Self = Self(26);
    pub const Float64x: Self = Self(27);
    pub const GnuFloat128: Self = Self(28);
    pub const BFloat16: Self = Self(29);
    pub const StorageHalf: Self = Self(30);
    pub const Char8T: Self = Self(31);
}

pub const kFundamentalTypeCount: u32 = FundamentalType::Char8T.0 as u32 + 1;

pub use super::fundamental_type_cpp::{
    FloatingRank, FloatingRepresentation, FloatingRepresentationForTarget, FundamentalTypeName,
    FundamentalTypeSize, FundamentalTypeSizeForTarget, IsFloatingFundamental,
};

// The member-wise zero value (step K, item D): C++ value-initialization of a
// record with such a member (`SignedChar`, any byte is a value).
impl crate::compat::zeroed::Zeroed for FundamentalType {
    const ZEROED: Self = Self(0);
}
