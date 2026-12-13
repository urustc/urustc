// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Literal translation of dev/lowir-scaffold.cpp. Independent original scaffold,
//! registered for source correspondence; never dispatched by a compiler tool.

use crate::compat::byte_string::ByteString;
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::vector;
pub use crate::scaffold_common::{ToolFailure, collect_args};
pub use crate::scaffold_common::{has_batch_stdin_arg, has_help_arg};
pub use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;

// Physical reversal preserves reverse C++ member destruction.
pub struct Invocation {
    pub exercise: ByteString,
    pub inputs: Vec<ByteString>,
    pub outfile: ByteString,
}
pub fn parse_invocation(args: &[ByteString]) -> Result<Invocation, ToolFailure> {
    let mut invocation = Invocation {
        outfile: ByteString::new(),
        inputs: Vec::new(),
        exercise: ByteString::new(),
    };
    let mut i = 0;
    while i < args.len() {
        let option = ByteString::from_bytes(args[i].as_bytes())?;
        if option.as_bytes() == b"-o" || option.as_bytes() == b"--exercise" {
            i += 1;
            if i == args.len() {
                return Err(ToolFailure::logic(b"missing option value")?);
            }
            let value = if option.as_bytes() == b"-o" {
                &mut invocation.outfile
            } else {
                &mut invocation.exercise
            };
            if !value.is_empty() {
                return Err(ToolFailure::logic(b"repeated option")?);
            }
            value.assign(args[i].as_bytes())?;
        } else if !option.is_empty() && option.as_bytes()[0] == b'-' {
            return Err(ToolFailure::logic(b"unknown option")?);
        } else {
            vector::push_string_copy(&mut invocation.inputs, &option)?;
        }
        i += 1;
    }
    if invocation.outfile.is_empty()
        || (invocation.inputs.is_empty() == (invocation.exercise.is_empty()))
    {
        return Err(ToolFailure::logic(b"expected input files or one exercise")?);
    }
    if !invocation.exercise.is_empty()
        && invocation.exercise.as_bytes() != b"sum"
        && invocation.exercise.as_bytes() != b"swap"
        && invocation.exercise.as_bytes() != b"call"
    {
        return Err(ToolFailure::logic(b"unknown exercise")?);
    }
    Ok(invocation)
}

pub fn run_lowir_mode(
    args: &[ByteString],
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
) -> Result<i32, ToolFailure> {
    crate::scaffold_common::run_lowir(
        args,
        cin,
        cout,
        has_batch_stdin_arg,
        has_help_arg,
        super::tool_help_text_h::lowir_help_text,
        parse_invocation,
    )
}

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    crate::scaffold_common::run_tool(argv, cin, cout, cerr, run_lowir_mode)
}
