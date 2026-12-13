//! Translation of dev/src/lex/source_language.h.

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceLanguage(pub u8);

impl SourceLanguage {
    pub const Cxx: Self = Self(0);
    pub const C: Self = Self(1);
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CEdition {
    C90,
    C95,
    C99,
    C11,
    C17,
    C23,
}
