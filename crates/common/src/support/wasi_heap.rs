//! Translation of dev/src/support/wasi_heap.cpp.
#![cfg(all(target_arch = "wasm32", target_os = "wasi"))]

// Use the same break address as the exported libc entry point.
pub use urc_host::process_abi::{wasi_heap_break as heap_break, wasi_sbrk as sbrk};
