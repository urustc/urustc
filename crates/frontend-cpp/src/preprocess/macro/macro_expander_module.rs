// The implementation shares access to the declaration's private state.
include!("macro_expander.rs");

#[path = "macro_expander/expansion.rs"]
pub mod macro_expander_cpp;
