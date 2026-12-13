//! Translation of dev/src/preprocess/visibility_pragma.h.
use super::ir_symbol_model_h::{SV_DEFAULT, SymbolVisibility};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisibilityPragma {
    pub value: SymbolVisibility,
    pub specified: bool,
}

impl Default for VisibilityPragma {
    fn default() -> Self {
        Self {
            value: SV_DEFAULT,
            specified: false,
        }
    }
}
