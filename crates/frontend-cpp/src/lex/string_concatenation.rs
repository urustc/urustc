//! Translation of dev/src/lex/string_concatenation.h.

use super::fundamental_type_h::FundamentalType;
use super::text_literal_h::{EncodingPrefix, StringElementType};
use super::token_spelling_h::TokenSpelling;
use crate::compat::byte_string::ByteString;

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct Piece {
    pub offset: u32,
    pub length: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct SequenceSuffix {
    pub(super) offset: usize,
    pub(super) length: u32,
}

/// Owns reusable sequence buffers. Returned pointers are nonowning: keep this
/// owner stationary and live while observing them, and respect clear/add and
/// concatenate invalidation exactly as at the C++ call sites.
pub struct StringLiteralSequence {
    // Rust drops fields in declaration order, C++ in reverse declaration
    // order. Reverse the three owners to retain units/pieces/spellings release.
    pub(super) units_: ByteString,
    pub(super) pieces_: Vec<Piece>,
    pub(super) spellings_: ByteString,
    pub(super) prefix_: EncodingPrefix,
    pub(super) width_: u32,
    pub(super) suffix_: SequenceSuffix,
    pub(super) reserved_suffixes_: bool,
    pub(super) conditional_escapes_: bool,
    pub(super) short_wchar_: bool,
    pub(super) numeric_escapes_: bool,
}

impl StringLiteralSequence {
    pub fn set_reserved_suffixes(&mut self, on: bool) {
        self.reserved_suffixes_ = on;
    }

    pub fn set_conditional_escapes(&mut self, on: bool) {
        self.conditional_escapes_ = on;
    }

    pub fn set_short_wchar(&mut self, on: bool) {
        self.short_wchar_ = on;
    }

    pub fn encoding_prefix(&self) -> EncodingPrefix {
        self.prefix_
    }

    pub fn source(&self) -> TokenSpelling {
        TokenSpelling {
            text: self.spellings_.as_bytes().as_ptr(),
            length: self.spellings_.len() as u32,
        }
    }

    pub fn element_type(&self) -> FundamentalType {
        if self.prefix_ == EncodingPrefix::Wide && self.short_wchar_ {
            FundamentalType::UnsignedShortInt
        } else {
            StringElementType(self.prefix_)
        }
    }

    pub fn data(&self) -> *const u8 {
        self.units_.as_bytes().as_ptr()
    }

    pub fn bytes(&self) -> &[u8] {
        self.units_.as_bytes()
    }

    pub fn size(&self) -> u32 {
        self.units_.len() as u32
    }

    pub fn element_count(&self) -> u32 {
        self.size() / self.width_
    }

    pub fn numeric_escapes(&self) -> bool {
        self.numeric_escapes_
    }

    pub(super) fn ud_suffix_bytes(&self, length: u32) -> &[u8] {
        if length == 0 {
            return &[];
        }
        let start = self.suffix_.offset;
        &self.spellings_.as_bytes()[start..start + length as usize]
    }

    /// The bytes `source()` addresses.
    pub fn source_bytes(&self) -> &[u8] {
        self.spellings_.as_bytes()
    }

    /// The bytes `ud_suffix()` addresses.
    pub fn suffix_bytes(&self) -> &[u8] {
        self.ud_suffix_bytes(self.suffix_.length)
    }

    pub fn ud_suffix(&self) -> TokenSpelling {
        let length = self.suffix_.length;
        if length == 0 {
            return TokenSpelling {
                text: std::ptr::null(),
                length: 0,
            };
        }
        // The retained offset reborrows the same byte address, even if
        // earlier mutable field borrows invalidated the previous provenance.
        TokenSpelling {
            text: self
                .spellings_
                .as_bytes()
                .as_ptr()
                .wrapping_add(self.suffix_.offset),
            length,
        }
    }
}

impl Default for StringLiteralSequence {
    fn default() -> Self {
        Self::new()
    }
}

impl StringLiteralSequence {
    /// C++ implicit construction and in-class member initializers.
    pub fn new() -> Self {
        Self {
            spellings_: ByteString::new(),
            pieces_: Vec::new(),
            units_: ByteString::new(),
            prefix_: EncodingPrefix::None,
            width_: 1,
            suffix_: SequenceSuffix {
                offset: 0,
                length: 0,
            },
            reserved_suffixes_: false,
            conditional_escapes_: false,
            short_wchar_: false,
            numeric_escapes_: false,
        }
    }
}
