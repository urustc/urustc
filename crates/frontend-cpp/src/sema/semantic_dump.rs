//! The dump is an output view of the same borrowed semantic graph. It owns no
//! analyzer, types, scopes or identifiers and introduces no demand/cache state.
pub(super) use super::semantic_dump_cpp::AppendWideEnumeratorValue;
pub use super::semantic_dump_cpp::PrintTypesDump;
