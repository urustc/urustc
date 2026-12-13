//! Shared representations, target descriptions and support.
#![allow(
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_imports
)]
#[path = "target/aarch64/logical_immediate.rs"]
pub mod aarch64_logical_immediate_h;
#[path = "support/archive/members.rs"]
mod archive_cpp;
#[path = "support/archive.rs"]
pub mod archive_h;
#[path = "support/backend_error.rs"]
pub mod backend_error_h;
#[path = "support/floating/binary128/arithmetic.rs"]
pub mod binary128_cpp;
#[path = "support/floating/binary128.rs"]
pub mod binary128_h;
#[path = "support/floating/binary128_host.rs"]
pub mod binary128_host_cpp;
#[path = "support/floating/binary128_internal.rs"]
mod binary128_internal_h;
#[path = "support/floating/binary128_wide.rs"]
mod binary128_wide_cpp;
#[path = "support/text/char_classes/classification.rs"]
pub mod char_classes_cpp;
#[path = "support/text/char_classes.rs"]
pub mod char_classes_h;
#[path = "support/codegen_error.rs"]
pub mod codegen_error;
pub mod compat;
#[path = "support/floating/extended_float.rs"]
pub mod extended_float_h;
#[path = "support/file_handle.rs"]
pub mod file_handle_h;
#[path = "types/fundamental_type/ranks.rs"]
pub mod fundamental_type_cpp;
#[path = "types/fundamental_type.rs"]
pub mod fundamental_type_h;
#[path = "support/unicode/identifier/normalization.rs"]
pub mod identifier_cpp;
#[path = "support/unicode/identifier.rs"]
pub mod identifier_h;
#[path = "support/floating/interchange_float/conversion.rs"]
pub mod interchange_float_cpp;
#[path = "support/floating/interchange_float.rs"]
pub mod interchange_float_h;
#[path = "support/internal_error.rs"]
pub mod internal_error_h;
#[path = "support/not_implemented.rs"]
pub mod not_implemented_h;
#[path = "support/small_list.rs"]
pub mod small_list_h;
#[path = "support/stack_budget.rs"]
pub mod stack_budget_h;
#[path = "target_model.rs"]
pub mod target_model_h;
#[path = "target/target/parsing.rs"]
pub mod target_parse_cpp;
#[path = "target/target.rs"]
pub mod target_parse_h;
#[path = "support/telemetry.rs"]
pub mod telemetry_h;
#[path = "support/testing/test_runner.rs"]
pub mod test_runner_cpp;
#[path = "support/tool_errors.rs"]
pub mod tool_errors_h;
#[path = "support/tool_help_text.rs"]
pub mod tool_help_text_h;
#[path = "support/unicode/utf8/encoding.rs"]
pub mod utf8_cpp;
#[path = "support/unicode/utf8.rs"]
pub mod utf8_h;
#[path = "support/version.rs"]
pub mod version_h;
#[path = "support/wasi_heap.rs"]
pub mod wasi_heap_cpp;
#[path = "support/memory/zeroed_allocator.rs"]
pub mod zeroed_allocator_h;
pub use crate::compat::flat_map_h;
pub use crate::compat::pointer_map_h;
pub use crate::compat::scratch_list_h;
pub use crate::compat::{arena_cpp, arena_h};
#[path = "support/number_conversion.rs"]
pub mod number_conversion;
