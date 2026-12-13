// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Literal translation of dev/ppexpr-scaffold.cpp. Independent original scaffold,
//! registered for source correspondence; never dispatched by a compiler tool.
use super::not_implemented_h::{CPPGM_EXIT_NOT_IMPLEMENTED, NotImplementedException};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::{BadAlloc, RuntimeError, vector};
use std::ffi::CStr;

pub fn PA3Mock_IsDefinedIdentifier(identifier: &[u8]) -> bool {
    if identifier.is_empty() {
        false
    } else {
        (identifier[0] as i8) % 2 != 0
    }
}
pub fn HasBatchStdinArg(argv: &Arguments<'_>) -> Result<bool, StringError> {
    for i in 1..argv.len() {
        if ByteString::from_bytes(argv.get(i).to_bytes())?.as_bytes() == b"--batch-stdin" {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn RunNotImplementedBatchMode(cin: &mut StandardInput, cout: &mut dyn OutputStream) -> i32 {
    let mut line = ByteString::new();
    while cin.getline(&mut line, cout) {
        cout.insert_bytes(b"EXIT_NOT_IMPLEMENTED");
        cout.insert_char(b'\n');
        cout.flush();
    }
    0
}

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    let result = (|| {
        if HasBatchStdinArg(argv)? {
            return Ok(RunNotImplementedBatchMode(cin, cout));
        }
        Err(ToolFailure::NotImplemented(NotImplementedException::new()?))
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
