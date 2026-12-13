//! Translation of dev/src/opt/packed_loads.cpp.
use super::function_ir_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use crate::compat::BadAlloc;

// Reassemble two adjacent unsigned halves with one little-endian load.
fn combine_adjacent_loads(
    body: &mut FunctionBody,
    uses: &[u32],
    block_of: &[BlockId],
    block: BlockId,
    id: InstId,
) -> bool {
    let combine = body.instructions[id as usize];
    // Keep the original narrow access types for field projection through a phi.
    if combine.next == kNoId {
        return false;
    }
    let consumer = &body.instructions[combine.next as usize];
    let joined = Value::temp(combine.result);
    let reads_word = if consumer.op == Opcode::Compare {
        consumer.ops[0] == joined || consumer.ops[1] == joined
    } else {
        matches!(consumer.op, Opcode::Return | Opcode::Store) && consumer.ops[0] == joined
    };
    if !reads_word {
        return false;
    }
    let width = integer_bits(combine.r#type.kind());
    if !matches!(width, 16 | 32 | 64) {
        return false;
    }
    let producer = |value: Value| -> Option<&Instruction> {
        if !value.is(ValueKind::Temp)
            || value.index as usize >= uses.len()
            || uses[value.index as usize] != 1
        {
            return None;
        }
        let def = body.temps[value.index as usize].def as usize;
        if def < block_of.len() && block_of[def] == block {
            Some(&body.instructions[def])
        } else {
            None
        }
    };
    let mut high = producer(combine.ops[0]);
    let mut low = producer(combine.ops[1]);
    if !high.is_some_and(|inst| inst.op == Opcode::Binary) {
        std::mem::swap(&mut high, &mut low);
    }
    let Some(shift) = high else {
        return false;
    };
    if shift.op != Opcode::Binary
        || BinaryOp(shift.sub) != BinaryOp::Shl
        || shift.r#type != combine.r#type
        || !shift.ops[1].is(ValueKind::Integer)
        || body.literals[shift.ops[1].index as usize].low != u64::from(width / 2)
    {
        return false;
    }
    let half = |extend: Option<&Instruction>| -> Option<&Instruction> {
        let extend = extend?;
        if extend.op != Opcode::Convert
            || ConvertOp(extend.sub) != ConvertOp::ZExt
            || extend.r#type != combine.r#type
            || integer_bits(convert_source_type(extend).kind()) != width / 2
        {
            return None;
        }
        producer(extend.ops[0])
            .filter(|load| load.op == Opcode::Load && load.flags & IF_VOLATILE.0 == 0)
    };
    high = half(producer(shift.ops[0]));
    low = half(low);
    let (Some(high), Some(low)) = (high, low) else {
        return false;
    };
    let Some(step) = producer(high.ops[0]) else {
        return false;
    };
    if step.op != Opcode::Index || step.ops[0] != low.ops[0] || !step.ops[1].is(ValueKind::Integer)
    {
        return false;
    }
    let bytes = u64::from(width / 16);
    let stride = storage_bytes(step.r#type);
    if stride == 0
        || stride > bytes
        || bytes % stride != 0
        || body.literals[step.ops[1].index as usize].low != bytes / stride
    {
        return false;
    }
    // Both loads must reach the consumer through pure operations.
    let clear = |read: &Instruction| {
        let mut next = read.next;
        let mut steps = 0;
        while next != id {
            if next == kNoId || steps == 16 {
                return false;
            }
            let inst = &body.instructions[next as usize];
            if !std::ptr::eq(inst, high) && !std::ptr::eq(inst, low) && !is_pure(inst) {
                return false;
            }
            next = inst.next;
            steps += 1;
        }
        true
    };
    if !clear(high) || !clear(low) {
        return false;
    }
    let mut load = make_instruction(Opcode::Load, combine.r#type);
    load.ops[0] = low.ops[0];
    load.result = combine.result;
    load.next = combine.next;
    load.location = combine.location;
    body.instructions[id as usize] = load;
    true
}

pub fn simplify_packed_load(
    body: &mut FunctionBody,
    uses: &[u32],
    block_of: &[BlockId],
    block: BlockId,
    previous: &mut InstId,
    id: InstId,
) -> Result<bool, BadAlloc> {
    if body.instructions[id as usize].op == Opcode::Binary {
        return Ok(combine_adjacent_loads(body, uses, block_of, block, id));
    }
    let original = body.instructions[id as usize];
    let result = original.r#type;
    let floating =
        original.op == Opcode::Copy && matches!(result.kind(), TypeKind::F32 | TypeKind::F64);
    if !floating {
        return Ok(false);
    }
    let single = |body: &FunctionBody, value: Value| -> Option<Instruction> {
        if !value.is(ValueKind::Temp)
            || value.index < body.parameter_count
            || value.index as usize >= uses.len()
            || uses[value.index as usize] != 1
        {
            return None;
        }
        let def = body.temps[value.index as usize].def;
        if def != kNoId && (def as usize) < block_of.len() && block_of[def as usize] == block {
            Some(body.instructions[def as usize])
        } else {
            None
        }
    };
    let mut value = original.ops[0];
    if !value.is(ValueKind::Temp) {
        return Ok(false);
    }
    let mut carrier = body.temps[value.index as usize].r#type;
    if !float_twins(result, carrier) {
        return Ok(false);
    }
    let mut source = single(body, value);
    if source.is_none()
        || source.unwrap().op != Opcode::Convert
        || ConvertOp(source.unwrap().sub) != ConvertOp::Trunc
    {
        return Ok(false);
    }
    carrier = convert_source_type(&source.unwrap());
    value = source.unwrap().ops[0];
    source = single(body, value);
    if !carrier.is_integer()
        || carrier.kind() == TypeKind::I1
        || storage_bytes(carrier) <= storage_bytes(result)
    {
        return Ok(false);
    }
    let mut offset = 0u64;
    if source.is_some_and(|s| {
        s.op == Opcode::Binary
            && s.r#type == carrier
            && matches!(BinaryOp(s.sub), BinaryOp::UShr | BinaryOp::Shr)
    }) {
        let count = source.unwrap().ops[1];
        if !count.is(ValueKind::Integer) {
            return Ok(false);
        }
        let bits = body.literals[count.index as usize];
        if bits.high != 0 || bits.low >= 8 * storage_bytes(carrier) || !bits.low.is_multiple_of(8) {
            return Ok(false);
        }
        offset = bits.low / 8;
        value = source.unwrap().ops[0];
        source = single(body, value);
    }
    if source.is_none()
        || source.unwrap().op != Opcode::Load
        || source.unwrap().r#type != carrier
        || source.unwrap().flags & IF_VOLATILE.0 != 0
        || offset + storage_bytes(result) > storage_bytes(carrier)
    {
        return Ok(false);
    }
    let load = source.unwrap();
    let mut next = load.next;
    let mut steps = 0;
    while next != id {
        if next == kNoId || steps == 16 || !is_pure(&body.instructions[next as usize]) {
            return Ok(false);
        }
        next = body.instructions[next as usize].next;
        steps += 1;
    }
    let mut address = load.ops[0];
    let mut emit_address =
        |body: &mut FunctionBody, mut inst: Instruction| -> Result<Value, BadAlloc> {
            inst.location = load.location;
            let added = append_instruction(body, inst)?;
            let temp = append_temp(body, body.pointer_type(), added)?;
            body.instructions[added as usize].result = temp;
            insert_after(body, block, *previous, added);
            *previous = added;
            Ok(Value::temp(temp))
        };
    if offset != 0 {
        if address.is(ValueKind::Slot) {
            let mut addr = make_instruction(Opcode::Addr, body.pointer_type());
            addr.ops[0] = address;
            address = emit_address(body, addr)?;
        }
        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        index.ops[0] = address;
        index.ops[1] = integer_value(body, integer_literal(offset as i64))?;
        address = emit_address(body, index)?;
    }
    let mut narrowed = make_instruction(Opcode::Load, result);
    narrowed.result = original.result;
    narrowed.next = original.next;
    narrowed.location = original.location;
    narrowed.ops[0] = address;
    body.instructions[id as usize] = narrowed;
    Ok(true)
}
