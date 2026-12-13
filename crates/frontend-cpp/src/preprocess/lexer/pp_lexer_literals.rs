//! Translation of dev/src/preprocess/lexer/pp_lexer_literals.cpp.

use super::char_classes_h::*;
use super::pp_lexer_h::{PPLexer, UniversalCharacterName};
use super::pp_token_h::*;
use super::source_buffer_h::{SourceError, SourceFailure};
use super::translation_reader_h::{SourceChar, TranslationReader, kEndOfSource};
use crate::compat::byte_string::ByteString;

fn IsSimpleEscapeChar(c: i32) -> bool {
    matches!(
        c,
        0x27 | 0x22 | 0x3F | 0x5C | 0x61 | 0x62 | 0x66 | 0x6E | 0x72 | 0x74 | 0x76
    )
}

const kMaxRawStringDelimiterChars: usize = 16;

struct RawStringExtent {
    end: u32,
    verbatim: bool,
}

fn IsMappedByte(c: SourceChar) -> bool {
    c.code_point >= 0x80 && c.end.wrapping_sub(c.begin) == 1
}

fn ScanRawString(
    reader: &TranslationReader<'_, '_>,
    token_begin: u32,
    begin: u32,
) -> Result<RawStringExtent, SourceFailure> {
    let mut delimiter = [0i32; kMaxRawStringDelimiterChars];
    let mut delimiter_chars = 0;
    let mut verbatim = true;
    let mut c = crate::compat::cpp_try!(reader.raw(begin));
    while c.code_point != b'(' as i32 {
        if c.code_point == kEndOfSource {
            return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                SourceError::new(
                    token_begin,
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"unterminated raw string literal")
                            .map_err(SourceFailure::String)
                    )
                    .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)
            )));
        }
        if !IsRawStringDelimiterChar(c.code_point) {
            return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                SourceError::new(
                    c.begin,
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"invalid raw string delimiter")
                            .map_err(SourceFailure::String)
                    )
                    .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)
            )));
        }
        if delimiter_chars == kMaxRawStringDelimiterChars {
            return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                SourceError::new(
                    c.begin,
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"raw string delimiter is too long")
                            .map_err(SourceFailure::String)
                    )
                    .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)
            )));
        }
        delimiter[delimiter_chars] = c.code_point;
        delimiter_chars += 1;
        verbatim = verbatim && !IsMappedByte(c);
        c = crate::compat::cpp_try!(reader.raw(c.end));
    }
    loop {
        c = crate::compat::cpp_try!(reader.raw(c.end));
        if c.code_point == kEndOfSource {
            return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                SourceError::new(
                    token_begin,
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"unterminated raw string literal")
                            .map_err(SourceFailure::String)
                    )
                    .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)
            )));
        }
        verbatim = verbatim && !IsMappedByte(c);
        if c.code_point != b')' as i32 {
            continue;
        }
        let mut close = c;
        let mut matched = 0;
        while matched <= delimiter_chars {
            close = crate::compat::cpp_try!(reader.raw(close.end));
            if close.code_point
                != (if matched < delimiter_chars {
                    delimiter[matched]
                } else {
                    b'"' as i32
                })
            {
                break;
            }
            verbatim = verbatim && !IsMappedByte(close);
            matched += 1;
        }
        if matched > delimiter_chars {
            return Ok(RawStringExtent {
                end: close.end,
                verbatim,
            });
        }
    }
}

impl PPLexer<'_, '_> {
    pub(crate) fn lex_quoted_literal(
        &mut self,
        plain: PPTokenKind,
        user_defined: PPTokenKind,
    ) -> Result<LexedPPToken<'_>, SourceFailure> {
        let opening = self.cur_;
        let quote = opening.code_point;
        crate::compat::cpp_try!(self.take(self.cur_));
        loop {
            let c = self.cur_.code_point;
            if c == quote {
                crate::compat::cpp_try!(self.take(self.cur_));
                return self.finish_literal(plain, user_defined);
            }
            if c == b'\n' as i32 || c == kEndOfSource {
                if !self.lone_quotes_ || opening.begin != self.token_begin_ {
                    return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                        SourceError::new(
                            self.token_begin_,
                            crate::compat::cpp_try!(
                                ByteString::from_bytes(b"unterminated quoted literal")
                                    .map_err(SourceFailure::String)
                            )
                            .as_bytes(),
                        )
                        .map_err(SourceFailure::Allocation)
                    )));
                }
                self.cur_ = opening;
                self.start_token();
                crate::compat::cpp_try!(self.take(self.cur_));
                return Ok(self.finish(PPTokenKind::NonWhitespaceCharacter, kNoPunctuator));
            }
            if c == b'\\' as i32 {
                crate::compat::cpp_try!(
                    self.lex_escape_sequence(self.c_source_ && plain == PPTokenKind::StringLiteral)
                );
            } else {
                crate::compat::cpp_try!(self.take(self.cur_));
            }
        }
    }

    fn lex_escape_sequence(&mut self, c_string: bool) -> Result<(), SourceFailure> {
        let backslash = self.cur_;
        let introducer = crate::compat::cpp_try!(self.peek_after(backslash));
        let c = introducer.code_point;
        if IsSimpleEscapeChar(c) || (self.gnu_escapes_ && (c == b'e' as i32 || c == b'E' as i32)) {
            crate::compat::cpp_try!(self.take(backslash));
            crate::compat::cpp_try!(self.take(introducer));
            return Ok(());
        }
        if c_string && c != kEndOfSource && c != b'\n' as i32 {
            let mut ucn = UniversalCharacterName::default();
            if (c == b'u' as i32 || c == b'U' as i32)
                && self.read_universal_character_name(backslash, &mut ucn)?
            {
                let value = ucn.value as i32;
                if IsControlCharacter(value) || IsBasicSourceCharacter(value) {
                    *self.token_.spelling_flags_mut() |= kC23LiteralUcn;
                }
                if ucn.end - backslash.begin == u32::from(ucn.length) {
                    self.append_source_bytes(backslash.begin, ucn.end)?;
                    self.cur_ = self.reader_.logical(ucn.end, false)?;
                    return Ok(());
                }
            }
            self.take(backslash)?;
            self.take(introducer)?;
            return Ok(());
        }
        if IsOctalDigit(c) {
            crate::compat::cpp_try!(self.take(backslash));
            let mut digits = 0;
            while digits < 3 && IsOctalDigit(self.cur_.code_point) {
                crate::compat::cpp_try!(self.take(self.cur_));
                digits += 1;
            }
            return Ok(());
        }
        if c == b'x' as i32 {
            crate::compat::cpp_try!(self.take(backslash));
            crate::compat::cpp_try!(self.take(introducer));
            if !IsHexDigit(self.cur_.code_point) {
                return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                    SourceError::new(
                        backslash.begin,
                        crate::compat::cpp_try!(
                            ByteString::from_bytes(b"hex escape has no digits")
                                .map_err(SourceFailure::String)
                        )
                        .as_bytes(),
                    )
                    .map_err(SourceFailure::Allocation)
                )));
            }
            while IsHexDigit(self.cur_.code_point) {
                crate::compat::cpp_try!(self.take(self.cur_));
            }
            return Ok(());
        }
        if c == b'u' as i32 || c == b'U' as i32 {
            crate::compat::cpp_try!(self.lex_literal_universal_character_name(backslash));
            return Ok(());
        }
        if self.conditional_escapes_ && c != kEndOfSource && c != b'\n' as i32 {
            self.take(backslash)?;
            self.take(introducer)?;
            return Ok(());
        }
        Err(SourceFailure::Lexical(crate::compat::cpp_try!(
            SourceError::new(
                backslash.begin,
                crate::compat::cpp_try!(
                    ByteString::from_bytes(b"invalid escape sequence")
                        .map_err(SourceFailure::String)
                )
                .as_bytes(),
            )
            .map_err(SourceFailure::Allocation)
        )))
    }

    fn lex_literal_universal_character_name(
        &mut self,
        backslash: SourceChar,
    ) -> Result<(), SourceFailure> {
        let mut ucn = UniversalCharacterName::default();
        if !crate::compat::cpp_try!(self.read_universal_character_name(backslash, &mut ucn)) {
            return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                SourceError::new(
                    backslash.begin,
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"invalid escape sequence")
                            .map_err(SourceFailure::String)
                    )
                    .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)
            )));
        }
        if !IsUniversalCharacterValue(ucn.value) {
            return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                SourceError::new(
                    backslash.begin,
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"invalid universal character value")
                            .map_err(SourceFailure::String)
                    )
                    .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)
            )));
        }
        let value = ucn.value as i32;
        if IsControlCharacter(value) || IsBasicSourceCharacter(value) {
            if self.c_source_ {
                *self.token_.spelling_flags_mut() |= kC23LiteralUcn;
            }
            crate::compat::cpp_try!(self.take(backslash));
            while self.cur_.begin < ucn.end {
                crate::compat::cpp_try!(self.take(self.cur_));
            }
            return Ok(());
        }
        self.take_ucn(
            &ucn,
            SourceChar {
                code_point: value,
                begin: ucn.begin,
                end: ucn.end,
            },
        )
    }

    fn finish_literal(
        &mut self,
        plain: PPTokenKind,
        user_defined: PPTokenKind,
    ) -> Result<LexedPPToken<'_>, SourceFailure> {
        if self.c_source_ || !crate::compat::cpp_try!(self.take_identifier_start()) {
            return Ok(self.finish(plain, kNoPunctuator));
        }
        while crate::compat::cpp_try!(self.take_identifier_continue()) {}
        Ok(self.finish(user_defined, kNoPunctuator))
    }

    pub(crate) fn lex_raw_string_literal(&mut self) -> Result<LexedPPToken<'_>, SourceFailure> {
        crate::compat::cpp_try!(self.append(self.cur_));
        let begin = self.cur_.end;
        let extent =
            crate::compat::cpp_try!(ScanRawString(&self.reader_, self.token_begin_, begin,));
        if extent.verbatim {
            crate::compat::cpp_try!(self.append_source_bytes(begin, extent.end));
        } else {
            let mut offset = begin;
            while offset < extent.end {
                let c = crate::compat::cpp_try!(self.reader_.raw(offset));
                crate::compat::cpp_try!(self.append(c));
                offset = c.end;
            }
        }
        self.cur_ = crate::compat::cpp_try!(self.reader_.logical(extent.end, false));
        self.finish_literal(
            PPTokenKind::StringLiteral,
            PPTokenKind::UserDefinedStringLiteral,
        )
    }

    pub(crate) fn try_lex_header_name(&mut self) -> Result<bool, SourceFailure> {
        let close = if self.cur_.code_point == b'<' as i32 {
            b'>' as i32
        } else {
            b'"' as i32
        };
        let mut c = crate::compat::cpp_try!(self.peek_after(self.cur_));
        if c.code_point == close {
            return Ok(false);
        }
        while c.code_point != close {
            if c.code_point == b'\n' as i32 || c.code_point == kEndOfSource {
                return Ok(false);
            }
            c = crate::compat::cpp_try!(self.peek_after(c));
        }
        let end = c.end;
        while self.cur_.begin < end {
            let mut ucn = UniversalCharacterName::default();
            if self.cur_.code_point == b'\\' as i32
                && !self.c_source_
                && crate::compat::cpp_try!(self.read_universal_character_name(self.cur_, &mut ucn))
            {
                crate::compat::cpp_try!(
                    self.take(crate::compat::cpp_try!(self.ucn_outside_literal(&ucn)))
                );
            } else {
                crate::compat::cpp_try!(self.take(self.cur_));
            }
        }
        Ok(true)
    }
}
