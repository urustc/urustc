//! Compiler driver and tool entry points.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code
)]
pub use urc_asm::*;
pub use urc_backend::*;
pub use urc_codegen_native::*;
pub use urc_codegen_wasm::*;
pub use urc_common::*;
pub use urc_frontend_cpp::*;
pub use urc_lowir::*;
pub use urc_lowir_opt::*;
pub use urc_runtime as runtime;
#[path = "driver/aarch64_environment/headers.rs"]
pub mod aarch64_environment_cpp;
#[path = "driver/aarch64_environment.rs"]
pub mod aarch64_environment_h;
#[path = "abimangle.rs"]
pub mod abimangle_cpp;
#[path = "scaffolds/abimangle.rs"]
pub mod abimangle_scaffold_cpp;
#[path = "driver/binary128_predefines.rs"]
pub mod binary128_predefines_h;
#[path = "host_config.rs"]
pub mod builtin_host_configuration;
#[path = "cppgm.rs"]
pub mod cppgm_cpp;
#[path = "scaffolds/cppgm.rs"]
pub mod cppgm_scaffold_cpp;
pub mod failure;
#[path = "driver/host_environment/discovery.rs"]
pub mod host_environment_cpp;
#[path = "driver/host_environment.rs"]
pub mod host_environment_h;
#[path = "driver/host_link/options.rs"]
pub mod host_link_cpp;
#[path = "driver/host_link.rs"]
pub mod host_link_h;
#[path = "driver/integer_predefines/widths.rs"]
pub mod integer_predefines_cpp;
#[path = "driver/integer_predefines.rs"]
pub mod integer_predefines_h;
#[path = "lowir2native.rs"]
pub mod lowir2native_cpp;
#[path = "scaffolds/lowir2native.rs"]
pub mod lowir2native_scaffold_cpp;
#[path = "lowir.rs"]
pub mod lowir_cpp;
#[path = "scaffolds/lowir.rs"]
pub mod lowir_scaffold_cpp;
#[path = "lowiropt.rs"]
pub mod lowiropt_cpp;
#[path = "scaffolds/lowiropt.rs"]
pub mod lowiropt_scaffold_cpp;
#[path = "driver/make_dependencies/rules.rs"]
pub mod make_dependencies_cpp;
#[path = "driver/make_dependencies.rs"]
pub mod make_dependencies_h;
#[path = "driver/native_assembly/source.rs"]
pub mod native_assembly_cpp;
#[path = "driver/native_assembly.rs"]
pub mod native_assembly_h;
#[path = "scaffolds/not_implemented.rs"]
pub mod not_implemented;
#[path = "posttoken.rs"]
pub mod posttoken_cpp;
#[path = "scaffolds/posttoken.rs"]
pub mod posttoken_scaffold_cpp;
#[path = "ppexpr.rs"]
pub mod ppexpr_cpp;
#[path = "scaffolds/ppexpr.rs"]
pub mod ppexpr_scaffold_cpp;
#[path = "pptoken.rs"]
pub mod pptoken_cpp;
#[path = "scaffolds/pptoken.rs"]
pub mod pptoken_scaffold_cpp;
#[path = "preproc.rs"]
pub mod preproc_cpp;
#[path = "scaffolds/preproc.rs"]
pub mod preproc_scaffold_cpp;
#[path = "scaffolds/common.rs"]
mod scaffold_common;
pub mod test_runner;
mod tool_arguments;
pub mod tool_help;
mod tool_io;
mod tool_program;
#[path = "driver/toolchain/execution.rs"]
pub mod toolchain_cpp;
#[path = "driver/toolchain.rs"]
pub mod toolchain_h;
#[path = "driver/wasm_assembly/data.rs"]
mod wasm_assembly_data_cpp;
#[path = "driver/wasm_assembly/assemble.rs"]
pub mod wasm_assembly_h;
#[path = "driver/wasm_assembly/instructions.rs"]
mod wasm_assembly_instructions_cpp;
#[path = "driver/wasm_assembly/object.rs"]
mod wasm_assembly_object_cpp;
#[path = "driver/wasm_assembly/parser.rs"]
mod wasm_assembly_parser_cpp;
#[path = "driver/wasm_assembly/state.rs"]
mod wasm_assembly_parser_h;
#[path = "driver/wasm_assembly/tokens.rs"]
mod wasm_assembly_tokens_cpp;
#[path = "driver/wasm_environment/headers.rs"]
pub mod wasm_environment_cpp;
#[path = "driver/wasm_environment.rs"]
pub mod wasm_environment_h;
#[path = "driver/wasm_link_options/parsing.rs"]
pub mod wasm_link_options_cpp;
#[path = "driver/wasm_link_options.rs"]
pub mod wasm_link_options_h;
