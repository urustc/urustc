// SPDX-License-Identifier: Apache-2.0
//! Compiler-side runner policy. Process ABIs and
//! leaf adapters are supplied by the host crate and keep their old names.
pub use super::process_abi::*;
pub use super::process_startup::{run_tool, terminate};
use std::ffi::c_int;

// Compiler byte strings retain the path policy. The host-only leaf owns the
// terminated argv and executes the original post-fork sequence.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub struct HostLinkCommand<'a>(ForkExecPlan<'a>);

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl<'a> HostLinkCommand<'a> {
    pub fn new(command: &'a [super::byte_string::ByteString]) -> Result<Self, super::BadAlloc> {
        ForkExecPlan::new(command, super::file_input::path_prefix)
            .map(Self)
            .map_err(|_| super::BadAlloc)
    }

    pub fn start(&mut self) -> c_int {
        self.0.start()
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use super::process_startup::{append_host_error, host_error_string};

/// fflush(NULL): flush every open output stream.
#[inline]
pub fn flush_all_streams() -> c_int {
    let result = super::process_abi::flush_all_c_streams();
    // A Rust-owned stdout comes after every stream the tools open in glibc's
    // newest-first order, and stderr and stdin hold no output.
    if super::standard_streams::flush_rust_standard_output() {
        result
    } else {
        -1
    }
}
