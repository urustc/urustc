//! Translation of dev/src/lowir/instruction.h.

use super::lowir_name_table_h::NameId;
use super::lowir_types_h::{MemoryOrder, Opcode, Type, TypeKind, ValueKind};

pub use super::lowir_records_h::*;

// Opcode::Call subcode for a required indirect tail transfer.
pub const kTailCall: u8 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Constant {
    pub kind: ValueKind,
    pub float_kind: TypeKind,
    pub bits: Literal,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct DebugLocation {
    pub file: NameId,
    pub line: u32,
    pub column: u32,
    pub scope: u32,
}

impl DebugLocation {
    #[inline]
    pub fn present(&self) -> bool {
        self.file != 0
    }
}
