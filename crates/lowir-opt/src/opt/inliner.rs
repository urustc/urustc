#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InlineWave {
    Ordinary,
    Once,
    Late,
}

#[derive(Default)]
pub struct InlineBudgets {
    pub once_unit: u64,
    pub growth_unit: u64,
    pub force_unit: u64,
    // Remaining instructions for calls in copies revisited inside nested loops.
    pub nest_unit: u64,
    // Set for the last wave, which only moves a private body into its one
    // remaining call. No later wave copies the merged caller, so the size
    // limits that guard the ordinary once wave do not apply.
    pub absorb_single: bool,
}

// The callback receives temporary reborrows of its C++ captured owners,
// including the live unrolled-size and nounwind vectors that simplification
// updates and grows. run_inline_wave receives unrolled_size after original_size.
pub use super::inliner_cpp::{Simplify, Team, run_inline_wave, run_source_inline_wave};
pub use super::optimizer_cpp::{inline_source_required, materialize_call_arguments};
