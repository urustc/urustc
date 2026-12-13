//! Translation of dev/src/preprocess/source/translation_reader.h.

use super::source_buffer_h::{SourceBuffer, SourceFailure};
use crate::compat::reentrant::Slot;
use std::cell::RefCell;

pub const kEndOfSource: i32 = -1;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SourceChar {
    pub code_point: i32,
    pub begin: u32,
    pub end: u32,
}

/// The byte already read by the translation reader and the remainder of
/// that same source image, including its terminating NUL.
pub(crate) struct SourceCursor<'a> {
    offset: u32,
    first: u8,
    remaining: &'a [u8],
}

impl SourceCursor<'_> {
    #[inline(always)]
    pub(crate) fn scan_classified(self, classes: &[u8; 256], mask: u8) -> (u32, u8, u8) {
        assert!(classes[0] & mask == 0);
        let class = classes[self.first as usize];
        if class & mask == 0 {
            return (self.offset, self.first, class);
        }
        let begin = self.offset.wrapping_add(1);
        for (distance, &byte) in self.remaining.iter().enumerate() {
            let class = classes[byte as usize];
            if class & mask == 0 {
                return (begin.wrapping_add(distance as u32), byte, class);
            }
        }
        unreachable!("source cursor without a terminating NUL");
    }
}

pub struct TranslationReader<'a, 's> {
    pub(crate) bytes_: &'a [u8],
    pub(crate) size_: u32,
    pub(crate) translate_: bool,
    pub(crate) crlf_splices_: bool,
    pub(crate) trigraphs_: bool,
    pub(crate) spaced_splices_: bool,
    pub(crate) spaced_splice_offsets_: Option<&'s Slot<Vec<u32>>>,
}

impl<'a, 's> TranslationReader<'a, 's> {
    pub fn new(
        source: &'a SourceBuffer,
        translate: bool,
        crlf_splices: bool,
        spaced_splice_offsets: Option<&'s Slot<Vec<u32>>>,
    ) -> Self {
        Self {
            bytes_: source.data(),
            size_: source.size(),
            translate_: translate,
            crlf_splices_: crlf_splices,
            trigraphs_: source.translation().trigraphs,
            spaced_splices_: source.translation().spaced_splices,
            spaced_splice_offsets_: spaced_splice_offsets,
        }
    }

    #[inline(always)]
    fn direct(&self, offset: u32, comment: bool) -> Option<(SourceChar, SourceCursor<'a>)> {
        // SourceBuffer limits the content to u32::MAX bytes. The image
        // contains one more byte, its terminating NUL. Requiring a nonempty
        // suffix excludes that terminator and bounds both slice accesses.
        let consumed = (offset as usize).checked_add(1)?;
        if consumed < self.bytes_.len() {
            let byte = self.bytes_[offset as usize];
            let remaining = &self.bytes_[consumed..];
            if (byte < 0x80 && byte != b'\\' && byte != b'?') || (comment && byte >= 0x80) {
                return Some((
                    SourceChar {
                        code_point: byte as i32,
                        begin: offset,
                        end: offset.wrapping_add(1),
                    },
                    SourceCursor {
                        offset,
                        first: byte,
                        remaining,
                    },
                ));
            }
        }
        None
    }

    #[inline(always)]
    pub fn logical(&self, offset: u32, comment: bool) -> Result<SourceChar, SourceFailure> {
        if let Some((current, _)) = self.direct(offset, comment) {
            return Ok(current);
        }
        self.logical_slow(offset, comment)
    }

    #[inline(always)]
    pub(crate) fn logical_with_cursor(
        &self,
        offset: u32,
    ) -> Result<(SourceChar, SourceCursor<'a>), SourceFailure> {
        if let Some(result) = self.direct(offset, false) {
            return Ok(result);
        }
        let current = self.logical_slow(offset, false)?;
        let offset = current.begin;
        let (&first, remaining) = self.bytes_[offset as usize..]
            .split_first()
            .expect("source cursor starts at or before its terminator");
        Ok((
            current,
            SourceCursor {
                offset,
                first,
                remaining,
            },
        ))
    }

    #[inline(always)]
    pub(crate) fn scan_ascii_digits(&self, offset: u32) -> (u32, u8) {
        let remaining = &self.bytes_[offset as usize..];
        for (distance, &byte) in remaining.iter().enumerate() {
            if !byte.is_ascii_digit() {
                return (offset.wrapping_add(distance as u32), byte);
            }
        }
        unreachable!("source scan without a terminating NUL");
    }

    #[inline(always)]
    pub fn raw(&self, offset: u32) -> Result<SourceChar, SourceFailure> {
        if offset < self.size_ {
            // The retained source slice covers size_ bytes.
            let byte = self.bytes_[offset as usize];
            if byte < 0x80 {
                return Ok(SourceChar {
                    code_point: byte as i32,
                    begin: offset,
                    end: offset.wrapping_add(1),
                });
            }
        }
        self.raw_slow(offset)
    }
}

#[cfg(test)]
mod cursor_tests {
    use super::*;
    use crate::compat::byte_string::ByteString;

    #[test]
    fn source_digit_scan_stops_at_the_terminator() {
        let source =
            SourceBuffer::new(ByteString::from_bytes(b"01234567890123456789").unwrap()).unwrap();
        let reader = TranslationReader::new(&source, true, true, None);
        assert_eq!(reader.scan_ascii_digits(1), (20, b'\n'));
        assert_eq!(reader.scan_ascii_digits(source.size()), (21, 0));
    }
}
