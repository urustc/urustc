//! Target dispatch and LowIR library operations.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_imports
)]
use urc_asm::*;
use urc_codegen_native::*;
use urc_codegen_wasm::*;
use urc_common::*;
use urc_lowir::*;
use urc_lowir_opt::*;
#[path = "backend/compile/program.rs"]
pub mod backend_compile_cpp;
#[path = "backend/compile.rs"]
pub mod backend_compile_h;
#[path = "backend/lowir_c_assembly.rs"]
pub mod backend_lowir_c_assembly_cpp;
#[path = "backend/lowir_c_debug.rs"]
pub mod backend_lowir_c_debug_cpp;
#[path = "backend/lowir_c_direct.rs"]
pub mod backend_lowir_c_direct_cpp;
#[path = "backend/lowir_c.rs"]
pub mod backend_lowir_c_h;
#[path = "backend/lowir_c_metadata.rs"]
pub mod backend_lowir_c_metadata_cpp;
#[path = "backend/lowir_c_module/native_compilation.rs"]
pub mod backend_lowir_c_module_cpp;
#[path = "backend/lowir_c_module.rs"]
pub mod backend_lowir_c_module_h;
#[path = "backend/lowir_c_records.rs"]
pub mod backend_lowir_c_records_cpp;
mod library_program;
