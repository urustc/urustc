//! Translation of dev/src/native/select/selector.h.
use super::function_selector_h::FunctionSelector;
use super::telemetry_h::Counter;
use crate::compat::owned::Owned;
use std::convert::Infallible;
use std::marker::PhantomPinned;

#[repr(C)]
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
impl Default for SelectStats {
    fn default() -> Self {
        Self {
            functions: zero_counter(),
            lowir_instructions: zero_counter(),
            mir_instructions: zero_counter(),
            spills: zero_counter(),
            homes: zero_counter(),
            lazy_addresses: zero_counter(),
            folded_loads: zero_counter(),
            fused_compares: zero_counter(),
            promoted_slots: zero_counter(),
            dead_slots: zero_counter(),
            global_registers: zero_counter(),
            liveness_steps: zero_counter(),
            hull_fallbacks: zero_counter(),
            edge_blocks: zero_counter(),
            eh_walks: zero_counter(),
            eh_states: zero_counter(),
            threaded_blocks: zero_counter(),
            layout_branches: zero_counter(),
            strlen_prefixes: zero_counter(),
            dynamic_copies: zero_counter(),
            jump_tables: zero_counter(),
            rotated_loops: zero_counter(),
            dispatch_tails: zero_counter(),
            loop_splits: zero_counter(),
            home_splits: zero_counter(),
            ordered_frames: zero_counter(),
            dead_frame_stores: zero_counter(),
            shared_frame_objects: zero_counter(),
            register_grants: zero_counter(),
            register_releases: zero_counter(),
            grant_busy: zero_counter(),
            grant_busy_parameters: zero_counter(),
            grant_busy_values: zero_counter(),
            defined_in_plan: zero_counter(),
            defined_other_register: zero_counter(),
            defined_frame: zero_counter(),
        }
    }
}
// The original counters initialize from integer zero in both telemetry arms.
fn zero_counter() -> Counter {
    #[cfg(not(feature = "telemetry-off"))]
    {
        0
    }
    #[cfg(feature = "telemetry-off")]
    {
        Counter::from_value(0)
    }
}

// Construction, destruction and forwarded operations belong to selector.cpp.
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
