//! Translation of dev/src/opt/interprocedural.h.
// Rust has no free-function forward declarations; the body remains in its
// separate mapped implementation module, including its unsafe owner contract. The callback receives an ephemeral
// reborrow of the same Program and stats that the C++ std::function captures.
pub use super::interprocedural_cpp::{
    copy_for_callees, forward_calls, infer_function_memory, infer_optimized_readonly,
    specialize_arguments,
};
pub use super::virtual_calls_cpp::speculate_virtual_calls;
// The optional moved output represents the source declaration's nullptr default.
pub use super::static_init_cpp::initialize_statically;

pub use super::private_allocations_cpp::elide_private_allocations;
pub use super::private_snapshots_cpp::scalarize_private_snapshots;
pub use super::query_groups_cpp::share_query_misses;
