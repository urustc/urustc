//! Translation of dev/src/lower/sse_instructions.h.
#![forbid(unsafe_code)]
use super::lowir_model_h::VectorOp;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SseForm {
    pub scalar: bool,
    pub vector_result: bool,
    pub floating: bool,
    pub lane_bytes: u32,
    pub source_floating: bool,
    pub source_bytes: u32,
    pub second_vector: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SseInstruction {
    pub op: VectorOp,
    pub swapped: bool,
    pub repeated: bool,
    pub immediate: i32,
    pub literal_operand: i32,
}

impl Default for SseInstruction {
    fn default() -> Self {
        Self {
            op: VectorOp::Pzero,
            swapped: false,
            repeated: false,
            immediate: -1,
            literal_operand: -1,
        }
    }
}

pub use super::sse_instructions_cpp::SseInstructionOf;
