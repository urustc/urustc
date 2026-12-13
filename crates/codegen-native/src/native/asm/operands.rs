//! Translation of dev/src/native/asm/operands.h.
pub use super::native_asm_operands_cpp::{byte_rex, fail, integer_width, physical, rm};

use super::assembly_parser_h::Instruction;
pub fn operand_size_prefix(inst: &Instruction, bits: u32) -> u8 {
    if (bits == 16 && inst.code_bits != 16) || (bits == 32 && inst.code_bits == 16) {
        0x66
    } else {
        0
    }
}
