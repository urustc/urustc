//! Translation of dev/src/opt/packed_loads.h.
use super::lowir_instruction_h::Instruction;
use super::lowir_types_h::{BinaryOp, Opcode};

pub use super::packed_loads_cpp::simplify_packed_load;

pub fn packed_load_candidate(inst: &Instruction) -> bool {
    (inst.op == Opcode::Copy && inst.r#type.is_float())
        || (inst.op == Opcode::Binary && inst.sub == BinaryOp::Or.0)
}
