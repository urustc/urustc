//! Translation of dev/src/native/asm/vector_operands.h.
use super::assembler_h::RM;

pub struct VectorEncodingPlan {
    pub bits: u32,
    pub memory_bits: u32,
    pub reg: u32,
    pub source: u32,
    pub other: RM,
    pub opcode: u8,
    pub control: u8,
    pub has_immediate: bool,
}

pub use super::native_asm_vector_operands_cpp::prepare_vector_encoding;
