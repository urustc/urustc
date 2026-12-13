//! Translation of dev/src/lowir/debug_validation.h.
use super::lowir_instruction_h::{SymbolId, kNoId};
use std::ffi::CStr;
pub struct DebugDiagnostic {
    pub message: Option<&'static CStr>,
    pub r#type: u32,
    pub function: SymbolId,
}
impl Default for DebugDiagnostic {
    fn default() -> Self {
        Self {
            message: None,
            r#type: 0,
            function: kNoId,
        }
    }
}
pub use super::lowir_debug_validation_cpp::{link_debug_scopes, validate_debug_info};
