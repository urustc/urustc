use super::number_literal_h::{HasNumberSyntax, NumberDialect, number_syntax};
use super::pp_lexer_h::PPLexerOptions;
use super::tool_errors_h::InvocationError;
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::tool_boundary::Arguments;
use std::ffi::CStr;

pub struct LanguageMode {
    pub edition: u8,
    pub strict: bool,
    pub literals: NumberDialect,
}

impl LanguageMode {
    pub fn lexer_options(&self) -> PPLexerOptions<'static> {
        let defaults = PPLexerOptions::default();

        PPLexerOptions {
            digit_separators: HasNumberSyntax(self.literals, number_syntax::Separators),
            binary_exponents: HasNumberSyntax(self.literals, number_syntax::HexFloat),
            cxx_edition: self.edition,
            ..defaults
        }
    }
}

pub fn ReadLanguageMode(standard: &ByteString) -> Result<LanguageMode, LanguageModeFailure> {
    static modes: [([&[u8]; 4], u8, NumberDialect); 5] = [
        (
            [b"c++11", b"gnu++11", b"c++0x", b"gnu++0x"],
            11,
            NumberDialect::Cxx11,
        ),
        (
            [b"c++14", b"gnu++14", b"c++1y", b"gnu++1y"],
            14,
            NumberDialect::Cxx14,
        ),
        (
            [b"c++17", b"gnu++17", b"c++1z", b"gnu++1z"],
            17,
            NumberDialect::Cxx17,
        ),
        (
            [b"c++20", b"gnu++20", b"c++2a", b"gnu++2a"],
            20,
            NumberDialect::Cxx17,
        ),
        (
            [b"c++23", b"gnu++23", b"c++2b", b"gnu++2b"],
            23,
            NumberDialect::Cxx17,
        ),
    ];
    for mode in &modes {
        for name in mode.0 {
            if standard.as_bytes() == name {
                return Ok(LanguageMode {
                    edition: mode.1,
                    strict: !standard.as_bytes().starts_with(b"gnu"),
                    literals: mode.2,
                });
            }
        }
    }
    let message = ByteString::concat(b"unsupported language standard: ", standard.as_bytes())?;
    Err(LanguageModeFailure::Invocation(
        InvocationError::from_string(message.as_bytes())?,
    ))
}

pub fn ReadTokenToolMode(argv: &Arguments<'_>) -> Result<LanguageMode, LanguageModeFailure> {
    let mut mode = ReadLanguageMode(&ByteString::from_bytes(b"c++11")?)?;
    for i in 1..argv.len() {
        let argument = ByteString::from_bytes(argv.get(i).to_bytes())?;
        if !argument.as_bytes().starts_with(b"-std=") {
            return Err(LanguageModeFailure::Invocation(InvocationError::from_cstr(
                c"invalid usage",
            )?));
        }
        mode = ReadLanguageMode(&ByteString::from_bytes(&argument.as_bytes()[5..])?)?;
    }
    Ok(mode)
}

// Distinct source exceptions travel through the mode reader's new try scope.
#[derive(Debug)]
pub enum LanguageModeFailure {
    String(StringError),
    Allocation(BadAlloc),
    Invocation(InvocationError),
}
impl From<StringError> for LanguageModeFailure {
    fn from(error: StringError) -> Self {
        Self::String(error)
    }
}
impl From<BadAlloc> for LanguageModeFailure {
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl LanguageModeFailure {
    pub fn what(&self) -> &CStr {
        match self {
            Self::String(StringError::Allocation(_)) | Self::Allocation(_) => c"std::bad_alloc",
            Self::String(StringError::Length(error)) => error.what(),
            Self::Invocation(error) => error.0.what(),
        }
    }
}
