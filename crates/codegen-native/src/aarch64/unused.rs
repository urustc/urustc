//! The values that nothing reads, which need no code without optimization.

use super::allocation_cpp::Error;
use super::function_ir_h::for_each_operand_const;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{IF_VOLATILE, Opcode, ValueKind};
use crate::compat::vector;

/// Whether `inst` does nothing but calculate its result. A phi has a home
/// that its predecessors store to, so it counts as something else.
fn only_calculates(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Load => inst.flags & IF_VOLATILE.0 == 0,
        Opcode::Copy | Opcode::Addr | Opcode::FrameAddress | Opcode::Index => true,
        Opcode::Unary | Opcode::Binary | Opcode::Compare => true,
        Opcode::Select | Opcode::Convert => true,
        _ => false,
    }
}

/// Which instructions of `body` calculate something that is not used, also
/// where another one of these is the only user.
pub(super) fn unused_instructions(body: &FunctionBody) -> Result<Vec<bool>, Error> {
    let mut unused = Vec::new();
    vector::resize(&mut unused, body.instructions.len(), false)?;
    let mut uses = Vec::new();
    vector::resize(&mut uses, body.temps.len(), 0u32)?;
    let index = |value: &Value| (value.kind == ValueKind::Temp).then_some(value.index as usize);
    for block in &body.blocks {
        let mut at = block.first;
        while at != kNoId {
            let inst = &body.instructions[at as usize];
            for_each_operand_const::<Error>(body, inst, |value| {
                if let Some(temp) = index(value) {
                    uses[temp] += 1;
                }
                Ok(())
            })?;
            at = inst.next;
        }
    }
    let defined = |temp: usize| {
        let def = body.temps[temp].def;
        (def != kNoId && only_calculates(&body.instructions[def as usize])).then_some(def as usize)
    };
    let mut work = Vec::new();
    for (temp, _) in uses.iter().enumerate().filter(|(_, uses)| **uses == 0) {
        if let Some(def) = defined(temp) {
            vector::push(&mut work, def)?;
        }
    }
    while let Some(at) = work.pop() {
        unused[at] = true;
        for_each_operand_const::<Error>(body, &body.instructions[at], |value| {
            let Some(temp) = index(value) else {
                return Ok(());
            };
            uses[temp] -= 1;
            match defined(temp) {
                Some(def) if uses[temp] == 0 => Ok(vector::push(&mut work, def)?),
                _ => Ok(()),
            }
        })?;
    }
    Ok(unused)
}
