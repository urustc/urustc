use super::function_selector_h::FunctionSelector;
use super::telemetry_h::Counter;
use crate::compat::owned::Owned;
use std::convert::Infallible;
use std::marker::PhantomPinned;

#[repr(C)]
#[derive(Default)]
pub struct SelectStats {
    pub functions: Counter,
    pub lowir_instructions: Counter,
    pub mir_instructions: Counter,
    pub spills: Counter,
    pub homes: Counter,
    pub lazy_addresses: Counter,
    pub folded_loads: Counter,
    pub fused_compares: Counter,
    pub promoted_slots: Counter,
    pub dead_slots: Counter,
    pub global_registers: Counter,
    pub liveness_steps: Counter,
    pub hull_fallbacks: Counter,
    pub edge_blocks: Counter,
    pub eh_walks: Counter,
    pub eh_states: Counter,
    pub threaded_blocks: Counter,
    pub layout_branches: Counter,
    pub strlen_prefixes: Counter,
    pub dynamic_copies: Counter,
    pub jump_tables: Counter,
    pub rotated_loops: Counter,
    pub dispatch_tails: Counter,
    pub loop_splits: Counter,
    pub home_splits: Counter,
    pub ordered_frames: Counter,
    pub dead_frame_stores: Counter,
    pub shared_frame_objects: Counter,
    pub register_grants: Counter,
    pub register_releases: Counter,
    pub grant_busy: Counter,
    pub grant_busy_parameters: Counter,
    pub grant_busy_values: Counter,
    pub defined_in_plan: Counter,
    pub defined_other_register: Counter,
    pub defined_frame: Counter,
}

// state_ owns exactly one persistent
// FunctionSelector (C++ deletes it in the destructor; stats_ has no destructor,
// so the field order of the Rust drop is not observable).
// C++ deletes both copy operations and supplies no move operation. Pinning is
// required when its constructor establishes state_'s reference to stats_.
#[repr(C)]
pub struct Selector {
    pub(super) stats_: SelectStats,
    pub(super) state_: Owned<FunctionSelector>,
    pub(super) pin_: PhantomPinned,
}
impl Selector {
    pub fn copy_deleted(_other: &Self, deleted: Infallible) -> Self {
        match deleted {}
    }
    pub fn assign_deleted(&mut self, _other: &Self, deleted: Infallible) -> &mut Self {
        match deleted {}
    }
    pub fn stats(&self) -> &SelectStats {
        &self.stats_
    }
}

// The source's statistics are trivially copyable (the object compiler copies
// them); every counter is Copy.
impl Clone for SelectStats {
    fn clone(&self) -> Self {
        *self
    }
}
impl Copy for SelectStats {}
