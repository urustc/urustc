//! Translation of dev/src/preprocess/lexer/pp_lexer.h.

use super::pp_token_cursor_h::PPTokenCursorBase;
use super::pp_token_h::PPTokenSlot;
use super::source_buffer_h::{SourceBuffer, SourceFailure};
use super::source_language_h::CEdition;
use super::translation_reader_h::{SourceChar, TranslationReader};
use super::utf8_h::Utf8EncodedLength;
use crate::compat::byte_string::ByteString;
use std::cell::{Cell, RefCell};

pub struct PPLexerOptions<'s> {
    pub c_source: bool,
    pub assembler: bool,
    pub unicode_literal_prefixes: bool,
    pub c_edition: CEdition,
    pub line_comments: bool,
    pub digraphs: bool,
    pub location_base: u32,
    pub header_names_on_request: bool,
    pub token_text: bool,
    pub binary_exponents: bool,
    pub digit_separators: bool,
    pub cxx_edition: u8,
    pub legacy_comment_bytes: bool,
    pub lone_quotes: bool,
    pub gnu_escapes: bool,
    pub keyword_macros: bool,
    pub conditional_escapes: bool,
    pub dollar_identifiers: bool,
    pub crlf_splices: bool,
    pub spaced_splice_offsets: Option<&'s crate::compat::reentrant::Slot<Vec<u32>>>,
}

impl Default for PPLexerOptions<'_> {
    fn default() -> Self {
        Self {
            c_source: false,
            assembler: false,
            unicode_literal_prefixes: true,
            c_edition: CEdition::C17,
            line_comments: true,
            digraphs: true,
            location_base: 0,
            header_names_on_request: false,
            token_text: false,
            binary_exponents: false,
            digit_separators: false,
            cxx_edition: 11,
            legacy_comment_bytes: false,
            lone_quotes: false,
            gnu_escapes: false,
            keyword_macros: false,
            conditional_escapes: false,
            dollar_identifiers: false,
            crlf_splices: false,
            spaced_splice_offsets: None,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum DirectiveContext {
    LineStart,
    AfterHash,
    AfterInclude,
    Other,
}

#[derive(Default)]
pub(crate) struct UniversalCharacterName {
    pub value: u32,
    pub begin: u32,
    pub end: u32,
    pub spelling: [u8; 10],
    pub length: u8,
}

pub struct MacroSpellingScratch {
    pub(crate) text: ByteString,
    pub(crate) normalized_prefix: usize,
}

impl Default for MacroSpellingScratch {
    fn default() -> Self {
        Self {
            text: ByteString::new(),
            normalized_prefix: 0,
        }
    }
}

pub struct PPLexer<'a, 's> {
    // The C++ class is polymorphic: its first word is the PPTokenCursor
    // vtable pointer, making `new PPLexer` a 176-byte request. Rust dispatch
    // needs no such word; this one only keeps the request the same size.
    pub(crate) vtable_slot_: usize,
    pub(crate) source_: &'a SourceBuffer,
    pub(crate) reader_: TranslationReader<'a, 's>,
    pub(crate) cur_: SourceChar,
    pub(crate) token_: PPTokenSlot,
    pub(crate) scratch_: ByteString,
    pub(crate) macro_spelling_: Option<&'a RefCell<MacroSpellingScratch>>,
    pub(crate) token_begin_: u32,
    pub(crate) clean_end_: u32,
    pub(crate) token_end_: u32,
    pub(crate) base_: u32,
    pub(crate) dirty_: bool,
    pub(crate) header_names_on_request_: bool,
    pub(crate) c_source_: bool,
    pub(crate) assembler_: bool,
    pub(crate) unicode_literal_prefixes_: bool,
    pub(crate) c_edition_: CEdition,
    pub(crate) line_comments_: bool,
    pub(crate) digraphs_: bool,
    pub(crate) binary_exponents_: bool,
    pub(crate) digit_separators_: bool,
    pub(crate) utf8_character_literals_: bool,
    pub(crate) cxx20_: bool,
    pub(crate) legacy_comment_bytes_: bool,
    pub(crate) lone_quotes_: bool,
    pub(crate) gnu_escapes_: bool,
    pub(crate) keyword_macros_: bool,
    pub(crate) conditional_escapes_: bool,
    pub(crate) dollar_identifiers_: bool,
    pub(crate) context_: Cell<DirectiveContext>,
    pub(crate) cursor_base_: PPTokenCursorBase,
}

impl<'a> PPLexer<'a, '_> {
    pub(crate) fn bytes(&self) -> &[u8] {
        self.source_.data()
    }

    pub fn request_header_name(&self) {
        self.context_.set(DirectiveContext::AfterInclude);
    }

    pub fn allow_line_comments(&mut self) {
        self.line_comments_ = true;
    }

    pub fn capture_macro_spelling(&mut self, scratch: Option<&'a RefCell<MacroSpellingScratch>>) {
        self.macro_spelling_ = scratch;
    }

    #[inline(always)]
    pub(crate) fn append(&mut self, c: SourceChar) -> Result<(), SourceFailure> {
        if !self.dirty_
            && c.begin == self.clean_end_
            && c.end.wrapping_sub(c.begin) == Utf8EncodedLength(c.code_point as u32)
        {
            self.clean_end_ = c.end;
        } else {
            self.append_translated(c)?;
        }
        self.token_end_ = c.end;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn take(&mut self, c: SourceChar) -> Result<(), SourceFailure> {
        self.append(c)?;
        self.cur_ = self.reader_.logical(c.end, false)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn skip(&mut self, c: SourceChar) -> Result<(), SourceFailure> {
        self.token_end_ = c.end;
        self.cur_ = self.reader_.logical(c.end, false)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn skip_comment(&mut self, c: SourceChar) -> Result<(), SourceFailure> {
        self.token_end_ = c.end;
        self.cur_ = self.reader_.logical(c.end, self.legacy_comment_bytes_)?;
        Ok(())
    }

    #[inline(always)]
    pub(crate) fn peek_after(&self, c: SourceChar) -> Result<SourceChar, SourceFailure> {
        self.reader_.logical(c.end, false)
    }
}
