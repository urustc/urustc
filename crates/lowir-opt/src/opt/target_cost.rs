//! Translation of dev/src/opt/target_cost.h.
// The separate implementation retains allocation failures as BadAlloc results.
pub use super::target_cost_cpp::{switch_runs, wasm_inline_instruction_cost};
