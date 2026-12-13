//! Translation of dev/src/preprocess/source/translation_reader.cpp.

use super::source_buffer_h::{SourceError, SourceFailure};
use super::translation_reader_h::*;
use super::utf8_h::{DecodeUtf8, DescribeUtf8DecodeStatus, Utf8DecodeStatus};
use crate::compat::byte_string::ByteString;

fn TrigraphReplacement(third: u8) -> i32 {
    match third {
        b'=' => b'#' as i32,
        b'/' => b'\\' as i32,
        b'\'' => b'^' as i32,
        b'(' => b'[' as i32,
        b')' => b']' as i32,
        b'!' => b'|' as i32,
        b'<' => b'{' as i32,
        b'>' => b'}' as i32,
        b'-' => b'~' as i32,
        _ => 0,
    }
}

static kWindows1252C1: [u16; 32] = [
    0x20AC, 0x0081, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0x008D, 0x017D, 0x008F, 0x0090, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x009D, 0x017E, 0x0178,
];

fn Windows1252ContinuationByte(byte: u8) -> i32 {
    if byte < 0xA0 {
        kWindows1252C1[(byte - 0x80) as usize] as i32
    } else {
        byte as i32
    }
}

fn SpliceWhitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | 0x0b | 0x0c)
}

impl TranslationReader<'_, '_> {
    pub(crate) fn skip_line_splices(&self, mut offset: u32) -> Result<u32, SourceFailure> {
        while offset < self.size_ {
            let mut end = 0;
            if self.bytes_[offset as usize] == b'\\' {
                end = self.splice_end(offset, offset + 1)?;
            } else if self.trigraphs_
                && self.size_ - offset >= 3
                && self.bytes_[offset as usize] == b'?'
                && self.bytes_[(offset + 1) as usize] == b'?'
                && self.bytes_[(offset + 2) as usize] == b'/'
            {
                end = self.splice_end(offset, offset + 3)?;
            }
            if end == 0 {
                return Ok(offset);
            }
            offset = end;
        }
        Ok(offset)
    }

    fn splice_end(&self, backslash: u32, after: u32) -> Result<u32, SourceFailure> {
        let mut offset = after;
        if self.spaced_splices_ {
            while offset < self.size_ && SpliceWhitespace(self.bytes_[offset as usize]) {
                offset += 1;
            }
        }
        let spaced = offset != after;
        if self.crlf_splices_ && offset < self.size_ && self.bytes_[offset as usize] == b'\r' {
            offset += 1;
        }
        if offset == self.size_ || self.bytes_[offset as usize] != b'\n' {
            return Ok(0);
        }
        if spaced {
            self.record_spaced_splice(backslash)?;
        }
        Ok(offset + 1)
    }

    pub fn spliced_new_line(
        &self,
        from: u32,
        newline: u32,
        consumed: bool,
    ) -> Result<bool, SourceFailure> {
        if !self.translate_ {
            return Ok(false);
        }
        let mut end = newline;
        if self.crlf_splices_ && end > from && self.bytes_[(end - 1) as usize] == b'\r' {
            end -= 1;
        }
        let adjacent = end;
        if self.spaced_splices_ {
            while end > from && SpliceWhitespace(self.bytes_[(end - 1) as usize]) {
                end -= 1;
            }
        }
        let mut width = 0;
        if end > from && self.bytes_[(end - 1) as usize] == b'\\' {
            width = 1;
        } else if self.trigraphs_
            && end - from >= 3
            && &self.bytes_[(end - 3) as usize..end as usize] == b"??/"
        {
            width = 3;
        }
        if width != 0 && consumed && end != adjacent {
            self.record_spaced_splice(end - width)?;
        }
        Ok(width != 0)
    }

    fn record_spaced_splice(&self, offset: u32) -> Result<(), SourceFailure> {
        if let Some(offsets) = self.spaced_splice_offsets_
            && offsets.last().is_none_or(|last| last < offset)
        {
            offsets.push(offset).map_err(SourceFailure::Allocation)?;
        }
        Ok(())
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn logical_slow(
        &self,
        mut offset: u32,
        comment: bool,
    ) -> Result<SourceChar, SourceFailure> {
        if !self.translate_ {
            return self.raw(offset);
        }
        offset = self.skip_line_splices(offset)?;
        if offset >= self.size_ {
            return Ok(SourceChar {
                code_point: kEndOfSource,
                begin: self.size_,
                end: self.size_,
            });
        }
        let byte = self.bytes_[offset as usize];
        if byte == b'?'
            && self.trigraphs_
            && self.size_ - offset >= 3
            && self.bytes_[offset.wrapping_add(1) as usize] == b'?'
        {
            let replacement = TrigraphReplacement(self.bytes_[offset.wrapping_add(2) as usize]);
            if replacement != 0 {
                return Ok(SourceChar {
                    code_point: replacement,
                    begin: offset,
                    end: offset.wrapping_add(3),
                });
            }
        }
        if byte < 0x80 || comment {
            return Ok(SourceChar {
                code_point: byte as i32,
                begin: offset,
                end: offset.wrapping_add(1),
            });
        }
        self.decode_multibyte(offset)
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn raw_slow(&self, offset: u32) -> Result<SourceChar, SourceFailure> {
        if offset >= self.size_ {
            return Ok(SourceChar {
                code_point: kEndOfSource,
                begin: self.size_,
                end: self.size_,
            });
        }
        self.decode_multibyte(offset)
    }

    pub(crate) fn decode_multibyte(&self, offset: u32) -> Result<SourceChar, SourceFailure> {
        let decoded = DecodeUtf8(
            &self.bytes_[offset as usize..],
            self.size_.wrapping_sub(offset) as usize,
        );
        if decoded.status == Utf8DecodeStatus::Ok {
            return Ok(SourceChar {
                code_point: decoded.code_point as i32,
                begin: offset,
                end: offset.wrapping_add(decoded.length),
            });
        }
        let byte = self.bytes_[offset as usize];
        if decoded.status == Utf8DecodeStatus::InvalidLeadingByte && (0x80..=0xBF).contains(&byte) {
            return Ok(SourceChar {
                code_point: Windows1252ContinuationByte(byte),
                begin: offset,
                end: offset.wrapping_add(1),
            });
        }
        let message = crate::compat::cpp_try!(
            ByteString::from_bytes(DescribeUtf8DecodeStatus(decoded.status).to_bytes())
                .map_err(SourceFailure::String)
        );
        Err(SourceFailure::Lexical(crate::compat::cpp_try!(
            SourceError::new(offset, message.as_bytes()).map_err(SourceFailure::Allocation)
        )))
    }
}
