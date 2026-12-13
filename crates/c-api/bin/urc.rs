//! Compiler driver for the installed C and C++ frontend.
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
include!("compiler_entry.rs");
