//! Translation of dev/src/lowir/text_lexer.cpp.

use super::lowir_name_table_h::NameTable;
use super::lowir_text_lexer_h::{Lexer, Token, TokenKind};
use super::utf8_h::{DecodeUtf8, Utf8DecodeStatus};
use crate::compat::byte_string::{ByteString, StringError};
use std::ptr;

fn is_digit(c: u8) -> bool {
    c.is_ascii_digit()
}

fn is_alnum(c: u8) -> bool {
    is_digit(c) || c.is_ascii_lowercase() || c.is_ascii_uppercase() || c == b'_'
}

fn is_name_char(c: u8) -> bool {
    is_alnum(c) || c == b'.' || c == b'$'
}

fn is_space(c: u8) -> bool {
    c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' || c == b'\x0c' || c == b'\x0b'
}

fn is_file_char(c: u8) -> bool {
    !is_space(c) && c != b',' && c != b'(' && c != b')'
}

fn punctuator(c: u8) -> TokenKind {
    match c {
        b'(' => TokenKind::LParen,
        b')' => TokenKind::RParen,
        b'[' => TokenKind::LBracket,
        b']' => TokenKind::RBracket,
        b'{' => TokenKind::LBrace,
        b'}' => TokenKind::RBrace,
        b',' => TokenKind::Comma,
        b':' => TokenKind::Colon,
        b'=' => TokenKind::Equals,
        b'+' => TokenKind::Plus,
        _ => TokenKind::Invalid,
    }
}

fn sigil(c: u8) -> TokenKind {
    match c {
        b'%' => TokenKind::Temp,
        b'$' => TokenKind::Slot,
        b'@' => TokenKind::Global,
        b'^' => TokenKind::Block,
        _ => TokenKind::Invalid,
    }
}

// rest_ is the C++ position_..end_ pair. peek() is the C++ position_ <
// end_ test with its *position_ read, and an empty peek is position_ ==
// end_; bump() is ++position_ after a peek found a byte.
impl<'i> Lexer<'i> {
    pub fn new(names: &mut NameTable, input: &'i [u8]) -> Result<Self, StringError> {
        let mut result = Self {
            input_: input,
            rest_: input.iter(),
            line_: 1,
            // The source first writes current_ in scan. An initialized Rust
            // value is required before that call; these are its memset values.
            current_: Token {
                kind: TokenKind::End,
                line: 0,
                text: ptr::null(),
                length: 0,
                name: 0,
                debug_file: 0,
                debug_line: 0,
                debug_column: 0,
                debug_scope: 0,
                problem: None,
            },
        };
        crate::compat::cpp_try!(result.scan(names));
        Ok(result)
    }

    fn skip_space(position: &mut std::slice::Iter<'_, u8>, line: &mut u32) {
        while let Some(&c) = position.as_slice().first() {
            if c == b'#' {
                while position.as_slice().first().is_some_and(|&c| c != b'\n') {
                    position.next();
                }
            } else if !is_space(c) {
                return;
            } else {
                if c == b'\n' {
                    *line = line.wrapping_add(1);
                }
                position.next();
            }
        }
    }

    pub(super) fn scan(&mut self, names: &mut NameTable) -> Result<(), StringError> {
        Self::skip_space(&mut self.rest_, &mut self.line_);
        self.current_ = Token {
            kind: TokenKind::End,
            line: self.line_,
            text: self.position(),
            length: 0,
            name: 0,
            debug_file: 0,
            debug_line: 0,
            debug_column: 0,
            debug_scope: 0,
            problem: None,
        };
        let Some(c) = self.peek() else {
            self.current_.kind = TokenKind::End;
            return Ok(());
        };
        // The scanners' results pass through, as cpp_try! then Ok(()) would.
        if c == b'"' {
            return self.scan_string(names);
        }
        let name_kind = sigil(c);
        if name_kind != TokenKind::Invalid {
            self.bump();
            let scanned = self.scan_word(names, name_kind, self.rest_.as_slice());
            if scanned.is_ok() && self.current_.length == 0 {
                self.current_.kind = TokenKind::Invalid;
                self.current_.problem = Some(&c"expected a name after its sigil");
            }
            return scanned;
        }
        if c == b'-' {
            let arrow = self.rest_.as_slice().get(1) == Some(&b'>');
            self.current_.kind = if arrow {
                TokenKind::Arrow
            } else {
                TokenKind::Minus
            };
            self.current_.length = if arrow { 2 } else { 1 };
            // position_ += token.length
            self.bump();
            if arrow {
                self.bump();
            }
            return Ok(());
        }
        if c == b'!' {
            crate::compat::cpp_try!(self.scan_debug(names));
            self.current_.length = (self.position().addr() - self.current_.text.addr()) as u32;
            return Ok(());
        }
        if is_digit(c)
            || (c == b'.'
                && self
                    .rest_
                    .as_slice()
                    .get(1)
                    .is_some_and(|&next| is_digit(next)))
        {
            self.scan_number();
            return Ok(());
        }
        if is_name_char(c) {
            return self.scan_word(names, TokenKind::Word, self.rest_.as_slice());
        }
        self.current_.kind = punctuator(c);
        self.current_.length = 1;
        if self.current_.kind == TokenKind::Invalid {
            self.current_.problem = Some(&c"unexpected character");
        }
        self.bump();
        Ok(())
    }

    // start is the input from position_ on: both calls (in scan) pass the
    // cursor's bytes, as the C++ passes position_.
    fn scan_word(
        &mut self,
        names: &mut NameTable,
        kind: TokenKind,
        start: &'i [u8],
    ) -> Result<(), StringError> {
        loop {
            while self.peek().is_some_and(is_name_char) {
                self.bump();
            }
            if kind == TokenKind::Word || self.peek().is_none_or(|c| c < 0x80) {
                break;
            }
            let available = self.rest_.len();
            let decoded = DecodeUtf8(self.rest_.as_slice(), available);
            if decoded.status != Utf8DecodeStatus::Ok {
                self.current_.kind = TokenKind::Invalid;
                self.current_.problem = Some(&c"invalid UTF-8 in a name");
                self.bump();
                self.current_.length = (self.position().addr() - start.as_ptr().addr()) as u32;
                return Ok(());
            }
            // A decoded sequence lies within the available bytes.
            self.rest_ = self.rest_.as_slice()[decoded.length as usize..].iter();
        }
        // The cursor is still a suffix of start. Lend the consumed prefix
        // once for the keyword test and for interning.
        let mut word = &start[..start.len() - self.rest_.len()];
        if kind == TokenKind::Word && word == b"obj" && self.peek() == Some(b'<') {
            while self.peek().is_some_and(|c| c != b'>' && !is_space(c)) {
                self.bump();
            }
            if self.peek() == Some(b'>') {
                self.bump();
            }
            word = &start[..start.len() - self.rest_.len()];
        }
        self.current_.kind = kind;
        self.current_.text = start.as_ptr();
        self.current_.length = word.len() as u32;
        self.current_.name = crate::compat::cpp_try!(names.intern_bytes(word));
        Ok(())
    }

    fn scan_number(&mut self) {
        let start = self.position();
        // end_ - position_ > 1 && position_[0] == '0' && position_[1] in xX
        let hex = matches!(self.rest_.as_slice(), [b'0', b'x' | b'X', ..]);
        while let Some(c) = self.peek() {
            let exponent = if hex {
                c == b'p' || c == b'P'
            } else {
                c == b'e' || c == b'E'
            };
            if exponent && matches!(self.rest_.as_slice().get(1), Some(b'+' | b'-')) {
                // position_ += 2
                self.bump();
                self.bump();
            } else if is_alnum(c) || c == b'.' {
                self.bump();
            } else {
                break;
            }
        }
        self.current_.kind = TokenKind::Number;
        self.current_.text = start;
        self.current_.length = (self.position().addr() - start.addr()) as u32;
    }

    fn scan_decimal(
        position: &mut std::slice::Iter<'_, u8>,
        line: &mut u32,
        value: &mut u64,
    ) -> bool {
        Self::skip_space(position, line);
        let start = position.as_slice();
        *value = 0;
        let mut overflow = false;
        while let Some(&c) = position.as_slice().first()
            && is_digit(c)
        {
            if *value > (u64::MAX - 9) / 10 {
                overflow = true;
            }
            *value = value.wrapping_mul(10).wrapping_add(u64::from(c - b'0'));
            position.next();
        }
        if position.as_slice().as_ptr() == start.as_ptr() {
            return false;
        }
        if overflow || start[0] == b'0' {
            *value = 0;
        }
        true
    }

    fn scan_debug(&mut self, names: &mut NameTable) -> Result<(), StringError> {
        self.current_.kind = TokenKind::Invalid;
        self.current_.problem = Some(&c"malformed !dbg(file, line, column) location");
        // end_ - position_ < 4 || memcmp(position_, "!dbg", 4) != 0
        if !self.rest_.as_slice().starts_with(b"!dbg") {
            self.bump();
            self.current_.problem = Some(&c"unexpected character");
            return Ok(());
        }
        self.rest_ = self.rest_.as_slice()[4..].iter();
        Self::skip_space(&mut self.rest_, &mut self.line_);
        if self.peek() != Some(b'(') {
            return Ok(());
        }
        self.bump();
        Self::skip_space(&mut self.rest_, &mut self.line_);
        let file = self.rest_.as_slice();
        while self.peek().is_some_and(is_file_char) {
            self.bump();
        }
        let length = self.position().addr() - file.as_ptr().addr();
        if length == 0 {
            return Ok(());
        }
        self.current_.debug_file = crate::compat::cpp_try!(names.intern_bytes(&file[..length]));
        for field in 0..2 {
            Self::skip_space(&mut self.rest_, &mut self.line_);
            if self.peek() != Some(b',') {
                return Ok(());
            }
            self.bump();
            if !Self::scan_decimal(
                &mut self.rest_,
                &mut self.line_,
                if field == 0 {
                    &mut self.current_.debug_line
                } else {
                    &mut self.current_.debug_column
                },
            ) {
                return Ok(());
            }
        }
        Self::skip_space(&mut self.rest_, &mut self.line_);
        self.current_.debug_scope = 0;
        if self.peek() == Some(b',') {
            self.bump();
            if !Self::scan_decimal(
                &mut self.rest_,
                &mut self.line_,
                &mut self.current_.debug_scope,
            ) {
                return Ok(());
            }
            Self::skip_space(&mut self.rest_, &mut self.line_);
        }
        if self.peek() != Some(b')') {
            return Ok(());
        }
        self.bump();
        self.current_.kind = TokenKind::Debug;
        self.current_.problem = None;
        Ok(())
    }
    fn scan_string(&mut self, names: &mut NameTable) -> Result<(), StringError> {
        self.bump();
        let mut decoded = ByteString::new();
        while let Some(mut c) = self.peek()
            && c != b'"'
            && c != b'\n'
        {
            self.bump();
            if c == 0 {
                self.current_.kind = TokenKind::Invalid;
                self.current_.problem = Some(&c"null byte in quoted name");
                return Ok(());
            }
            if c == b'\\' {
                let Some(escaped) = self.peek() else {
                    break;
                };
                c = escaped;
                self.bump();
                if c == b'n' {
                    c = b'\n';
                } else if c == b't' {
                    c = b'\t';
                } else if c == b'r' {
                    c = b'\r';
                } else if c != b'\\' && c != b'"' {
                    self.current_.kind = TokenKind::Invalid;
                    self.current_.problem = Some(&c"invalid escape in debug name");
                    return Ok(());
                }
            }
            crate::compat::cpp_try!(decoded.push_back(c));
        }
        if self.peek() != Some(b'"') {
            self.current_.kind = TokenKind::Invalid;
            self.current_.problem = Some(&c"unterminated debug name");
            return Ok(());
        }
        self.bump();
        self.current_.kind = TokenKind::String;
        self.current_.length = (self.position().addr() - self.current_.text.addr()) as u32;
        self.current_.name = if decoded.is_empty() {
            0
        } else {
            crate::compat::cpp_try!(names.intern_bytes(decoded.as_bytes()))
        };
        Ok(())
    }
}
