// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Shared command-line parsing for the driver and the independent scaffolds.
use crate::compat::{
    BadAlloc,
    byte_string::{ByteString, StringError},
    tool_boundary::Arguments,
    vector,
};
use std::ffi::CStr;
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EmitMode {
    None,
    Ast,
    Types,
    Semantics,
    LowIR,
}
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DriverMode {
    Query,
    Preprocess,
    Compile,
    Link,
}

pub(super) fn collect_args<E: From<BadAlloc> + From<StringError>>(
    argv: &Arguments<'_>,
) -> Result<Vec<ByteString>, E> {
    let mut args = Vec::new();
    for i in 1..argv.len() {
        // The implicit string temporary is constructed before push_back grows.
        vector::push(&mut args, ByteString::from_bytes(argv.get(i).to_bytes())?)?;
    }
    Ok(args)
}
/// Keep argument storage alive for the command and drop it before error reporting.
pub(super) fn with_args<E: From<BadAlloc> + From<StringError>>(
    argv: &Arguments<'_>,
    run: impl FnOnce(&[ByteString]) -> Result<i32, E>,
) -> Result<i32, E> {
    let args = collect_args::<E>(argv)?;
    run(&args)
}

pub fn has_lowir_arg(args: &[ByteString], first: &CStr, second: Option<&CStr>) -> bool {
    for arg_entry in args.iter() {
        if arg_entry.as_bytes() == first.to_bytes()
            || (second.is_some() && arg_entry.as_bytes() == second.unwrap().to_bytes())
        {
            return true;
        }
    }
    false
}
pub fn has_arg(args: &[ByteString], needle: &[u8]) -> bool {
    for arg_entry in args.iter() {
        if arg_entry.as_bytes() == needle {
            return true;
        }
    }
    false
}
pub fn has_help_arg(args: &[ByteString]) -> bool {
    has_arg(args, b"--help") || has_arg(args, b"-h")
}
pub fn starts_with(value: &[u8], prefix: &[u8]) -> bool {
    value.len() >= prefix.len() && &value[..prefix.len()] == prefix
}
pub fn is_optimization_flag(arg: &[u8]) -> bool {
    starts_with(arg, b"-O")
}
pub fn is_debug_info_flag(arg: &[u8]) -> bool {
    arg == b"-g0" || arg == b"-gline-tables-only" || arg == b"-g" || starts_with(arg, b"-g")
}
pub fn is_benign_driver_flag(arg: &[u8]) -> bool {
    arg == b"-Wall"
        || arg == b"-Winvalid-offsetof"
        || arg == b"-pipe"
        || arg == b"-w"
        || arg == b"-pg"
        || arg == b"-pedantic"
        || arg == b"-pedantic-errors"
        || starts_with(arg, b"-W")
        || starts_with(arg, b"-f")
        || starts_with(arg, b"-m")
        || starts_with(arg, b"-std=")
}
pub(super) fn missing_option_argument<E: From<BadAlloc> + From<StringError>>(
    option: &[u8],
    expected: &[u8],
    error: fn(&[u8]) -> Result<E, BadAlloc>,
) -> Result<E, E> {
    let mut message = ByteString::concat(b"missing ", expected)?;
    message.append(b" after ")?;
    message.append(option)?;
    Ok(error(message.as_bytes())?)
}
pub(super) fn consume_required_option_argument<E: From<BadAlloc> + From<StringError>>(
    args: &[ByteString],
    i: &mut usize,
    option: &[u8],
    expected: &[u8],
    error: fn(&[u8]) -> Result<E, BadAlloc>,
) -> Result<(), E> {
    if *i + 1 >= args.len() {
        return Err(missing_option_argument(option, expected, error)?);
    }
    *i += 1;
    Ok(())
}
pub(super) fn consume_joined_or_separate_option<E: From<BadAlloc> + From<StringError>>(
    args: &[ByteString],
    i: &mut usize,
    option: &[u8],
    expected: &[u8],
    error: fn(&[u8]) -> Result<E, BadAlloc>,
) -> Result<bool, E> {
    if args[*i].as_bytes() == option {
        consume_required_option_argument(args, i, option, expected, error)?;
        return Ok(true);
    }
    if starts_with(args[*i].as_bytes(), option) && args[*i].len() > option.len() {
        return Ok(true);
    }
    Ok(false)
}
pub(super) fn consume_emit_flag<E: From<BadAlloc> + From<StringError>>(
    args: &mut Vec<ByteString>,
    flag: &[u8],
    value: EmitMode,
    out: &mut EmitMode,
    error: fn(&[u8]) -> Result<E, BadAlloc>,
) -> Result<(), E> {
    let mut kept = Vec::new();
    let mut found = false;
    for arg_entry in args.iter() {
        if arg_entry.as_bytes() == flag {
            found = true;
            continue;
        }
        vector::push_string_copy(&mut kept, arg_entry)?;
    }
    if !found {
        return Ok(());
    }
    if *out != EmitMode::None {
        return Err(error(b"multiple --emit-* options provided")?);
    }
    *out = value;
    std::mem::swap(args, &mut kept);
    Ok(())
}
pub(super) fn parse_emit_mode<E: From<BadAlloc> + From<StringError>>(
    args: &mut Vec<ByteString>,
    error: fn(&[u8]) -> Result<E, BadAlloc>,
) -> Result<EmitMode, E> {
    let mut mode = EmitMode::None;
    consume_emit_flag(args, b"--emit-ast", EmitMode::Ast, &mut mode, error)?;
    consume_emit_flag(args, b"--emit-types", EmitMode::Types, &mut mode, error)?;
    // This literal is a heap-backed temporary std::string in the source.
    consume_emit_flag(
        args,
        ByteString::from_bytes(b"--emit-semantics")?.as_bytes(),
        EmitMode::Semantics,
        &mut mode,
        error,
    )?;
    consume_emit_flag(args, b"--emit-lowir", EmitMode::LowIR, &mut mode, error)?;
    Ok(mode)
}
