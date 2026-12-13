//! Compiler driver alias. The Rust frontend is reserved for a future release.
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
include!("compiler_entry.rs");
