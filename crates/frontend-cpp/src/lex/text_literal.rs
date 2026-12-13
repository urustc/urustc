//! Translation of dev/src/lex/text_literal.h.

use super::fundamental_type_h::FundamentalType;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EncodingPrefix(pub u8);

impl EncodingPrefix {
    pub const None: Self = Self(0);
    pub const Utf8: Self = Self(1);
    pub const Utf16: Self = Self(2);
    pub const Utf32: Self = Self(3);
    pub const Wide: Self = Self(4);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TextLiteralParts {
    pub prefix: EncodingPrefix,
    pub raw: bool,
    pub quote: i8,
    pub body_begin: u32,
    pub body_end: u32,
    pub suffix_begin: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiteralCharacter {
    pub value: u64,
    pub numeric: bool,
}

pub const kNumericEscapeTooLarge: u64 = 0x100000000;

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CharacterDialect(pub u8);
impl CharacterDialect {
    pub const Course: Self = Self(0);
    pub const Gnu: Self = Self(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharacterLiteralValue {
    pub valid: bool,
    pub multicharacter: bool,
    pub r#type: FundamentalType,
    pub code_point: u32,
    pub suffix_begin: u32,
}

pub use super::text_literal_cpp::{
    CodeUnitWidth, DecodeLiteralCharacterWithOptions, EvaluateCharacterLiteralForEdition,
    EvaluateCharacterLiteralWithOptions, SplitTextLiteral, StringElementType, TextLiteralPieceEnd,
};

// Rust has no default arguments. These adapters pass the frozen defaults;
// the separately mapped implementation bodies accept all explicit options.
pub fn DecodeLiteralCharacter(
    text: &[u8],
    end: u32,
    pos: &mut u32,
    c: &mut LiteralCharacter,
) -> bool {
    DecodeLiteralCharacterWithOptions(text, end, pos, c, false)
}

pub fn EvaluateCharacterLiteral(
    text: &[u8],
    length: u32,
    dialect: CharacterDialect,
) -> CharacterLiteralValue {
    EvaluateCharacterLiteralForEdition(text, length, dialect, false, 11, false)
}
