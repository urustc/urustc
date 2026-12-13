// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Literal translation of dev/abimangle-scaffold.cpp. Independent original scaffold,
//! registered for source correspondence; never dispatched by a compiler tool.
use super::not_implemented_h::{CPPGM_EXIT_NOT_IMPLEMENTED, NotImplementedException};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::{BadAlloc, RuntimeError, vector};
use std::ffi::CStr;

use crate::compat::file_output::FileOutput;
use crate::compat::output_stream::ClassicOutputStream;
pub struct AbimangleInvocation {
    pub inputs: Vec<ByteString>,
    pub outfile: ByteString,
}
pub fn mangle_fact_files(input_paths: &[ByteString]) -> Result<ByteString, ToolFailure> {
    let _ = input_paths;
    Err(ToolFailure::NotImplemented(NotImplementedException::new()?))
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
pub fn print_help(cout: &mut dyn OutputStream) {
    cout.insert_bytes(super::tool_help_text_h::abimangle_help_text().to_bytes());
}
pub fn parse_invocation(argv: &Arguments<'_>) -> Result<AbimangleInvocation, ToolFailure> {
    let mut invocation = AbimangleInvocation {
        outfile: ByteString::new(),
        inputs: Vec::new(),
    };
    let mut i = 1;
    while i < argv.len() {
        let arg = ByteString::from_bytes(argv.get(i).to_bytes())?;
        if arg.as_bytes() == b"-o" {
            if i + 1 >= argv.len() {
                return Err(ToolFailure::logic(b"missing output file after -o")?);
            }
            i += 1;
            invocation.outfile.assign(argv.get(i).to_bytes())?;
            i += 1;
            continue;
        }
        vector::push_string_copy(&mut invocation.inputs, &arg)?;
        i += 1;
    }
    if invocation.outfile.is_empty() || invocation.inputs.is_empty() {
        return Err(ToolFailure::logic(b"invalid usage")?);
    }
    Ok(invocation)
}
pub fn run_abimangle(
    argv: &Arguments<'_>,
    cout: &mut dyn OutputStream,
) -> Result<i32, ToolFailure> {
    if has_help_arg(argv)? {
        print_help(cout);
        return Ok(0);
    }
    let invocation = parse_invocation(argv)?;
    let mut buffer = FileOutput::open(&invocation.outfile)?;
    if !buffer.is_open() {
        let mut message = ByteString::concat(
            b"unable to open output file '",
            invocation.outfile.as_bytes(),
        )?;
        message.append(b"'")?;
        return Err(ToolFailure::logic(message.as_bytes())?);
    }
    let mut out = ClassicOutputStream::new(&mut buffer);
    out.insert_bytes(mangle_fact_files(&invocation.inputs)?.as_bytes());
    Ok(0)
}
pub fn main(
    argv: &Arguments<'_>,
    _cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    match run_abimangle(argv, cout) {
        Ok(status) => status,
        Err(e) => {
            let status = if matches!(e, ToolFailure::NotImplemented(_)) {
                cerr.insert_bytes(cout, b"ERROR: ");
                CPPGM_EXIT_NOT_IMPLEMENTED
            } else {
                cerr.insert_bytes(cout, b"abimangle: ");
                1
            };
            cerr.insert_bytes(cout, e.what().to_bytes());
            if status == CPPGM_EXIT_NOT_IMPLEMENTED {
                cerr.endl(cout);
            } else {
                cerr.insert_bytes(cout, b"\n");
            }
            status
        }
    }
}

#[derive(Debug)]
pub enum ToolFailure {
    NotImplemented(NotImplementedException),
    Allocation(BadAlloc),
    Length(RuntimeError),
    Logic(RuntimeError),
}
impl From<BadAlloc> for ToolFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<StringError> for ToolFailure {
    fn from(e: StringError) -> Self {
        match e {
            StringError::Allocation(e) => Self::Allocation(e),
            StringError::Length(e) => Self::Length(e),
        }
    }
}
impl ToolFailure {
    fn logic(message: &[u8]) -> Result<Self, BadAlloc> {
        Ok(Self::Logic(RuntimeError::new(message)?))
    }
    fn what(&self) -> &CStr {
        match self {
            Self::NotImplemented(e) => e.logic_error.what(),
            Self::Allocation(_) => c"std::bad_alloc",
            Self::Logic(e) | Self::Length(e) => e.what(),
        }
    }
}
