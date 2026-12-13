//! Translation of dev/src/abi/facts/abi_fact_reader.h.
//!
//! Reads files and cases in order, retaining already written names on failure.
//! Compiler stages construct graph targets directly and never use this adapter.
// Rust has no separate free-function prototype; reexport the mapped cpp body.
pub use super::abi_fact_reader_cpp::mangle_fact_files;
