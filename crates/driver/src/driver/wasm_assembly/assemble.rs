//! Translation of dev/src/wasm/assembly.h.

pub use super::wasm_assembly_parser_cpp::assemble;

// The cursor's exceptions pass through assembly independently of Wasm errors.
pub use super::wasm_assembly_parser_h::AssemblyError;
