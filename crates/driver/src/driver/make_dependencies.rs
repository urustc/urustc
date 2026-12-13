//! Translation of dev/src/driver/make_dependencies.h.
use crate::compat::byte_string::ByteString;

pub use super::make_dependencies_cpp::{quote_make_name, write_make_rule};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    None,
    Only,
    SideFile,
}

pub struct MakeDependencies {
    pub mode: Mode,
    pub include_system: bool,
    pub phony: bool,
    pub targets: Vec<ByteString>,
    pub file: ByteString,
}

impl Default for MakeDependencies {
    fn default() -> Self {
        Self {
            mode: Mode::None,
            include_system: false,
            phony: false,
            file: ByteString::new(),
            targets: Vec::new(),
        }
    }
}
