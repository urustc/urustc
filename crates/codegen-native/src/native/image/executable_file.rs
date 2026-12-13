//! Translation of dev/src/native/image/executable_file.h.
pub use super::arm64_macho_cpp::write_arm64_macho;
pub use super::executable_file_cpp::{layout_executable, write_executable_file};
pub use super::macho_executable_cpp::{layout_macho_executable, write_macho_executable};
use crate::target_h::Target;

pub struct ExecutableLayout {
    pub target: Target,
    pub text_offset: u64,
    pub text_address: u64,
    pub rodata_offset: u64,
    pub rodata_address: u64,
    pub data_offset: u64,
    pub data_address: u64,
    pub bss_address: u64,
    pub headers: u32,
    pub has_rodata: bool,
    pub has_data: bool,
    pub rebases: Vec<u64>,
}

impl Default for ExecutableLayout {
    fn default() -> Self {
        Self {
            target: Target::Linux,
            text_offset: 0,
            text_address: 0,
            rodata_offset: 0,
            rodata_address: 0,
            data_offset: 0,
            data_address: 0,
            bss_address: 0,
            headers: 0,
            has_rodata: false,
            has_data: false,
            rebases: Vec::new(),
        }
    }
}
