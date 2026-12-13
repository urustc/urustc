// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Literal translation of the PA33 lowiropt scaffold (dev/lowiropt-scaffold.cpp).
//! Registered for source correspondence; never dispatched by a compiler tool.

use crate::compat::byte_string::ByteString;
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::vector;
pub use crate::scaffold_common::{ToolFailure, collect_args};
pub use crate::scaffold_common::{has_batch_stdin_arg, has_help_arg};
pub use crate::scaffold_common::{is_optimization_level, starts_with_dash};
pub use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;

pub struct LowIROptInvocation {
    pub inputs: Vec<ByteString>,
    pub outfile: ByteString,
    pub optimization_level: i32,
    pub has_optimization_level: bool,
}
pub fn parse_lowiropt_invocation(args: &[ByteString]) -> Result<LowIROptInvocation, ToolFailure> {
    let mut invocation = LowIROptInvocation {
        has_optimization_level: false,
        optimization_level: 0,
        outfile: ByteString::new(),
        inputs: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        let mut optimization_level = 0;
        if is_optimization_level(args[i].as_bytes(), &mut optimization_level) {
            if invocation.has_optimization_level {
                return Err(ToolFailure::logic(
                    b"multiple optimization levels provided",
                )?);
            }
            invocation.has_optimization_level = true;
            invocation.optimization_level = optimization_level;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-o" {
            if i + 1 >= args.len() {
                return Err(ToolFailure::logic(b"missing output file after -o")?);
            }
            if !invocation.outfile.is_empty() {
                return Err(ToolFailure::logic(b"multiple output files provided")?);
            }
            i += 1;
            invocation.outfile.assign(args[i].as_bytes())?;
            i += 1;
            continue;
        }
        if starts_with_dash(args[i].as_bytes()) {
            let message = ByteString::concat(b"unknown option: ", args[i].as_bytes())?;
            return Err(ToolFailure::logic(message.as_bytes())?);
        }
        vector::push_string_copy(&mut invocation.inputs, &args[i])?;
        i += 1;
    }
    if !invocation.has_optimization_level
        || invocation.outfile.is_empty()
        || invocation.inputs.is_empty()
    {
        return Err(ToolFailure::logic(b"invalid usage")?);
    }
    Ok(invocation)
}

pub fn run_lowiropt_mode(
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
        super::tool_help_text_h::lowiropt_help_text,
        parse_lowiropt_invocation,
    )
}

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    crate::scaffold_common::run_tool(argv, cin, cout, cerr, run_lowiropt_mode)
}
