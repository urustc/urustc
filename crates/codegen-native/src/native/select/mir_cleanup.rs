//! Translation of dev/src/native/select/mir_cleanup.h.
// Rust declarations re-export their separately mapped implementation bodies.
// The C++ default addressed = false on duplicate_short_tails is explicit at calls.
pub use super::mir_cleanup_cpp::{
    drop_guarded_integer_extensions, drop_redundant_constants, drop_redundant_copies,
    drop_redundant_tests, drop_repeated_compares, drop_unused_frame, duplicate_short_tails,
    fold_call_targets, forward_float_homes, forward_frame_copies, forward_home_reloads,
    forward_return_slots, fuse_adds_and_extensions, fuse_copies_into_lea, hoist_zeroes,
    thread_decided_tests,
};

pub use super::division_width_cpp::narrow_variable_divides;

pub use super::upper_halves_cpp::narrow_unread_halves;

pub use super::edge_moves_cpp::hoist_edge_moves;

#[derive(Clone, Copy, Default)]
pub struct TailCopies {
    pub rotations: u32,
    pub dispatches: u32,
}

pub use super::constant_stores_cpp::merge_constant_stores;
