// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/ppexpr.cpp, including the unwrapped batch fallback.

use super::controlling_expression_h::{
    ControllingExpressionEvaluator, ControllingExpressionResult, ControllingExpressionStatus,
    MacroDefinitionQuery, MacroDefinitionQueryBase,
};
use super::internal_error_h::InternalError;
use super::language_mode_h::{LanguageModeFailure, ReadTokenToolMode};
use super::pp_arithmetic_h::PPValue;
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

pub fn MockIsDefinedIdentifier(identifier: &[u8], length: u32) -> bool {
    length != 0 && (identifier[0] & 1) != 0
}

pub struct MockMacroDefinitions {
    base_: MacroDefinitionQueryBase,
}

impl MacroDefinitionQuery for MockMacroDefinitions {
    fn is_defined(&self, spelling: &[u8], length: u32) -> Result<bool, SourceFailure> {
        Ok(MockIsDefinedIdentifier(spelling, length))
    }
}

pub struct ResultWriter<'a> {
    out_: &'a mut (dyn OutputStream + 'a),
    buffer_: ByteString,
}

const kFlushSize: usize = 64 * 1024;

impl<'a> ResultWriter<'a> {
    pub fn new(out: &'a mut (dyn OutputStream + 'a)) -> Result<Self, StringError> {
        let mut writer = Self {
            out_: out,
            buffer_: ByteString::new(),
        };
        writer.buffer_.reserve(kFlushSize + 64)?;
        Ok(writer)
    }

    pub fn write(&mut self, result: &ControllingExpressionResult) -> Result<(), StringError> {
        if result.status == ControllingExpressionStatus::Invalid {
            self.buffer_.append(b"error\n")?;
        } else if result.status == ControllingExpressionStatus::Valid {
            self.write_value(&result.value)?;
        }
        if self.buffer_.len() >= kFlushSize {
            self.flush();
        }
        Ok(())
    }

    pub fn write_end(&mut self) -> Result<(), StringError> {
        self.buffer_.append(b"eof\n")?;
        self.flush();
        Ok(())
    }

    pub fn stream(&mut self) -> &mut (dyn OutputStream + 'a) {
        self.out_
    }

    pub fn flush(&mut self) {
        self.out_.write(self.buffer_.as_bytes());
        self.out_.flush();
        self.buffer_.erase_suffix(0);
    }

    fn write_value(&mut self, value: &PPValue) -> Result<(), StringError> {
        let negative = !value.is_unsigned && (value.bits >> 63) != 0;
        let mut magnitude = if negative {
            0u64.wrapping_sub(value.bits)
        } else {
            value.bits
        };
        let mut digits = [0u8; 24];
        let end = digits.len();
        let mut first = end;
        loop {
            first -= 1;
            digits[first] = b'0' + (magnitude % 10) as u8;
            magnitude /= 10;
            if magnitude == 0 {
                break;
            }
        }
        if negative {
            first -= 1;
            digits[first] = b'-';
        }
        self.buffer_.append(&digits[first..end])?;
        if value.is_unsigned {
            self.buffer_.push_back(b'u')?;
        }
        self.buffer_.push_back(b'\n')?;
        Ok(())
    }
}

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

// Result propagation supplies the outer try's unwind boundary. The inner
// SourceError catch retains source, lexer, macros, evaluator and writer; other
// failures destroy them in the original reverse order before outer diagnostics.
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
    let macros = MockMacroDefinitions {
        base_: MacroDefinitionQueryBase,
    };
    let mut evaluator = ControllingExpressionEvaluator::new(&macros, mode.literals, false);
    evaluator.set_cxx_edition(mode.edition);
    let mut output = ResultWriter::new(cout)?;
    loop {
        let result = match evaluator.evaluate_lexer(&mut lexer) {
            Ok(result) => result,
            Err(error) => match error.into_kind() {
                SourceFailureKind::Lexical(error) => {
                    output.flush();
                    cerr.insert_bytes(output.stream(), b"ERROR: <stdin>:");
                    let message = FormatSourceError(&source, &error)?;
                    cerr.insert_bytes(output.stream(), message.as_bytes());
                    cerr.endl(output.stream());
                    return Ok(1);
                }
                other => return Err(SourceFailure::throw(other).into()),
            },
        };
        output.write(&result)?;
        if result.end_of_file {
            break;
        }
    }
    output.write_end()?;
    Ok(0)
}

enum ToolFailure {
    Internal(InternalError),
    // The thrown object itself, taken from its slot at this boundary.
    Source(SourceFailureKind),
    Mode(LanguageModeFailure),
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

impl ToolFailure {
    fn what(&self) -> &CStr {
        match self {
            Self::Mode(error) => error.what(),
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
