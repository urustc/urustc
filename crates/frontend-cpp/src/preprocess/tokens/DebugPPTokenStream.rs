// (C) 2013 CPPGM Foundation. All Rights Reserved. www.cppgm.org
//! Translation of dev/src/preprocess/tokens/DebugPPTokenStream.h.

use super::IPPTokenStream_h::{IPPTokenStream, IPPTokenStreamBase};
use super::source_buffer_h::SourceFailure;
use crate::compat::byte_string::ByteString;
use crate::compat::output_stream::OutputStream;

pub struct DebugPPTokenStream<'a> {
    pub cout: &'a mut dyn OutputStream,
    pub(crate) base_: IPPTokenStreamBase,
}

impl IPPTokenStream for DebugPPTokenStream<'_> {
    fn emit_whitespace_sequence(&mut self) -> Result<(), SourceFailure> {
        self.cout.insert_bytes(b"whitespace-sequence 0 \n");
        Ok(())
    }

    fn emit_new_line(&mut self) -> Result<(), SourceFailure> {
        self.cout.insert_bytes(b"new-line 0 \n");
        Ok(())
    }

    fn emit_header_name(&mut self, data: &ByteString) -> Result<(), SourceFailure> {
        self.write_token(b"header-name", data);
        Ok(())
    }

    fn emit_identifier(&mut self, data: &ByteString) -> Result<(), SourceFailure> {
        self.write_token(b"identifier", data);
        Ok(())
    }

    fn emit_pp_number(&mut self, data: &ByteString) -> Result<(), SourceFailure> {
        self.write_token(b"pp-number", data);
        Ok(())
    }

    fn emit_character_literal(&mut self, data: &ByteString) -> Result<(), SourceFailure> {
        self.write_token(b"character-literal", data);
        Ok(())
    }

    fn emit_user_defined_character_literal(
        &mut self,
        data: &ByteString,
    ) -> Result<(), SourceFailure> {
        self.write_token(b"user-defined-character-literal", data);
        Ok(())
    }

    fn emit_string_literal(&mut self, data: &ByteString) -> Result<(), SourceFailure> {
        self.write_token(b"string-literal", data);
        Ok(())
    }

    fn emit_user_defined_string_literal(&mut self, data: &ByteString) -> Result<(), SourceFailure> {
        self.write_token(b"user-defined-string-literal", data);
        Ok(())
    }

    fn emit_preprocessing_op_or_punc(&mut self, data: &ByteString) -> Result<(), SourceFailure> {
        self.write_token(b"preprocessing-op-or-punc", data);
        Ok(())
    }

    fn emit_non_whitespace_char(&mut self, data: &ByteString) -> Result<(), SourceFailure> {
        self.write_token(b"non-whitespace-character", data);
        Ok(())
    }

    fn emit_eof(&mut self) -> Result<(), SourceFailure> {
        self.cout.insert_bytes(b"eof\n");
        Ok(())
    }
}

impl DebugPPTokenStream<'_> {
    fn write_token(&mut self, r#type: &[u8], data: &ByteString) {
        self.cout.insert_bytes(r#type);
        self.cout.insert_bytes(b" ");
        self.cout.insert_size(data.len());
        self.cout.insert_bytes(b" ");
        self.cout.write(data.as_bytes());
        self.cout.insert_char(b'\n');
    }
}

impl<'a> DebugPPTokenStream<'a> {
    /// Bind this facade to the caller's persistent cout owner.
    pub fn new(cout: &'a mut dyn OutputStream) -> Self {
        Self {
            cout,
            base_: IPPTokenStreamBase,
        }
    }
}
