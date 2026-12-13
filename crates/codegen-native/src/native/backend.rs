//! Translation of dev/src/native/backend.h.
pub use super::backend_cpp::compile_program;
pub type BackendOptions<'a> = super::backend_options_h::Options<'a>;
