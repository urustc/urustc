//! Compiler-facing native extended floating point.

#[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
compile_error!("the frozen long double ABI requires x86-64 Linux SysV");

pub use urc_host::x87::*;
