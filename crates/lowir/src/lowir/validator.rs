//! Translation of dev/src/lowir/validator.h.

use super::lowir_instruction_h::{InstId, SymbolId, kNoId};
use super::lowir_name_table_h::NameId;
use std::ffi::CStr;

/// A validity violation, rendered only when reported. Static message pointers
/// become nullable static CStr observers; no diagnostic string is allocated.
#[derive(Clone, Copy, Debug)]
pub struct Diagnostic {
    pub message: Option<&'static CStr>,
    pub detail: NameId,
    pub function: SymbolId,
    pub inst: InstId,
}

impl Default for Diagnostic {
    fn default() -> Self {
        Self {
            message: None,
            detail: 0,
            function: kNoId,
            inst: kNoId,
        }
    }
}

// Function declarations remain in this mapped header, with bodies in .cpp.
// Rust has no separate non-FFI function declaration, so re-export the bodies.
pub use super::lowir_validator_cpp::{
    apply_legacy_roles, describe, validate_constructed_program, validate_program,
};
