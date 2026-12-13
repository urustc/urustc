//! Translation of dev/src/sema/asm_data.h.
#![forbid(unsafe_code)]
use crate::compat::arena_link::CStrLink;
use crate::compat::arena_slice::ListLink;
use crate::compat::byte_string::ByteString;

/// Nonowning section view backed by arena links.
#[repr(C)]
pub struct AsmDataSection {
    pub name: CStrLink,
    pub bytes: ListLink<u8>,
    pub strings: bool,
}

impl crate::compat::CppDefault for AsmDataSection {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

/// Reverse physical order preserves C++ reverse member destruction. The
/// names and byte vectors use the shared fallible libstdc++ storage rules.
pub struct AsmDataImage {
    pub strings: bool,
    pub bytes: Vec<u8>,
    pub name: ByteString,
}

pub use super::asm_data_cpp::{AsmDataText, LiftAsmData};
