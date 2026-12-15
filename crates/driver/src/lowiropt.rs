// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
use super::internal_error_h::InternalError;
use super::lowir_program_h::Program;
use super::lowir_text_parser_cpp::Error as ReadError;
use super::lowir_text_reader_cpp::read_program_files;
use super::lowir_text_reader_h::ReadStatistics;
use super::lowir_text_writer_h::write_program_file;
use super::lowir_validator_h::{Diagnostic, describe, validate_constructed_program};
#[cfg(not(feature = "telemetry-off"))]
use super::optimizer_h::describe_stats;
use super::optimizer_h::{OptimizerOptions, OptimizerStats, optimize_program, parse_inline_limit};
use super::target_model_h::has_gnu_sincos;
use super::tool_errors_h::InvocationError;
use super::{telemetry_h, tool_help::lowiropt_help_text};
use crate::compat::byte_string::{ByteString, StringError};
#[cfg(not(feature = "telemetry-off"))]
use crate::compat::host_metrics;
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::{BadAlloc, vector};
pub use crate::tool_arguments::has_lowir_arg as has_arg;
pub use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;
use std::ffi::CStr;

pub fn collect_args(argv: &Arguments<'_>) -> Result<Vec<ByteString>, ToolFailure> {
    crate::tool_arguments::collect_args(argv)
}

pub struct Invocation {
    pub has_level: bool,
    pub options: OptimizerOptions,
    pub outfile: ByteString,
    pub inputs: Vec<ByteString>,
    pub stats: bool,
    pub validate: bool,
}
impl Drop for Invocation {
    fn drop(&mut self) {
        // Release the owned members in C++ reverse declaration order.
        drop(std::mem::take(&mut self.inputs));
        drop(std::mem::replace(&mut self.outfile, ByteString::new()));
        drop(std::mem::take(&mut self.options));
    }
}

pub fn parse_invocation(args: &[ByteString]) -> Result<Invocation, ToolFailure> {
    let mut invocation = Invocation {
        has_level: false,
        options: OptimizerOptions::default(),
        outfile: ByteString::new(),
        inputs: Vec::new(),
        stats: false,
        validate: false,
    };
    let mut merge_functions = None;
    let mut i = 0;
    while i < args.len() {
        let option = &args[i];
        if option.len() == 3
            && option.as_bytes()[0] == b'-'
            && option.as_bytes()[1] == b'O'
            && ((b'0'..=b'3').contains(&option.as_bytes()[2])
                || matches!(option.as_bytes()[2], b's' | b'z'))
        {
            if invocation.has_level {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"multiple optimization levels provided",
                )?));
            }
            invocation.has_level = true;
            invocation.options.minimize_size = option.as_bytes()[2] == b'z';
            invocation.options.level = if matches!(option.as_bytes()[2], b's' | b'z') {
                2
            } else {
                (option.as_bytes()[2] - b'0') as i32
            };
        } else if option.as_bytes() == b"-o" {
            i += 1;
            if i == args.len() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"missing output file after -o",
                )?));
            }
            if !invocation.outfile.is_empty() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"multiple output files provided",
                )?));
            }
            invocation.outfile.assign(args[i].as_bytes())?;
        } else if option.as_bytes() == b"--inline-limit" {
            i += 1;
            if i == args.len() || !parse_inline_limit(&args[i], &mut invocation.options.limits)? {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"invalid --inline-limit",
                )?));
            }
        } else if matches!(
            option.as_bytes(),
            b"-fmerge-functions" | b"-fno-merge-functions"
        ) {
            merge_functions = Some(option.as_bytes() == b"-fmerge-functions");
        } else if option.as_bytes() == b"--stats" {
            if !telemetry_h::kEnabled {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    telemetry_h::kUnavailable,
                )?));
            }
            invocation.stats = true;
        } else if option.as_bytes() == b"--validate" {
            invocation.validate = true;
        } else if option.as_bytes() == b"--verify-passes" {
            invocation.options.verify_passes = true;
        } else if option.as_bytes().starts_with(b"--verify-passes=") {
            // Keep the source's literal compare count of 16. The literal has
            // 16 bytes, including '=', so the suffix begins at exactly 16.
            invocation.options.verify_passes = true;
            invocation.options.verify_dump = ByteString::from_bytes(&option.as_bytes()[16..])?;
        } else if !option.is_empty() && option.as_bytes()[0] == b'-' {
            let mut message = ByteString::new();
            message.reserve(b"unknown option: ".len() + option.len())?;
            message.append(b"unknown option: ")?;
            message.append(option.as_bytes())?;
            return Err(ToolFailure::Invocation(InvocationError::from_string(
                message.as_bytes(),
            )?));
        } else {
            vector::push_string_copy(&mut invocation.inputs, option)?;
        }
        i += 1;
    }
    invocation
        .options
        .configure_function_merging(merge_functions);
    if !invocation.has_level || invocation.outfile.is_empty() || invocation.inputs.is_empty() {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            c"usage: lowiropt -O<0-3> -o <outfile> <lowirfile>...",
        )?));
    }
    Ok(invocation)
}

#[cfg(not(feature = "telemetry-off"))]
pub fn milliseconds_since(start: i64) -> f64 {
    host_metrics::steady_now().wrapping_sub(start) as f64 / 1_000_000.0
}

pub fn run_lowiropt_mode(
    args: &[ByteString],
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, ToolFailure> {
    if has_arg(args, c"--batch-stdin", None) {
        return Ok(run_not_implemented_batch_mode(cin, cout));
    }
    if has_arg(args, c"--help", Some(c"-h")) {
        cout.insert_bytes(lowiropt_help_text().to_bytes());
        cout.insert_bytes(b"  -Os, -Oz   optimize for smaller code\n");
        cout.insert_bytes(b"  -f[no-]merge-functions   fold identical functions before inlining (default at -O2 and above)\n");
        return Ok(0);
    }
    let mut invocation = parse_invocation(args)?;
    let mut program = Program::new()?;
    let mut read = ReadStatistics::new();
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
    let mut stats = OptimizerStats::default();
    invocation.options.has_gnu_sincos = has_gnu_sincos(program.target);
    optimize_program(&mut program, &invocation.options, Some(&mut stats))?;
    let mut diagnostic = Diagnostic::default();
    if invocation.validate && !validate_constructed_program(&program, &mut diagnostic, true)? {
        let mut message = describe(&program, &diagnostic)?;
        message.insert_prefix(b"optimized LowIR is invalid: ")?;
        return Err(ToolFailure::Internal(InternalError::from_string(
            message.as_bytes(),
            InternalError::kNoLocation,
        )?));
    }
    #[cfg(not(feature = "telemetry-off"))]
    let start = host_metrics::steady_now();
    if !write_program_file(&program, &invocation.outfile)? {
        cerr.insert_bytes(cout, b"ERROR: cannot write ");
        cerr.insert_bytes(cout, invocation.outfile.as_bytes());
        cerr.endl(cout);
        return Ok(1);
    }
    #[cfg(not(feature = "telemetry-off"))]
    if invocation.stats {
        let rss = host_metrics::peak_rss();
        let description = describe_stats(&stats)?;
        cerr.insert_bytes(cout, description.as_bytes());
        cerr.insert_bytes(cout, b" parse_ms=");
        let mut buffer = [0; 64];
        cerr.insert_bytes(
            cout,
            host_metrics::default_float(read.parse_ms, &mut buffer),
        );
        cerr.insert_bytes(cout, b" validate_ms=");
        cerr.insert_bytes(
            cout,
            host_metrics::default_float(read.validate_ms, &mut buffer),
        );
        cerr.insert_bytes(cout, b" write_ms=");
        cerr.insert_bytes(
            cout,
            host_metrics::default_float(milliseconds_since(start), &mut buffer),
        );
        cerr.insert_bytes(cout, b" peak_rss_kb=");
        let mut digits = [0; 20];
        cerr.insert_bytes(cout, host_metrics::decimal_long(rss, &mut digits));
        cerr.endl(cout);
    }
    Ok(0)
}

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    let result =
        crate::tool_arguments::with_args(argv, |args| run_lowiropt_mode(args, cin, cout, cerr));
    crate::tool_io::finish(
        result,
        cout,
        cerr,
        |error| matches!(error, ToolFailure::Internal(_)),
        ToolFailure::what,
    )
}

pub enum ToolFailure {
    Allocation(BadAlloc),
    String(StringError),
    Invocation(InvocationError),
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
            Self::Internal(e) => e.logic_error.what(),
            Self::Read(ReadError::Failure(e)) => {
                CStr::from_bytes_until_nul(e.message.as_bytes_with_nul()).unwrap()
            }
        }
    }
}
