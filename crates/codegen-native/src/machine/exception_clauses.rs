//! Translation of dev/src/machine/exception_clauses.h.
use super::lowir_instruction_h::Instruction;
use super::lowir_types_h::{Opcode, ValueKind};

pub const kMaxSelector: i64 = 1 << 16;

pub fn bare_cleanup(inst: &Instruction) -> bool {
    inst.op == Opcode::EhCleanup && inst.ops[0].kind != ValueKind::Block
}

pub fn clause(inst: &Instruction) -> bool {
    inst.op == Opcode::EhCatch
        || inst.op == Opcode::EhCatchAll
        || inst.op == Opcode::EhFilter
        || bare_cleanup(inst)
}

pub fn selector_bit(selector: i64) -> u64 {
    1u64 << if (0..=62).contains(&selector) {
        selector
    } else {
        63
    }
}
