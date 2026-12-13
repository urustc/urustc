//! Translation of dev/src/opt/value_reads.cpp.
use super::function_ir_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use crate::compat::BadAlloc;

fn value_slots(op: Opcode) -> u32 {
    match op {
        Opcode::Copy
        | Opcode::Unary
        | Opcode::Convert
        | Opcode::Store
        | Opcode::AtomicStore
        | Opcode::StackAlloc
        | Opcode::WriteMxcsr
        | Opcode::StackRestore
        | Opcode::Throw
        | Opcode::Branch
        | Opcode::Switch
        | Opcode::Return => 1,
        Opcode::Binary | Opcode::Compare => 3,
        Opcode::Select | Opcode::Vector => 7,
        Opcode::Index | Opcode::AtomicAddFetch | Opcode::AtomicExchange => 2,
        _ => 0,
    }
}

fn read_type(body: &FunctionBody, inst: &Instruction, operand: usize) -> Type {
    if inst.op == Opcode::Convert {
        return convert_source_type(inst);
    }
    if inst.op == Opcode::Branch
        || (inst.op == Opcode::Select && operand == 0)
        || inst.op == Opcode::Vector
    {
        return body.slots[inst.ops[operand].index as usize].r#type;
    }
    if inst.op == Opcode::Binary
        && operand == 1
        && matches!(
            BinaryOp(inst.sub),
            BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr
        )
    {
        return Type::scalar(TypeKind::I64);
    }
    if inst.op == Opcode::WriteMxcsr {
        return Type::scalar(TypeKind::U32);
    }
    if inst.op == Opcode::StackRestore {
        return body.pointer_type();
    }
    if matches!(inst.op, Opcode::Index | Opcode::StackAlloc | Opcode::Switch) {
        return Type::scalar(TypeKind::I64);
    }
    inst.r#type
}

pub fn materialize_slot_read(
    body: &mut FunctionBody,
    block: BlockId,
    prev: &mut InstId,
    slot: Value,
    r#type: Type,
    location: u32,
) -> Result<Value, BadAlloc> {
    let mut load = make_instruction(Opcode::Load, r#type);
    load.ops[0] = slot;
    load.location = location;
    let id = append_instruction(body, load)?;
    let result = append_temp(body, r#type, id)?;
    body.instructions[id as usize].result = result;
    insert_after(body, block, *prev, id);
    *prev = id;
    Ok(Value::temp(result))
}

pub fn materialize_slot_values(
    body: &mut FunctionBody,
    block: BlockId,
    prev: &mut InstId,
    id: InstId,
) -> Result<(), BadAlloc> {
    let mask = value_slots(body.instructions[id as usize].op);
    for k in 0..3 {
        let value = body.instructions[id as usize].ops[k];
        if (mask & (1 << k)) == 0 || !value.is(ValueKind::Slot) {
            continue;
        }
        let r#type = read_type(body, &body.instructions[id as usize], k);
        if r#type.is_object() {
            continue;
        }
        let location = body.instructions[id as usize].location;
        let loaded = materialize_slot_read(body, block, prev, value, r#type, location)?;
        body.instructions[id as usize].ops[k] = loaded;
    }
    Ok(())
}
