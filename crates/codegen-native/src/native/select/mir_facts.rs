//! Translation of dev/src/native/select/mir_facts.h.
// Rust free declarations re-export the separately mapped implementation bodies.
pub use super::mir_facts_cpp::{
    flags_dead_after, narrow_kind, plain_gpr, simple_inst, wide_kind, written_reg,
};
