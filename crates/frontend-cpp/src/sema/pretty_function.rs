//! Translation of dev/src/sema/pretty_function.h.
#![forbid(unsafe_code)]
//! Canonical Clang-form function signatures and predefined function names.
//! Byte strings preserve arbitrary source spelling bytes; typed errors carry
//! the original allocation/length exceptions to the caller.
//! Callers pass the source-location spelling flag explicitly. The C++ default
//! for predefined-function names is false.

pub use super::pretty_function_cpp::{PredefinedFunctionName, PrettyFunctionName};
