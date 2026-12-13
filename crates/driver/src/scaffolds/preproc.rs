// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Literal translation of dev/preproc-scaffold.cpp. This independent original
//! scaffold is registered for correspondence; the compiler tool never calls it.
use super::not_implemented_h::{CPPGM_EXIT_NOT_IMPLEMENTED, NotImplementedException};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_input::{FileInput, path_prefix, stat_path};
use crate::compat::file_output::FileOutput;
use crate::compat::output_stream::{ClassicOutputStream, OutputStream};
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::{BadAlloc, RuntimeError, vector};
use std::ffi::CStr;

pub type PreprocessorFileId = (u64, u64);

pub fn GetPreprocessorFileId(path: &ByteString, fileid: &mut PreprocessorFileId) -> bool {
    let Some(info) = stat_path(path_prefix(path)) else {
        return false;
    };
    *fileid = (info.device, info.inode);
    true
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
    let result: Result<i32, ToolFailure> = (|| {
        if HasBatchStdinArg(argv)? {
            return Ok(RunNotImplementedBatchMode(cin, cout));
        }

        let mut args = Vec::new();
        for i in 1..argv.len() {
            vector::emplace_string_bytes(&mut args, argv.get(i).to_bytes())?;
        }
        if args.len() < 3 || args[0].as_bytes() != b"-o" {
            return Err(ToolFailure::Logic(RuntimeError::new(b"invalid usage")?));
        }

        let outfile = ByteString::from_bytes(args[1].as_bytes())?;
        let nsrcfiles = args.len() - 2;

        // This is the unconditional throw in the frozen scaffold. Keep the
        // supplied unreachable output template below it in its original order.
        Err(ToolFailure::NotImplemented(NotImplementedException::new()?))?;

        let mut buffer = FileOutput::open(&outfile)?;
        let mut out = ClassicOutputStream::new(&mut buffer);
        out.insert_bytes(b"preproc ");
        out.insert_size(nsrcfiles);
        out.insert_char(b'\n');
        out.flush();
        for i in 0..nsrcfiles {
            let srcfile = ByteString::from_bytes(args[i + 2].as_bytes())?;
            out.insert_bytes(b"sof ");
            out.insert_bytes(srcfile.as_bytes());
            out.insert_char(b'\n');
            out.flush();

            let _input = FileInput::open(&srcfile)?;
            out.insert_bytes(b"not yet implemented");
            out.insert_char(b'\n');
            out.flush();
            out.insert_bytes(b"eof");
            out.insert_char(b'\n');
            out.flush();
        }
        Ok(0)
    })();
    match result {
        Ok(status) => status,
        Err(error) => {
            let status = if matches!(error, ToolFailure::NotImplemented(_)) {
                CPPGM_EXIT_NOT_IMPLEMENTED
            } else {
                1
            };
            cerr.insert_bytes(cout, b"ERROR: ");
            cerr.insert_bytes(cout, error.what().to_bytes());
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
    fn from(error: BadAlloc) -> Self {
        Self::Allocation(error)
    }
}
impl From<StringError> for ToolFailure {
    fn from(error: StringError) -> Self {
        match error {
            StringError::Allocation(error) => Self::Allocation(error),
            StringError::Length(error) => Self::Length(error),
        }
    }
}
impl ToolFailure {
    pub fn what(&self) -> &CStr {
        match self {
            Self::NotImplemented(error) => error.logic_error.what(),
            Self::Allocation(_) => c"std::bad_alloc",
            Self::Length(error) | Self::Logic(error) => error.what(),
        }
    }
}
