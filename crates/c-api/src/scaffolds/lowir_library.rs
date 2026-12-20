//! The source's failing entry points are exported only in the scaffold build.
use std::ffi::{c_char, c_int};
use std::ptr;
use urc_driver::lowir_interface_h::*;

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_abi_version() -> u32 {
    CPPGM_LOWIR_ABI_VERSION
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_version() -> *const c_char {
    c"0.0.0".as_ptr()
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_body_reserve(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _minimum: *const CppgmBodyCounts,
    _buffers: *mut CppgmBodyBuffers,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_body_commit(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _counts: *const CppgmBodyCounts,
    _temp_count: u32,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_create(_version: u32, _target: u32) -> *mut CppgmLowir {
    ptr::null_mut()
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_destroy(_handle: *mut CppgmLowir) {}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_error(_handle: *const CppgmLowir) -> *const c_char {
    c"optional LowIR library is not implemented".as_ptr()
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_symbol(
    _handle: *mut CppgmLowir,
    _name: *const c_char,
    _length: u32,
) -> u32 {
    CPPGM_NO_ID
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_signature(
    _handle: *mut CppgmLowir,
    _result: CppgmType,
    _parameters: *const CppgmType,
    _count: u32,
    _variadic: u32,
) -> u32 {
    CPPGM_NO_ID
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_function(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _signature: u32,
    _binding: u32,
    _definition: u32,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_global(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _ty: CppgmType,
    _binding: u32,
    _storage: u32,
    _items: *const CppgmDataItem,
    _count: u32,
    _declaration: u32,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_validate(_handle: *mut CppgmLowir) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_write(_handle: *mut CppgmLowir, _path: *const c_char) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_compile(_handle: *mut CppgmLowir, _level: u32, _pic: u32) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_compile_with_flags(
    _handle: *mut CppgmLowir,
    _level: u32,
    _pic: u32,
    _flags: u32,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_object_data(_handle: *const CppgmLowir) -> *const u8 {
    ptr::null()
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_object_size(_handle: *const CppgmLowir) -> u64 {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_boundary(
    _handle: *mut CppgmLowir,
    _result: CppgmType,
    _parameters: *const CppgmParameter,
    _count: u32,
    _boundary: *const CppgmBoundary,
) -> u32 {
    CPPGM_NO_ID
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_symbol_fact(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _key: u32,
    _value: u32,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_symbol_name(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _key: u32,
    _name: *const c_char,
    _length: u32,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_body_argument_facts(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _facts: *const CppgmArgumentFact,
    _count: u32,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_assembly(
    _handle: *mut CppgmLowir,
    _assembly: *const CppgmAssembly,
) -> u32 {
    CPPGM_NO_ID
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_debug_file(
    _handle: *mut CppgmLowir,
    _name: *const c_char,
    _length: u32,
) -> u32 {
    CPPGM_NO_ID
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_function_location(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _location: *const CppgmDebugLocation,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_body_locations(
    _handle: *mut CppgmLowir,
    _symbol: u32,
    _locations: *const CppgmDebugLocation,
    _count: u32,
    _indices: *const u32,
) -> c_int {
    0
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_debug_type(
    _handle: *mut CppgmLowir,
    _ty: *const CppgmDebugType,
) -> u32 {
    CPPGM_NO_ID
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_debug_scope(
    _handle: *mut CppgmLowir,
    _function: u32,
    _parent: u32,
) -> u32 {
    CPPGM_NO_ID
}

// SAFETY: these C ABI names are exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_debug_local(
    _handle: *mut CppgmLowir,
    _function: u32,
    _slot: u32,
    _ty: u32,
    _scope: u32,
    _name: *const c_char,
    _length: u32,
    _declaration: *const CppgmDebugLocation,
) -> c_int {
    0
}

// SAFETY: this C ABI name is exported only by the independent scaffold build.
#[cfg_attr(feature = "lowir-library-scaffold", unsafe(no_mangle))]
pub extern "C" fn cppgm_lowir_record(
    _handle: *mut CppgmLowir,
    _bytes: u64,
    _alignment: u32,
    _fields: *const CppgmField,
    _count: u32,
) -> CppgmType {
    0
}
