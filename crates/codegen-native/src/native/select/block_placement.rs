//! Translation of dev/src/native/select/block_placement.h.
// Rust has no non-FFI free-function forward declarations; re-export the bodies
// from their separate frozen implementation mapping.
pub use super::block_placement_cpp::{
    PlacingFrequency, block_frequencies, block_frequencies_scoped, place_blocks, place_cold_blocks,
    reorder_blocks,
};
