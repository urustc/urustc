//! Translation of dev/src/preprocess/lexer/pp_lexer.cpp.

use super::char_classes_h::*;
use super::identifier_h::{CharacterProperties, NfcCheck, Properties};
use super::pp_lexer_h::{DirectiveContext, PPLexer, PPLexerOptions, UniversalCharacterName};
use super::pp_token_cursor_h::{PPTokenCursor, PPTokenCursorBase};
use super::pp_token_h::*;
use super::source_buffer_h::{SourceBuffer, SourceError, SourceFailure};
use super::source_language_h::CEdition;
use super::token_kind_h::TokenKind;
use super::token_spelling_h::TokenSpelling;
use super::translation_reader_h::{SourceChar, TranslationReader, kEndOfSource};
use super::utf8_h::{AppendUtf8, Utf8EncodedLength};
use crate::compat::byte_string::ByteString;
use std::cell::Cell;

// The frozen ByteClass table; C++ zero-initializes its remaining entries.
const kIdentifierByte: u8 = 1;
const kSpaceByte: u8 = 2;
const kLineCommentByte: u8 = 4;
const kBlockCommentByte: u8 = 8;
const kPlainLineByte: u8 = 16;
const kDigitByte: u8 = 32;
const kNoOffset: u32 = !0;
// The byte scans stop at the NUL that ends every source image: its class has
// none of the identifier, space, plain-line, or digit bits.
const _: () =
    assert!(kByteClasses[0] & (kIdentifierByte | kSpaceByte | kPlainLineByte | kDigitByte) == 0);
const _: () = {
    let mut b = 0usize;
    while b < 256 {
        let is_digit = b >= b'0' as usize && b <= b'9' as usize;
        assert!(((kByteClasses[b] & kDigitByte) != 0) == is_digit);
        b += 1;
    }
};
const kByteClasses: [u8; 256] = [
    12, 28, 28, 28, 28, 28, 28, 28, 28, 30, 8, 30, 30, 30, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
    28, 28, 28, 28, 28, 28, 28, 28, 30, 28, 12, 28, 28, 28, 28, 12, 28, 28, 20, 28, 28, 28, 28, 12,
    61, 61, 61, 61, 61, 61, 61, 61, 61, 61, 28, 28, 28, 28, 28, 0, 28, 29, 29, 29, 29, 29, 29, 29,
    29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 28, 0, 28, 28, 29,
    28, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29, 29,
    29, 29, 29, 28, 28, 28, 28, 28, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

impl<'a, 's> PPLexer<'a, 's> {
    pub fn new(
        source: &'a SourceBuffer,
        options: &PPLexerOptions<'s>,
    ) -> Result<Self, SourceFailure> {
        let cursor_base_ = PPTokenCursorBase;
        let reader_ = TranslationReader::new(
            source,
            !options.token_text,
            options.crlf_splices,
            options.spaced_splice_offsets,
        );
        let cur_ = crate::compat::cpp_try!(reader_.logical(source.begin_offset(), false));
        Ok(Self {
            vtable_slot_: 0,
            source_: source,
            reader_,
            cur_,
            token_: PPTokenSlot::new(PPTokenKind(0)),
            scratch_: ByteString::new(),
            macro_spelling_: None,
            token_begin_: 0,
            clean_end_: 0,
            token_end_: 0,
            base_: options.location_base,
            dirty_: false,
            header_names_on_request_: options.header_names_on_request,
            binary_exponents_: options.binary_exponents,
            legacy_comment_bytes_: options.legacy_comment_bytes,
            lone_quotes_: options.lone_quotes,
            c_source_: options.c_source,
            assembler_: options.assembler,
            unicode_literal_prefixes_: options.unicode_literal_prefixes,
            c_edition_: options.c_edition,
            line_comments_: options.line_comments,
            digraphs_: options.digraphs,
            digit_separators_: options.digit_separators,
            utf8_character_literals_: options.cxx_edition >= 17,
            cxx20_: options.cxx_edition >= 20,
            gnu_escapes_: options.gnu_escapes,
            keyword_macros_: options.keyword_macros,
            conditional_escapes_: options.conditional_escapes,
            dollar_identifiers_: options.dollar_identifiers,
            context_: Cell::new(if options.header_names_on_request {
                DirectiveContext::Other
            } else {
                DirectiveContext::LineStart
            }),
            cursor_base_,
        })
    }
}

impl PPTokenCursor for PPLexer<'_, '_> {
    #[inline(always)]
    fn next(&mut self) -> Result<&PPToken, SourceFailure> {
        self.next_token::<false>().map(|lexed| lexed.token())
    }
}

impl PPLexer<'_, '_> {
    /// PPTokenCursor::next, lending the token with its spelling.
    #[inline(always)]
    pub fn next_lexed(&mut self) -> Result<LexedPPToken<'_>, SourceFailure> {
        self.next_token::<false>()
    }

    pub fn next_retaining_comments(&mut self) -> Result<LexedPPToken<'_>, SourceFailure> {
        self.next_token::<true>()
    }

    #[inline(always)]
    fn next_token<const KEEP_COMMENTS: bool>(&mut self) -> Result<LexedPPToken<'_>, SourceFailure> {
        self.start_token();
        let c = self.cur_.code_point;
        if c == kEndOfSource {
            return Ok(self.finish_empty(PPTokenKind::EndOfFile));
        }
        if c == b'\n' as i32 {
            crate::compat::cpp_try!(self.skip(self.cur_));
            return Ok(self.finish_empty(PPTokenKind::NewLine));
        }
        if (IsHorizontalWhitespace(c) || c == b'/' as i32)
            && crate::compat::cpp_try!(self.skip_whitespace_sequence::<KEEP_COMMENTS>())
        {
            if KEEP_COMMENTS && self.clean_end_ != self.token_begin_ {
                return Ok(self.finish(PPTokenKind::Comment, kNoPunctuator));
            }
            return Ok(self.finish_empty(PPTokenKind::WhitespaceSequence));
        }
        if self.context_.get() == DirectiveContext::AfterInclude
            && (c == b'<' as i32 || c == b'"' as i32)
            && crate::compat::cpp_try!(self.try_lex_header_name())
        {
            return Ok(self.finish(PPTokenKind::HeaderName, kNoPunctuator));
        }
        if c >= 0x80 {
            if self.c_edition_ == CEdition::C23 {
                return self.lex_c23_identifier(self.cur_, None);
            }
            if IsIdentifierStart(c, self.c_edition_ == CEdition::C99) {
                return self.lex_identifier_or_prefixed_literal();
            }
        } else if IsAsciiNondigit(c) || (c == b'$' as i32 && self.dollar_identifiers_) {
            return self.lex_identifier_or_prefixed_literal();
        }
        if IsAsciiDigit(c)
            || (c == b'.' as i32
                && IsAsciiDigit(crate::compat::cpp_try!(self.peek_after(self.cur_)).code_point))
        {
            return self.lex_pp_number();
        }
        if c == b'\'' as i32 {
            return self.lex_quoted_literal(
                PPTokenKind::CharacterLiteral,
                PPTokenKind::UserDefinedCharacterLiteral,
            );
        }
        if c == b'"' as i32 {
            return self.lex_quoted_literal(
                PPTokenKind::StringLiteral,
                PPTokenKind::UserDefinedStringLiteral,
            );
        }
        if c == b'\\' as i32 {
            return self.lex_backslash();
        }
        let punctuator = crate::compat::cpp_try!(self.try_lex_punctuator());
        if punctuator != 0 {
            return Ok(self.finish(PPTokenKind::PreprocessingOpOrPunc, punctuator));
        }
        crate::compat::cpp_try!(self.take(self.cur_));
        Ok(self.finish(PPTokenKind::NonWhitespaceCharacter, kNoPunctuator))
    }
}

impl PPLexer<'_, '_> {
    pub(crate) fn start_token(&mut self) {
        self.token_begin_ = self.cur_.begin;
        self.clean_end_ = self.cur_.begin;
        self.token_end_ = self.cur_.begin;
        self.dirty_ = false;
        *self.token_.spelling_flags_mut() = 0;
    }

    pub(crate) fn make_dirty(&mut self) -> Result<(), SourceFailure> {
        if self.dirty_ {
            return Ok(());
        }
        self.dirty_ = true;
        crate::compat::cpp_try!(
            self.scratch_
                .assign(
                    self.reader_
                        .bytes_
                        .get(self.token_begin_ as usize..self.clean_end_ as usize)
                        .unwrap_or(&[])
                )
                .map_err(SourceFailure::String)
        );
        Ok(())
    }

    #[inline(never)]
    pub(crate) fn append_translated(&mut self, c: SourceChar) -> Result<(), SourceFailure> {
        crate::compat::cpp_try!(self.make_dirty());
        AppendUtf8(&mut self.scratch_, c.code_point as u32).map_err(SourceFailure::String)
    }

    pub(crate) fn append_source_bytes(
        &mut self,
        begin: u32,
        end: u32,
    ) -> Result<(), SourceFailure> {
        if !self.dirty_ && begin == self.clean_end_ {
            self.clean_end_ = end;
        } else {
            crate::compat::cpp_try!(self.make_dirty());
            crate::compat::cpp_try!(
                self.scratch_
                    .append(
                        self.reader_
                            .bytes_
                            .get(begin as usize..end as usize)
                            .unwrap_or(&[])
                    )
                    .map_err(SourceFailure::String)
            );
        }
        self.token_end_ = end;
        Ok(())
    }

    fn spelling_is(&self, text: &[u8]) -> bool {
        // Only update_directive_context calls this, from finish just before
        // it publishes the token's spelling: the current source or scratch
        // extent current_spelling reads. Comparing that extent with `text`
        // is the C++ test of the published length and bytes.
        self.current_spelling().0 == text
    }

    // The C++ stores the spelling and length before it updates the
    // directive context. Here the update runs first and the spelling is
    // published after it: the update reads the head and the current spelling
    // extent (spelling_is), which is exactly what is then published, and
    // writes only context_, so no value anyone reads changes.
    #[inline(always)]
    pub(crate) fn finish(&mut self, kind: PPTokenKind, punctuator: u8) -> LexedPPToken<'_> {
        self.token_.set_head(
            kind,
            punctuator,
            self.base_.wrapping_add(self.token_begin_),
            self.base_.wrapping_add(self.token_end_),
        );
        self.update_directive_context(kind);
        let spelling = if self.dirty_ {
            self.scratch_.as_bytes()
        } else {
            // token_begin_ <= clean_end_ <= size: a clean run only extends
            // over source bytes the reader returned. Outside that the C++
            // reads outside the image.
            &self.reader_.bytes_[self.token_begin_ as usize..self.clean_end_ as usize]
        };
        self.token_.publish(spelling)
    }

    #[inline(always)]
    pub(crate) fn finish_empty(&mut self, kind: PPTokenKind) -> LexedPPToken<'_> {
        self.token_.set_head(
            kind,
            kNoPunctuator,
            self.base_.wrapping_add(self.token_begin_),
            self.base_.wrapping_add(self.token_end_),
        );
        self.update_directive_context(kind);
        // An empty spelling still points at token_begin_ in the source image.
        let begin = self.token_begin_ as usize;
        self.token_.publish(&self.reader_.bytes_[begin..begin])
    }

    fn update_directive_context(&self, kind: PPTokenKind) {
        if self.header_names_on_request_ {
            if kind != PPTokenKind::WhitespaceSequence {
                self.context_.set(DirectiveContext::Other);
            }
            return;
        }
        match kind {
            PPTokenKind::WhitespaceSequence => (),
            PPTokenKind::NewLine => {
                self.context_.set(DirectiveContext::LineStart);
            }
            PPTokenKind::PreprocessingOpOrPunc => {
                self.context_.set(
                    if self.context_.get() == DirectiveContext::LineStart
                        && self.token_.record().punctuator == kHashPunctuator
                    {
                        DirectiveContext::AfterHash
                    } else {
                        DirectiveContext::Other
                    },
                );
            }
            PPTokenKind::Identifier => {
                self.context_.set(
                    if self.context_.get() == DirectiveContext::AfterHash
                        && (self.spelling_is(b"include") || self.spelling_is(b"include_next"))
                    {
                        DirectiveContext::AfterInclude
                    } else {
                        DirectiveContext::Other
                    },
                );
            }
            _ => {
                self.context_.set(DirectiveContext::Other);
            }
        }
    }

    fn skip_whitespace_sequence<const KEEP_COMMENTS: bool>(
        &mut self,
    ) -> Result<bool, SourceFailure> {
        loop {
            if IsHorizontalWhitespace(self.cur_.code_point) {
                let (cursor, byte, classification) =
                    self.source_
                        .scan_classified(self.cur_.end as usize, &kByteClasses, kSpaceByte);
                let end = cursor as u32;
                self.token_end_ = end;
                self.cur_ = if classification != 0 && byte != 0 {
                    SourceChar {
                        code_point: i32::from(byte),
                        begin: end,
                        end: end + 1,
                    }
                } else {
                    self.reader_.logical(end, false)?
                };
                continue;
            }
            if self.cur_.code_point != b'/' as i32 {
                return Ok(self.token_end_ != self.token_begin_);
            }
            let second = self.peek_after(self.cur_)?;
            let line_comment = second.code_point == b'/' as i32 && self.line_comments_;
            if !line_comment && second.code_point != b'*' as i32 {
                return Ok(self.token_end_ != self.token_begin_);
            }
            if KEEP_COMMENTS && self.token_end_ != self.token_begin_ {
                return Ok(true);
            }
            if line_comment {
                self.skip_comment(second)?;
                while self.cur_.code_point != b'\n' as i32 && self.cur_.code_point != kEndOfSource {
                    self.skip_comment_bytes(false)?;
                }
            } else {
                self.skip_comment(second)?;
                self.skip_block_comment()?;
            }
            if KEEP_COMMENTS {
                self.clean_end_ = self.token_end_;
                return Ok(true);
            }
        }
    }

    fn plain_line_end(&self, mut at: u32) -> Result<u32, SourceFailure> {
        let text = self.reader_.bytes_;
        loop {
            let (cursor, byte, _) =
                self.source_
                    .scan_classified(at as usize, &kByteClasses, kPlainLineByte);
            at = cursor as u32;
            if byte == b'\n' {
                return Ok(at);
            }
            let next = text.get(at as usize + 1).copied().unwrap_or(0);
            if byte != b'/' || next == b'*' {
                return Ok(kNoOffset);
            }
            if next != b'/' || !self.line_comments_ {
                at += 1;
                continue;
            }
            let found = text
                .get(at as usize..self.reader_.size_ as usize)
                .and_then(|s| s.iter().position(|&b| b == b'\n'));
            let Some(found) = found else {
                return Ok(kNoOffset);
            };
            let last = at + found as u32;
            if self.legacy_comment_bytes_ {
                return if self.reader_.spliced_new_line(at + 2, last, false)? {
                    Ok(kNoOffset)
                } else {
                    Ok(last)
                };
            }
            for &b in text.get((at + 2) as usize..last as usize).unwrap_or(&[]) {
                if kByteClasses[b as usize] == 0 {
                    return Ok(kNoOffset);
                }
            }
            return Ok(last);
        }
    }

    pub fn skip_plain_lines(&mut self) -> Result<(), SourceFailure> {
        let mut at = self.cur_.begin;
        loop {
            let (cursor, byte, _) =
                self.source_
                    .scan_classified(at as usize, &kByteClasses, kSpaceByte);
            if byte == b'#' || byte == b'%' {
                break;
            }
            let end = self.plain_line_end(cursor as u32)?;
            if end == kNoOffset {
                break;
            }
            at = end + 1;
        }
        if at == self.cur_.begin {
            return Ok(());
        }
        self.cur_ = self.reader_.logical(at, false)?;
        self.update_directive_context(PPTokenKind::NewLine);
        Ok(())
    }

    pub fn skip_plain_line_rest(&mut self) -> Result<bool, SourceFailure> {
        let end = self.plain_line_end(self.cur_.begin)?;
        if end == kNoOffset {
            return Ok(false);
        }
        self.cur_ = self.reader_.logical(end, false)?;
        Ok(true)
    }

    #[inline(always)]
    pub fn skip_space(&mut self) -> Result<u8, SourceFailure> {
        let c = self.cur_.code_point;
        if IsHorizontalWhitespace(c) {
            let end = self.cur_.end;
            if end < self.reader_.size_
                && let Some(&next) = self.reader_.bytes_.get(end as usize)
                && next.is_ascii()
                && !matches!(next, b'\n' | b'/' | b'\\' | b'?')
                && (kByteClasses[next as usize] & kSpaceByte) == 0
            {
                // The original whitespace scan stops at end, and logical()
                // returns this physical byte without translating it.
                self.start_token();
                self.token_end_ = end;
                self.cur_ = SourceChar {
                    code_point: i32::from(next),
                    begin: end,
                    end: end + 1,
                };
                return Ok(kLeadingSpace);
            }
        } else if c != i32::from(b'\n') && c != i32::from(b'/') {
            return Ok(0);
        }
        self.skip_space_slow()
    }

    #[inline(never)]
    fn skip_space_slow(&mut self) -> Result<u8, SourceFailure> {
        let mut flags = 0;
        loop {
            let c = self.cur_.code_point;
            if c == b'\n' as i32 {
                self.cur_ = self.reader_.logical(self.cur_.end, false)?;
                flags |= kLeadingSpace | kStartOfLine;
                continue;
            }
            if !IsHorizontalWhitespace(c) && c != b'/' as i32 {
                break;
            }
            self.start_token();
            if !self.skip_whitespace_sequence::<false>()? {
                break;
            }
            flags |= kLeadingSpace;
        }
        if (flags & kStartOfLine) != 0 {
            self.update_directive_context(PPTokenKind::NewLine);
        }
        Ok(flags)
    }

    fn skip_comment_bytes(&mut self, block: bool) -> Result<(), SourceFailure> {
        let text = self.reader_.bytes_;
        let size = self.reader_.size_;
        let mut end = self.cur_.end;
        if self.legacy_comment_bytes_ {
            loop {
                let found = text.get(end as usize..size as usize).and_then(|s| {
                    s.iter()
                        .position(|&b| b == if block { b'*' } else { b'\n' })
                });
                let last = found.map_or(size, |n| end + n as u32);
                if block || found.is_none() || !self.reader_.spliced_new_line(end, last, true)? {
                    self.token_end_ = last;
                    self.cur_ = self.reader_.logical(last, true)?;
                    return Ok(());
                }
                end = last + 1;
            }
        }
        let wanted = if block {
            kBlockCommentByte
        } else {
            kLineCommentByte
        };
        let rest = text.get(end as usize..size as usize).unwrap_or(&[]);
        for &byte in rest {
            if (kByteClasses[byte as usize] & wanted) == 0 {
                break;
            }
            end += 1;
        }
        self.token_end_ = end;
        self.cur_ = self.reader_.logical(end, false)?;
        Ok(())
    }

    fn skip_block_comment(&mut self) -> Result<(), SourceFailure> {
        loop {
            if self.cur_.code_point == kEndOfSource {
                return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                    SourceError::new(
                        self.token_begin_,
                        crate::compat::cpp_try!(
                            ByteString::from_bytes(b"unterminated block comment")
                                .map_err(SourceFailure::String)
                        )
                        .as_bytes(),
                    )
                    .map_err(SourceFailure::Allocation)
                )));
            }
            if self.cur_.code_point != b'*' as i32 {
                self.skip_comment_bytes(true)?;
                continue;
            }
            self.skip_comment(self.cur_)?;
            if self.cur_.code_point == b'/' as i32 {
                crate::compat::cpp_try!(self.skip(self.cur_));
                return Ok(());
            }
        }
    }

    pub(crate) fn read_universal_character_name(
        &self,
        backslash: SourceChar,
        ucn: &mut UniversalCharacterName,
    ) -> Result<bool, SourceFailure> {
        let mut c = crate::compat::cpp_try!(self.peek_after(backslash));

        let digits = if c.code_point == b'u' as i32 {
            4
        } else if c.code_point == b'U' as i32 {
            8
        } else {
            return Ok(false);
        };
        ucn.spelling[0] = b'\\';
        ucn.spelling[1] = c.code_point as u8;
        let mut value: u32 = 0;
        for i in 0..digits {
            c = crate::compat::cpp_try!(self.peek_after(c));
            if !IsHexDigit(c.code_point) {
                return Ok(false);
            }
            ucn.spelling[i + 2] = c.code_point as u8;
            value = (value << 4) | HexDigitValue(c.code_point) as u32;
        }
        ucn.length = (digits + 2) as u8;
        ucn.value = value;
        ucn.begin = backslash.begin;
        ucn.end = c.end;
        Ok(true)
    }

    pub(crate) fn take_ucn(
        &mut self,
        ucn: &UniversalCharacterName,
        decoded: SourceChar,
    ) -> Result<(), SourceFailure> {
        if let Some(scratch) = self.macro_spelling_ {
            self.make_dirty()?;
            let mut scratch = scratch.borrow_mut();
            if self.token_.record().spelling_flags & kWrittenMacroSpelling == 0 {
                *self.token_.spelling_flags_mut() |= kWrittenMacroSpelling;
                scratch.text.erase_suffix(0);
                scratch.normalized_prefix = 0;
            }
            let prefix = scratch.normalized_prefix;
            scratch
                .text
                .append(&self.scratch_.as_bytes()[prefix..])
                .map_err(SourceFailure::String)?;
            scratch
                .text
                .append(&ucn.spelling[..ucn.length as usize])
                .map_err(SourceFailure::String)?;
            scratch.normalized_prefix =
                self.scratch_.len() + Utf8EncodedLength(decoded.code_point as u32) as usize;
        }
        self.take(decoded)
    }

    /// The spelling remains readable until the producer next changes the
    /// capture buffer or its owner is dropped, as for the token spelling.
    pub fn written_macro_spelling(&mut self) -> Result<TokenSpelling, SourceFailure> {
        let mut scratch = self
            .macro_spelling_
            .expect("macro spelling capture is enabled")
            .borrow_mut();
        let prefix = scratch.normalized_prefix;
        scratch
            .text
            .append(&self.scratch_.as_bytes()[prefix..])
            .map_err(SourceFailure::String)?;
        scratch.normalized_prefix = self.scratch_.len();
        Ok(TokenSpelling {
            text: scratch.text.as_bytes().as_ptr(),
            length: scratch.text.len() as u32,
        })
    }

    pub fn with_written_macro_spelling<R>(
        &mut self,
        f: impl FnOnce(&[u8]) -> R,
    ) -> Result<R, SourceFailure> {
        let mut scratch = self
            .macro_spelling_
            .expect("macro spelling capture is enabled")
            .borrow_mut();
        let prefix = scratch.normalized_prefix;
        scratch
            .text
            .append(&self.scratch_.as_bytes()[prefix..])
            .map_err(SourceFailure::String)?;
        scratch.normalized_prefix = self.scratch_.len();
        Ok(f(scratch.text.as_bytes()))
    }

    pub(crate) fn ucn_outside_literal(
        &self,
        ucn: &UniversalCharacterName,
    ) -> Result<SourceChar, SourceFailure> {
        if !IsUniversalCharacterValue(ucn.value)
            || IsControlCharacter(ucn.value as i32)
            || IsBasicSourceCharacter(ucn.value as i32)
        {
            return Err(SourceFailure::Lexical(crate::compat::cpp_try!(
                SourceError::new(
                    ucn.begin,
                    crate::compat::cpp_try!(
                        ByteString::from_bytes(b"invalid universal character value")
                            .map_err(SourceFailure::String)
                    )
                    .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)
            )));
        }
        Ok(SourceChar {
            code_point: ucn.value as i32,
            begin: ucn.begin,
            end: ucn.end,
        })
    }

    pub(crate) fn take_identifier_start(&mut self) -> Result<bool, SourceFailure> {
        let c = self.cur_.code_point;
        if c < 0x80 && c != b'\\' as i32 {
            if !IsAsciiNondigit(c) && !(c == b'$' as i32 && self.dollar_identifiers_) {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.take(self.cur_));
            return Ok(true);
        }
        self.take_identifier_start_slow()
    }

    #[cold]
    #[inline(never)]
    fn take_identifier_start_slow(&mut self) -> Result<bool, SourceFailure> {
        if self.cur_.code_point == b'\\' as i32 {
            let mut ucn = UniversalCharacterName::default();
            if self.assembler_ || !self.read_universal_character_name(self.cur_, &mut ucn)? {
                return Ok(false);
            }
            let c = crate::compat::cpp_try!(self.ucn_outside_literal(&ucn));
            if !IsIdentifierStart(c.code_point, false) {
                return Ok(false);
            }
            self.take_ucn(&ucn, c)?;
            return Ok(true);
        }
        if !IsIdentifierStart(self.cur_.code_point, false) {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.take(self.cur_));
        Ok(true)
    }

    #[inline(always)]
    pub(crate) fn take_identifier_continue(&mut self) -> Result<bool, SourceFailure> {
        let c = self.cur_.code_point;
        if c < 0x80 && c != b'\\' as i32 {
            if !IsAsciiNondigit(c)
                && !IsAsciiDigit(c)
                && !(c == b'$' as i32 && self.dollar_identifiers_)
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.take(self.cur_));
            return Ok(true);
        }
        self.take_identifier_continue_slow()
    }

    #[cold]
    #[inline(never)]
    fn take_identifier_continue_slow(&mut self) -> Result<bool, SourceFailure> {
        if self.cur_.code_point == b'\\' as i32 {
            let mut ucn = UniversalCharacterName::default();
            if self.assembler_ || !self.read_universal_character_name(self.cur_, &mut ucn)? {
                return Ok(false);
            }
            let c = crate::compat::cpp_try!(self.ucn_outside_literal(&ucn));
            if !self.is_identifier_continue(c.code_point) {
                if self.c_edition_ == CEdition::C99 {
                    let error = SourceError::new(
                        ucn.begin,
                        ByteString::from_bytes(
                            b"universal character name is outside the C99 identifier ranges",
                        )
                        .map_err(SourceFailure::String)?
                        .as_bytes(),
                    )
                    .map_err(SourceFailure::Allocation)?;
                    return Err(SourceFailure::Lexical(error));
                }
                return Ok(false);
            }
            self.take_ucn(&ucn, c)?;
            return Ok(true);
        }
        if !self.is_identifier_continue(self.cur_.code_point) {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.take(self.cur_));
        Ok(true)
    }

    #[inline(always)]
    fn is_identifier_continue(&self, code_point: i32) -> bool {
        if code_point < 0x80 {
            return IsAsciiNondigit(code_point) || IsAsciiDigit(code_point);
        }
        self.is_non_ascii_identifier_continue(code_point)
    }

    #[cold]
    #[inline(never)]
    fn is_non_ascii_identifier_continue(&self, code_point: i32) -> bool {
        if self.c_edition_ == CEdition::C23 {
            return Properties(code_point as u32).xid_continue();
        }
        IsIdentifierContinue(code_point, self.c_edition_ == CEdition::C99)
    }

    #[cold]
    #[inline(never)]
    fn finish_identifier_tail(&mut self) -> Result<(), SourceFailure> {
        if self.c_edition_ == CEdition::C23 {
            let last = if self.dirty_ {
                self.scratch_.as_bytes().last().copied().unwrap_or(0)
            } else {
                self.reader_
                    .bytes_
                    .get(self.clean_end_.wrapping_sub(1) as usize)
                    .copied()
                    .unwrap_or(0)
            };
            let mut check = NfcCheck::default();
            check
                .append(u32::from(last), CharacterProperties::default())
                .map_err(SourceFailure::Allocation)?;
            self.take_c23_identifier_tail(&mut check)
        } else {
            while self.take_identifier_continue()? {}
            Ok(())
        }
    }

    #[cold]
    #[inline(never)]
    fn lex_identifier_slow_first(&mut self, first: SourceChar) -> Result<(), SourceFailure> {
        self.append(first)?;
        self.cur_ = self.reader_.logical(first.end, false)?;
        if !self.dirty_ && self.cur_.begin == self.clean_end_ {
            let (cursor, byte, classification) = self.source_.scan_classified(
                self.clean_end_ as usize,
                &kByteClasses,
                kIdentifierByte,
            );
            let end = cursor as u32;
            if end != self.clean_end_ {
                self.clean_end_ = end;
                self.token_end_ = end;
                self.cur_ = if classification != 0 && byte != 0 {
                    SourceChar {
                        code_point: i32::from(byte),
                        begin: end,
                        end: end + 1,
                    }
                } else {
                    self.reader_.logical(end, false)?
                };
            }
            if classification != 0 && (byte != b'$' || !self.dollar_identifiers_) {
                return Ok(());
            }
        }
        self.finish_identifier_tail()
    }

    fn lex_identifier_or_prefixed_literal(&mut self) -> Result<LexedPPToken<'_>, SourceFailure> {
        let first = self.cur_;
        if first.code_point < 0x80 && first.end.wrapping_sub(first.begin) == 1 {
            let (cursor, byte, classification) =
                self.source_
                    .scan_classified(first.end as usize, &kByteClasses, kIdentifierByte);
            let end = cursor as u32;
            self.clean_end_ = end;
            self.token_end_ = end;
            self.cur_ = if classification != 0 && byte != 0 {
                SourceChar {
                    code_point: i32::from(byte),
                    begin: end,
                    end: end + 1,
                }
            } else {
                self.reader_.logical(end, false)?
            };
            if classification == 0 || (byte == b'$' && self.dollar_identifiers_) {
                self.finish_identifier_tail()?;
            }
        } else {
            self.lex_identifier_slow_first(first)?;
        }
        if self.cur_.code_point == b'"' as i32 {
            if self.is_encoding_prefix() {
                return self.lex_quoted_literal(
                    PPTokenKind::StringLiteral,
                    PPTokenKind::UserDefinedStringLiteral,
                );
            }
            if !self.c_source_ && self.is_raw_string_prefix() {
                return self.lex_raw_string_literal();
            }
        } else if self.cur_.code_point == b'\'' as i32 && self.is_character_prefix() {
            return self.lex_quoted_literal(
                PPTokenKind::CharacterLiteral,
                PPTokenKind::UserDefinedCharacterLiteral,
            );
        }
        if !self.c_source_
            && matches!(
                first.code_point,
                0x61 | 0x62 | 0x63 | 0x64 | 0x6E | 0x6F | 0x78
            )
        {
            let punctuator = self.identifier_like_operator();
            if punctuator != kNoPunctuator
                && !(self.keyword_macros_
                    && (IsPunctuator(punctuator, TokenKind::KW_NEW)
                        || IsPunctuator(punctuator, TokenKind::KW_DELETE)))
            {
                return Ok(self.finish(PPTokenKind::PreprocessingOpOrPunc, punctuator));
            }
        }
        Ok(self.finish(PPTokenKind::Identifier, kNoPunctuator))
    }

    fn lex_backslash(&mut self) -> Result<LexedPPToken<'_>, SourceFailure> {
        let mut ucn = UniversalCharacterName::default();
        if self.assembler_ || !self.read_universal_character_name(self.cur_, &mut ucn)? {
            crate::compat::cpp_try!(self.take(self.cur_));
            return Ok(self.finish(PPTokenKind::NonWhitespaceCharacter, kNoPunctuator));
        }
        let c = self.ucn_outside_literal(&ucn)?;
        if self.c_edition_ == CEdition::C23 {
            return self.lex_c23_identifier(c, Some(&ucn));
        }
        self.take_ucn(&ucn, c)?;
        if !IsIdentifierStart(c.code_point, self.c_edition_ == CEdition::C99) {
            if self.c_edition_ == CEdition::C99 {
                let error = SourceError::new(
                    ucn.begin,
                    ByteString::from_bytes(
                        b"universal character name cannot start a C99 identifier",
                    )
                    .map_err(SourceFailure::String)?
                    .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)?;
                return Err(SourceFailure::Lexical(error));
            }
            return Ok(self.finish(PPTokenKind::NonWhitespaceCharacter, kNoPunctuator));
        }
        while self.take_identifier_continue()? {}
        Ok(self.finish(PPTokenKind::Identifier, kNoPunctuator))
    }

    fn lex_c23_identifier(
        &mut self,
        first: SourceChar,
        ucn: Option<&UniversalCharacterName>,
    ) -> Result<LexedPPToken<'_>, SourceFailure> {
        let point = first.code_point as u32;
        let properties = Properties(point);
        if let Some(ucn) = ucn {
            self.take_ucn(ucn, first)?;
        } else {
            self.take(first)?;
        }
        if !properties.xid_start() {
            return Ok(self.finish(PPTokenKind::NonWhitespaceCharacter, kNoPunctuator));
        }
        let mut check = NfcCheck::default();
        if !check
            .append(point, properties)
            .map_err(SourceFailure::Allocation)?
        {
            let error = SourceError::new(
                self.token_begin_,
                ByteString::from_bytes(b"identifier is not in Unicode Normalization Form C")
                    .map_err(SourceFailure::String)?
                    .as_bytes(),
            )
            .map_err(SourceFailure::Allocation)?;
            return Err(SourceFailure::Lexical(error));
        }
        self.take_c23_identifier_tail(&mut check)?;
        Ok(self.finish(PPTokenKind::Identifier, kNoPunctuator))
    }

    fn take_c23_identifier_tail(&mut self, check: &mut NfcCheck) -> Result<(), SourceFailure> {
        loop {
            let mut next = self.cur_;
            let escaped = next.code_point == b'\\' as i32;
            let mut ucn = UniversalCharacterName::default();
            if escaped {
                if self.assembler_ || !self.read_universal_character_name(next, &mut ucn)? {
                    break;
                }
                next = self.ucn_outside_literal(&ucn)?;
            }
            let point = next.code_point;
            let mut properties = CharacterProperties::default();
            if point >= 0x80 {
                properties = Properties(point as u32);
                if !properties.xid_continue() {
                    break;
                }
            } else if !IsAsciiNondigit(point)
                && !IsAsciiDigit(point)
                && !(point == b'$' as i32 && self.dollar_identifiers_)
            {
                break;
            }
            if !check
                .append(point as u32, properties)
                .map_err(SourceFailure::Allocation)?
            {
                let error = SourceError::new(
                    self.token_begin_,
                    ByteString::from_bytes(b"identifier is not in Unicode Normalization Form C")
                        .map_err(SourceFailure::String)?
                        .as_bytes(),
                )
                .map_err(SourceFailure::Allocation)?;
                return Err(SourceFailure::Lexical(error));
            }
            if escaped {
                self.take_ucn(&ucn, next)?;
            } else {
                self.take(next)?;
            }
        }
        if !check.normalized().map_err(SourceFailure::Allocation)? {
            let error = SourceError::new(
                self.token_begin_,
                ByteString::from_bytes(b"identifier is not in Unicode Normalization Form C")
                    .map_err(SourceFailure::String)?
                    .as_bytes(),
            )
            .map_err(SourceFailure::Allocation)?;
            return Err(SourceFailure::Lexical(error));
        }
        Ok(())
    }

    fn take_digit_bytes(&mut self) -> Result<(), SourceFailure> {
        if self.dirty_ || self.cur_.begin != self.clean_end_ || !IsAsciiDigit(self.cur_.code_point)
        {
            return Ok(());
        }
        // A logical ASCII digit has the same single-byte spelling in the source.
        let (cursor, byte, classification) =
            self.source_
                .scan_classified(self.cur_.end as usize, &kByteClasses, kDigitByte);
        let end = cursor as u32;
        self.clean_end_ = end;
        self.token_end_ = end;
        self.cur_ = if classification != 0 && byte != 0 {
            SourceChar {
                code_point: i32::from(byte),
                begin: end,
                end: end + 1,
            }
        } else {
            self.reader_.logical(end, false)?
        };
        Ok(())
    }

    fn lex_pp_number(&mut self) -> Result<LexedPPToken<'_>, SourceFailure> {
        if self.cur_.code_point == b'.' as i32 {
            crate::compat::cpp_try!(self.take(self.cur_));
        }
        crate::compat::cpp_try!(self.take(self.cur_));
        loop {
            self.take_digit_bytes()?;
            let c = self.cur_.code_point;
            if c == b'e' as i32
                || c == b'E' as i32
                || (self.binary_exponents_ && (c == b'p' as i32 || c == b'P' as i32))
            {
                let sign = crate::compat::cpp_try!(self.peek_after(self.cur_));
                crate::compat::cpp_try!(self.take(self.cur_));
                if sign.code_point == b'+' as i32 || sign.code_point == b'-' as i32 {
                    crate::compat::cpp_try!(self.take(sign));
                }
            } else if c == b'.' as i32 {
                self.take(self.cur_)?;
            } else if self.digit_separators_ && c == b'\'' as i32 {
                let next = self.peek_after(self.cur_)?;
                if !self.is_identifier_continue(next.code_point) {
                    return Ok(self.finish(PPTokenKind::PPNumber, kNoPunctuator));
                }
                self.take(self.cur_)?;
                self.take(next)?;
            } else if !crate::compat::cpp_try!(self.take_identifier_continue()) {
                return Ok(self.finish(PPTokenKind::PPNumber, kNoPunctuator));
            }
        }
    }
}
