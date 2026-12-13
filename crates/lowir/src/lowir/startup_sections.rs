//! Translation of dev/src/lowir/startup_sections.h.
use super::lowir_instruction_h::SymbolId;
pub use super::lowir_startup_sections_cpp::startup_functions;
use std::ffi::CStr;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupFunction {
    pub symbol: SymbolId,
    pub priority: u32,
}
pub fn lifetime_array_section(name: &CStr, prefix: &[u8; 11], priority: &mut u32) -> bool {
    let name = name.to_bytes();
    if !name.starts_with(prefix) {
        return false;
    }
    *priority = 65535;
    if name.len() == 11 {
        return true;
    }
    if name[11] != b'.' || name.len() == 12 {
        return false;
    }
    *priority = 0;
    for &digit in &name[12..] {
        if !digit.is_ascii_digit() || *priority > 6553 {
            return false;
        }
        *priority = *priority * 10 + (digit - b'0') as u32;
    }
    *priority <= 65535
}

pub fn initializer_section(name: &CStr, priority: &mut u32) -> bool {
    lifetime_array_section(name, b".init_array", priority)
}

pub fn finalizer_section(name: &CStr, priority: &mut u32) -> bool {
    lifetime_array_section(name, b".fini_array", priority)
}
