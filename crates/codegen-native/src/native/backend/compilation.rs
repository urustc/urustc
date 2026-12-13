//! Translation of dev/src/native/backend.cpp.
#![forbid(unsafe_code)]
pub use crate::allocation_cpp::{Error, ErrorKind};
use crate::backend_h::BackendOptions;
use crate::compat::byte_string::ByteString;
use crate::compat::{host_metrics, stdio, vector};
use crate::emitter_cpp::BackendFunctionEmitter;
use crate::emitter_h::{EmitStats, RuntimeSymbols};
use crate::file_handle_h::FileHandle;
use crate::global_data_h::{GlobalAddress, global_size, write_global};
use crate::image_h::{Image, Section};
use crate::ir_symbol_model_h::{CAM_FIXED, SR_ENTRY, SR_FINI, SR_INIT};
use crate::linker_h::{LinkStats, link_executable};
use crate::lowir_assembly_h::find_assembly_function;
use crate::lowir_instruction_h::kNoId;
use crate::lowir_program_h::{Program, Symbol, SymbolKind};
use crate::lowir_types_h::TypeKind;
use crate::mir_h::{Function, Startup};
use crate::mir_writer_h::MirWriter;
use crate::object_compiler_cpp::NativeBackendProgram;
pub use crate::object_compiler_cpp::compile_program;
use crate::object_compiler_h::ObjectStats;
use crate::object_file_h::ObjectFile;
use crate::runtime_h::{
    declare_runtime, emit_runtime, kFloatConversionSymbols, kWideDivisionSymbols,
};
use crate::selector_h::Selector;
use std::ffi::CStr;

// Both phases propagate the same source exceptions; only BackendError is caught
// by this file. Retain the distinct InternalError and allocation identities.
impl From<crate::emitter_cpp::Error> for Error {
    fn from(error: crate::emitter_cpp::Error) -> Self {
        match error.into_kind() {
            crate::emitter_cpp::ErrorKind::Allocation(e) => Self::Allocation(e),
            crate::emitter_cpp::ErrorKind::Backend(e) => Self::Backend(e),
            crate::emitter_cpp::ErrorKind::Internal(e) => Self::Internal(e),
            crate::emitter_cpp::ErrorKind::String(e) => Self::String(e),
        }
    }
}

pub(super) use crate::emitter_cpp::SelectedMir;

fn milliseconds_since(start: i64) -> f64 {
    host_metrics::steady_now().wrapping_sub(start) as f64 / 1_000_000.0
}

fn emit_global(
    image: &mut Image,
    program: &Program,
    symbol: u32,
    addresses: &mut Vec<GlobalAddress>,
) -> Result<(), Error> {
    let s = &program.symbols[symbol as usize];
    let g = &program.globals[s.detail as usize];
    let section = Section::Data;
    let mut align = 1u32;
    let size = global_size(program, g, &mut align);
    let base = crate::compat::cpp_try!(image.reserve(section, size, align as u64));
    crate::compat::cpp_try!(image.define(symbol, section, base));
    addresses.clear();
    crate::compat::cpp_try!(write_global(program, g, image.data(), base, addresses));
    for address in addresses {
        crate::compat::cpp_try!(image.add_data_fixup(
            section,
            base.wrapping_add(address.offset),
            address.target,
            address.addend,
        ));
    }
    Ok(())
}

fn object_name<'a>(program: &'a Program, symbol: &Symbol) -> &'a CStr {
    program.spelling_cstr(if symbol.metadata.object != 0 {
        symbol.metadata.object
    } else {
        symbol.name
    })
}

fn declares_atexit(program: &Program, symbol: &Symbol) -> bool {
    if symbol.metadata.tls_for != kNoId
        || object_name(program, symbol) != c"atexit"
        || program.functions[symbol.detail as usize].signature == kNoId
    {
        return false;
    }
    let signature =
        &program.signatures[program.functions[symbol.detail as usize].signature as usize];
    signature.parameter_count == 1
        && signature.boundary.arity == CAM_FIXED
        && program.parameters[signature.first_parameter as usize]
            .r#type
            .kind()
            == TypeKind::Ptr
        && signature.result.kind() == TypeKind::I32
}

fn find_startup(program: &Program) -> Startup {
    let mut startup = Startup::default();
    let mut defines_atexit = false;
    let mut s = 0u32;
    while (s as usize) < program.symbols.len() {
        let symbol = &program.symbols[s as usize];
        if symbol.kind == SymbolKind::FunctionDeclaration && declares_atexit(program, symbol) {
            startup.atexit = s;
        }
        if symbol.kind != SymbolKind::FunctionDefinition
            && find_assembly_function(program, s).is_null()
        {
            s = s.wrapping_add(1);
            continue;
        }
        defines_atexit = defines_atexit || object_name(program, symbol) == c"atexit";
        match symbol.metadata.facts.role {
            SR_ENTRY => {
                startup.entry = s;
                startup.entry_params = program.signatures
                    [program.functions[symbol.detail as usize].signature as usize]
                    .parameter_count;
            }
            SR_INIT => startup.init = s,
            SR_FINI => startup.fini = s,
            _ => {}
        }
        s = s.wrapping_add(1);
    }
    if defines_atexit {
        startup.atexit = kNoId;
    }
    startup
}

pub(super) fn compile_validated_program(
    mut input: NativeBackendProgram<'_>,
    options: &BackendOptions,
    error: &mut ByteString,
    stats_line: Option<&mut ByteString>,
) -> Result<bool, Error> {
    if input
        .program()
        .assembly
        .get()
        .is_some_and(|module| !module.globals.is_empty() || !module.functions.is_empty())
    {
        return compile_assembly_items(&mut input, options, error, stats_line);
    }
    let program = input.program();
    let start = host_metrics::steady_now();
    let mut startup = find_startup(program);
    let mut constructors = Vec::new();
    let mut destructors = Vec::new();
    if !crate::compat::cpp_try!(crate::lowir_startup_sections_cpp::startup_functions(
        program,
        &mut constructors,
        error,
        Some(&mut destructors),
    )) {
        return Ok(false);
    }
    for function in &constructors {
        crate::compat::cpp_try!(crate::compat::vector::push(
            &mut startup.constructors,
            function.symbol
        ));
    }
    for function in destructors.iter().rev() {
        crate::compat::cpp_try!(crate::compat::vector::push(
            &mut startup.destructors,
            function.symbol,
        ));
    }
    if !options.output.is_empty() && startup.entry == kNoId {
        crate::compat::cpp_try!(error.assign(b"no entry function for an executable"));
        return Ok(false);
    }
    let mut image = Image::new();
    image.target = options.target;
    let mut runtime = RuntimeSymbols::default();
    crate::compat::cpp_try!(declare_runtime(&mut image, &mut runtime));
    let mut mir_handle = if options.machine_ir.is_empty() {
        FileHandle::null()
    } else {
        FileHandle::open_terminated(options.machine_ir.as_bytes_with_nul(), c"wb")
    };
    let mir_file = mir_handle.get();
    if !options.machine_ir.is_empty() && mir_file.is_null() {
        error.move_assign(crate::compat::cpp_try!(ByteString::concat(
            b"cannot write ",
            options.machine_ir.as_bytes(),
        )));
        return Ok(false);
    }
    let mut emit_stats = EmitStats::default();
    let mut selector = crate::compat::cpp_try!(Selector::create());
    selector.set_optimization_level(options.optimization_level);
    let mut select_ms = 0.0;
    let mut encode_ms = 0.0;
    // A Result closure retains the exact C++ try scope and reverse destruction
    // order: MIR, emitter, address vector, writer; the selector survives it.
    let result = (|| -> Result<bool, Error> {
        let mut writer = MirWriter::new(program, &mut mir_handle);
        if !mir_file.is_null() {
            crate::compat::cpp_try!(writer.header(&startup, options.target));
        }
        let mut data_bytes = 0u64;
        for i in 0..program.order.len() {
            let symbol = &program.symbols[program.order[i] as usize];
            if symbol.kind != SymbolKind::GlobalDefinition {
                continue;
            }
            let mut align = 1u32;
            data_bytes = data_bytes.wrapping_add(
                global_size(
                    program,
                    &program.globals[symbol.detail as usize],
                    &mut align,
                )
                .wrapping_add(align as u64),
            );
        }
        crate::compat::cpp_try!(vector::reserve(image.data(), data_bytes as usize));
        let mut addresses = Vec::new();
        for i in 0..program.order.len() {
            let s = program.order[i];
            if program.symbols[s as usize].kind != SymbolKind::GlobalDefinition {
                continue;
            }
            crate::compat::cpp_try!(emit_global(&mut image, program, s, &mut addresses));
            if !mir_file.is_null() {
                crate::compat::cpp_try!(writer.global(s));
            }
        }
        let mut emitter = BackendFunctionEmitter::new(&mut image, &runtime, &mut emit_stats);
        let mut mir = Function::default();
        for i in 0..program.order.len() {
            let s = program.order[i];
            if program.symbols[s as usize].kind != SymbolKind::FunctionDefinition {
                continue;
            }
            let mut phase = 0i64;
            if stats_line.is_some() {
                phase = host_metrics::steady_now();
            }
            let selected =
                crate::compat::cpp_try!(SelectedMir::select(&mut selector, program, s, &mut mir));
            if stats_line.is_some() {
                select_ms += milliseconds_since(phase);
            }
            if !mir_file.is_null() {
                crate::compat::cpp_try!(writer.function(&selected));
            }
            if !options.output.is_empty() {
                if stats_line.is_some() {
                    phase = host_metrics::steady_now();
                }
                crate::compat::cpp_try!(emitter.emit(selected.function()));
                if !emitter.inline_modules().is_empty() {
                    return Err(super::backend_error_h::BackendError::from_cstr(
                        c"sectioned inline assembly requires host object output",
                    )?
                    .into());
                }
                if stats_line.is_some() {
                    encode_ms += milliseconds_since(phase);
                }
            }
        }
        if !mir_file.is_null() && !writer.finish() {
            error.move_assign(crate::compat::cpp_try!(ByteString::concat(
                b"cannot write ",
                options.machine_ir.as_bytes(),
            )));
            return Ok(false);
        }
        Ok(true)
    })();
    match result.map_err(Error::into_kind) {
        Ok(true) => {}
        Ok(false) => return Ok(false),
        Err(ErrorKind::Backend(e)) => {
            crate::compat::cpp_try!(error.assign(e.0.what().to_bytes()));
            return Ok(false);
        }
        Err(e) => return Err(Error::throw(e)),
    }
    if !mir_handle.close() {
        error.move_assign(crate::compat::cpp_try!(ByteString::concat(
            b"cannot write ",
            options.machine_ir.as_bytes(),
        )));
        return Ok(false);
    }
    if !crate::compat::cpp_try!(write_program_image(
        &mut image, program, &startup, &runtime, options, error
    )) {
        return Ok(false);
    }
    record_compilation_stats(
        stats_line,
        &selector,
        &emit_stats,
        start,
        select_ms,
        encode_ms,
    )
}

fn record_compilation_stats(
    stats_line: Option<&mut ByteString>,
    selector: &Selector,
    emit_stats: &EmitStats,
    start: i64,
    select_ms: f64,
    encode_ms: f64,
) -> Result<bool, Error> {
    #[cfg(not(feature = "telemetry-off"))]
    if let Some(stats_line) = stats_line {
        let s = selector.stats();
        let rss = host_metrics::peak_rss();
        let mut line = crate::compat::stream::DiagnosticStream::new();
        line.insert(b"lowir2native_stats functions=");
        line.insert_size(s.functions as usize);
        line.insert(b" lowir_instructions=");
        line.insert_size(s.lowir_instructions as usize);
        line.insert(b" mir_instructions=");
        line.insert_size(s.mir_instructions as usize);
        line.insert(b" spills=");
        line.insert_size(s.spills as usize);
        line.insert(b" homes=");
        line.insert_size(s.homes as usize);
        line.insert(b" lazy_addresses=");
        line.insert_size(s.lazy_addresses as usize);
        line.insert(b" folded_loads=");
        line.insert_size(s.folded_loads as usize);
        line.insert(b" fused_compares=");
        line.insert_size(s.fused_compares as usize);
        line.insert(b" promoted_slots=");
        line.insert_size(s.promoted_slots as usize);
        line.insert(b" dead_slots=");
        line.insert_size(s.dead_slots as usize);
        line.insert(b" global_registers=");
        line.insert_size(s.global_registers as usize);
        line.insert(b" liveness_steps=");
        line.insert_size(s.liveness_steps as usize);
        line.insert(b" hull_fallbacks=");
        line.insert_size(s.hull_fallbacks as usize);
        line.insert(b" edge_blocks=");
        line.insert_size(s.edge_blocks as usize);
        line.insert(b" threaded_blocks=");
        line.insert_size(s.threaded_blocks as usize);
        line.insert(b" layout_branches=");
        line.insert_size(s.layout_branches as usize);
        line.insert(b" strlen_prefixes=");
        line.insert_size(s.strlen_prefixes as usize);
        line.insert(b" dynamic_copies=");
        line.insert_size(s.dynamic_copies as usize);
        line.insert(b" jump_tables=");
        line.insert_size(s.jump_tables as usize);
        line.insert(b" rotated_loops=");
        line.insert_size(s.rotated_loops as usize);
        line.insert(b" dispatch_tails=");
        line.insert_size(s.dispatch_tails as usize);
        line.insert(b" loop_splits=");
        line.insert_size(s.loop_splits as usize);
        line.insert(b" home_splits=");
        line.insert_size(s.home_splits as usize);
        line.insert(b" ordered_frames=");
        line.insert_size(s.ordered_frames as usize);
        line.insert(b" dead_frame_stores=");
        line.insert_size(s.dead_frame_stores as usize);
        line.insert(b" shared_frame_objects=");
        line.insert_size(s.shared_frame_objects as usize);
        line.insert(b" native_returns=");
        line.insert_size(emit_stats.returns as usize);
        line.insert(b" short_branches=");
        line.insert_size(emit_stats.short_branches as usize);
        line.insert(b" long_branches=");
        line.insert_size(emit_stats.long_branches as usize);
        line.insert(b" fixups=");
        line.insert_size(emit_stats.fixups as usize);
        line.insert(b" scratch_carried_reloads=");
        line.insert_size(emit_stats.scratch_carried_reloads as usize);
        line.insert(b" code_bytes=");
        line.insert_size(emit_stats.code_bytes as usize);
        let mut buffer = [0u8; 64];
        line.insert(b" select_ms=");
        line.insert(host_metrics::default_float(select_ms, &mut buffer));
        line.insert(b" encode_ms=");
        line.insert(host_metrics::default_float(encode_ms, &mut buffer));
        line.insert(b" total_ms=");
        line.insert(host_metrics::default_float(
            milliseconds_since(start),
            &mut buffer,
        ));
        line.insert(b" peak_rss_kb=");
        let mut digits = [0u8; 20];
        line.insert(host_metrics::decimal_long(rss, &mut digits));
        stats_line.move_assign(crate::compat::cpp_try!(line.str()));
    }
    #[cfg(feature = "telemetry-off")]
    let _ = (
        stats_line, selector, emit_stats, start, select_ms, encode_ms,
    );
    Ok(true)
}

fn write_program_image(
    image: &mut Image,
    program: &Program,
    startup: &Startup,
    runtime: &RuntimeSymbols,
    options: &BackendOptions,
    error: &mut ByteString,
) -> Result<bool, Error> {
    if !options.output.is_empty() {
        let entry = crate::compat::cpp_try!(emit_runtime(image, program, startup, runtime));
        let mut undefined = kNoId;
        if !crate::compat::cpp_try!(image.write_executable(
            &options.output,
            entry,
            error,
            &mut undefined
        )) {
            if let Some(out) = options.undefined_symbol
                && undefined != kNoId
            {
                out.set(true);
            }
            if (undefined as usize) < program.symbols.len() {
                let name = program.spelling_cstr(program.symbols[undefined as usize].name);
                let mut suffix = crate::compat::cpp_try!(ByteString::from_bytes(b": "));
                crate::compat::cpp_try!(suffix.append(name.to_bytes()));
                crate::compat::cpp_try!(error.append(suffix.as_bytes()));
            } else if undefined == runtime.eh_catch {
                crate::compat::cpp_try!(
                    error.append(b": C++ catch clauses need cppgm's link-mode runtime library")
                );
            } else {
                for (k, division_symbol) in kWideDivisionSymbols.iter().enumerate() {
                    if undefined == runtime.wide_division[k] {
                        let mut suffix = crate::compat::cpp_try!(ByteString::from_bytes(b": "));
                        crate::compat::cpp_try!(suffix.append(division_symbol.to_bytes()));
                        crate::compat::cpp_try!(
                            suffix.append(b" (i128 division) needs cppgm's link mode")
                        );
                        crate::compat::cpp_try!(error.append(suffix.as_bytes()));
                    }
                }
                for (k, conversion_symbol) in kFloatConversionSymbols.iter().enumerate() {
                    if undefined == runtime.float_conversion[k] {
                        let mut suffix = crate::compat::cpp_try!(ByteString::from_bytes(b": "));
                        crate::compat::cpp_try!(suffix.append(conversion_symbol.to_bytes()));
                        crate::compat::cpp_try!(
                            suffix.append(b" (i128/floating conversion) needs cppgm's link mode")
                        );
                        crate::compat::cpp_try!(error.append(suffix.as_bytes()));
                    }
                }
            }
            return Ok(false);
        }
    }

    Ok(true)
}

fn compile_assembly_items(
    input: &mut NativeBackendProgram<'_>,
    options: &BackendOptions,
    error: &mut ByteString,
    stats_line: Option<&mut ByteString>,
) -> Result<bool, Error> {
    if !options.machine_ir.is_empty() {
        error.assign(b"opaque assembly definitions have no ordinary machine-IR body")?;
        return Ok(false);
    }
    let mut objects = Vec::new();
    objects
        .try_reserve_exact(1)
        .map_err(|_| crate::compat::BadAlloc)?;
    objects.push(ObjectFile::new()?);
    let mut object_stats = ObjectStats::default();
    if !input.compile_opaque_items(
        &mut objects[0],
        options,
        error,
        stats_line.is_some().then_some(&mut object_stats),
    )? {
        return Ok(false);
    }
    let mut link_stats = LinkStats::default();
    if !options.output.is_empty()
        && !link_executable(
            &mut objects,
            &options.output,
            error,
            stats_line.is_some().then_some(&mut link_stats),
            options.target,
            true,
            true,
        )?
    {
        return Ok(false);
    }
    #[cfg(not(feature = "telemetry-off"))]
    if let Some(stats_line) = stats_line {
        let mut line = crate::compat::stream::DiagnosticStream::new();
        line.insert(b"native assembly_items=1 sections=");
        line.insert_size(object_stats.sections as usize);
        line.insert(b" symbols=");
        line.insert_size(object_stats.symbols as usize);
        stats_line.move_assign(line.str()?);
    }
    Ok(true)
}
