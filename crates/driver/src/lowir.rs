// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/lowir.cpp.
use super::internal_error_h::InternalError;
use super::lowir_exercises_h::build_exercise;
use super::lowir_program_h::Program;
use super::lowir_text_parser_cpp::Error as ReadError;
use super::lowir_text_reader_cpp::read_program_files;
use super::lowir_text_reader_h::ReadStatistics;
use super::lowir_text_writer_h::write_program_file;
use super::lowir_validator_h::{Diagnostic, describe, validate_constructed_program};
use super::tool_errors_h::{InputOutputError, InvocationError};
use super::{telemetry_h, tool_help_text_h::lowir_help_text};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::{BadAlloc, host_metrics, vector};
pub use crate::tool_arguments::has_lowir_arg as has_arg;
pub use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;
use std::ffi::CStr;

pub fn collect_args(argv: &Arguments<'_>) -> Result<Vec<ByteString>, ToolFailure> {
    crate::tool_arguments::collect_args(argv)
}

pub struct Invocation {
    pub outfile: ByteString,
    pub inputs: Vec<ByteString>,
    pub exercise: ByteString,
    pub stats: bool,
}
impl Drop for Invocation {
    fn drop(&mut self) {
        // C++ destroys members in reverse declaration order.
        drop(std::mem::replace(&mut self.exercise, ByteString::new()));
        drop(std::mem::take(&mut self.inputs));
        drop(std::mem::replace(&mut self.outfile, ByteString::new()));
    }
}

pub fn parse_invocation(args: &[ByteString]) -> Result<Invocation, ToolFailure> {
    let mut invocation = Invocation {
        outfile: ByteString::new(),
        inputs: Vec::new(),
        exercise: ByteString::new(),
        stats: false,
    };
    let mut i = 0;
    while i < args.len() {
        let option = ByteString::from_bytes(args[i].as_bytes())?;
        if option.as_bytes() == b"-o" || option.as_bytes() == b"--exercise" {
            i += 1;
            if i == args.len() {
                let message = joined(b"missing value after ", &option)?;
                return Err(ToolFailure::Invocation(InvocationError::from_string(
                    message.as_bytes(),
                )?));
            }
            let value = if option.as_bytes() == b"-o" {
                &mut invocation.outfile
            } else {
                &mut invocation.exercise
            };
            if !value.is_empty() {
                let message = joined(b"repeated option: ", &option)?;
                return Err(ToolFailure::Invocation(InvocationError::from_string(
                    message.as_bytes(),
                )?));
            }
            value.assign(args[i].as_bytes())?;
        } else if option.as_bytes() == b"--stats" {
            if !telemetry_h::kEnabled {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    telemetry_h::kUnavailable,
                )?));
            }
            invocation.stats = true;
        } else if !option.is_empty() && option.as_bytes()[0] == b'-' {
            let message = joined(b"unknown option: ", &option)?;
            return Err(ToolFailure::Invocation(InvocationError::from_string(
                message.as_bytes(),
            )?));
        } else {
            vector::push_string_copy(&mut invocation.inputs, &option)?;
        }
        i += 1;
    }
    if invocation.outfile.is_empty()
        || invocation.inputs.is_empty() == (invocation.exercise.is_empty())
    {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            c"expected input files or one exercise",
        )?));
    }
    Ok(invocation)
}

pub fn milliseconds_since(start: i64) -> f64 {
    host_metrics::steady_now().wrapping_sub(start) as f64 / 1_000_000.0
}

pub fn report_stats(
    program: &Program,
    read: &ReadStatistics,
    build_ms: f64,
    write_ms: f64,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) {
    #[cfg(feature = "telemetry-off")]
    let _ = (program, read, build_ms, write_ms, cout, cerr);
    #[cfg(not(feature = "telemetry-off"))]
    {
        let (mut blocks, mut instructions, mut temps, mut literals, mut operands) =
            (0usize, 0usize, 0usize, 0usize, 0usize);
        for function in &program.functions {
            let Some(body) = function.body.get() else {
                continue;
            };
            blocks = blocks.wrapping_add(body.blocks.len());
            instructions = instructions.wrapping_add(body.instructions.len());
            temps = temps.wrapping_add(body.temps.len());
            literals = literals.wrapping_add(body.literals.len());
            operands = operands.wrapping_add(body.operands.len());
        }
        let rss = host_metrics::peak_rss();
        cerr.insert_bytes(cout, b"lowir stats: source_bytes=");
        cerr.insert_size(cout, read.source_bytes as usize);
        cerr.insert_bytes(cout, b" symbols=");
        cerr.insert_size(cout, program.symbols.len());
        cerr.insert_bytes(cout, b" functions=");
        cerr.insert_size(cout, program.functions.len());
        cerr.insert_bytes(cout, b" globals=");
        cerr.insert_size(cout, program.globals.len());
        cerr.insert_bytes(cout, b" data_items=");
        cerr.insert_size(cout, program.data_items.len());
        cerr.insert_bytes(cout, b" signatures=");
        cerr.insert_size(cout, program.signatures.len());
        cerr.insert_bytes(cout, b" blocks=");
        cerr.insert_size(cout, blocks);
        cerr.insert_bytes(cout, b" instructions=");
        cerr.insert_size(cout, instructions);
        cerr.insert_bytes(cout, b" temps=");
        cerr.insert_size(cout, temps);
        cerr.insert_bytes(cout, b" literals=");
        cerr.insert_size(cout, literals);
        cerr.insert_bytes(cout, b" extra_operands=");
        cerr.insert_size(cout, operands);
        cerr.insert_bytes(cout, b" names=");
        cerr.insert_size(cout, program.names().size() as usize);
        cerr.insert_bytes(cout, b" name_arena_bytes=");
        cerr.insert_size(cout, program.names().arena_bytes_reserved());
        let mut buffer = [0; 64];
        cerr.insert_bytes(cout, b" parse_ms=");
        cerr.insert_bytes(
            cout,
            host_metrics::default_float(read.parse_ms, &mut buffer),
        );
        cerr.insert_bytes(cout, b" validate_ms=");
        cerr.insert_bytes(
            cout,
            host_metrics::default_float(read.validate_ms, &mut buffer),
        );
        cerr.insert_bytes(cout, b" build_ms=");
        cerr.insert_bytes(cout, host_metrics::default_float(build_ms, &mut buffer));
        cerr.insert_bytes(cout, b" write_ms=");
        cerr.insert_bytes(cout, host_metrics::default_float(write_ms, &mut buffer));
        cerr.insert_bytes(cout, b" peak_rss_kb=");
        let mut digits = [0; 20];
        cerr.insert_bytes(cout, host_metrics::decimal_long(rss, &mut digits));
        cerr.endl(cout);
    }
}

pub fn run_lowir_mode(
    args: &[ByteString],
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, ToolFailure> {
    if has_arg(args, c"--batch-stdin", None) {
        return Ok(run_not_implemented_batch_mode(cin, cout));
    }
    if has_arg(args, c"--help", Some(c"-h")) {
        cout.insert_bytes(lowir_help_text().to_bytes());
        return Ok(0);
    }
    let invocation = parse_invocation(args)?;
    let mut program = Program::new()?;
    let mut read = ReadStatistics::new();
    let mut build_ms = 0.0;
    if !invocation.exercise.is_empty() {
        let start = host_metrics::steady_now();
        if !build_exercise(&mut program, &invocation.exercise)? {
            let message = joined(b"unknown LowIR exercise: ", &invocation.exercise)?;
            return Err(ToolFailure::Invocation(InvocationError::from_string(
                message.as_bytes(),
            )?));
        }
        let mut diagnostic = Diagnostic::default();
        if !validate_constructed_program(&program, &mut diagnostic, true)? {
            let mut message = describe(&program, &diagnostic)?;
            message.insert_prefix(b"invalid exercise program: ")?;
            return Err(ToolFailure::Internal(InternalError::from_string(
                message.as_bytes(),
                InternalError::kNoLocation,
            )?));
        }
        build_ms = milliseconds_since(start);
    } else {
        let mut error = ByteString::new();
        if !read_program_files(
            &mut program,
            invocation.inputs.as_slice(),
            &mut error,
            Some(&mut read),
        )? {
            cerr.insert_bytes(cout, b"ERROR: ");
            cerr.insert_bytes(cout, error.as_bytes());
            cerr.endl(cout);
            return Ok(1);
        }
    }
    let start = host_metrics::steady_now();
    if !write_program_file(&program, &invocation.outfile)? {
        let message = joined(b"cannot write ", &invocation.outfile)?;
        return Err(ToolFailure::Io(InputOutputError::from_string(
            message.as_bytes(),
        )?));
    }
    if invocation.stats {
        report_stats(
            &program,
            &read,
            build_ms,
            milliseconds_since(start),
            cout,
            cerr,
        );
    }
    Ok(0)
}

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    // The argument temporary survives run_lowir_mode and dies before catches.
    let result = (|| {
        let args = collect_args(argv)?;
        run_lowir_mode(&args, cin, cout, cerr)
    })();
    crate::tool_io::finish(
        result,
        cout,
        cerr,
        |error| matches!(error, ToolFailure::Internal(_)),
        ToolFailure::what,
    )
}

// const char* + const string& reserves once before either append.
fn joined(prefix: &[u8], text: &ByteString) -> Result<ByteString, StringError> {
    let mut message = ByteString::new();
    message.reserve(prefix.len() + text.len())?;
    message.append(prefix)?;
    message.append(text.as_bytes())?;
    Ok(message)
}

pub enum ToolFailure {
    Allocation(BadAlloc),
    String(StringError),
    Invocation(InvocationError),
    Io(InputOutputError),
    Internal(InternalError),
    Read(ReadError),
}
impl From<BadAlloc> for ToolFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<StringError> for ToolFailure {
    fn from(e: StringError) -> Self {
        Self::String(e)
    }
}
impl From<ReadError> for ToolFailure {
    fn from(e: ReadError) -> Self {
        Self::Read(e)
    }
}
impl ToolFailure {
    pub fn what(&self) -> &CStr {
        match self {
            Self::Allocation(_)
            | Self::String(StringError::Allocation(_))
            | Self::Read(ReadError::Allocation(_)) => c"std::bad_alloc",
            Self::String(StringError::Length(e)) | Self::Read(ReadError::Length(e)) => e.what(),
            Self::Invocation(e) => e.0.what(),
            Self::Io(e) => e.0.what(),
            Self::Internal(e) => e.logic_error.what(),
            Self::Read(ReadError::Failure(e)) => {
                CStr::from_bytes_until_nul(e.message.as_bytes_with_nul()).unwrap()
            }
        }
    }
}
