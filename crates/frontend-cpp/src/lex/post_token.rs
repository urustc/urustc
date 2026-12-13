//! Translation of dev/src/lex/post_token.h.
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::token_kind_h::TokenKind;
use super::token_spelling_h::TokenSpelling;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PostTokenKind(pub u8);
impl PostTokenKind {
    pub const Simple: Self = Self(0);
    pub const Identifier: Self = Self(1);
    pub const Literal: Self = Self(2);
    pub const UserDefinedLiteral: Self = Self(3);
    pub const Invalid: Self = Self(4);
    pub const EndOfFile: Self = Self(5);
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiteralForm(pub u8);
impl LiteralForm {
    pub const Integer: Self = Self(0);
    pub const Floating: Self = Self(1);
    pub const Character: Self = Self(2);
    pub const String: Self = Self(3);
    pub const Imaginary: Self = Self(4);
    pub const BitInt: Self = Self(5);
}

/// The C++ value union; `identifier()` and `imaginary_value()` read an arm
/// without `unsafe`.
pub type PostTokenValue = crate::compat::identifier_or_bits::IdentifierOrBits<Identifier>;

/// Borrowed views last until the next demand. Keep producer and tokenizer live
/// and stationary, and never read fields for categories that do not define them.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PostToken {
    pub kind: PostTokenKind,
    pub simple: TokenKind,
    pub form: LiteralForm,
    pub r#type: FundamentalType,
    pub begin: u32,
    pub end: u32,
    pub source: TokenSpelling,
    pub value: PostTokenValue,
    pub multicharacter: bool,
    pub quiet_system_macro: bool,
    pub numeric_string_escapes: bool,
    pub ud_suffix: TokenSpelling,
    pub data: *const u8,
    pub size: u32,
    pub elements: u32,
}
