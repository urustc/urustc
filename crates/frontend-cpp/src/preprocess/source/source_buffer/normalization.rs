//! Translation of dev/src/preprocess/source/source_buffer.cpp.

use super::source_buffer_h::*;
use super::tool_errors_h::{InputOutputError, LimitError};
use super::translation_reader_h::TranslationReader;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::stream::{DiagnosticStream, InputStreamBuffer};

fn NormalizeCarriageReturns(bytes: &mut [u8]) {
    let mut at = 0;
    while at != bytes.len() {
        let Some(next) = bytes[at..].iter().position(|&byte| byte == b'\r') else {
            return;
        };
        at += next;
        if at + 1 == bytes.len() || bytes[at + 1] != b'\n' {
            bytes[at] = b'\n';
        }
        at += 1;
    }
}

impl SourceBuffer {
    pub fn new(bytes: ByteString) -> Result<Self, SourceFailure> {
        Self::with_translation(bytes, SourceTranslation::default())
    }

    pub fn with_translation(
        bytes: ByteString,
        translation: SourceTranslation,
    ) -> Result<Self, SourceFailure> {
        let mut out = Self {
            bytes_: bytes,
            begin_: 0,
            translation_: translation,
        };
        if out.bytes_.len() >= u32::MAX as usize {
            return Err(SourceFailure::Limit(crate::compat::cpp_try!(
                LimitError::from_cstr(c"source file is too large")
                    .map_err(SourceFailure::Allocation)
            )));
        }
        if out.bytes_.as_bytes().starts_with(b"\xEF\xBB\xBF") {
            out.begin_ = 3;
        }
        if out.bytes_.len() == out.begin_ as usize {
            return Ok(out);
        }
        if out.translation_.c_line_endings {
            NormalizeCarriageReturns(&mut out.bytes_.as_mut_bytes()[out.begin_ as usize..]);
        }
        if out.bytes_.as_bytes()[out.bytes_.len() - 1] != b'\n'
            || TranslationReader::new(&out, true, out.translation_.c_line_endings, None)
                .spliced_new_line(out.begin_, out.size() - 1, false)?
        {
            crate::compat::cpp_try!(out.bytes_.push_back(b'\n').map_err(SourceFailure::String));
        }
        Ok(out)
    }

    pub(crate) fn new_token_text(
        bytes: ByteString,
        _tag: TokenTextTag,
    ) -> Result<Self, SourceFailure> {
        let mut out = Self {
            bytes_: bytes,
            begin_: 0,
            translation_: SourceTranslation::default(),
        };
        if out.bytes_.len() >= u32::MAX as usize {
            return Err(SourceFailure::Limit(crate::compat::cpp_try!(
                LimitError::from_cstr(c"token text is too large")
                    .map_err(SourceFailure::Allocation)
            )));
        }
        crate::compat::cpp_try!(out.bytes_.push_back(b'\n').map_err(SourceFailure::String));
        Ok(out)
    }

    pub fn ForTokenText(text: ByteString) -> Result<Self, SourceFailure> {
        Self::new_token_text(text, TokenTextTag)
    }

    pub fn ReadFrom<B: InputStreamBuffer>(
        input: &mut B,
    ) -> Result<Self, ReadSourceFailure<B::Error>>
    where
        B::Error: ReadSourceThrown,
    {
        Self::ReadFrom_with_translation(input, SourceTranslation::default())
    }

    pub fn ReadFrom_with_translation<B: InputStreamBuffer>(
        input: &mut B,
        translation: SourceTranslation,
    ) -> Result<Self, ReadSourceFailure<B::Error>>
    where
        B::Error: ReadSourceThrown,
    {
        let mut bytes = ByteString::new();
        let buffer = input;
        let start =
            crate::compat::cpp_try!(buffer.seek_current().map_err(ReadSourceFailure::Stream));
        let end = crate::compat::cpp_try!(buffer.seek_end().map_err(ReadSourceFailure::Stream));
        if start != -1 && end != -1 && end >= start {
            if crate::compat::cpp_try!(
                buffer
                    .seek_position(start)
                    .map_err(ReadSourceFailure::Stream)
            ) != start
            {
                let error = crate::compat::cpp_try!(
                    InputOutputError::from_cstr(c"cannot rewind source input").map_err(|error| {
                        ReadSourceFailure::Source(SourceFailure::Allocation(error))
                    })
                );
                return Err(ReadSourceFailure::Source(SourceFailure::InputOutput(error)));
            }
            crate::compat::cpp_try!(
                bytes
                    .reserve(((end - start) as usize).wrapping_add(1))
                    .map_err(|error| ReadSourceFailure::Source(SourceFailure::String(error)))
            );
        }
        // C++ `char chunk[1 << 16];` is not initialized: only the bytes sgetn
        // extracts are ever written or read, so a short file touches only the
        // pages it fills. with_read_chunk lends storage with that same cost.
        crate::compat::cpp_try!(crate::compat::stream::with_read_chunk(
            |chunk| -> Result<(), ReadSourceFailure<B::Error>> {
                loop {
                    let extracted = crate::compat::cpp_try!(
                        buffer.getn_into(chunk).map_err(ReadSourceFailure::Stream)
                    );
                    if extracted.is_empty() {
                        break;
                    }
                    crate::compat::cpp_try!(bytes.append(extracted).map_err(|error| {
                        ReadSourceFailure::Source(SourceFailure::String(error))
                    }));
                }
                Ok(())
            }
        ));
        Self::with_translation(bytes, translation).map_err(ReadSourceFailure::Source)
    }
}

impl<'a> SourceLineCursor<'a> {
    pub fn new(source: &'a SourceBuffer) -> Self {
        Self {
            source_: source,
            offset_: source.begin_offset(),
            line_start_: source.begin_offset(),
            line_: 1,
        }
    }

    /// As in C++, offsets must be valid physical positions. Non-decreasing
    /// offsets are the caller's contract; subtraction retains u32 wrapping.
    pub fn advance_to(&mut self, offset: u32) -> SourcePosition {
        let data = self.source_.data();
        while self.offset_ < offset {
            let found = data[self.offset_ as usize..offset as usize]
                .iter()
                .position(|&c| c == b'\n');
            let Some(found) = found else {
                self.offset_ = offset;
                break;
            };
            self.offset_ = (self.offset_ + found as u32).wrapping_add(1);
            self.line_start_ = self.offset_;
            self.line_ = self.line_.wrapping_add(1);
        }
        SourcePosition {
            line: self.line_,
            column: offset.wrapping_sub(self.line_start_) as usize + 1,
        }
    }
}

pub fn FormatSourceError(
    source: &SourceBuffer,
    error: &SourceError,
) -> Result<ByteString, StringError> {
    let mut cursor = SourceLineCursor::new(source);
    let mut offset = if error.offset() < source.size() {
        error.offset()
    } else {
        source.size()
    };
    if offset < source.begin_offset() {
        offset = source.begin_offset();
    }
    let position = cursor.advance_to(offset);
    let mut text = DiagnosticStream::new();
    text.insert_size(position.line);
    text.insert(b":");
    text.insert_size(position.column);
    text.insert(b": ");
    text.insert(error.runtime_error.what().to_bytes());
    text.str()
}
