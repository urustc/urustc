// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Literal translation of dev/lowir2native-scaffold.cpp. Independent original scaffold,
//! registered for source correspondence; never dispatched by a compiler tool.

use crate::compat::byte_string::ByteString;
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::vector;
pub use crate::scaffold_common::{ToolFailure, collect_args};
pub use crate::scaffold_common::{is_optimization_level, starts_with_dash};
pub use crate::tool_arguments::{has_arg, has_help_arg};
pub use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;

pub struct LowIR2NativeInvocation {
    pub srcfiles: Vec<ByteString>,
    pub machine_ir_file: ByteString,
    pub outfile: ByteString,
    pub output_target: ByteString,
    pub optimization_level: i32,
    pub has_optimization_level: bool,
}
pub fn has_batch_stdin_arg(args: &[ByteString]) -> bool {
    has_arg(args, b"--batch-stdin")
}
pub fn parse_lowir2native_invocation(
    args: &[ByteString],
) -> Result<LowIR2NativeInvocation, ToolFailure> {
    let mut invocation = LowIR2NativeInvocation {
        has_optimization_level: false,
        optimization_level: 0,
        output_target: ByteString::new(),
        outfile: ByteString::new(),
        machine_ir_file: ByteString::new(),
        srcfiles: Vec::new(),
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
        if args[i].as_bytes() == b"--target" {
            if i + 1 >= args.len() {
                return Err(ToolFailure::logic(b"missing target after --target")?);
            }
            if !invocation.output_target.is_empty() {
                return Err(ToolFailure::logic(b"multiple --target options provided")?);
            }
            i += 1;
            invocation.output_target.assign(args[i].as_bytes())?;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"--dump-machine-ir" || args[i].as_bytes() == b"--dump-native-plan"
        {
            if i + 1 >= args.len() {
                return Err(ToolFailure::logic(
                    b"missing output file after --dump-machine-ir",
                )?);
            }
            if !invocation.machine_ir_file.is_empty() {
                return Err(ToolFailure::logic(
                    b"multiple machine IR dump paths provided",
                )?);
            }
            i += 1;
            invocation.machine_ir_file.assign(args[i].as_bytes())?;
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
        vector::push_string_copy(&mut invocation.srcfiles, &args[i])?;
        i += 1;
    }
    if (invocation.outfile.is_empty() && invocation.machine_ir_file.is_empty())
        || invocation.srcfiles.is_empty()
    {
        return Err(ToolFailure::logic(b"invalid usage")?);
    }
    Ok(invocation)
}

pub fn run_lowir2native_mode(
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
        super::tool_help_text_h::lowir2native_help_text,
        parse_lowir2native_invocation,
    )
}

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    crate::scaffold_common::run_tool(argv, cin, cout, cerr, run_lowir2native_mode)
}
