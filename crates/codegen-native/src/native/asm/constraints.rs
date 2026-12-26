use super::{asm_model_h as model, lowir_instruction_h::Literal, mir_h::Reg};
pub fn assembly_vector_register(reg: Reg) -> bool {
    (16..48).contains(&reg)
}
pub fn assembly_mask_register(reg: Reg) -> bool {
    (48..56).contains(&reg)
}
pub fn assembly_register_key(reg: &model::Register) -> Reg {
    if reg.bank == model::RegisterBank::Gpr && reg.number < 16 {
        return reg.number;
    }
    if reg.bank == model::RegisterBank::Vector && reg.number < 32 {
        return 16 + reg.number;
    }
    if reg.bank == model::RegisterBank::Mask && reg.number < 8 {
        return 48 + reg.number;
    }
    super::mir_h::kNoReg
}
pub fn assembly_register_bit(reg: Reg) -> u64 {
    1u64 << reg
}
pub fn ordinary_assembly_mask(reg: Reg) -> u32 {
    if reg < 32 {
        super::mir_h::reg_bit(reg)
    } else {
        0
    }
}
// Volatile AArch64 units including LR, excluding ordinary staging registers.
pub const kAArch64BindingRegisters: u64 = 0xffff00ff4000f1ff;
// What an operand can name as its only register: all but x29 and sp.
pub const kAArch64FixedRegisters: u64 = 0xffffffff5fffffff;

#[repr(C)]
#[derive(Default)]
pub struct AssemblyBinding {
    pub registers: Vec<Reg>,
    pub second_registers: Vec<Reg>,
    pub locations: Vec<u8>,
    pub constants: Vec<Literal>,
    pub symbols: Vec<model::SymbolReference>,
    pub sources: Vec<u32>,
}
impl AssemblyBinding {
    pub fn second(&self, operand: u32) -> Reg {
        if self.second_registers.is_empty() {
            super::mir_h::kNoReg
        } else {
            self.second_registers[operand as usize]
        }
    }
}
impl Drop for AssemblyBinding {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.sources));
        drop(std::mem::take(&mut self.symbols));
        drop(std::mem::take(&mut self.constants));
        drop(std::mem::take(&mut self.locations));
        drop(std::mem::take(&mut self.second_registers));
        drop(std::mem::take(&mut self.registers));
    }
}
pub use super::native_asm_constraints_cpp::assign_assembly_operands;
