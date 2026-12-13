// Output format of DebugPostTokenOutputStream from the CPPGM PA2 starter code
// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/src/lex/post_token_writer.cpp.

use super::fundamental_type_cpp::FundamentalTypeName;
use super::fundamental_type_h::FundamentalType;
use super::post_token_h::{LiteralForm, PostTokenKind};
use super::post_token_writer_h::PostTokenWriter;
use super::token_kind_cpp::TokenKindName;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::lent::Lent;
use crate::compat::output_stream::OutputStream;
use crate::token_input::{WriterRange, WriterToken};
use std::ffi::CStr;

const kFlushThreshold: usize = 1 << 16;

fn UserDefinedFormName(form: LiteralForm) -> &'static CStr {
    match form {
        LiteralForm::Integer => c"integer ",
        LiteralForm::Floating => c"floating ",
        LiteralForm::Character => c"character ",
        LiteralForm::String => c"string ",
        _ => c"",
    }
}

impl<'a> PostTokenWriter<'a> {
    pub fn borrow(out: &'a mut (dyn OutputStream + 'a)) -> Self {
        Self::from_stream(Lent::from_mut(out))
    }

    pub(crate) fn from_stream(out_: Lent<'a, dyn OutputStream + 'a>) -> Self {
        Self {
            out_,
            buffer_: ByteString::new(),
        }
    }

    pub fn stream(&mut self) -> &mut (dyn OutputStream + 'a) {
        &mut *self.out_
    }
}

impl Drop for PostTokenWriter<'_> {
    fn drop(&mut self) {
        self.flush();
    }
}

impl PostTokenWriter<'_> {
    pub fn write_produced(&mut self, loan: WriterToken<'_>) -> Result<(), StringError> {
        let token = loan.record();
        match token.kind {
            PostTokenKind::Simple => {
                crate::compat::cpp_try!(self.append(c"simple "));
                crate::compat::cpp_try!(self.append_count(loan.bytes(WriterRange::Source)));
                crate::compat::cpp_try!(self.append(c" "));
                crate::compat::cpp_try!(self.append(TokenKindName(token.simple)));
            }
            PostTokenKind::Identifier => {
                crate::compat::cpp_try!(self.append(c"identifier "));
                crate::compat::cpp_try!(self.append_count(loan.bytes(WriterRange::Source)));
            }
            PostTokenKind::Literal => {
                if token.multicharacter {
                    crate::compat::cpp_try!(self.append(c"invalid "));
                    crate::compat::cpp_try!(self.append_count(loan.bytes(WriterRange::Source)));
                } else {
                    crate::compat::cpp_try!(self.append(c"literal "));
                    crate::compat::cpp_try!(self.append_count(loan.bytes(WriterRange::Source)));
                    crate::compat::cpp_try!(self.append(c" "));
                    crate::compat::cpp_try!(self.append_type_and_value(&loan));
                }
            }
            PostTokenKind::UserDefinedLiteral => {
                crate::compat::cpp_try!(self.append(c"user-defined-literal "));
                crate::compat::cpp_try!(self.append_count(loan.bytes(WriterRange::Source)));
                crate::compat::cpp_try!(self.append(c" "));
                crate::compat::cpp_try!(self.append_count(loan.bytes(WriterRange::Suffix)));
                crate::compat::cpp_try!(self.append(c" "));
                crate::compat::cpp_try!(self.append(UserDefinedFormName(token.form)));
                if token.form == LiteralForm::Integer || token.form == LiteralForm::Floating {
                    crate::compat::cpp_try!(self.append_ud_prefix(&loan));
                } else {
                    crate::compat::cpp_try!(self.append_type_and_value(&loan));
                }
            }
            PostTokenKind::Invalid => {
                crate::compat::cpp_try!(self.append(c"invalid "));
                crate::compat::cpp_try!(self.append_count(loan.bytes(WriterRange::Source)));
            }
            PostTokenKind::EndOfFile => crate::compat::cpp_try!(self.append(c"eof")),
            _ => {}
        }
        crate::compat::cpp_try!(self.buffer_.push_back(b'\n'));
        if self.buffer_.len() >= kFlushThreshold {
            self.flush();
        }
        Ok(())
    }

    pub fn write_line(&mut self, text: &ByteString) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.buffer_.append(text.as_bytes()));
        crate::compat::cpp_try!(self.buffer_.push_back(b'\n'));
        if self.buffer_.len() >= kFlushThreshold {
            self.flush();
        }
        Ok(())
    }

    pub fn flush(&mut self) {
        self.out_.write(self.buffer_.as_bytes());
        self.out_.flush();
        self.buffer_.erase_suffix(0);
    }

    fn append(&mut self, text: &CStr) -> Result<(), StringError> {
        self.buffer_.append(text.to_bytes())
    }

    fn append_count(&mut self, text: &[u8]) -> Result<(), StringError> {
        self.buffer_.append(text)
    }

    fn append_type_and_value(&mut self, loan: &WriterToken<'_>) -> Result<(), StringError> {
        let token = loan.record();
        if token.form == LiteralForm::String {
            crate::compat::cpp_try!(self.append(c"array of "));
            {
                let text = crate::compat::cpp_try!(crate::compat::decimal::unsigned(u64::from(
                    token.elements
                )));
                crate::compat::cpp_try!(self.buffer_.append(text.as_bytes()));
            }
            crate::compat::cpp_try!(self.append(c" "));
        } else if token.form == LiteralForm::Imaginary {
            crate::compat::cpp_try!(self.append(c"_Complex "));
        }
        if token.form == LiteralForm::BitInt {
            if token.r#type == FundamentalType::UnsignedInt {
                crate::compat::cpp_try!(self.append(c"unsigned "));
            }
            crate::compat::cpp_try!(self.append(c"_BitInt("));
            {
                let text = crate::compat::cpp_try!(crate::compat::decimal::unsigned(u64::from(
                    token.elements
                )));
                crate::compat::cpp_try!(self.buffer_.append(text.as_bytes()));
            }
            crate::compat::cpp_try!(self.append(c")"));
        } else {
            crate::compat::cpp_try!(self.append(FundamentalTypeName(token.r#type)));
        }
        crate::compat::cpp_try!(self.append(c" "));
        if token.form == LiteralForm::Imaginary {
            crate::compat::cpp_try!(self.buffer_.resize(
                self.buffer_.len().wrapping_add(2 * token.size as usize),
                b'0'
            ));
        }
        const kHexDigits: &[u8; 16] = b"0123456789ABCDEF";
        let start = self.buffer_.len();
        crate::compat::cpp_try!(
            self.buffer_
                .resize(start.wrapping_add(2 * token.size as usize), 0)
        );
        let out = &mut self.buffer_.as_mut_bytes()[start..];
        let data = loan.bytes(WriterRange::LiteralData);
        for i in 0..token.size as usize {
            out[2 * i] = kHexDigits[(data[i] >> 4) as usize];
            out[2 * i + 1] = kHexDigits[(data[i] & 0x0f) as usize];
        }
        Ok(())
    }

    fn append_ud_prefix(&mut self, loan: &WriterToken<'_>) -> Result<(), StringError> {
        self.append_count(loan.bytes(WriterRange::NumericPrefix))
    }
}
