//! Translation of dev/src/preprocess/tokens/pp_token_emitter.cpp.

use super::IPPTokenStream_h::IPPTokenStream;
use super::pp_lexer_h::{PPLexer, PPLexerOptions};
use super::pp_token_cursor_h::PPTokenCursor;
use super::pp_token_h::PPTokenKind;
use super::source_buffer_h::{SourceBuffer, SourceFailure, SourceLineCursor};
use crate::compat::byte_string::ByteString;

fn EmitSpelledToken(
    output: &mut dyn IPPTokenStream,
    kind: PPTokenKind,
    text: &ByteString,
) -> Result<(), SourceFailure> {
    match kind {
        PPTokenKind::HeaderName => output.emit_header_name(text),
        PPTokenKind::Identifier => output.emit_identifier(text),
        PPTokenKind::PPNumber => output.emit_pp_number(text),
        PPTokenKind::CharacterLiteral => output.emit_character_literal(text),
        PPTokenKind::UserDefinedCharacterLiteral => {
            output.emit_user_defined_character_literal(text)
        }
        PPTokenKind::StringLiteral => output.emit_string_literal(text),
        PPTokenKind::UserDefinedStringLiteral => output.emit_user_defined_string_literal(text),
        PPTokenKind::PreprocessingOpOrPunc => output.emit_preprocessing_op_or_punc(text),
        PPTokenKind::NonWhitespaceCharacter => output.emit_non_whitespace_char(text),
        PPTokenKind::WhitespaceSequence
        | PPTokenKind::NewLine
        | PPTokenKind::EndOfFile
        | PPTokenKind::Placemarker
        | PPTokenKind::SharedExpansion
        | PPTokenKind::Comment => Ok(()),
        _ => Ok(()),
    }
}

pub fn EmitPPTokens_options(
    source: &SourceBuffer,
    output: &mut dyn IPPTokenStream,
    options: &PPLexerOptions<'_>,
) -> Result<(), SourceFailure> {
    let mut lexer = crate::compat::cpp_try!(PPLexer::new(source, options));
    let mut lines = SourceLineCursor::new(source);
    let mut text = ByteString::new();
    loop {
        let token = *crate::compat::cpp_try!(lexer.next());
        if token.kind == PPTokenKind::EndOfFile {
            crate::compat::cpp_try!(output.emit_eof());
            return Ok(());
        }
        if token.kind == PPTokenKind::WhitespaceSequence {
            crate::compat::cpp_try!(output.emit_whitespace_sequence());
            continue;
        }

        let position = lines.advance_to(token.begin);
        crate::compat::cpp_try!(output.set_source_location(position.line, position.column));
        if token.kind == PPTokenKind::NewLine {
            crate::compat::cpp_try!(output.emit_new_line());
            continue;
        }
        // next() published this token through finish, whose (spelling, length)
        // view is the lexer's current source or scratch extent; the lexer is
        // not demanded again before this copy.
        let spelling = lexer.current_spelling().0;
        crate::compat::cpp_try!(text.assign(spelling).map_err(SourceFailure::String));
        crate::compat::cpp_try!(EmitSpelledToken(output, token.kind, &text));
    }
}
