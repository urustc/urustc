//! Translation of dev/src/wasm/object_reader.h.

pub use super::wasm_archive_cpp::read_link_file;
pub use super::wasm_object_code_cpp::{decode_object_chunk, validate_object_code};
pub use super::wasm_object_constants_cpp::{
    read_constant_expression, read_global_definitions, read_object_type,
};
pub use super::wasm_object_customs_cpp::read_object_customs;
pub use super::wasm_object_elements_cpp::read_object_elements;
pub use super::wasm_object_expression_validation_cpp::validate_constant_function;
pub use super::wasm_object_features_cpp::validate_link_features;
pub use super::wasm_object_metadata_cpp::{read_linking, read_relocations};
pub use super::wasm_object_reader_cpp::read_object_bytes;
