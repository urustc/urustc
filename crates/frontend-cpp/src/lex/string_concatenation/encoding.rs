//! Translation of dev/src/lex/string_concatenation.cpp.

use super::string_concatenation_h::{Piece, SequenceSuffix, StringLiteralSequence};
use super::text_literal_h::{
    CodeUnitWidth, DecodeLiteralCharacterWithOptions, EncodingPrefix, LiteralCharacter,
    SplitTextLiteral, TextLiteralParts,
};
use super::ud_suffix_h::IsUserDefinedSuffix;
use super::utf8_h::{AppendUtf8, DecodeUtf8, Utf8DecodeStatus};
use crate::compat::byte_string::StringError;
use crate::compat::vector;

impl StringLiteralSequence {
    pub fn clear(&mut self) {
        self.spellings_.erase_suffix(0);
        self.pieces_.clear();
    }

    pub fn add(&mut self, spelling: &[u8], length: u32) -> Result<(), StringError> {
        if !self.pieces_.is_empty() {
            crate::compat::cpp_try!(self.spellings_.push_back(b' '));
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.pieces_,
            Piece {
                offset: self.spellings_.len() as u32,
                length,
            },
        ));
        crate::compat::cpp_try!(self.spellings_.append(&spelling[..length as usize]));
        Ok(())
    }

    pub fn concatenate(&mut self) -> Result<bool, StringError> {
        self.units_.erase_suffix(0);
        self.numeric_escapes_ = false;
        if !self.combine_prefixes_and_suffixes() {
            return Ok(false);
        }

        self.width_ = if self.prefix_ == EncodingPrefix::Wide && self.short_wchar_ {
            2
        } else {
            CodeUnitWidth(self.prefix_)
        };
        for i in 0..self.pieces_.len() {
            let piece = self.pieces_[i];
            let text = &self.spellings_.as_bytes()[piece.offset as usize..];
            // Rust requires initialized storage; SplitTextLiteral succeeds here
            // and overwrites every field before it is observed.
            let mut parts = TextLiteralParts {
                prefix: EncodingPrefix::None,
                raw: false,
                quote: 0,
                body_begin: 0,
                body_end: 0,
                suffix_begin: 0,
            };
            SplitTextLiteral(text, piece.length, &mut parts);
            if !crate::compat::cpp_try!(self.encode_body(piece.offset, &parts)) {
                return Ok(false);
            }
        }
        crate::compat::cpp_try!(self.append_unit(0));
        Ok(true)
    }

    fn combine_prefixes_and_suffixes(&mut self) -> bool {
        self.prefix_ = EncodingPrefix::None;
        self.suffix_ = SequenceSuffix {
            offset: 0,
            length: 0,
        };
        for piece in &self.pieces_ {
            let text = &self.spellings_.as_bytes()[piece.offset as usize..];
            let mut parts = TextLiteralParts {
                prefix: EncodingPrefix::None,
                raw: false,
                quote: 0,
                body_begin: 0,
                body_end: 0,
                suffix_begin: 0,
            };
            if !SplitTextLiteral(text, piece.length, &mut parts) || parts.quote != b'"' as i8 {
                return false;
            }
            if parts.prefix != EncodingPrefix::None {
                if self.prefix_ != EncodingPrefix::None && self.prefix_ != parts.prefix {
                    return false;
                }
                self.prefix_ = parts.prefix;
            }

            let suffix = &text[parts.suffix_begin as usize..];
            let suffix_length = piece.length - parts.suffix_begin;
            if suffix_length == 0 {
                continue;
            }
            if !IsUserDefinedSuffix(suffix, suffix_length, self.reserved_suffixes_) {
                return false;
            }
            if self.suffix_.length == 0 {
                self.suffix_ = SequenceSuffix {
                    offset: piece.offset as usize + parts.suffix_begin as usize,
                    length: suffix_length,
                };
            } else if self.suffix_.length != suffix_length
                || self.ud_suffix_bytes(suffix_length) != &suffix[..suffix_length as usize]
            {
                return false;
            }
        }
        true
    }

    // A spelling offset replaces the C++ pointer into this owner. Form only
    // short field borrows, ending them before a method mutably borrows self;
    // spellings_ is never mutated while encoding the sequence.
    fn encode_body(&mut self, offset: u32, parts: &TextLiteralParts) -> Result<bool, StringError> {
        if self.width_ == 1 && parts.raw {
            let text = &self.spellings_.as_bytes()[offset as usize..];
            crate::compat::cpp_try!(
                self.units_
                    .append(&text[parts.body_begin as usize..parts.body_end as usize])
            );
            return Ok(true);
        }

        let max_unit = if self.width_ == 1 {
            0xFF
        } else if self.width_ == 2 {
            0xFFFF
        } else {
            0xFFFFFFFF
        };
        let mut pos = parts.body_begin;
        while pos < parts.body_end {
            let text = &self.spellings_.as_bytes()[offset as usize..];
            if self.width_ == 1 && text[pos as usize] != b'\\' {
                let escape = text[pos as usize..parts.body_end as usize]
                    .iter()
                    .position(|&byte| byte == b'\\');
                let run_end = match escape {
                    None => parts.body_end,
                    Some(escape) => pos + escape as u32,
                };
                crate::compat::cpp_try!(self.units_.append(&text[pos as usize..run_end as usize]));
                pos = run_end;
                continue;
            }

            let mut c = LiteralCharacter {
                value: 0,
                numeric: false,
            };
            if parts.raw {
                let decoded = DecodeUtf8(&text[pos as usize..], (parts.body_end - pos) as usize);
                if decoded.status != Utf8DecodeStatus::Ok {
                    return Ok(false);
                }
                c.value = decoded.code_point as u64;
                c.numeric = false;
                pos += decoded.length;
            } else if !DecodeLiteralCharacterWithOptions(
                text,
                parts.body_end,
                &mut pos,
                &mut c,
                self.conditional_escapes_,
            ) {
                return Ok(false);
            }

            if c.numeric {
                self.numeric_escapes_ = true;
                if c.value > max_unit {
                    return Ok(false);
                }
                crate::compat::cpp_try!(self.append_unit(c.value as u32));
            } else {
                crate::compat::cpp_try!(self.append_code_point(c.value as u32));
            }
        }
        Ok(true)
    }

    fn append_unit(&mut self, unit: u32) -> Result<(), StringError> {
        for i in 0..self.width_ {
            crate::compat::cpp_try!(self.units_.push_back((unit >> (8 * i)) as u8));
        }
        Ok(())
    }

    fn append_code_point(&mut self, code_point: u32) -> Result<(), StringError> {
        if self.width_ == 1 {
            crate::compat::cpp_try!(AppendUtf8(&mut self.units_, code_point));
        } else if self.width_ == 2 && code_point > 0xFFFF {
            let offset = code_point - 0x10000;
            crate::compat::cpp_try!(self.append_unit(0xD800 | (offset >> 10)));
            crate::compat::cpp_try!(self.append_unit(0xDC00 | (offset & 0x3FF)));
        } else {
            crate::compat::cpp_try!(self.append_unit(code_point));
        }
        Ok(())
    }
}
