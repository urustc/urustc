// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/posttoken.cpp, including the unwrapped batch fallback.

use super::identifier_table_h::{InternError, InternErrorKind};
use super::internal_error_h::InternalError;
use super::language_mode_h::{LanguageModeFailure, ReadTokenToolMode};
use super::post_token_h::PostTokenKind;
use super::post_token_writer_h::PostTokenWriter;
use super::post_tokenizer_h::{PostTokenFailure, PostTokenFailureKind};
use super::pp_lexer_h::PPLexer;
use super::source_buffer_h::{
    FormatSourceError, ReadSourceFailure, ReadSourceFailureKind, SourceBuffer, SourceFailure,
    SourceFailureKind,
};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use std::ffi::CStr;
use urc_frontend_cpp::token_input::StandalonePostTokenizer;

pub use super::tool_io::{HasBatchStdinArg, RunNotImplementedBatchMode};

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    super::tool_io::finish(
        main_body(argv, cin, cout, cerr),
        cout,
        cerr,
        |error| matches!(error, ToolFailure::Internal(_)),
        ToolFailure::what,
    )
}

// A separate Result scope implements outer try unwinding. Locals drop in the
// original reverse order: output, tokens, lexer, source. The inner SourceError
// handler retains all four owners, including the writer's destructor flush.
fn main_body(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, ToolFailure> {
    if HasBatchStdinArg(argv)? {
        return Ok(RunNotImplementedBatchMode(cin, cout));
    }
    let mode = ReadTokenToolMode(argv)?;
    let source = match SourceBuffer::ReadFrom(cin) {
        Ok(source) => source,
        Err(error) => match error.into_kind() {
            ReadSourceFailureKind::Source(error) => return Err(error.into()),
            ReadSourceFailureKind::Stream(never) => match never {},
        },
    };
    let mut lexer = PPLexer::new(&source, &mode.lexer_options())?;
    let mut tokens = StandalonePostTokenizer::new(&mut lexer, mode.literals, mode.edition);
    let mut output = PostTokenWriter::borrow(cout);
    loop {
        // tokens and lexer are stationary; no earlier token view remains live
        // across this demand. The source and lexer scratch remain valid.
        let token = match tokens.next_token() {
            Ok(token) => token,
            Err(error) => match error.into_kind() {
                PostTokenFailureKind::Input(input) => match input.into_kind() {
                    SourceFailureKind::Lexical(error) => {
                        output.flush();
                        cerr.insert_bytes(output.stream(), b"ERROR: <stdin>:");
                        let message = FormatSourceError(&source, &error)?;
                        cerr.insert_bytes(output.stream(), message.as_bytes());
                        cerr.endl(output.stream());
                        return Ok(1);
                    }
                    other => {
                        return Err(PostTokenFailure::Input(SourceFailure::throw(other)).into());
                    }
                },
                other => return Err(PostTokenFailure::throw(other).into()),
            },
        };
        token.write_to(&mut output)?;
        if token.kind() == PostTokenKind::EndOfFile {
            break;
        }
    }
    output.flush();
    Ok(0)
}

// Typed exception identity is retained through the outer catches. Interning is
// disabled here, but its propagated exception variants remain exhaustive.
enum ToolFailure {
    Internal(InternalError),
    // The thrown object itself, taken from its slot at this boundary.
    Source(SourceFailureKind),
    Mode(LanguageModeFailure),
    Diagnostic(crate::failure::Failure),
}

impl From<LanguageModeFailure> for ToolFailure {
    fn from(value: LanguageModeFailure) -> Self {
        Self::Mode(value)
    }
}

impl From<SourceFailure> for ToolFailure {
    fn from(value: SourceFailure) -> Self {
        Self::Source(value.into_kind())
    }
}

impl From<StringError> for ToolFailure {
    fn from(value: StringError) -> Self {
        Self::Source(SourceFailureKind::String(value))
    }
}

impl From<PostTokenFailure<SourceFailure>> for ToolFailure {
    fn from(value: PostTokenFailure<SourceFailure>) -> Self {
        Self::Source(match value.into_kind() {
            PostTokenFailureKind::Input(error) => error.into_kind(),
            PostTokenFailureKind::Diagnostic(error) => return Self::Diagnostic(error.into()),
            PostTokenFailureKind::String(error) => SourceFailureKind::String(error),
            PostTokenFailureKind::Intern(error) => match error.into_kind() {
                InternErrorKind::Allocation(error) => SourceFailureKind::Allocation(error),
                InternErrorKind::Limit(error) => SourceFailureKind::Limit(error),
            },
        })
    }
}

impl ToolFailure {
    fn what(&self) -> &CStr {
        match self {
            Self::Mode(error) => error.what(),
            Self::Diagnostic(error) => error.what(),
            Self::Internal(error) => error.logic_error.what(),
            Self::Source(error) => match error {
                SourceFailureKind::Allocation(_) => c"std::bad_alloc",
                SourceFailureKind::String(StringError::Allocation(_)) => c"std::bad_alloc",
                SourceFailureKind::String(StringError::Length(error)) => error.what(),
                SourceFailureKind::Limit(error) => error.0.what(),
                SourceFailureKind::InputOutput(error) => error.0.what(),
                SourceFailureKind::Lexical(error) => error.runtime_error.what(),
            },
        }
    }
}
