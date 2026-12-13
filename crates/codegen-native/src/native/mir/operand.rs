//! Translation of dev/src/native/mir/operand.h.
use crate::lowir_instruction_h::{Literal, kNoId};
use crate::lowir_types_h::TypeKind;
pub use crate::mir_model_h::*;

pub const kFrame: Reg = 0xfd;
pub const kSelectScratch: Reg = R10;
pub const kEmitScratch: Reg = R11;
pub const kAllocatableGprs: u32 =
    (kCallerSavedGprs | kCalleeSavedGprs) & !((1u32 << R10) | (1u32 << R11));
pub const kAllocatableXmms: u32 = 0x3fff0000;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Operand {
    pub kind: OperandKind,
    pub reg: Reg,
    pub index: Reg,
    pub scale: u8,
    pub r#type: TypeKind,
    pub access: SymbolAccess,
    pub disp: i32,
    pub symbol: u32,
    pub imm: i64,
    pub imm_high: i64,
}
impl Default for Operand {
    fn default() -> Self {
        Self {
            kind: OperandKind::None,
            reg: kNoReg,
            index: kNoReg,
            scale: 1,
            r#type: TypeKind::Void,
            access: SymbolAccess::Direct,
            disp: 0,
            symbol: kNoId,
            imm: 0,
            imm_high: 0,
        }
    }
}
impl Operand {
    pub fn is_reg(&self) -> bool {
        self.kind == OperandKind::Reg
    }
    pub fn is_mem(&self) -> bool {
        self.kind == OperandKind::Mem
    }
    pub fn is_imm(&self) -> bool {
        self.kind == OperandKind::Imm
    }
    pub fn uses_reg(&self, r: Reg) -> bool {
        (self.kind == OperandKind::Reg && self.reg == r)
            || (self.kind == OperandKind::Mem && (self.reg == r || self.index == r))
    }
    pub fn make_reg(r: Reg) -> Self {
        let defaults = Self::default();

        Self {
            kind: OperandKind::Reg,
            reg: r,
            ..defaults
        }
    }
    pub fn make_imm(value: i64, high: i64) -> Self {
        let defaults = Self::default();

        Self {
            kind: OperandKind::Imm,
            imm: value,
            imm_high: high,
            ..defaults
        }
    }
    pub fn make_mem(base: Reg, disp: i32, index: Reg, scale: u8) -> Self {
        let defaults = Self::default();

        Self {
            kind: OperandKind::Mem,
            reg: base,
            index,
            scale,
            disp,
            ..defaults
        }
    }
    pub fn make_frame(disp: i32) -> Self {
        Self::make_mem(kFrame, disp, kNoReg, 1)
    }
    pub fn make_symbol_mem(symbol: u32, addend: i32) -> Self {
        let defaults = Self::default();

        Self {
            kind: OperandKind::Mem,
            symbol,
            disp: addend,
            ..defaults
        }
    }
    pub fn make_symbol(symbol: u32, addend: i32) -> Self {
        let defaults = Self::default();

        Self {
            kind: OperandKind::Symbol,
            symbol,
            disp: addend,
            ..defaults
        }
    }
    pub fn make_label(block: u32) -> Self {
        let defaults = Self::default();

        Self {
            kind: OperandKind::Label,
            symbol: block,
            ..defaults
        }
    }
    pub fn make_fimm(kind: TypeKind, bits: &Literal) -> Self {
        let defaults = Self::default();

        Self {
            kind: OperandKind::FImm,
            r#type: kind,
            imm: bits.low as i64,
            imm_high: bits.high as i64,
            ..defaults
        }
    }
    pub fn displaced(&self, delta: i32) -> Self {
        let mut op = *self;
        // The source's signed addition is defined when the result fits i32.
        op.disp += delta;
        op
    }
}
impl PartialEq for Operand {
    // operator== is defined in native/select/operands.cpp, not this header.
    fn eq(&self, other: &Self) -> bool {
        crate::operands_cpp::operand_equal(self, other)
    }
}
