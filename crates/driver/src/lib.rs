//! Compiler driver and tool entry points.

#[cfg(feature = "cpp")]
#[path = "cpp.rs"]
mod cpp;
#[cfg(feature = "cpp")]
pub use cpp::*;
#[cfg(feature = "rust")]
pub mod rust;
