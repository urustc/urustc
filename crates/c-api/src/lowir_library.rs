//! The C library's exports live in the C ABI boundary crate; each demand
//! forms safe views of its foreign arguments and calls the compiler crate.
use std::ffi::{c_char, c_int};
use std::ptr;
use urc_driver::backend_lowir_c_module_h::{
    AssemblyInput, CppgmLowir as Module, CppgmLowirHandle as Handle,
};
use urc_driver::codegen_error::{Error, ErrorKind};
use urc_driver::compat::{byte_string::StringError, owned::Owned};
use urc_driver::lowir_interface_h::*;
use urc_driver::target_model_h::Target;
use urc_driver::version_h::CPPGM_VERSION_TERMINATED;
pub use urc_host::c_abi::{ErrorText, Text};
use urc_host::c_abi::{invoke_handle, records};

fn record_error(error: &mut ErrorText<'_>, thrown: Error) {
    let thrown = thrown.into_kind();
    let message = match &thrown {
        ErrorKind::Internal(error) => error.logic_error.what().to_bytes(),
        ErrorKind::Backend(error) => error.0.what().to_bytes(),
        ErrorKind::String(StringError::Length(error)) => error.what().to_bytes(),
        ErrorKind::Allocation(_) | ErrorKind::String(StringError::Allocation(_)) => {
            b"std::bad_alloc"
        }
    };
    Module::fail(error, message);
}

// Compiler failures are explicit Results. The C boundary reports them in the
// module's fixed buffer, including when the allocator itself failed.
/// # Safety
/// A nonnull handle must be live and calls on it serialized. The action's
/// foreign arguments must meet the selected module operation's contract.
unsafe fn invoke<R>(
    handle: *mut CppgmLowir,
    failure: R,
    action: impl FnOnce(&mut Module, &mut ErrorText<'_>) -> Result<R, Error>,
) -> R {
    // SAFETY: a live handle is a stationary `Handle` (`CAbiHandle<Module>`)
    // and calls on it are serialized. The action borrows only the module state;
    // the error array, which the C caller may pass back as a string, is reached
    // only through ErrorText.
    unsafe { invoke_handle::<CppgmLowir, Module, R, Error>(handle, failure, action, record_error) }
}

/// The views of a CppgmAssembly argument, borrowed for one call: None for a
/// null table, Text for the template text. Each view matches the count
/// beside it in `record` (the assembly demand reads `record.text_size` bytes
/// of `text`).
/// # Safety
/// Each nonnull table of record names its count of initialized records,
/// a nonnull location one record, readable and unwritten for 'a; a nonnull
/// text names text_size bytes that only the demand's ErrorText writes.
unsafe fn assembly_input(record: &CppgmAssembly) -> AssemblyInput<'_> {
    // SAFETY: the caller's contract gives each nonnull table its count of
    // initialized records, readable and unwritten for 'a, and the text its
    // text_size bytes.
    unsafe {
        AssemblyInput::new(
            record,
            Text::new(record.text.cast(), record.text_size),
            record.location.as_ref(),
            (
                records(record.operands, record.operand_count),
                records(record.alternatives, record.alternative_count),
                records(record.groups, record.group_count),
            ),
            (
                records(record.registers, record.register_count),
                records(record.immediates, record.immediate_count),
                records(record.pieces, record.piece_count),
            ),
            records(record.clobbers, record.clobber_count),
        )
    }
}

const targets: [Target; 7] = [
    Target::Linux,
    Target::MacOS,
    Target::Wasm32,
    Target::Wasi,
    Target::Emscripten,
    Target::AArch64Linux,
    Target::AArch64MacOS,
];
const _: () = assert!(targets.len() == CPPGM_TARGET_AARCH64_MACOS as usize + 1);

// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_abi_version() -> u32 {
    CPPGM_LOWIR_ABI_VERSION
}

// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_version() -> *const c_char {
    CPPGM_VERSION_TERMINATED.as_ptr().cast()
}

// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_create(version: u32, target: u32) -> *mut CppgmLowir {
    if !(CPPGM_LOWIR_ABI_VERSION_MIN..=CPPGM_LOWIR_ABI_VERSION).contains(&version)
        || target as usize >= targets.len()
        || (version < 5 && target > CPPGM_TARGET_MACOS)
    {
        return ptr::null_mut();
    }
    match Owned::try_new_with(|| Handle::try_new(Module::new)) {
        Ok(mut owner) => {
            let module = &mut owner.get_mut().module;
            module.program.target = targets[target as usize];
            module.program.explicit_target = true;
            owner.into_raw().cast()
        }
        Err(_) => ptr::null_mut(),
    }
}

/// # Safety
/// A nonnull handle must come from cppgm_lowir_create and no accesses may follow destruction.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_destroy(handle: *mut CppgmLowir) {
    if !handle.is_null() {
        // SAFETY: creation transferred exactly one Owned allocation to this handle.
        unsafe { drop(Owned::from_raw(handle.cast::<Handle>())) };
    }
}

/// # Safety
/// A nonnull handle must be live and calls serialized. Keep the returned pointer within the handle's lifetime.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_error(handle: *const CppgmLowir) -> *const c_char {
    // SAFETY: a nonnull handle is a live `Handle` with serialized calls and
    // remains live for the duration of any reads through the returned pointer.
    unsafe {
        Handle::error_ptr(
            handle,
            c"invalid ABI version, target, or allocation failure",
        )
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// A nonnull name must provide length readable bytes.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_symbol(
    handle: *mut CppgmLowir,
    name: *const c_char,
    length: u32,
) -> u32 {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    unsafe {
        invoke(handle, CPPGM_NO_ID, |module, error| {
            module.symbol(error, Text::new(name.cast(), length))
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// Nonnull parameters must provide count initialized records.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_signature(
    handle: *mut CppgmLowir,
    result: CppgmType,
    parameters: *const CppgmType,
    count: u32,
    variadic: u32,
) -> u32 {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    unsafe {
        invoke(handle, CPPGM_NO_ID, |module, error| {
            module.signature(error, result, records(parameters, count), count, variadic)
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_function(
    handle: *mut CppgmLowir,
    symbol: u32,
    signature: u32,
    binding: u32,
    definition: u32,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            module
                .function(error, symbol, signature, binding, definition)
                .map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// Nonnull items must provide count initialized records.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_global(
    handle: *mut CppgmLowir,
    symbol: u32,
    ty: CppgmType,
    binding: u32,
    storage: u32,
    items: *const CppgmDataItem,
    count: u32,
    declaration: u32,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            module
                .global(
                    error,
                    symbol,
                    ty,
                    (binding, storage),
                    (records(items, count), count),
                    declaration,
                )
                .map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// Nonnull minimum must be readable and buffers writable. The returned body pools
/// remain module-owned and are usable only until the next reserve or commit.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_body_reserve(
    handle: *mut CppgmLowir,
    symbol: u32,
    minimum: *const CppgmBodyCounts,
    buffers: *mut CppgmBodyBuffers,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            if !minimum.is_null() && !buffers.is_null() {
                // The counts may be buffers->capacity; the source consumes
                // them before it publishes the buffers, so take a copy first.
                let minimum = *minimum;
                module
                    .reserve_body(error, symbol, &minimum, &mut *buffers)
                    .map(u32::from)
            } else {
                Ok(u32::from(Module::fail(error, b"null body buffer request")))
            }
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// Nonnull counts must be readable. Reserved body pools must meet the C body construction contract.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_body_commit(
    handle: *mut CppgmLowir,
    symbol: u32,
    counts: *const CppgmBodyCounts,
    temp_count: u32,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            if !counts.is_null() {
                module
                    .commit_body(error, symbol, &*counts, temp_count)
                    .map(u32::from)
            } else {
                Ok(u32::from(Module::fail(error, b"null body counts")))
            }
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// Nonnull parameters must provide count initialized records and a nonnull boundary must be readable.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_boundary(
    handle: *mut CppgmLowir,
    result: CppgmType,
    parameters: *const CppgmParameter,
    count: u32,
    boundary: *const CppgmBoundary,
) -> u32 {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    unsafe {
        invoke(handle, CPPGM_NO_ID, |module, error| {
            module.boundary(
                error,
                result,
                records(parameters, count),
                count,
                boundary.as_ref(),
            )
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// Nonnull fields must provide count initialized records.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_record(
    handle: *mut CppgmLowir,
    bytes: u64,
    alignment: u32,
    fields: *const CppgmField,
    count: u32,
) -> CppgmType {
    // SAFETY: the boundary checks the handle before demanding the field range.
    unsafe {
        invoke(handle, 0, |module, error| {
            module.record(error, bytes, alignment, records(fields, count), count)
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_symbol_fact(
    handle: *mut CppgmLowir,
    symbol: u32,
    key: u32,
    value: u32,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            Ok(u32::from(module.symbol_fact(error, symbol, key, value)))
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// A nonnull name must provide length readable bytes.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_symbol_name(
    handle: *mut CppgmLowir,
    symbol: u32,
    key: u32,
    name: *const c_char,
    length: u32,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            module
                .symbol_name(error, symbol, key, Text::new(name.cast(), length))
                .map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// Nonnull facts must provide count initialized records.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_body_argument_facts(
    handle: *mut CppgmLowir,
    symbol: u32,
    facts: *const CppgmArgumentFact,
    count: u32,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            module
                .argument_facts(error, symbol, records(facts, count), count)
                .map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// A nonnull assembly and the subrecords and byte ranges it names must be readable.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_assembly(
    handle: *mut CppgmLowir,
    assembly: *const CppgmAssembly,
) -> u32 {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    unsafe {
        invoke(handle, CPPGM_NO_ID, |module, error| {
            if !assembly.is_null() {
                return module.assembly(error, &assembly_input(&*assembly));
            }
            Module::fail(error, b"null assembly template");
            Ok(CPPGM_NO_ID)
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// A nonnull name must provide length readable bytes.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_debug_file(
    handle: *mut CppgmLowir,
    name: *const c_char,
    length: u32,
) -> u32 {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    unsafe {
        invoke(handle, CPPGM_NO_ID, |module, error| {
            module.debug_file(error, Text::new(name.cast(), length))
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// A nonnull location must be readable.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_function_location(
    handle: *mut CppgmLowir,
    symbol: u32,
    location: *const CppgmDebugLocation,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            Ok(u32::from(module.function_location(
                error,
                symbol,
                location.as_ref(),
            )))
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// Nonnull locations must provide count initialized records. Nonnull indices must
/// provide one initialized index per instruction in the committed body.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_body_locations(
    handle: *mut CppgmLowir,
    symbol: u32,
    locations: *const CppgmDebugLocation,
    count: u32,
    indices: *const u32,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            // Without a committed body or with null locations the source
            // never reads indices; otherwise it reads one per instruction.
            let instructions = Module::committed_body(&module.program, symbol)
                .and_then(|detail| module.program.functions[detail].body.get())
                .map_or(0, |body| body.instructions.len() as u32);
            module
                .body_locations(
                    error,
                    symbol,
                    records(locations, count),
                    count,
                    records(indices, instructions),
                )
                .map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// A nonnull type and any name bytes it refers to must be readable.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_debug_type(
    handle: *mut CppgmLowir,
    ty: *const CppgmDebugType,
) -> u32 {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    unsafe {
        invoke(handle, CPPGM_NO_ID, |module, error| {
            if !ty.is_null() {
                let ty = &*ty;
                return module.debug_type(error, ty, Text::new(ty.name.cast(), ty.name_length));
            }
            Module::fail(error, b"null debug type");
            Ok(CPPGM_NO_ID)
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_debug_scope(
    handle: *mut CppgmLowir,
    function: u32,
    parent: u32,
) -> u32 {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    unsafe {
        invoke(handle, CPPGM_NO_ID, |module, error| {
            module.debug_scope(error, function, parent)
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// A nonnull name must provide length readable bytes and a nonnull declaration must be readable.
/// The demand forms its reads of every nonnull array or record argument on entry,
/// so each must be valid as stated on every path, including one where the
/// demand fails before the C++ would read it.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_debug_local(
    handle: *mut CppgmLowir,
    function: u32,
    slot: u32,
    ty: u32,
    scope: u32,
    name: *const c_char,
    length: u32,
    declaration: *const CppgmDebugLocation,
) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            module
                .debug_local(
                    error,
                    function,
                    slot,
                    ty,
                    scope,
                    (Text::new(name.cast(), length), declaration.as_ref()),
                )
                .map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_validate(handle: *mut CppgmLowir) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            module.validate(error).map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
/// A nonnull path must be a readable NUL-terminated byte string.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_write(handle: *mut CppgmLowir, path: *const c_char) -> c_int {
    // SAFETY: the boundary checks the handle before demanding any argument.
    // The caller retains all input and output storage through that demand.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            module.write(error, Text::from_c_str(path)).map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_compile(
    handle: *mut CppgmLowir,
    level: u32,
    pic: u32,
) -> c_int {
    // SAFETY: the caller meets the same handle contract as the flagged entry.
    unsafe { cppgm_lowir_compile_with_flags(handle, level, pic, 0) }
}

/// # Safety
/// A nonnull handle must be live and calls on it serialized.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_compile_with_flags(
    handle: *mut CppgmLowir,
    level: u32,
    pic: u32,
    flags: u32,
) -> c_int {
    // SAFETY: invoke checks for null and exclusively borrows the live module.
    // All compile options are passed by value.
    (unsafe {
        invoke(handle, 0u32, |module, error| {
            module
                .compile_library(error, level, pic, flags)
                .map(u32::from)
        })
    }) as c_int
}

/// # Safety
/// A nonnull handle must be live and calls serialized. Keep the returned bytes within the handle's lifetime.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_object_data(handle: *const CppgmLowir) -> *const u8 {
    // SAFETY: a nonnull handle is a live `Handle` with serialized calls and
    // no exclusive Rust reference covering `module` or `error`. The vector's
    // pointer keeps its allocation provenance without a slice borrow.
    unsafe {
        Handle::query(handle, ptr::null(), |module| {
            if module.object.capacity() == 0 {
                ptr::null()
            } else {
                module.object.as_ptr()
            }
        })
    }
}

/// # Safety
/// A nonnull handle must be live and calls serialized.
// SAFETY: the library build exports each C ABI name exactly once.
#[cfg_attr(not(feature = "lowir-library-scaffold"), unsafe(no_mangle))]
pub unsafe extern "C" fn cppgm_lowir_object_size(handle: *const CppgmLowir) -> u64 {
    // SAFETY: a nonnull handle is a live `Handle` with serialized calls and
    // no exclusive Rust reference covering `module` or `error`.
    unsafe { Handle::query(handle, 0, |module| module.object.len() as u64) }
}
