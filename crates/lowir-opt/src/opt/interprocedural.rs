// The callback temporarily reborrows the program and statistics.
pub use super::interprocedural_cpp::{
    copy_for_callees, forward_calls, infer_function_memory, infer_function_memory_with,
    infer_optimized_readonly, propagate_cold_functions, specialize_arguments,
};
pub use super::virtual_calls_cpp::speculate_virtual_calls;
// The optional moved output represents the source declaration's nullptr default.
pub use super::static_init_cpp::initialize_statically;

pub use super::private_allocations_cpp::elide_private_allocations;
pub use super::private_snapshots_cpp::scalarize_private_snapshots;
pub use super::query_groups_cpp::share_query_misses;
