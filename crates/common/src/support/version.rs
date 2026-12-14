//! The compiler release is independent of the LowIR ABI and the C++ bootstrap input.

/// NUL-terminated release text exposed through the LowIR C API.
pub const CPPGM_VERSION_TERMINATED: &str = concat!(env!("CARGO_PKG_VERSION"), "\0");
