// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Invocation and error handling for the original cppgm and LowIR scaffolds.
use super::not_implemented_h::{CPPGM_EXIT_NOT_IMPLEMENTED, NotImplementedException};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::{BadAlloc, RuntimeError};
use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;
use std::ffi::CStr;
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
    pub(super) fn logic(message: &[u8]) -> Result<Self, BadAlloc> {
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
pub fn has_help_arg(args: &[ByteString]) -> bool {
    for arg in args {
        if arg.as_bytes() == b"--help" || arg.as_bytes() == b"-h" {
            return true;
        }
    }
    false
}
pub fn has_batch_stdin_arg(args: &[ByteString]) -> bool {
    for arg in args {
        if arg.as_bytes() == b"--batch-stdin" {
            return true;
        }
    }
    false
}
pub fn is_optimization_level(arg: &[u8], level: &mut i32) -> bool {
    if arg == b"-O0" {
        *level = 0;
        return true;
    }
    if arg == b"-O1" {
        *level = 1;
        return true;
    }
    if arg == b"-O2" {
        *level = 2;
        return true;
    }
    false
}
pub fn starts_with_dash(arg: &[u8]) -> bool {
    !arg.is_empty() && arg[0] == b'-'
}
pub fn collect_args(argv: &Arguments<'_>) -> Result<Vec<ByteString>, ToolFailure> {
    crate::tool_arguments::collect_args(argv)
}
pub(super) fn run_tool(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    run: impl FnOnce(
        &[ByteString],
        &mut StandardInput,
        &mut dyn OutputStream,
    ) -> Result<i32, ToolFailure>,
) -> i32 {
    let result = (|| {
        let args = collect_args(argv)?;
        run(&args, cin, cout)
    })();
    match result {
        Ok(status) => status,
        Err(e) => {
            let status = if matches!(e, ToolFailure::NotImplemented(_)) {
                CPPGM_EXIT_NOT_IMPLEMENTED
            } else {
                1
            };
            cerr.insert_bytes(cout, b"ERROR: ");
            cerr.insert_bytes(cout, e.what().to_bytes());
            cerr.endl(cout);
            status
        }
    }
}
pub(super) fn run_lowir<I>(
    args: &[ByteString],
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    has_batch_stdin_arg: impl FnOnce(&[ByteString]) -> bool,
    has_help_arg: impl FnOnce(&[ByteString]) -> bool,
    help: impl FnOnce() -> &'static CStr,
    parse_invocation: impl FnOnce(&[ByteString]) -> Result<I, ToolFailure>,
) -> Result<i32, ToolFailure> {
    if has_batch_stdin_arg(args) {
        return Ok(run_not_implemented_batch_mode(cin, cout));
    }
    if has_help_arg(args) {
        cout.insert_bytes(help().to_bytes());
        return Ok(0);
    }
    let invocation = parse_invocation(args)?;
    let error = Err(ToolFailure::NotImplemented(NotImplementedException::new()?));
    drop(invocation);
    error
}
