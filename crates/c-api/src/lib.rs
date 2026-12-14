//! The C ABI boundary above the compiler crate. It owns the foreign entry
//! points that the C ABI forces to be unsafe: the LowIR C library's exports
//! here, and the tools' C process entries in its binaries. Each one forms
//! safe views of its foreign arguments and calls safe compiler-crate APIs.
//!
//! The tool binaries do not link this library; each lists the compiler's
//! stdout exit flush in its own `.fini_array` beside its C entry.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[path = "lowir_library.rs"]
pub mod lowir_library_cpp;
#[path = "scaffolds/lowir_library.rs"]
pub mod lowir_library_scaffold_cpp;

// The library's static and shared artifacts keep the compiler crate's exit
// flush of Rust-owned stdout bytes, after the C library's own streams, as
// when the exports were part of the compiler crate.
#[cfg(not(target_os = "wasi"))]
#[used]
// SAFETY: .fini_array holds pointers to functions the C runtime calls once
// during exit, after the atexit handlers; the entry is a C-ABI function that
// takes no arguments, never unwinds, and uses only thread-local Cells, the C
// library and write(2).
#[cfg(not(target_os = "macos"))]
#[unsafe(link_section = ".fini_array")]
static STANDARD_OUTPUT_EXIT_FLUSH: extern "C" fn() =
    urc_driver::compat::standard_streams::flush_standard_output_at_exit;
