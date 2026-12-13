//! Translation of dev/src/preprocess/tokens/IPPTokenStream.h.

use super::source_buffer_h::SourceFailure;
use crate::compat::byte_string::ByteString;

/// Spellings are borrowed only for the duration of each callback.
pub trait IPPTokenStream {
    fn set_source_line(&mut self, line: usize) -> Result<(), SourceFailure> {
        let _ = line;
        Ok(())
    }

    fn set_source_location(&mut self, line: usize, column: usize) -> Result<(), SourceFailure> {
        self.set_source_line(line)?;
        let _ = column;
        Ok(())
    }

    fn emit_whitespace_sequence(&mut self) -> Result<(), SourceFailure>;
    fn emit_new_line(&mut self) -> Result<(), SourceFailure>;
    fn emit_header_name(&mut self, data: &ByteString) -> Result<(), SourceFailure>;
    fn emit_identifier(&mut self, data: &ByteString) -> Result<(), SourceFailure>;
    fn emit_pp_number(&mut self, data: &ByteString) -> Result<(), SourceFailure>;
    fn emit_character_literal(&mut self, data: &ByteString) -> Result<(), SourceFailure>;
    fn emit_user_defined_character_literal(
        &mut self,
        data: &ByteString,
    ) -> Result<(), SourceFailure>;
    fn emit_string_literal(&mut self, data: &ByteString) -> Result<(), SourceFailure>;
    fn emit_user_defined_string_literal(&mut self, data: &ByteString) -> Result<(), SourceFailure>;
    fn emit_preprocessing_op_or_punc(&mut self, data: &ByteString) -> Result<(), SourceFailure>;
    fn emit_non_whitespace_char(&mut self, data: &ByteString) -> Result<(), SourceFailure>;
    fn emit_eof(&mut self) -> Result<(), SourceFailure>;
}

// Concrete translated subclasses keep this last, so the empty base destructor
// runs after their own members. Traits cannot themselves supply a destructor.
pub(crate) struct IPPTokenStreamBase;

impl Drop for IPPTokenStreamBase {
    fn drop(&mut self) {}
}
