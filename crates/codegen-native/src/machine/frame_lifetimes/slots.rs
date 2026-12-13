//! Translation of dev/src/machine/frame_lifetimes.cpp.
use super::function_ir_h::is_eh_instruction;
use super::loops_cpp::locate;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::{IF_VOLATILE, Opcode, Type, ValueKind, storage_bytes};
use crate::compat::{BadAlloc, vector};

#[repr(C)]
#[derive(Clone, Copy)]
struct CopyLife {
    slot: u32,
    block: u32,
    first: u32,
    last: u32,
    writes: u32,
    calls: u32,
    pinned: bool,
}
impl CopyLife {
    fn new(id: u32) -> Self {
        Self {
            slot: id,
            block: kNoId,
            first: kNoId,
            last: 0,
            writes: 0,
            calls: 0,
            pinned: false,
        }
    }
}
fn touch(
    program: &Program,
    body: &FunctionBody,
    inst: &Instruction,
    value: Value,
    operand: u32,
    (block, position, index): (u32, u32, &[u32]),
    lives: &mut [CopyLife],
) {
    if !value.is(ValueKind::Slot) && !value.is(ValueKind::Temp) {
        return;
    }
    let address = locate(body, value);
    if !address.root.is(ValueKind::Slot) || index[address.root.index as usize] == kNoId {
        return;
    }
    let life = &mut lives[index[address.root.index as usize] as usize];
    if life.block != kNoId && life.block != block {
        life.pinned = true;
    }
    life.block = block;
    if life.first == kNoId {
        life.first = position;
    }
    life.last = position;
    if !address.known || address.offset != 0 {
        life.pinned = true;
    } else if inst.op == Opcode::Addr && operand == 0 {
    } else if inst.op == Opcode::CopyObject
        && operand == 1
        && inst.immediate >= 0
        && inst.immediate as u64 == body.slots[life.slot as usize].r#type.bytes() as u64
    {
        life.writes = life.writes.wrapping_add(1);
    } else if inst.op == Opcode::Call && operand >= 3 {
        let signature = program.call_signature(inst);
        let argument = operand - 3;
        if signature.is_some_and(|signature| {
            argument < signature.parameter_count
                && program.parameters[signature.first_parameter as usize + argument as usize].r#type
                    == body.slots[life.slot as usize].r#type
        }) {
            life.calls = life.calls.wrapping_add(1);
        } else {
            life.pinned = true;
        }
    } else {
        life.pinned = true;
    }
}

pub fn whole_object_slot(body: &FunctionBody, destination: Value, bytes: u64) -> u32 {
    let address = locate(body, destination);
    if !address.root.is(ValueKind::Slot) || !address.known || address.offset != 0 {
        return kNoId;
    }
    let ty = body.slots[address.root.index as usize].r#type;
    if ty.is_object() && storage_bytes(ty) == bytes {
        address.root.index
    } else {
        kNoId
    }
}

pub fn returned_object_slot(
    body: &FunctionBody,
    ty: Type,
    parameter_of: &[u32],
) -> Result<u32, BadAlloc> {
    let mut counts = Vec::new();
    let mut best = kNoId;
    let mut maximum = 0;
    for &block in &body.layout {
        let last = body.blocks[block as usize].last;
        if last == kNoId {
            continue;
        }
        let ret = &body.instructions[last as usize];
        if ret.op != Opcode::Return || !ret.ops[0].is(ValueKind::Slot) {
            continue;
        }
        let slot = ret.ops[0].index;
        if (!parameter_of.is_empty() && parameter_of[slot as usize] != kNoId)
            || !body.slots[slot as usize].r#type.is_object()
            || storage_bytes(body.slots[slot as usize].r#type) != storage_bytes(ty)
        {
            continue;
        }
        if counts.is_empty() {
            vector::resize(&mut counts, body.slots.len(), 0u32)?;
        }
        counts[slot as usize] = counts[slot as usize].wrapping_add(1);
        let n = counts[slot as usize];
        if n > maximum || (n == maximum && slot < best) {
            best = slot;
            maximum = n;
        }
    }
    Ok(best)
}

pub fn parameter_copy_slot(body: &FunctionBody, inst: &Instruction, reads: &[u32]) -> u32 {
    let from = inst.ops[0];
    if inst.op != Opcode::CopyObject
        || !from.is(ValueKind::Temp)
        || from.index >= body.parameter_count
        || reads[from.index as usize] != 1
        || inst.immediate < 0
    {
        return kNoId;
    }
    let ty = body.temps[from.index as usize].r#type;
    if !ty.is_object() || inst.immediate as u64 != storage_bytes(ty) {
        return kNoId;
    }
    whole_object_slot(body, inst.ops[1], storage_bytes(ty))
}

pub fn call_result_copy_slot(body: &FunctionBody, call: &Instruction, reads: &[u32]) -> u32 {
    if call.op != Opcode::Call
        || call.result == kNoId
        || !call.r#type.is_object()
        || reads[call.result as usize] != 1
    {
        return kNoId;
    }
    let mut next = call.next;
    while next != kNoId && body.instructions[next as usize].op == Opcode::Addr {
        next = body.instructions[next as usize].next;
    }
    if next == kNoId {
        return kNoId;
    }
    let copy = &body.instructions[next as usize];
    if copy.op != Opcode::CopyObject
        || copy.flags & IF_VOLATILE.0 != 0
        || copy.ops[0] != Value::temp(call.result)
        || copy.immediate < 0
        || copy.immediate as u64 != storage_bytes(call.r#type)
    {
        return kNoId;
    }
    whole_object_slot(body, copy.ops[1], storage_bytes(call.r#type))
}

pub fn sequential_copy_slots(program: &Program, body: &FunctionBody) -> Result<Vec<u32>, BadAlloc> {
    let mut lives = Vec::new();
    for s in 0..body.slots.len() {
        if body.slots[s].r#type.is_object() {
            vector::push(&mut lives, CopyLife::new(s as u32))?;
        }
    }
    if lives.len() < 2 || lives.len() > 64 {
        return Ok(Vec::new());
    }
    let mut index = Vec::new();
    vector::assign(&mut index, body.slots.len(), kNoId)?;
    for i in 0..lives.len() {
        index[lives[i].slot as usize] = i as u32;
    }
    let mut position = 0u32;
    for &block in &body.layout {
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if is_eh_instruction(inst.op) || inst.op == Opcode::StackAlloc || inst.op == Opcode::Asm
            {
                return Ok(Vec::new());
            }
            for k in 0..3 {
                touch(
                    program,
                    body,
                    inst,
                    inst.ops[k],
                    k as u32,
                    (block, position, &index),
                    &mut lives,
                );
            }
            for k in 0..inst.extra_count {
                touch(
                    program,
                    body,
                    inst,
                    body.operands[inst.extra_first.wrapping_add(k) as usize],
                    k + 3,
                    (block, position, &index),
                    &mut lives,
                );
            }
            i = inst.next;
            position = position.wrapping_add(1);
        }
    }
    let mut owner = Vec::new();
    vector::assign(&mut owner, body.slots.len(), kNoId)?;
    for i in 0..lives.len() {
        let life = lives[i];
        if life.pinned || life.writes != 1 || life.calls != 1 {
            continue;
        }
        owner[life.slot as usize] = life.slot;
        for j in 0..i {
            let candidate = lives[j].slot;
            if owner[candidate as usize] != candidate
                || body.slots[candidate as usize].r#type != body.slots[life.slot as usize].r#type
            {
                continue;
            }
            let mut disjoint = true;
            let mut k = 0;
            while k < i && disjoint {
                if owner[lives[k].slot as usize] == candidate {
                    disjoint = lives[k].block == life.block
                        && (lives[k].last < life.first || life.last < lives[k].first);
                }
                k += 1;
            }
            if disjoint {
                owner[life.slot as usize] = candidate;
                break;
            }
        }
    }
    Ok(owner)
}
