//! Translation of dev/src/native/x86/code_location.h.
use crate::lowir_instruction_h::DebugLocation;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLocation {
    pub offset: u32,
    pub location: DebugLocation,
}
