//! Translation of dev/src/opt/fixed_allocations.cpp.
use super::function_ir_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::SlotKind;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use crate::compat::{BadAlloc, vector};

pub fn materialize_fixed_allocations(
    program: &Program,
    body: &mut FunctionBody,
) -> Result<bool, BadAlloc> {
    let mut candidate = false;
    for &block in &body.layout {
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            candidate =
                candidate || (inst.op == Opcode::StackAlloc && inst.ops[0].is(ValueKind::Integer));
            i = inst.next;
        }
    }
    if !candidate || !body.code_labels.is_empty() {
        return Ok(false);
    }
    let mut cfg = Cfg::default();
    build_cfg_light(program, body, &mut cfg)?;
    let mut degree = Vec::new();
    vector::resize(&mut degree, body.blocks.len(), 0u32)?;
    for &block in &cfg.rpo {
        for k in cfg.succ.offsets()[block as usize]..cfg.succ.offsets()[block as usize + 1] {
            degree[cfg.succ.targets()[k as usize] as usize] =
                degree[cfg.succ.targets()[k as usize] as usize].wrapping_add(1);
        }
        for k in cfg.handler.offsets()[block as usize]..cfg.handler.offsets()[block as usize + 1] {
            degree[cfg.handler.targets()[k as usize] as usize] =
                degree[cfg.handler.targets()[k as usize] as usize].wrapping_add(1);
        }
    }
    let mut work = Vec::new();
    for &block in &cfg.rpo {
        if degree[block as usize] == 0 {
            vector::push(&mut work, block)?;
        }
    }
    let mut changed = false;
    let mut next = 0;
    while next < work.len() {
        let block = work[next];
        let mut i = body.blocks[block as usize].first;
        while i != kNoId {
            let inst = body.instructions[i as usize];
            if inst.op == Opcode::StackAlloc && inst.ops[0].is(ValueKind::Integer) {
                let size = body.literals[inst.ops[0].index as usize];
                if size.high == 0 && size.low != 0 && size.low <= 65536 {
                    let slot = body.slots.len() as SlotId;
                    vector::push(
                        &mut body.slots,
                        Slot {
                            name: 0,
                            kind: SlotKind::Refarg,
                            index: 0,
                            reserved: 0,
                            r#type: Type::object(size.low, 4),
                        },
                    )?;
                    let result = inst.result;
                    let successor = inst.next;
                    let location = inst.location;
                    let mut replacement = make_instruction(Opcode::Addr, body.pointer_type());
                    replacement.result = result;
                    replacement.next = successor;
                    replacement.location = location;
                    replacement.ops[0] = Value::slot(slot);
                    body.instructions[i as usize] = replacement;
                    changed = true;
                }
            }
            i = body.instructions[i as usize].next;
        }
        let mut remove = |successor: BlockId| -> Result<(), BadAlloc> {
            degree[successor as usize] = degree[successor as usize].wrapping_sub(1);
            if degree[successor as usize] == 0 {
                vector::push(&mut work, successor)?;
            }
            Ok(())
        };
        for k in cfg.succ.offsets()[block as usize]..cfg.succ.offsets()[block as usize + 1] {
            remove(cfg.succ.targets()[k as usize])?;
        }
        for k in cfg.handler.offsets()[block as usize]..cfg.handler.offsets()[block as usize + 1] {
            remove(cfg.handler.targets()[k as usize])?;
        }
        next += 1;
    }
    Ok(changed)
}
pub fn scope_dynamic_allocations(body: &mut FunctionBody) -> Result<(), BadAlloc> {
    let mut dynamic = false;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            dynamic = dynamic || body.instructions[i as usize].op == Opcode::StackAlloc;
            i = body.instructions[i as usize].next;
        }
    }
    if !dynamic {
        return Ok(());
    }
    let save = make_instruction(Opcode::StackSave, body.pointer_type());
    let saved = append_instruction(body, save)?;
    let mark = append_temp(body, save.r#type, saved)?;
    body.instructions[saved as usize].result = mark;
    let entry = body.layout[0];
    let mut before = kNoId;
    let mut i = body.blocks[entry as usize].first;
    while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
        before = i;
        i = body.instructions[i as usize].next;
    }
    insert_after(body, entry, before, saved);
    for at in 0..body.layout.len() {
        let b = body.layout[at];
        let mut prev = kNoId;
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            if body.instructions[i as usize].op == Opcode::Return {
                let mut restore =
                    make_instruction(Opcode::StackRestore, Type::scalar(TypeKind::Void));
                restore.ops[0] = Value::temp(mark);
                restore.location = body.instructions[i as usize].location;
                let id = append_instruction(body, restore)?;
                insert_after(body, b, prev, id);
            }
            prev = i;
            i = body.instructions[i as usize].next;
        }
    }
    Ok(())
}
