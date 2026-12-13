//! Translation of dev/src/lowir/exercises.h.

// Rust represents the separate non-FFI declaration by re-exporting its body.
// Build sum (@sum_to), swap (@swap_values), or call (@call_twice) into the
// supplied empty Program. An unknown exercise returns false.
pub use super::lowir_exercises_cpp::build_exercise;
