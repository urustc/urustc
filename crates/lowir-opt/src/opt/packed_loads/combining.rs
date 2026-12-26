use super::function_ir_h::*;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use crate::compat::BadAlloc;

// Reassemble adjacent zero-extended pieces with one little-endian load.
fn combine_adjacent_loads(
    body: &mut FunctionBody,
    uses: &[u32],
    block_of: &[BlockId],
    block: BlockId,
    id: InstId,
) -> bool {
    let combine = body.instructions[id as usize];
    // Only combine a full-word use. A truncation can still be pushed
    // through a phi and read just one of the original fields.
    if combine.next == kNoId {
        return false;
    }
    let consumer = &body.instructions[combine.next as usize];
    let joined = Value::temp(combine.result);
    let reads_word = if consumer.op == Opcode::Compare {
        consumer.ops[0] == joined || consumer.ops[1] == joined
    } else if consumer.op == Opcode::Convert {
        ConvertOp(consumer.sub) == ConvertOp::ZExt && consumer.ops[0] == joined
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
    let read = |value: Value| -> Option<&Instruction> {
        let extend = producer(value)?;
        if extend.op != Opcode::Convert
            || ConvertOp(extend.sub) != ConvertOp::ZExt
            || extend.r#type != combine.r#type
        {
            return None;
        }
        producer(extend.ops[0]).filter(|load| {
            load.op == Opcode::Load
                && load.flags & IF_VOLATILE.0 == 0
                && load.r#type == convert_source_type(extend)
                && matches!(integer_bits(load.r#type.kind()), 8 | 16 | 32)
        })
    };
    // Peel the highest remaining piece at each OR. Both the shift and
    // address must match its exact position, with no gaps or overlaps.
    // A 64-bit word can contain at most eight byte loads.
    let mut loads = [kNoId; 8];
    let mut count = 0;
    let mut remaining = width;
    let mut base = Value::none();
    let mut rest = &combine;
    loop {
        let mut next = rest.ops[0];
        let mut high = producer(rest.ops[1]);
        if !high.is_some_and(|i| i.op == Opcode::Binary && BinaryOp(i.sub) == BinaryOp::Shl) {
            next = rest.ops[1];
            high = producer(rest.ops[0]);
        }
        let Some(shift) = high else { return false };
        if shift.op != Opcode::Binary
            || BinaryOp(shift.sub) != BinaryOp::Shl
            || shift.r#type != combine.r#type
            || !shift.ops[1].is(ValueKind::Integer)
        {
            return false;
        }
        let Some(part) = read(shift.ops[0]) else {
            return false;
        };
        let bits = integer_bits(part.r#type.kind());
        if bits >= remaining {
            return false;
        }
        remaining -= bits;
        if body.literals[shift.ops[1].index as usize].low != u64::from(remaining) {
            return false;
        }
        let Some(step) = producer(part.ops[0]) else {
            return false;
        };
        if step.op != Opcode::Index || !step.ops[1].is(ValueKind::Integer) {
            return false;
        }
        let offset = u64::from(remaining / 8);
        let stride = storage_bytes(step.r#type);
        if stride == 0
            || offset % stride != 0
            || body.literals[step.ops[1].index as usize].low != offset / stride
            || (count != 0 && base != step.ops[0])
        {
            return false;
        }
        base = step.ops[0];
        loads[count] = part.result;
        count += 1;
        let Some(lhs) = producer(next) else {
            return false;
        };
        if lhs.op == Opcode::Binary
            && BinaryOp(lhs.sub) == BinaryOp::Or
            && lhs.r#type == combine.r#type
        {
            rest = lhs;
            continue;
        }
        let Some(low) = read(next) else { return false };
        if low.ops[0] != base || integer_bits(low.r#type.kind()) != remaining {
            return false;
        }
        loads[count] = low.result;
        count += 1;
        break;
    }
    // The reads need not be in address order. Check each interval up
    // to the next matched load or the OR so no memory effect is crossed.
    let loads = &loads[..count];
    for &temp in loads {
        let def = body.temps[temp as usize].def;
        let mut next = body.instructions[def as usize].next;
        while next != id {
            if next == kNoId {
                return false;
            }
            let inst = &body.instructions[next as usize];
            if inst.op == Opcode::Load && loads.contains(&inst.result) {
                break;
            }
            if !is_pure(inst) {
                return false;
            }
            next = inst.next;
        }
    }
    let mut load = make_instruction(Opcode::Load, combine.r#type);
    load.ops[0] = base;
    load.result = combine.result;
    load.next = combine.next;
    load.location = combine.location;
    body.instructions[id as usize] = load;
    true
}

/// How many instructions may stand between a word's load and its last field.
const kFieldWindow: u32 = 32;

/// Whether memory still has at `inst`'s end what an earlier load found.
fn keeps_memory(inst: &Instruction) -> bool {
    is_pure(inst) || (inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0)
}

/// Whether `address` is in a slot of this function, as far as a few steps show.
fn in_slot(body: &FunctionBody, mut address: Value) -> bool {
    for _ in 0..4 {
        if !address.is(ValueKind::Temp) {
            break;
        }
        let def = body.temps[address.index as usize].def;
        match body.instructions.get(def as usize) {
            Some(inst) if matches!(inst.op, Opcode::Addr | Opcode::Index | Opcode::Copy) => {
                address = inst.ops[0];
            }
            _ => break,
        }
    }
    address.is(ValueKind::Slot)
}

/// Whether every use of the word that `load` reads takes one float out of it,
/// before anything writes to memory. A word that something else needs too is
/// read once, not again in parts. So is a word in a slot: the pass that splits
/// slots packed it, and would pack the parts again. `uses` is 0 for the
/// instructions of a float that has got its own load.
fn only_floats_read(body: &FunctionBody, uses: &[u32], load: &Instruction) -> bool {
    if in_slot(body, load.ops[0]) {
        return false;
    }
    let word = Value::temp(load.result);
    let mut left = uses[load.result as usize];
    // The temporaries that hold a part of the word, and how many of these no
    // copy has made a float of yet.
    let mut parts = [kNoId; 8];
    let (mut count, mut open) = (0, 0);
    let mut next = load.next;
    for _ in 0..kFieldWindow {
        if left == 0 && open == 0 {
            return true;
        }
        let Some(inst) = body.instructions.get(next as usize) else {
            return false;
        };
        let source = inst.ops[0];
        let of_part = source.is(ValueKind::Temp) && parts[..count].contains(&source.index);
        let cuts = match inst.op {
            Opcode::Convert => ConvertOp(inst.sub) == ConvertOp::Trunc,
            Opcode::Binary => {
                matches!(BinaryOp(inst.sub), BinaryOp::UShr | BinaryOp::Shr)
                    && inst.ops[1].is(ValueKind::Integer)
            }
            _ => false,
        };
        if cuts && (source == word || of_part) && uses[inst.result as usize] != 0 {
            if uses[inst.result as usize] != 1 || count == parts.len() {
                return false;
            }
            parts[count] = inst.result;
            count += 1;
            if source == word {
                left -= 1;
                open += 1;
            }
        } else if of_part && inst.op == Opcode::Copy && inst.r#type.is_float() {
            open -= 1;
        } else if !keeps_memory(inst) {
            return false;
        }
        next = inst.next;
    }
    false
}

pub fn simplify_packed_load(
    body: &mut FunctionBody,
    uses: &mut [u32],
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
        {
            return None;
        }
        let def = body.temps[value.index as usize].def;
        if def == kNoId || def as usize >= block_of.len() || block_of[def as usize] != block {
            return None;
        }
        let def = body.instructions[def as usize];
        let count = uses[value.index as usize];
        (count == 1 || (count > 1 && def.op == Opcode::Load && only_floats_read(body, uses, &def)))
            .then_some(def)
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
    let bits = original.ops[0];
    let mut shifted = None;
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
        shifted = Some(value);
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
        if next == kNoId
            || steps == kFieldWindow
            || !keeps_memory(&body.instructions[next as usize])
        {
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
    // Nothing reads the parts of the word that led here any more.
    for part in [Some(bits), shifted].into_iter().flatten() {
        uses[part.index as usize] = 0;
    }
    uses[load.result as usize] -= 1;
    Ok(true)
}
