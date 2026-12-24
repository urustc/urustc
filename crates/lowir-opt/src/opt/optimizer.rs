use super::target_model_h::{Target, has_gnu_sincos, splits_integer_reductions};
use super::telemetry_h::{Counter, Milliseconds};
use crate::compat::byte_string::ByteString;
use crate::compat::threads::Threads;

#[derive(Default, Clone, Copy)]
pub struct InlineLimits {
    pub caller_budget: u32,
    pub once_cap: u32,
    pub once_caller_budget: u32,
    pub hint_late_cap: u32,
}

pub struct OptimizerOptions {
    pub level: i32,
    pub minimize_size: bool,
    pub limits: InlineLimits,
    pub optional_inlining: bool,
    pub merge_functions: bool,
    pub vectorize: bool,
    /// Permit an extra vector register to shorten a loop-carried dependency.
    pub split_integer_reductions: bool,
    pub prune_private_c_data: bool,
    pub verify_passes: bool,
    pub verify_dump: ByteString,
    pub inline_thunk_targets: bool,
    pub has_gnu_sincos: bool,
    /// The threads that may work on the functions; the program comes out
    /// the same whatever their number.
    pub threads: Threads,
}
impl OptimizerOptions {
    /// Take what the target decides, so that a program compiles alike from
    /// memory and from its text.
    pub fn configure_target(&mut self, target: Target) {
        self.has_gnu_sincos = has_gnu_sincos(target);
        self.split_integer_reductions = splits_integer_reductions(target);
    }
    /// Apply the final optimization level only after processing any overrides.
    pub fn configure_function_merging(&mut self, explicit: Option<bool>) {
        self.merge_functions = explicit.unwrap_or(self.level >= 2);
    }
}

impl Default for OptimizerOptions {
    fn default() -> Self {
        Self {
            level: 0,
            minimize_size: false,
            limits: InlineLimits::default(),
            optional_inlining: true,
            merge_functions: false,
            vectorize: true,
            split_integer_reductions: false,
            prune_private_c_data: false,
            verify_passes: false,
            verify_dump: ByteString::new(),
            inline_thunk_targets: false,
            has_gnu_sincos: true,
            threads: Threads::ONE,
        }
    }
}

pub struct OptimizerStats {
    pub functions: Counter,
    pub instructions_in: u64,
    pub instructions_out: u64,
    pub blocks_in: u64,
    pub blocks_out: u64,
    pub folded: Counter,
    pub propagated: Counter,
    pub reused: Counter,
    pub dead: Counter,
    pub branches_folded: Counter,
    pub blocks_removed: Counter,
    pub blocks_merged: Counter,
    pub slots_promoted: Counter,
    pub phis_inserted: Counter,
    pub calls_inlined: Counter,
    pub calls_forwarded: Counter,
    pub inlined_instructions: Counter,
    pub functions_pruned: Counter,
    pub functions_merged: Counter,
    pub instructions_merged: Counter,
    pub duplicates_observed: Counter,
    pub duplicates_retained_binding: Counter,
    pub loads_reused: Counter,
    pub stores_removed: Counter,
    pub loops_removed: Counter,
    pub loops_unrolled: Counter,
    pub bit_recurrences_folded: Counter,
    pub bit_table_bytes: Counter,
    pub stores_sunk: Counter,
    pub loops_vectorized: Counter,
    pub loops_interchanged: Counter,
    pub loops_unswitched: Counter,
    pub counters_shifted: Counter,
    pub counters_widened: Counter,
    pub multiplies_reduced: Counter,
    pub tail_calls_removed: Counter,
    pub math_calls_shared: Counter,
    pub invariants_hoisted: Counter,
    pub specialized: Counter,
    pub calls_speculated: Counter,
    pub optimize_ms: Milliseconds,
}
impl Default for OptimizerStats {
    fn default() -> Self {
        #[cfg(not(feature = "telemetry-off"))]
        let (counter, milliseconds) = (0, 0.0);
        #[cfg(feature = "telemetry-off")]
        let (counter, milliseconds) = (Counter::from_value(0), Milliseconds::from_value(0.0));
        Self {
            functions: counter,
            instructions_in: 0,
            instructions_out: 0,
            blocks_in: 0,
            blocks_out: 0,
            folded: counter,
            propagated: counter,
            reused: counter,
            dead: counter,
            branches_folded: counter,
            blocks_removed: counter,
            blocks_merged: counter,
            slots_promoted: counter,
            phis_inserted: counter,
            calls_inlined: counter,
            calls_forwarded: counter,
            inlined_instructions: counter,
            functions_pruned: counter,
            functions_merged: counter,
            instructions_merged: counter,
            duplicates_observed: counter,
            duplicates_retained_binding: counter,
            loads_reused: counter,
            stores_removed: counter,
            loops_removed: counter,
            loops_unrolled: counter,
            bit_recurrences_folded: counter,
            bit_table_bytes: counter,
            stores_sunk: counter,
            loops_vectorized: counter,
            loops_interchanged: counter,
            loops_unswitched: counter,
            counters_shifted: counter,
            counters_widened: counter,
            multiplies_reduced: counter,
            tail_calls_removed: counter,
            math_calls_shared: counter,
            invariants_hoisted: counter,
            specialized: counter,
            calls_speculated: counter,
            optimize_ms: milliseconds,
        }
    }
}

// Rust reexports supply the separate source declarations without duplicating bodies.
pub use super::optimizer_cpp::{
    call_library_for_long_copies, describe_stats, legalize_i386_word_pairs, optimize_program,
    parse_inline_limit,
};
