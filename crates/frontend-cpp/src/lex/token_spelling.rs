//! Translation of dev/src/lex/token_spelling.h.

/// Borrowed UTF-8 spelling; the producer owns the bytes. A null text pointer
/// remains distinct from a nonnull pointer with zero length.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TokenSpelling {
    pub text: *const u8,
    pub length: u32,
}

// Lane syntax-forms: member-wise zero values (C++ value-initialization, the
// memset the code made with mem::zeroed), see compat::zeroed.
impl crate::compat::zeroed::Zeroed for TokenSpelling {
    const ZEROED: Self = Self {
        text: crate::compat::zeroed::Zeroed::ZEROED,
        length: crate::compat::zeroed::Zeroed::ZEROED,
    };
}
