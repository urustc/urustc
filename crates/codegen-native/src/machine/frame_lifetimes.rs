//! Translation of dev/src/machine/frame_lifetimes.h.
// Rust has no non-FFI free function forward declarations. Re-export the separate
// mapped implementation, preserving the public declaration and its owner.
pub use super::machine_frame_lifetimes_cpp::{
    call_result_copy_slot, parameter_copy_slot, returned_object_slot, sequential_copy_slots,
    whole_object_slot,
};
