// Student-facing scaffold for the PA5+ cppgm binary. See NOTICE.
//! Translation of dev/cppgm-scaffold.cpp, independently registered as frozen.
use super::not_implemented_h::NotImplementedException;
use crate::compat::byte_string::ByteString;
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::vector;
pub use crate::scaffold_common::{ToolFailure, collect_args};
pub use crate::tool_arguments::{
    DriverMode, EmitMode, has_arg, has_help_arg, is_benign_driver_flag, is_debug_info_flag,
    is_optimization_flag, starts_with,
};
pub use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;

pub struct DriverInvocation {
    pub mode: DriverMode,
}
impl Default for DriverInvocation {
    fn default() -> Self {
        Self::new()
    }
}

impl DriverInvocation {
    pub fn new() -> Self {
        Self {
            mode: DriverMode::Link,
        }
    }
}
pub fn is_query_driver_flag(arg: &[u8]) -> bool {
    arg == b"--version"
        || arg == b"-v"
        || arg == b"-dumpmachine"
        || arg == b"-dumpversion"
        || arg == b"-print-search-dirs"
}
pub fn missing_option_argument(option: &[u8], expected: &[u8]) -> Result<ToolFailure, ToolFailure> {
    crate::tool_arguments::missing_option_argument(option, expected, ToolFailure::logic)
}
pub fn consume_required_option_argument(
    args: &[ByteString],
    i: &mut usize,
    option: &[u8],
    expected: &[u8],
) -> Result<(), ToolFailure> {
    crate::tool_arguments::consume_required_option_argument(
        args,
        i,
        option,
        expected,
        ToolFailure::logic,
    )
}
pub fn consume_joined_or_separate_option(
    args: &[ByteString],
    i: &mut usize,
    option: &[u8],
    expected: &[u8],
) -> Result<bool, ToolFailure> {
    crate::tool_arguments::consume_joined_or_separate_option(
        args,
        i,
        option,
        expected,
        ToolFailure::logic,
    )
}
pub fn consume_emit_flag(
    args: &mut Vec<ByteString>,
    flag: &[u8],
    value: EmitMode,
    out: &mut EmitMode,
) -> Result<(), ToolFailure> {
    crate::tool_arguments::consume_emit_flag(args, flag, value, out, ToolFailure::logic)
}
pub fn parse_emit_mode(args: &mut Vec<ByteString>) -> Result<EmitMode, ToolFailure> {
    crate::tool_arguments::parse_emit_mode(args, ToolFailure::logic)
}
pub fn parse_source_output_invocation(
    args: &[ByteString],
    allow_lowir_options: bool,
) -> Result<(), ToolFailure> {
    let mut explicit_outfile = false;
    let mut inputs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i].as_bytes() == b"-o" {
            consume_required_option_argument(args, &mut i, b"-o", b"output file")?;
            explicit_outfile = true;
            i += 1;
            continue;
        }
        if allow_lowir_options
            && (is_optimization_flag(args[i].as_bytes()) || is_debug_info_flag(args[i].as_bytes()))
        {
            i += 1;
            continue;
        }
        if allow_lowir_options
            && (args[i].as_bytes() == b"--witness" || args[i].as_bytes() == b"--witness-debug")
        {
            let option = args[i].as_bytes();
            consume_required_option_argument(args, &mut i, option, b"output file")?;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-c"
            || args[i].as_bytes() == b"-E"
            || is_query_driver_flag(args[i].as_bytes())
        {
            return Err(ToolFailure::logic(b"invalid usage")?);
        }
        if starts_with(args[i].as_bytes(), b"-") {
            let message =
                ByteString::concat(b"unsupported option in emit mode: ", args[i].as_bytes())?;
            return Err(ToolFailure::logic(message.as_bytes())?);
        }
        vector::push_string_copy(&mut inputs, &args[i])?;
        i += 1;
    }
    if !explicit_outfile || inputs.is_empty() {
        return Err(ToolFailure::logic(b"invalid usage")?);
    }
    Ok(())
}
pub fn consume_preprocess_option(args: &[ByteString], i: &mut usize) -> Result<bool, ToolFailure> {
    if consume_joined_or_separate_option(
        args,
        i,
        b"-D",
        ByteString::from_bytes(b"macro definition")?.as_bytes(),
    )? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-U", b"macro name")? {
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-include" {
        consume_required_option_argument(args, i, b"-include", b"file")?;
        return Ok(true);
    }
    Ok(false)
}
pub fn consume_search_option(args: &[ByteString], i: &mut usize) -> Result<bool, ToolFailure> {
    if consume_joined_or_separate_option(args, i, b"-I", b"path")? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-isystem", b"path")?
        || consume_joined_or_separate_option(args, i, b"-iquote", b"path")?
    {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-L", b"path")? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-l", b"library name")? {
        return Ok(true);
    }
    Ok(false)
}
pub fn consume_dependency_option(args: &[ByteString], i: &mut usize) -> Result<bool, ToolFailure> {
    if args[*i].as_bytes() == b"-MMD"
        || args[*i].as_bytes() == b"-MD"
        || args[*i].as_bytes() == b"-MP"
    {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-MF", b"depfile path")? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-MT", b"target")? {
        return Ok(true);
    }
    if consume_joined_or_separate_option(args, i, b"-MQ", b"target")? {
        return Ok(true);
    }
    Ok(false)
}
pub fn consume_toolchain_option(args: &[ByteString], i: &mut usize) -> Result<bool, ToolFailure> {
    if is_debug_info_flag(args[*i].as_bytes()) {
        return Ok(true);
    }
    if is_optimization_flag(args[*i].as_bytes()) {
        return Ok(true);
    }
    if args[*i].as_bytes() == b"--target" {
        consume_required_option_argument(args, i, b"--target", b"target")?;
        return Ok(true);
    }
    if starts_with(args[*i].as_bytes(), b"--target=") {
        if args[*i].len() == b"--target=".len() {
            return Err(missing_option_argument(b"--target", b"target")?);
        }
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-std" {
        consume_required_option_argument(
            args,
            i,
            b"-std",
            ByteString::from_bytes(b"language standard")?.as_bytes(),
        )?;
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-stdlib" {
        consume_required_option_argument(
            args,
            i,
            b"-stdlib",
            ByteString::from_bytes(b"standard library name")?.as_bytes(),
        )?;
        return Ok(true);
    }
    if starts_with(args[*i].as_bytes(), b"-stdlib=") {
        return Ok(true);
    }
    if args[*i].as_bytes() == b"-pthread" {
        return Err(ToolFailure::logic(b"option not yet supported: -pthread")?);
    }
    Ok(false)
}
pub fn parse_driver_invocation(args: &[ByteString]) -> Result<DriverInvocation, ToolFailure> {
    if args.is_empty() {
        return Err(ToolFailure::logic(b"invalid usage")?);
    }
    let mut invocation = DriverInvocation::new();
    if is_query_driver_flag(args[0].as_bytes()) {
        if args.len() != 1 {
            return Err(ToolFailure::logic(
                b"query flag must be used as a direct invocation",
            )?);
        }
        invocation.mode = DriverMode::Query;
        return Ok(invocation);
    }
    let mut compile_only = false;
    let mut preprocess_only = false;
    let mut explicit_outfile = false;
    let mut inputs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if is_query_driver_flag(args[i].as_bytes()) {
            return Err(ToolFailure::logic(
                b"query flag must be used as a direct invocation",
            )?);
        }
        if args[i].as_bytes() == b"-c" {
            compile_only = true;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-E" {
            preprocess_only = true;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-o" {
            consume_required_option_argument(args, &mut i, b"-o", b"output file")?;
            explicit_outfile = true;
            i += 1;
            continue;
        }
        if consume_preprocess_option(args, &mut i)?
            || consume_search_option(args, &mut i)?
            || consume_dependency_option(args, &mut i)?
            || consume_toolchain_option(args, &mut i)?
            || is_benign_driver_flag(args[i].as_bytes())
        {
            i += 1;
            continue;
        }
        if starts_with(args[i].as_bytes(), b"-") {
            let message = ByteString::concat(b"unsupported driver option: ", args[i].as_bytes())?;
            return Err(ToolFailure::logic(message.as_bytes())?);
        }
        vector::push_string_copy(&mut inputs, &args[i])?;
        i += 1;
    }
    if compile_only && preprocess_only {
        return Err(ToolFailure::logic(b"cannot combine -c and -E")?);
    }
    if inputs.is_empty() {
        return Err(ToolFailure::logic(b"invalid usage")?);
    }
    if (compile_only || preprocess_only) && explicit_outfile && inputs.len() != 1 {
        return Err(ToolFailure::logic(
            b"cannot specify -o when generating multiple output files",
        )?);
    }
    invocation.mode = if preprocess_only {
        DriverMode::Preprocess
    } else if compile_only {
        DriverMode::Compile
    } else {
        DriverMode::Link
    };
    Ok(invocation)
}
pub fn run_unimplemented_mode(_feature: &[u8], _owner: &[u8]) -> Result<i32, ToolFailure> {
    Err(ToolFailure::NotImplemented(NotImplementedException::new()?))
}
pub fn run_emit_ast_mode(args: &[ByteString]) -> Result<i32, ToolFailure> {
    parse_source_output_invocation(args, false)?;
    run_unimplemented_mode(b"--emit-ast", b"PA5")
}
pub fn run_emit_types_mode(args: &[ByteString]) -> Result<i32, ToolFailure> {
    parse_source_output_invocation(args, false)?;
    run_unimplemented_mode(b"--emit-types", b"PA6")
}
pub fn run_emit_semantics_mode(args: &[ByteString]) -> Result<i32, ToolFailure> {
    parse_source_output_invocation(args, false)?;
    run_unimplemented_mode(b"--emit-semantics", b"PA7")
}
pub fn run_emit_lowir_mode(args: &[ByteString]) -> Result<i32, ToolFailure> {
    parse_source_output_invocation(args, true)?;
    run_unimplemented_mode(b"--emit-lowir", b"PA9")
}
pub fn run_driver_mode(args: &[ByteString]) -> Result<i32, ToolFailure> {
    let invocation = parse_driver_invocation(args)?;
    match invocation.mode {
        DriverMode::Query => run_unimplemented_mode(b"driver query mode", b"PA30"),
        DriverMode::Preprocess => {
            run_unimplemented_mode(b"hosted preprocess driver mode (-E)", b"PA30")
        }
        DriverMode::Compile => run_unimplemented_mode(b"compile driver mode (-c)", b"PA24"),
        DriverMode::Link => run_unimplemented_mode(b"link driver mode", b"PA24"),
    }
}
pub fn run_cppgm(
    raw_args: &[ByteString],
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
) -> Result<i32, ToolFailure> {
    if has_arg(raw_args, b"--batch-stdin") {
        return Ok(run_not_implemented_batch_mode(cin, cout));
    }
    if has_help_arg(raw_args) {
        cout.insert_bytes(super::tool_help_text_h::cppgm_help_text().to_bytes());
        return Ok(0);
    }
    let mut args = vector::copy_strings(raw_args)?;
    let mode = parse_emit_mode(&mut args)?;
    match mode {
        EmitMode::Ast => run_emit_ast_mode(&args),
        EmitMode::Types => run_emit_types_mode(&args),
        EmitMode::Semantics => run_emit_semantics_mode(&args),
        EmitMode::LowIR => run_emit_lowir_mode(&args),
        EmitMode::None => run_driver_mode(&args),
    }
}
pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    crate::scaffold_common::run_tool(argv, cin, cout, cerr, run_cppgm)
}
