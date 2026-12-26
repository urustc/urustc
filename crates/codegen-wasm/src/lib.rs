//! WebAssembly code generation and linking.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code
)]
use urc_asm::*;
use urc_common::*;
use urc_lowir::*;
use urc_lowir_opt::*;
use urc_machine::*;
#[path = "wasm/command.rs"]
pub mod command;
#[path = "wasm/abi/arguments.rs"]
pub mod wasm_abi_cpp;
#[path = "wasm/abi.rs"]
pub mod wasm_abi_h;
#[path = "wasm/archive.rs"]
pub mod wasm_archive_cpp;
#[path = "wasm/assembly_writer.rs"]
mod wasm_assembly_writer_cpp;
#[path = "wasm/backend/compilation.rs"]
mod wasm_backend_cpp;
#[path = "wasm/backend.rs"]
pub mod wasm_backend_h;
#[path = "wasm/bytes/sections.rs"]
pub mod wasm_bytes_cpp;
#[path = "wasm/bytes.rs"]
pub mod wasm_bytes_h;
#[path = "wasm/control/structuring.rs"]
pub mod wasm_control_cpp;
#[path = "wasm/control_emission.rs"]
pub mod wasm_control_emission_cpp;
#[path = "wasm/control.rs"]
pub mod wasm_control_h;
#[path = "wasm/control_regions.rs"]
pub mod wasm_control_regions_cpp;
#[path = "wasm/encoder/expressions.rs"]
pub mod wasm_encoder_cpp;
#[path = "wasm/encoder.rs"]
pub mod wasm_encoder_h;
#[path = "wasm/exception_payload.rs"]
pub mod wasm_exception_payload_cpp;
#[path = "wasm/exception_plan.rs"]
pub mod wasm_exception_plan_cpp;
#[path = "wasm/exception_runtime.rs"]
pub mod wasm_exception_runtime_cpp;
#[path = "wasm/exceptions.rs"]
pub mod wasm_exceptions_h;
#[path = "wasm/finalization.rs"]
pub mod wasm_finalization_cpp;
#[path = "wasm/frame.rs"]
pub mod wasm_frame_cpp;
#[path = "wasm/link_data_exports.rs"]
mod wasm_link_data_exports_cpp;
#[path = "wasm/link_folding.rs"]
mod wasm_link_folding_cpp;
#[path = "wasm/link_globals.rs"]
mod wasm_link_globals_cpp;
#[path = "wasm/link_output.rs"]
mod wasm_link_output_cpp;
#[path = "wasm/link_relocations.rs"]
mod wasm_link_relocations_cpp;
#[path = "wasm/linker/resolution.rs"]
mod wasm_linker_cpp;
#[path = "wasm/linker.rs"]
mod wasm_linker_h;
#[path = "wasm/local_cleanup.rs"]
pub mod wasm_local_cleanup_cpp;
#[path = "wasm/local_lifetimes/reuse.rs"]
mod wasm_local_lifetimes_cpp;
#[path = "wasm/local_lifetimes.rs"]
pub mod wasm_local_lifetimes_h;
#[path = "wasm/mir_facts.rs"]
pub mod wasm_mir_facts_cpp;
#[path = "wasm/mir.rs"]
pub mod wasm_mir_h;
#[path = "wasm/mir_writer.rs"]
pub mod wasm_mir_writer_cpp;
#[path = "wasm_model.rs"]
pub mod wasm_model_h;
#[path = "wasm/module/preparation.rs"]
pub mod wasm_module_cpp;
#[path = "wasm/module.rs"]
pub mod wasm_module_h;
#[path = "wasm/nonlocal_jumps/dispatch.rs"]
pub mod wasm_nonlocal_jumps_cpp;
#[path = "wasm/nonlocal_jumps.rs"]
pub mod wasm_nonlocal_jumps_h;
#[path = "wasm/object_aliases.rs"]
pub mod wasm_object_aliases_cpp;
#[path = "wasm/object_code.rs"]
pub mod wasm_object_code_cpp;
#[path = "wasm/object_compiler.rs"]
mod wasm_object_compiler_cpp;
#[path = "wasm/object_constants.rs"]
pub mod wasm_object_constants_cpp;
#[path = "wasm/object_cursor.rs"]
pub mod wasm_object_cursor_h;
#[path = "wasm/object_customs.rs"]
pub mod wasm_object_customs_cpp;
#[path = "wasm/object_elements.rs"]
pub mod wasm_object_elements_cpp;
#[path = "wasm/object_expression_validation.rs"]
pub mod wasm_object_expression_validation_cpp;
#[path = "wasm/object_features.rs"]
pub mod wasm_object_features_cpp;
#[path = "wasm/object.rs"]
pub mod wasm_object_h;
#[path = "wasm/object_lowering.rs"]
pub mod wasm_object_lowering_cpp;
#[path = "wasm/object_metadata.rs"]
pub mod wasm_object_metadata_cpp;
#[path = "wasm/object_places/layout.rs"]
pub mod wasm_object_places_cpp;
#[path = "wasm/object_places.rs"]
pub mod wasm_object_places_h;
#[path = "wasm/object_reader/decoding.rs"]
pub mod wasm_object_reader_cpp;
#[path = "wasm/object_reader.rs"]
pub mod wasm_object_reader_h;
#[path = "wasm/object_startup.rs"]
pub mod wasm_object_startup_cpp;
#[path = "wasm/object_validation.rs"]
pub mod wasm_object_validation_cpp;
#[path = "wasm/object_writer.rs"]
pub mod wasm_object_writer_cpp;
#[path = "wasm/runtime_inputs.rs"]
pub mod wasm_runtime_inputs_cpp;
#[path = "wasm/select_arithmetic.rs"]
pub mod wasm_select_arithmetic_cpp;
#[path = "wasm/select_assembly.rs"]
mod wasm_select_assembly_cpp;
#[path = "wasm/select_atomics.rs"]
mod wasm_select_atomics_cpp;
#[path = "wasm/select_builtins.rs"]
pub mod wasm_select_builtins_cpp;
#[path = "wasm/select_calls.rs"]
pub mod wasm_select_calls_cpp;
#[path = "wasm/select_exceptions.rs"]
pub mod wasm_select_exceptions_cpp;
#[path = "wasm/select_instructions.rs"]
pub mod wasm_select_instructions_cpp;
#[path = "wasm/select_objects.rs"]
pub mod wasm_select_objects_cpp;
#[path = "wasm/select_switch.rs"]
pub mod wasm_select_switch_cpp;
#[path = "wasm/select_varargs.rs"]
pub mod wasm_select_varargs_cpp;
#[path = "wasm/select_vectors.rs"]
pub mod wasm_select_vectors_cpp;
#[path = "wasm/select_wide_arithmetic.rs"]
pub mod wasm_select_wide_arithmetic_cpp;
#[path = "wasm/select_wide.rs"]
pub mod wasm_select_wide_cpp;
#[path = "wasm/select_wide_shift.rs"]
pub mod wasm_select_wide_shift_cpp;
#[path = "wasm/selector/instructions.rs"]
pub mod wasm_selector_cpp;
#[path = "wasm/selector.rs"]
pub mod wasm_selector_h;
#[path = "wasm/source_assembly/globals.rs"]
mod wasm_source_assembly_cpp;
#[path = "wasm/source_assembly.rs"]
pub mod wasm_source_assembly_h;
#[path = "wasm/validation/functions.rs"]
mod wasm_validation_cpp;
#[path = "wasm/validation.rs"]
pub mod wasm_validation_h;
#[path = "wasm/vector_carryless.rs"]
mod wasm_vector_carryless_cpp;
#[path = "wasm/vector_compare.rs"]
mod wasm_vector_compare_cpp;
#[path = "wasm/vector_convert.rs"]
mod wasm_vector_convert_cpp;
#[path = "wasm/vector_float.rs"]
mod wasm_vector_float_cpp;
#[path = "wasm/vector_horizontal.rs"]
mod wasm_vector_horizontal_cpp;
#[path = "wasm/vector_integer_math.rs"]
mod wasm_vector_integer_math_cpp;
#[path = "wasm/vector_permute.rs"]
mod wasm_vector_permute_cpp;
#[path = "wasm/vector_reciprocal.rs"]
mod wasm_vector_reciprocal_cpp;
#[path = "wasm/vector_reductions.rs"]
mod wasm_vector_reductions_cpp;
#[path = "wasm/vector_shift.rs"]
mod wasm_vector_shift_cpp;
#[path = "wasm/wide_locals.rs"]
pub mod wasm_wide_locals_cpp;
