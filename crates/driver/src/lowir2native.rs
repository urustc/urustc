// (C) 2013 CPPGM Foundation www.cppgm.org. See NOTICE.
//! Translation of dev/lowir2native.cpp.
use super::allocation_cpp::Error as NativeError;
use super::allocation_cpp::ErrorKind as NativeErrorKind;
use super::backend_h::BackendOptions;
use super::backend_options_h::WasmLinkOptions;
use super::internal_error_h::InternalError;
use super::linker_h::link_executable;
use super::lowir_text_parser_cpp::Error as ReadError;
use super::object_file_h::ObjectFile;
use super::optimizer_h::OptimizerOptions;
use super::target_h::{Target, host_target, parse_target};
use super::target_model_h::{Architecture, describe, has_gnu_sincos, is_aarch64, is_wasm};
use super::tool_errors_h::InvocationError;
use super::wasm_link_options_h::parse_wasm_link_option;
use super::{telemetry_h, tool_help_text_h::lowir2native_help_text};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::output_stream::OutputStream;
use crate::compat::standard_streams::{StandardError, StandardInput};
use crate::compat::tool_boundary::Arguments;
use crate::compat::{BadAlloc, stdio, vector};
pub use crate::tool_io::RunNotImplementedBatchMode as run_not_implemented_batch_mode;
use crate::{
    failure::Failure as DriverFailure,
    tool_program::{NativeFallback, ToolLowIr},
};
use std::{cell::Cell, ffi::CStr};

pub struct LowIR2NativeInvocation {
    pub has_optimization_level: bool,
    pub optimization_level: i32,
    pub minimize_size: bool,
    pub target: Target,
    pub output_target: ByteString,
    pub outfile: ByteString,
    pub machine_ir_file: ByteString,
    pub stats: bool,
    pub srcfiles: Vec<ByteString>,
    pub link_inputs: Vec<ByteString>,
    pub exports: Vec<ByteString>,
    pub sysroot: ByteString,
    pub resource_directory: ByteString,
    pub no_standard_libraries: bool,
    pub no_startfiles: bool,
    pub general_regs_only: bool,
    pub wasm_atomics: bool,
    pub wasm_atomics_explicit: bool,
    pub wasm_link: WasmLinkOptions,
}
impl Drop for LowIR2NativeInvocation {
    fn drop(&mut self) {
        // C++ releases owned members in reverse declaration order.
        drop(std::mem::take(&mut self.wasm_link));
        drop(std::mem::replace(
            &mut self.resource_directory,
            ByteString::new(),
        ));
        drop(std::mem::replace(&mut self.sysroot, ByteString::new()));
        drop(std::mem::take(&mut self.exports));
        drop(std::mem::take(&mut self.link_inputs));
        drop(std::mem::take(&mut self.srcfiles));
        drop(std::mem::replace(
            &mut self.machine_ir_file,
            ByteString::new(),
        ));
        drop(std::mem::replace(&mut self.outfile, ByteString::new()));
        drop(std::mem::replace(
            &mut self.output_target,
            ByteString::new(),
        ));
    }
}

pub fn collect_args(argv: &Arguments<'_>) -> Result<Vec<ByteString>, ToolFailure> {
    crate::tool_arguments::collect_args(argv)
}

pub fn has_arg(args: &[ByteString], needle: &ByteString) -> bool {
    for arg_entry in args.iter() {
        if arg_entry.as_bytes() == needle.as_bytes() {
            return true;
        }
    }
    false
}

pub fn has_help_arg(args: &[ByteString]) -> Result<bool, ToolFailure> {
    Ok(has_arg(args, &ByteString::from_bytes(b"--help")?)
        || has_arg(args, &ByteString::from_bytes(b"-h")?))
}

pub fn is_optimization_level(arg: &ByteString, level: &mut i32) -> bool {
    if arg.as_bytes() == b"-Oz" {
        *level = 2;
        return true;
    }
    if arg.len() == 3
        && arg.as_bytes()[0] == b'-'
        && arg.as_bytes()[1] == b'O'
        && arg.as_bytes()[2] >= b'0'
        && arg.as_bytes()[2] <= b'3'
    {
        *level = (arg.as_bytes()[2] - b'0') as i32;
        return true;
    }
    false
}

pub fn starts_with_dash(arg: &ByteString) -> bool {
    !arg.is_empty() && arg.as_bytes()[0] == b'-'
}

pub fn parse_lowir2native_invocation(
    args: &[ByteString],
) -> Result<LowIR2NativeInvocation, ToolFailure> {
    let mut invocation = LowIR2NativeInvocation {
        has_optimization_level: false,
        optimization_level: 0,
        minimize_size: false,
        target: host_target(),
        output_target: ByteString::new(),
        outfile: ByteString::new(),
        machine_ir_file: ByteString::new(),
        stats: false,
        srcfiles: Vec::new(),
        link_inputs: Vec::new(),
        exports: Vec::new(),
        sysroot: ByteString::new(),
        resource_directory: ByteString::new(),
        no_standard_libraries: false,
        no_startfiles: false,
        general_regs_only: false,
        wasm_atomics: true,
        wasm_atomics_explicit: false,
        wasm_link: WasmLinkOptions::default(),
    };
    let mut i = 0;
    while i < args.len() {
        let mut optimization_level = 0;
        if is_optimization_level(&args[i], &mut optimization_level) {
            if invocation.has_optimization_level {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"multiple optimization levels provided",
                )?));
            }
            invocation.has_optimization_level = true;
            invocation.optimization_level = optimization_level;
            invocation.minimize_size = args[i].as_bytes() == b"-Oz";
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"--stats" {
            if !telemetry_h::kEnabled {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    telemetry_h::kUnavailable,
                )?));
            }
            invocation.stats = true;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-mgeneral-regs-only" {
            invocation.general_regs_only = true;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-matomics" || args[i].as_bytes() == b"-mno-atomics" {
            invocation.wasm_atomics = args[i].as_bytes() == b"-matomics";
            invocation.wasm_atomics_explicit = true;
            i += 1;
            continue;
        }
        if parse_wasm_link_option(args, &mut i, &mut invocation.wasm_link)
            .map_err(ToolFailure::Driver)?
        {
            i += 1;
            continue;
        }
        let arg = args[i].as_bytes();
        if arg == b"--sysroot"
            || arg.starts_with(b"--sysroot=")
            || arg == b"-resource-dir"
            || arg.starts_with(b"-resource-dir=")
        {
            let root = arg.starts_with(b"--sysroot");
            let equal = arg.iter().position(|&byte| byte == b'=');
            if equal.is_none() && i + 1 >= args.len() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"missing target directory",
                )?));
            }
            let directory = ByteString::from_bytes(if let Some(equal) = equal {
                &arg[equal + 1..]
            } else {
                i += 1;
                args[i].as_bytes()
            })?;
            if directory.is_empty() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"empty target directory",
                )?));
            }
            let destination = if root {
                &mut invocation.sysroot
            } else {
                &mut invocation.resource_directory
            };
            destination.assign(directory.as_bytes())?;
            i += 1;
            continue;
        }
        if arg == b"-nostdlib" || arg == b"-nodefaultlibs" || arg == b"-nostartfiles" {
            invocation.no_standard_libraries =
                arg != b"-nostartfiles" || invocation.no_standard_libraries;
            invocation.no_startfiles = arg != b"-nodefaultlibs" || invocation.no_startfiles;
            i += 1;
            continue;
        }
        if arg == b"--export" || arg.starts_with(b"--export=") || arg.starts_with(b"-Wl,--export=")
        {
            if arg == b"--export" {
                if i + 1 >= args.len() {
                    return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                        c"missing name after --export",
                    )?));
                }
                i += 1;
                vector::push_string_copy(&mut invocation.exports, &args[i])?;
            } else {
                let offset = if arg.starts_with(b"-Wl,") { 13 } else { 9 };
                vector::push(
                    &mut invocation.exports,
                    ByteString::from_bytes(&arg[offset..])?,
                )?;
            }
            if invocation.exports.last().unwrap().is_empty() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"empty export name",
                )?));
            }
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"--target" || args[i].as_bytes().starts_with(b"--target=") {
            if args[i].as_bytes() == b"--target" && i + 1 >= args.len() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"missing target after --target",
                )?));
            }
            if !invocation.output_target.is_empty() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"multiple --target options provided",
                )?));
            }
            let output_target = if args[i].as_bytes() == b"--target" {
                i += 1;
                ByteString::from_bytes(args[i].as_bytes())?
            } else {
                ByteString::from_bytes(&args[i].as_bytes()[9..])?
            };
            invocation.output_target.move_assign(output_target);
            if !parse_target(&invocation.output_target, &mut invocation.target)? {
                let message = ByteString::concat(
                    b"unsupported target: ",
                    invocation.output_target.as_bytes(),
                )?;
                return Err(ToolFailure::Invocation(InvocationError::from_string(
                    message.as_bytes(),
                )?));
            }
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"--dump-machine-ir" || args[i].as_bytes() == b"--dump-native-plan"
        {
            if i + 1 >= args.len() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"missing output file after --dump-machine-ir",
                )?));
            }
            if !invocation.machine_ir_file.is_empty() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"multiple machine IR dump paths provided",
                )?));
            }
            i += 1;
            invocation.machine_ir_file.assign(args[i].as_bytes())?;
            i += 1;
            continue;
        }
        if args[i].as_bytes() == b"-o" {
            if i + 1 >= args.len() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"missing output file after -o",
                )?));
            }
            if !invocation.outfile.is_empty() {
                return Err(ToolFailure::Invocation(InvocationError::from_cstr(
                    c"multiple output files provided",
                )?));
            }
            i += 1;
            invocation.outfile.assign(args[i].as_bytes())?;
            i += 1;
            continue;
        }
        if starts_with_dash(&args[i]) {
            let message = ByteString::concat(b"unknown option: ", args[i].as_bytes())?;
            return Err(ToolFailure::Invocation(InvocationError::from_string(
                message.as_bytes(),
            )?));
        }
        let path = &args[i];
        let extension = ByteString::from_bytes(
            path.as_bytes()
                .iter()
                .rposition(|&byte| byte == b'.')
                .map_or(b"", |dot| &path.as_bytes()[dot..]),
        )?;
        if extension.as_bytes() == b".o"
            || extension.as_bytes() == b".obj"
            || extension.as_bytes() == b".a"
        {
            vector::push_string_copy(&mut invocation.link_inputs, path)?;
        } else {
            vector::push_string_copy(&mut invocation.srcfiles, path)?;
        }
        i += 1;
    }
    if (invocation.outfile.is_empty() && invocation.machine_ir_file.is_empty())
        || invocation.srcfiles.is_empty()
    {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            c"invalid usage",
        )?));
    }
    Ok(invocation)
}

fn link_with_runtime(
    program: NativeFallback<'_>,
    invocation: &LowIR2NativeInvocation,
    error: &mut ByteString,
) -> Result<bool, ToolFailure> {
    let program = program.recover_jump_thunks()?;
    let mut objects = Vec::new();
    // vector<ObjectFile>(1) allocates its storage before constructing the object.
    objects.try_reserve_exact(1).map_err(|_| BadAlloc)?;
    objects.push(ObjectFile::new()?);
    objects[0].path.assign(invocation.srcfiles[0].as_bytes())?;
    error.assign(b"")?;
    if !program.compile_runtime_object(
        &mut objects[0],
        error,
        invocation.optimization_level,
        invocation.target,
    )? || !link_executable(
        &mut objects,
        &invocation.outfile,
        error,
        None,
        invocation.target,
        true,
        true,
    )? {
        // The return value is ignored, as in C++.
        stdio::remove_terminated(invocation.outfile.as_bytes_with_nul());
        return Ok(false);
    }
    Ok(true)
}

pub fn run_lowir2native_mode(
    args: &[ByteString],
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> Result<i32, ToolFailure> {
    if has_arg(args, &ByteString::from_bytes(b"--batch-stdin")?) {
        return Ok(run_not_implemented_batch_mode(cin, cout));
    }
    if has_help_arg(args)? {
        cout.insert_bytes(lowir2native_help_text().to_bytes());
        cout.insert_bytes(b"  -Oz   optimize for smaller code\n");
        return Ok(0);
    }
    let invocation = parse_lowir2native_invocation(args)?;
    let mut input = ToolLowIr::new()?;
    let mut error = ByteString::new();
    let Some(mut program) = input.read(invocation.srcfiles.as_slice(), &mut error)? else {
        cerr.insert_bytes(cout, b"ERROR: ");
        cerr.insert_bytes(cout, error.as_bytes());
        cerr.endl(cout);
        return Ok(1);
    };
    let defaults = BackendOptions::default();
    let mut options = BackendOptions {
        target: invocation.target,
        ..defaults
    };
    if invocation.output_target.is_empty()
        && let Some(target) = program.explicit_target()
    {
        options.target = target;
    }
    if invocation.wasm_atomics_explicit && invocation.wasm_atomics && !is_wasm(options.target) {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            c"-matomics requires a Wasm target",
        )?));
    }
    if invocation.wasm_link.requested() && !is_wasm(options.target) {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            c"Wasm link options require a Wasm target",
        )?));
    }
    options.exports = vector::copy_strings(&invocation.exports)?;
    options.link_inputs = vector::copy_strings(&invocation.link_inputs)?;
    options.sysroot.assign(invocation.sysroot.as_bytes())?;
    options
        .resource_directory
        .assign(invocation.resource_directory.as_bytes())?;
    options.no_standard_libraries = invocation.no_standard_libraries;
    options.no_startfiles = invocation.no_startfiles;
    options.general_regs_only = invocation.general_regs_only;
    if options.general_regs_only && !is_aarch64(options.target) {
        return Err(ToolFailure::Invocation(InvocationError::from_cstr(
            c"-mgeneral-regs-only requires an AArch64 target",
        )?));
    }
    options.wasm_atomics = invocation.wasm_atomics;
    options.wasm_link = invocation.wasm_link.try_copy()?;
    options.output.assign(invocation.outfile.as_bytes())?;
    options
        .machine_ir
        .assign(invocation.machine_ir_file.as_bytes())?;
    options.optimization_level = invocation.optimization_level;
    let mut optimization = OptimizerOptions::default();
    if invocation.minimize_size {
        optimization.level = invocation.optimization_level;
        optimization.minimize_size = true;
        optimization.has_gnu_sincos = has_gnu_sincos(options.target);
        options.optimizer = Some(&optimization);
        options.wasm_link.compact_relocations = is_wasm(options.target);
        if describe(options.target).architecture == Architecture::X86_64 {
            program = program.optimize(&optimization)?;
        }
    }
    options.stats = invocation.stats;
    let undefined = Cell::new(false);
    options.undefined_symbol = Some(&undefined);
    let mut stats_line = ByteString::new();
    let (compiled, fallback) = program
        .compile(
            &options,
            &mut error,
            if invocation.stats {
                Some(&mut stats_line)
            } else {
                None
            },
            cout,
            cerr,
        )
        .map_err(ToolFailure::Driver)?;
    if !compiled
        && (is_aarch64(options.target)
            || !undefined.get()
            || !link_with_runtime(
                fallback.expect("native unresolved-symbol fallback"),
                &invocation,
                &mut error,
            )?)
    {
        cerr.insert_bytes(cout, b"ERROR: ");
        cerr.insert_bytes(cout, error.as_bytes());
        cerr.endl(cout);
        return Ok(1);
    }
    if invocation.stats {
        cerr.insert_bytes(cout, stats_line.as_bytes());
        cerr.endl(cout);
    }
    Ok(0)
}

pub fn main(
    argv: &Arguments<'_>,
    cin: &mut StandardInput,
    cout: &mut dyn OutputStream,
    cerr: &mut StandardError<'_>,
) -> i32 {
    let result = (|| {
        let args = collect_args(argv)?;
        run_lowir2native_mode(&args, cin, cout, cerr)
    })();
    crate::tool_io::finish(
        result,
        cout,
        cerr,
        |error| {
            matches!(
                error,
                ToolFailure::Internal(_)
                    | ToolFailure::Native(NativeErrorKind::Internal(_))
                    | ToolFailure::Driver(DriverFailure::Internal(_))
            )
        },
        ToolFailure::what,
    )
}

pub enum ToolFailure {
    Allocation(BadAlloc),
    String(StringError),
    Invocation(InvocationError),
    Internal(InternalError),
    Read(ReadError),
    // The thrown object itself, taken from its slot at this boundary.
    Native(NativeErrorKind),
    Driver(DriverFailure),
}
impl From<BadAlloc> for ToolFailure {
    fn from(e: BadAlloc) -> Self {
        Self::Allocation(e)
    }
}
impl From<StringError> for ToolFailure {
    fn from(e: StringError) -> Self {
        Self::String(e)
    }
}
impl From<ReadError> for ToolFailure {
    fn from(e: ReadError) -> Self {
        Self::Read(e)
    }
}
impl From<NativeError> for ToolFailure {
    fn from(e: NativeError) -> Self {
        Self::Native(e.into_kind())
    }
}
impl ToolFailure {
    pub fn what(&self) -> &CStr {
        match self {
            Self::Allocation(_)
            | Self::String(StringError::Allocation(_))
            | Self::Read(ReadError::Allocation(_))
            | Self::Native(NativeErrorKind::Allocation(_))
            | Self::Native(NativeErrorKind::String(StringError::Allocation(_))) => {
                c"std::bad_alloc"
            }
            Self::String(StringError::Length(e))
            | Self::Read(ReadError::Length(e))
            | Self::Native(NativeErrorKind::String(StringError::Length(e))) => e.what(),
            Self::Invocation(e) => e.0.what(),
            Self::Internal(e) | Self::Native(NativeErrorKind::Internal(e)) => e.logic_error.what(),
            Self::Native(NativeErrorKind::Backend(e)) => e.0.what(),
            Self::Driver(e) => e.what(),
            Self::Read(ReadError::Failure(e)) => {
                CStr::from_bytes_until_nul(e.message.as_bytes_with_nul()).unwrap()
            }
        }
    }
}
