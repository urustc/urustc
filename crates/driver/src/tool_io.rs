// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Batch fallback and error reporting shared by command-line tools.

use super::internal_error_h::CPPGM_EXIT_INTERNAL_ERROR;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use std::ffi::CStr;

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

pub(super) fn finish<E>(
    result: Result<i32, E>,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
    internal: impl FnOnce(&E) -> bool,
    what: impl FnOnce(&E) -> &CStr,
) -> i32 {
    let error = match result {
        Ok(status) => return status,
        Err(error) => error,
    };
    let status = if internal(&error) {
        cerr.insert_bytes(cout, b"internal compiler error: ");
        CPPGM_EXIT_INTERNAL_ERROR
    } else {
        cerr.insert_bytes(cout, b"ERROR: ");
        1
    };
    cerr.insert_bytes(cout, what(&error).to_bytes());
    cerr.endl(cout);
    status
}
