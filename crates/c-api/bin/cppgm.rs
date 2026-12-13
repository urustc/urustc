//! Course compiler and compatibility entry point.
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
include!("compiler_entry.rs");
