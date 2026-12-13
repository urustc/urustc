//! Translation of dev/src/lowir/text_lexer.h.

use super::lowir_name_table_h::{NameId, NameTable};
use crate::compat::byte_string::StringError;
use std::ffi::CStr;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    End,
    Word,
    String,
    Number,
    Temp,
    Slot,
    Global,
    Block,
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Equals,
    Plus,
    Minus,
    Arrow,
    Debug,
    Invalid,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Token {
    pub kind: TokenKind,
    pub line: u32,
    pub text: *const u8,
    pub length: u32,
    pub name: NameId,
    pub debug_file: NameId,
    pub debug_line: u64,
    pub debug_column: u64,
    pub debug_scope: u64,
    // The C++ const char* problem: a thin reference to a static C string, so
    // the record keeps its size, and None for nullptr.
    pub problem: Option<&'static &'static CStr>,
}

// C++ keeps NameTable& names_; each scanning call takes the table instead.
// rest_ is the C++ position_..end_ pointer pair: a slice iterator is exactly
// that pair, with its bytes as rest_.as_slice(). input_ is begin..end.
#[derive(Clone)]
pub struct Lexer<'i> {
    pub(super) input_: &'i [u8],
    pub(super) rest_: std::slice::Iter<'i, u8>,
    pub(super) line_: u32,
    pub(super) current_: Token,
}

impl<'i> Lexer<'i> {
    pub fn current(&self) -> &Token {
        &self.current_
    }

    pub fn advance(&mut self, names: &mut NameTable) -> Result<(), StringError> {
        self.scan(names)
    }

    /// The C++ position_.
    pub(super) fn position(&self) -> *const u8 {
        self.rest_.as_slice().as_ptr()
    }

    /// *position_ when position_ < end_, as the C++ tests and reads it.
    pub(super) fn peek(&self) -> Option<u8> {
        self.rest_.as_slice().first().copied()
    }

    /// ++position_ after a peek found a byte there.
    pub(super) fn bump(&mut self) {
        self.rest_.next();
    }

    /// The length input bytes at text, a pointer into this lexer's input as
    /// every token text is. Bounds checked: text and length need no promise.
    pub fn bytes(&self, text: *const u8, length: usize) -> &'i [u8] {
        let offset = text.addr().wrapping_sub(self.input_.as_ptr().addr());
        &self.input_[offset..offset.wrapping_add(length)]
    }

    /// The token's text: its length bytes at token.text.
    pub fn text(&self, token: &Token) -> &'i [u8] {
        self.bytes(token.text, token.length as usize)
    }

    /// *text for a pointer into this lexer's input or to its end. The input
    /// is a string's bytes, so the byte at the end is the string's NUL (an
    /// empty sigil name at the end of the input has its text there).
    pub fn byte(&self, text: *const u8) -> u8 {
        let offset = text.addr().wrapping_sub(self.input_.as_ptr().addr());
        if offset == self.input_.len() {
            0
        } else {
            self.input_[offset]
        }
    }
}
