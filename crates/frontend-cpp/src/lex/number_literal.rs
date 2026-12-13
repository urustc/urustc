//! Translation of dev/src/lex/number_literal.h.
use super::fundamental_type_h::FundamentalType;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumberLiteralKind(pub u8);
impl NumberLiteralKind {
    pub const Invalid: Self = Self(0);
    pub const Integer: Self = Self(1);
    pub const Floating: Self = Self(2);
    pub const UserDefinedInteger: Self = Self(3);
    pub const UserDefinedFloating: Self = Self(4);
    pub const ImaginaryInteger: Self = Self(5);
    pub const ImaginaryFloating: Self = Self(6);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberLiteral {
    pub kind: NumberLiteralKind,
    pub r#type: FundamentalType,
    pub binary: bool,
    pub suffix_begin: u32,
    pub integer: u64,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumberDialect(pub u8);
pub mod number_syntax {
    pub type Feature = u8;

    pub const Binary: Feature = 1 << 0;
    pub const Separators: Feature = 1 << 1;
    pub const HexFloat: Feature = 1 << 2;
    pub const ExtendedFloat: Feature = 1 << 3;
    pub const ReservedSuffix: Feature = 1 << 4;
    pub const GnuCharacter: Feature = 1 << 5;
    pub const QuadSuffix: Feature = 1 << 6;
    pub const Imaginary: Feature = 1 << 7;
    pub const Hosted: Feature = ExtendedFloat | ReservedSuffix | GnuCharacter | QuadSuffix;
}

impl NumberDialect {
    pub const Cxx11: Self = Self(0);
    pub const Cxx14: Self = Self(number_syntax::Binary | number_syntax::Separators);
    pub const Cxx17: Self = Self(Self::Cxx14.0 | number_syntax::HexFloat);
    pub const Gnu: Self = Self(Self::Cxx17.0 | number_syntax::Hosted);
    pub const GnuC: Self = Self(Self::Gnu.0 | number_syntax::Imaginary);
    pub const GnuCBeforeC23: Self = Self(Self::GnuC.0 & !number_syntax::Separators);
    pub const GnuStream: Self = Self(Self::Gnu.0 & !number_syntax::ReservedSuffix);
    pub const HostedCxx11: Self = Self(Self::Gnu.0 & !number_syntax::Separators);
    pub const StrictHostedCxx11: Self = Self(number_syntax::Hosted);
    pub const StrictHostedCxx14: Self = Self(Self::Cxx14.0 | number_syntax::Hosted);
}

pub const fn HasNumberSyntax(dialect: NumberDialect, feature: number_syntax::Feature) -> bool {
    dialect.0 & feature != 0
}

pub const fn NumberStreamDialect(dialect: NumberDialect) -> NumberDialect {
    NumberDialect(dialect.0 & !number_syntax::ReservedSuffix)
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct BitIntLiteral {
    pub low: u64,
    pub high: u64,
    pub width: u8,
    pub is_unsigned: bool,
}

pub fn BitIntSuffixLength(spelling: &[u8], length: u32, dialect: NumberDialect) -> u32 {
    if !HasNumberSyntax(dialect, number_syntax::Imaginary) || length < 3 {
        return 0;
    }
    let last = spelling[length as usize - 1];
    let trailing_unsigned = u32::from(last == b'u' || last == b'U');
    let end = (length - trailing_unsigned) as usize;
    let w = spelling[end - 2];
    let b = spelling[end - 1];
    if !((w == b'w' && b == b'b') || (w == b'W' && b == b'B')) {
        return 0;
    }
    let leading_unsigned = end > 2 && (spelling[end - 3] == b'u' || spelling[end - 3] == b'U');
    if trailing_unsigned != 0 && leading_unsigned {
        0
    } else {
        2 + trailing_unsigned + u32::from(leading_unsigned)
    }
}

// Rust has no default arguments: callers omitting the C++ argument pass Gnu.
pub use super::number_literal_cpp::{
    ClassifyBitInt, ClassifyNumberForTarget, ScanFloatingValueForTarget, UserIntegerValue,
};

pub fn ClassifyNumber(
    text: &[u8],
    length: u32,
    dialect: NumberDialect,
) -> Result<NumberLiteral, crate::compat::byte_string::StringError> {
    ClassifyNumberForTarget(text, length, dialect, super::target_model_h::Target::Linux)
}
pub fn ScanFloatingValue(
    text: &[u8],
    length: u32,
    ty: FundamentalType,
    scratch: &mut crate::compat::byte_string::ByteString,
    bytes: &mut [u8],
) -> Result<bool, crate::compat::byte_string::StringError> {
    ScanFloatingValueForTarget(
        text,
        length,
        ty,
        scratch,
        bytes,
        super::target_model_h::Target::Linux,
    )
}
