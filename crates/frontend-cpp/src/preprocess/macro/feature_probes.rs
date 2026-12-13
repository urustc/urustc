//! Translation of dev/src/preprocess/macro/feature_probes.h.

use super::source_language_h::CEdition;

/// The language modes used by the hosted feature probes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeatureModes {
    pub exceptions: bool,
    pub rtti: bool,
    pub language: u8,
    pub pedantic_errors: bool,
    pub c_edition: CEdition,
}

impl Default for FeatureModes {
    fn default() -> Self {
        Self {
            exceptions: true,
            rtti: true,
            language: 11,
            pedantic_errors: false,
            c_edition: CEdition::C17,
        }
    }
}

pub use super::feature_probes_cpp::{
    IsLanguageFeatureMacro, IsProvidedFeature, LanguageFeatureMacros,
};
