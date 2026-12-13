// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/abimangle.cpp.
use super::abi_encoder_h::{EncoderError, EncoderErrorKind};
use super::abi_fact_reader_cpp::{FactFileError, FactReadError, mangle_fact_files};
use super::abi_graph_h::{GraphError, GraphErrorKind};
use super::abi_stats_h::AbiMangleStats;
use super::file_handle_h::FileHandle;
use super::internal_error_h::CPPGM_EXIT_INTERNAL_ERROR;
use super::telemetry_h;
use super::tool_errors_h::{InputOutputError, InvocationError};
use super::tool_help_text_h::abimangle_help_text;
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_input::path_prefix;
use crate::compat::host_metrics;
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::StandardError;
use crate::compat::tool_boundary::Arguments;
use crate::compat::{stdio, vector};
use std::{ffi::CStr, ptr};

pub struct Invocation {
    outfile: ByteString,
    inputs: Vec<ByteString>,
    stats: bool,
}
impl Drop for Invocation {
    fn drop(&mut self) {
        // C++ destroys members in reverse declaration order.
        drop(std::mem::take(&mut self.inputs));
        drop(std::mem::replace(&mut self.outfile, ByteString::new()));
    }
}

pub fn has_help_arg(argv: &Arguments<'_>) -> Result<bool, StringError> {
    for i in 1..argv.len() {
        let arg = ByteString::from_bytes(argv.get(i).to_bytes())?;
        if arg.as_bytes() == b"--help" || arg.as_bytes() == b"-h" {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn parse_invocation(argv: &Arguments<'_>) -> Result<Invocation, ToolFailure> {
    let mut invocation = Invocation {
        outfile: ByteString::new(),
        inputs: Vec::new(),
        stats: false,
    };
    let mut i = 1;
    while i < argv.len() {
        let arg = ByteString::from_bytes(argv.get(i).to_bytes())?;
        if arg.as_bytes() == b"-o" {
            if i + 1 >= argv.len() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"missing output file after -o",
                )?));
            }
            if !invocation.outfile.is_empty() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"repeated option: -o",
                )?));
            }
            i += 1;
            invocation.outfile.assign(argv.get(i).to_bytes())?;
        } else if arg.as_bytes() == b"--stats" {
            if !telemetry_h::kEnabled {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    telemetry_h::kUnavailable,
                )?));
            }
            invocation.stats = true;
        } else if arg.len() > 1 && arg.as_bytes()[0] == b'-' {
            let message = joined(b"unknown option: ", &arg, b"")?;
            return Err(ToolFailure::Invocation(InvocationError::from_string(
                message.as_bytes(),
            )?));
        } else {
            vector::push_string_copy(&mut invocation.inputs, &arg)?;
        }
        i += 1;
    }
    if invocation.outfile.is_empty() || invocation.inputs.is_empty() {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            c"invalid usage",
        )?));
    }
    Ok(invocation)
}

pub fn report_stats(
    stats: &AbiMangleStats,
    mangle_ms: f64,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) {
    #[cfg(feature = "telemetry-off")]
    let _ = (stats, mangle_ms, cout, cerr);
    #[cfg(not(feature = "telemetry-off"))]
    {
        let rss = host_metrics::peak_rss();
        cerr.insert_bytes(cout, b"abimangle stats: source_files=");
        cerr.insert_size(cout, stats.source_files as usize);
        cerr.insert_bytes(cout, b" source_bytes=");
        cerr.insert_size(cout, stats.source_bytes as usize);
        cerr.insert_bytes(cout, b" cases=");
        cerr.insert_size(cout, stats.cases as usize);
        cerr.insert_bytes(cout, b" records=");
        cerr.insert_size(cout, stats.records as usize);
        cerr.insert_bytes(cout, b" definitions=");
        cerr.insert_size(cout, stats.definitions as usize);
        cerr.insert_bytes(cout, b" peak_graph_nodes=");
        cerr.insert_size(cout, stats.peak_graph_nodes as usize);
        cerr.insert_bytes(cout, b" peak_graph_bytes=");
        cerr.insert_size(cout, stats.peak_graph_bytes as usize);
        cerr.insert_bytes(cout, b" substitution_lookups=");
        cerr.insert_size(cout, stats.substitution_lookups as usize);
        cerr.insert_bytes(cout, b" substitution_hits=");
        cerr.insert_size(cout, stats.substitution_hits as usize);
        cerr.insert_bytes(cout, b" substitution_entries=");
        cerr.insert_size(cout, stats.substitution_entries as usize);
        cerr.insert_bytes(cout, b" entity_references=");
        cerr.insert_size(cout, stats.entity_references as usize);
        cerr.insert_bytes(cout, b" output_bytes=");
        cerr.insert_size(cout, stats.output_bytes as usize);
        cerr.insert_bytes(cout, b" mangle_ms=");
        let mut buffer = [0; 64];
        cerr.insert_bytes(cout, host_metrics::default_float(mangle_ms, &mut buffer));
        cerr.insert_bytes(cout, b" peak_rss_kb=");
        let mut digits = [0; 20];
        cerr.insert_bytes(cout, host_metrics::decimal_long(rss, &mut digits));
        cerr.endl(cout);
    }
}

pub fn run_abimangle(
    argv: &Arguments<'_>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, ToolFailure> {
    if has_help_arg(argv)? {
        cout.insert_bytes(abimangle_help_text().to_bytes());
        return Ok(0);
    }
    let invocation = parse_invocation(argv)?;
    let start = host_metrics::steady_now();
    let mut stats = AbiMangleStats::default();
    let mut out = FileHandle::open(path_prefix(&invocation.outfile), c"wb");
    if out.get().is_null() {
        let message = joined(b"unable to open output file '", &invocation.outfile, b"'")?;
        return Err(ToolFailure::Io(InputOutputError::from_string(
            message.as_bytes(),
        )?));
    }
    mangle_fact_files(&invocation.inputs, &mut out, Some(&mut stats))?;
    if !out.close() {
        let message = joined(b"unable to write output file '", &invocation.outfile, b"'")?;
        return Err(ToolFailure::Io(InputOutputError::from_string(
            message.as_bytes(),
        )?));
    }
    let mangle_ms = host_metrics::steady_now().wrapping_sub(start) as f64 / 1_000_000.0;
    if invocation.stats {
        report_stats(&stats, mangle_ms, cout, cerr);
    }
    Ok(0)
}

pub fn main(
    argv: &Arguments<'_>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    match run_abimangle(argv, cout, cerr) {
        Ok(status) => status,
        Err(error) if error.is_internal() => {
            cerr.insert_bytes(cout, b"internal compiler error: ");
            cerr.insert_bytes(cout, error.what().to_bytes());
            cerr.endl(cout);
            CPPGM_EXIT_INTERNAL_ERROR
        }
        Err(error) => {
            cerr.insert_bytes(cout, b"abimangle: ");
            cerr.insert_bytes(cout, error.what().to_bytes());
            cerr.insert_bytes(cout, b"\n");
            1
        }
    }
}

// const char* + const string& reserves once for both operands. The following
// rvalue suffix append retains that capacity, including allocation failures.
fn joined(prefix: &[u8], text: &ByteString, suffix: &[u8]) -> Result<ByteString, StringError> {
    let mut message = ByteString::new();
    message.reserve(prefix.len() + text.len())?;
    message.append(prefix)?;
    message.append(text.as_bytes())?;
    message.append(suffix)?;
    Ok(message)
}

#[derive(Debug)]
pub enum ToolFailure {
    Allocation(BadAlloc),
    String(StringError),
    Invocation(InvocationError),
    Io(InputOutputError),
    Fact(FactFileError),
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
impl From<FactFileError> for ToolFailure {
    fn from(e: FactFileError) -> Self {
        Self::Fact(e)
    }
}
impl ToolFailure {
    fn is_internal(&self) -> bool {
        matches!(
            self,
            Self::Fact(FactFileError::Read(FactReadError::Graph(
                GraphErrorKind::Internal(_)
            )))
        )
    }
    fn what(&self) -> &CStr {
        fn string(e: &StringError) -> &CStr {
            match e {
                StringError::Allocation(_) => c"std::bad_alloc",
                StringError::Length(e) => e.what(),
            }
        }
        match self {
            Self::Allocation(_) => c"std::bad_alloc",
            Self::String(e) => string(e),
            Self::Invocation(e) => e.0.what(),
            Self::Io(e) => e.0.what(),
            Self::Fact(FactFileError::Read(e)) => match e {
                FactReadError::Allocation(_)
                | FactReadError::Graph(GraphErrorKind::Allocation(_)) => c"std::bad_alloc",
                FactReadError::String(e) => string(e),
                FactReadError::Fact(e) => e.0.what(),
                FactReadError::Graph(GraphErrorKind::Internal(e)) => e.logic_error.what(),
            },
            Self::Fact(FactFileError::Encoder(e)) => match e {
                EncoderErrorKind::Allocation(_) => c"std::bad_alloc",
                EncoderErrorKind::String(e) => string(e),
                EncoderErrorKind::Encoding(e) => e.0.what(),
            },
        }
    }
}
