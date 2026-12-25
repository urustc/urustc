//! Pinned host ABIs and leaf adapters. Compiler policy and tool orchestration stay with their owners.

#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
pub mod binary128;
pub mod borrowed_stdio;
pub mod c_abi;
pub mod host_file;
pub mod host_float;
pub mod host_integer;
pub mod host_metrics;
pub mod host_time;
/// A module of a procedural macro host, as text: urustc compiles it with the
/// macros. It defines C library functions, so its unsafe code is reviewed here.
pub const MACRO_READS: &str = include_str!("macro_reads.rs");
pub mod output_buffer;
pub mod process_abi;
pub mod resource;
pub mod static_destructors;
pub mod stdio;
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
pub mod thread_arena;
pub mod threads;
pub mod tool_boundary;

#[cfg(target_arch = "x86_64")]
pub mod x87;
