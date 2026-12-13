//! Translation of dev/pptoken.cpp. The separately mapped linked test runner
//! dispatches this tool entry, including its original unwrapped batch fallback.

use super::DebugPPTokenStream_h::DebugPPTokenStream;
use super::internal_error_h::InternalError;
use super::language_mode_h::{LanguageModeFailure, ReadTokenToolMode};
use super::pp_token_emitter_h::EmitPPTokens_options;
use super::source_buffer_h::{
    FormatSourceError, ReadSourceFailure, ReadSourceFailureKind, SourceBuffer, SourceFailure,
    SourceFailureKind,
};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use std::ffi::CStr;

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

// Rust requires a propagation scope for the outer try/catch. This helper owns
// precisely its locals; returning an error drops output then source before the
// outer handlers run. The inner SourceError handler keeps both owners live.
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
    let mut output = DebugPPTokenStream::new(cout);
    match EmitPPTokens_options(&source, &mut output, &mode.lexer_options()) {
        Ok(()) => Ok(0),
        Err(error) => match error.into_kind() {
            SourceFailureKind::Lexical(error) => {
                output.cout.flush();
                cerr.insert_bytes(output.cout, b"ERROR: <stdin>:");
                let message = FormatSourceError(&source, &error)?;
                cerr.insert_bytes(output.cout, message.as_bytes());
                cerr.endl(output.cout);
                Ok(1)
            }
            other => Err(SourceFailure::throw(other).into()),
        },
    }
}

/// Distinct catch identities at the driver boundary. No panic substitutes for
/// an input rejection or an internal compiler error.
pub enum ToolFailure {
    Internal(InternalError),
    // The thrown object itself, taken from its slot at this boundary.
    Source(SourceFailureKind),
    LanguageMode(LanguageModeFailure),
}

impl From<LanguageModeFailure> for ToolFailure {
    fn from(value: LanguageModeFailure) -> Self {
        Self::LanguageMode(value)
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

impl ToolFailure {
    pub fn what(&self) -> &CStr {
        match self {
            Self::Internal(error) => error.logic_error.what(),
            Self::LanguageMode(error) => error.what(),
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
