//! Translation of dev/src/opt/guarded_records.cpp.
use super::function_ir_h::*;
use super::loops_cpp::locate;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

#[repr(C)]
#[derive(Clone, Copy)]
struct GuardedStore {
    id: InstId,
    offset: u32,
    mask: u64,
}

fn collect_guarded_stores(
    body: &FunctionBody,
    entry: BlockId,
    home: Value,
    bytes: u32,
    stores: &mut Vec<GuardedStore>,
) -> Result<bool, BadAlloc> {
    let mut id = body.blocks[entry as usize].first;
    while id != body.blocks[entry as usize].last {
        let inst = &body.instructions[id as usize];
        if inst.op == Opcode::Store {
            if stores.len() == 16 {
                return Ok(false);
            }
            let at = locate(body, inst.ops[1]);
            let width = storage_bytes(inst.r#type);
            if inst.flags & IF_VOLATILE.0 != 0
                || !at.known
                || at.root != home
                || at.offset < 0
                || width == 0
                || width > 8
                || at.offset as u64 + width > u64::from(bytes)
                || locate(body, inst.ops[0]).root == home
            {
                return Ok(false);
            }
            let offset = at.offset as u32;
            crate::compat::cpp_try!(vector::push(
                stores,
                GuardedStore {
                    id,
                    offset,
                    mask: ((1u64 << width) - 1) << offset,
                }
            ));
        } else {
            if !is_pure(inst) || inst.op == Opcode::FrameAddress || inst.op == Opcode::Phi {
                return Ok(false);
            }
            let mut names_home = false;
            crate::compat::cpp_try!(for_each_operand_const(body, inst, |value| {
                names_home = names_home || locate(body, *value).root == home;
                Ok::<_, BadAlloc>(())
            }));
            if names_home
                && (inst.result == kNoId || locate(body, Value::temp(inst.result)).root != home)
            {
                return Ok(false);
            }
        }
        id = inst.next;
    }
    let mut written = 0;
    for store in stores.iter_mut().rev() {
        let overlap = written & store.mask;
        if overlap != 0 && overlap != store.mask {
            return Ok(false);
        }
        written |= store.mask;
        if overlap != 0 {
            store.mask = 0;
        }
    }
    Ok(written == (1u64 << bytes) - 1)
}

fn distribute_guarded_stores(
    body: &mut FunctionBody,
    entry: BlockId,
    fast: BlockId,
    slow: BlockId,
    join: BlockId,
    copy_id: InstId,
    fields: &[GuardedStore],
) -> Result<(), BadAlloc> {
    let copy = body.instructions[copy_id as usize];
    let mut fast_tail = kNoId;
    let mut slow_tail = kNoId;
    for field in fields {
        let mut store = body.instructions[field.id as usize];
        unlink_after(
            body,
            entry,
            previous_in_block(body, entry, field.id),
            field.id,
        );
        if field.mask == 0 {
            continue;
        }
        let moved = append_instruction(body, store);
        let moved = crate::compat::cpp_try!(moved);
        insert_after(body, slow, slow_tail, moved);
        slow_tail = moved;
        let mut dest = copy.ops[1];
        if field.offset != 0 {
            let mut address = make_instruction(Opcode::Index, Type::scalar(TypeKind::U8));
            address.ops[0] = dest;
            address.ops[1] = crate::compat::cpp_try!(integer_value(
                body,
                integer_literal(i64::from(field.offset))
            ));
            address.location = copy.location;
            let id = append_instruction(body, address);
            let id = crate::compat::cpp_try!(id);
            let result = crate::compat::cpp_try!(append_temp(body, body.pointer_type(), id));
            body.instructions[id as usize].result = result;
            insert_after(body, fast, fast_tail, id);
            fast_tail = id;
            dest = Value::temp(result);
        }
        store.ops[1] = dest;
        store.flags &= !IF_TYPED.0;
        let id = append_instruction(body, store);
        let id = crate::compat::cpp_try!(id);
        insert_after(body, fast, fast_tail, id);
        fast_tail = id;
    }
    unlink_after(body, fast, fast_tail, copy_id);
    unlink_after(body, fast, fast_tail, copy.next);
    let mut remap: Vec<(TempId, TempId)> = Vec::new();
    let mut id = body.blocks[join as usize].first;
    while id != kNoId {
        let mut copied = body.instructions[id as usize];
        let remapped = for_each_operand_mut(&mut body.operands, &mut copied, |value| {
            if value.is(ValueKind::Temp) {
                for &(old, new) in &remap {
                    if value.index == old {
                        value.index = new;
                        break;
                    }
                }
            }
            Ok::<_, BadAlloc>(())
        });
        crate::compat::cpp_try!(remapped);
        let new_id = append_instruction(body, copied);
        let new_id = crate::compat::cpp_try!(new_id);
        if copied.result != kNoId {
            let result = crate::compat::cpp_try!(append_temp(
                body,
                body.temps[copied.result as usize].r#type,
                new_id,
            ));
            crate::compat::cpp_try!(vector::push(&mut remap, (copied.result, result)));
            body.instructions[new_id as usize].result = result;
        }
        insert_after(body, fast, fast_tail, new_id);
        fast_tail = new_id;
        id = body.instructions[id as usize].next;
    }
    Ok(())
}

pub static SPLIT_GUARDED_RECORD: PassFunction = PassFunction {
    run: split_guarded_record,
};

pub fn split_guarded_record(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    {
        let body = &*context.body;
        if body.layout.len() != 4 || body.slots.is_empty() || !body.locations.is_empty() {
            return Ok(false);
        }
        let entry = body.layout[0];
        let branch = &body.instructions[body.blocks[entry as usize].last as usize];
        if branch.op != Opcode::Branch || branch.sub == BranchPrediction::None.0 {
            return Ok(false);
        }
        let likely = branch.sub == BranchPrediction::Likely.0;
        let fast = branch.ops[if likely { 1 } else { 2 }].index;
        let slow = branch.ops[if likely { 2 } else { 1 }].index;
        let copy_id = body.blocks[fast as usize].first;
        let copy = body.instructions[copy_id as usize];
        let call = &body.instructions[body.blocks[slow as usize].first as usize];
        if fast == entry
            || slow == entry
            || fast == slow
            || copy.op != Opcode::CopyObject
            || copy.flags & IF_VOLATILE.0 != 0
            || copy.immediate < 8
            || copy.immediate > 32
            || call.op != Opcode::Call
            || copy.next == kNoId
            || call.next == kNoId
            || copy.next != body.blocks[fast as usize].last
            || call.next != body.blocks[slow as usize].last
            || !copy.ops[1].is(ValueKind::Temp)
            || copy.ops[1].index >= body.parameter_count
        {
            return Ok(false);
        }
        let fast_end = &body.instructions[copy.next as usize];
        let slow_end = &body.instructions[call.next as usize];
        let join = fast_end.ops[0].index;
        if fast_end.op != Opcode::Jump
            || slow_end.op != Opcode::Jump
            || slow_end.ops[0] != fast_end.ops[0]
            || join == entry
            || join == fast
            || join == slow
            || body.instructions[body.blocks[join as usize].last as usize].op != Opcode::Return
        {
            return Ok(false);
        }
        let source = locate(body, copy.ops[0]);
        if !source.known
            || !source.root.is(ValueKind::Slot)
            || source.offset != 0
            || body.slots[source.root.index as usize].r#type.bytes() != copy.immediate as u64
            || !context.no_eh()
        {
            return Ok(false);
        }
        let mut passed = false;
        crate::compat::cpp_try!(for_each_operand_const(body, call, |value| {
            passed = passed || locate(body, *value).root == source.root;
            Ok::<_, BadAlloc>(())
        }));
        if !passed {
            return Ok(false);
        }
        let mut suffix_length = 0;
        let mut id = body.blocks[join as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            suffix_length += 1;
            if suffix_length > 8
                || inst.extra_count != 0
                || inst.flags & IF_VOLATILE.0 != 0
                || !matches!(
                    inst.op,
                    Opcode::Index | Opcode::Load | Opcode::Binary | Opcode::Return
                )
            {
                return Ok(false);
            }
            let mut names_home = false;
            crate::compat::cpp_try!(for_each_operand_const(body, inst, |value| {
                names_home = names_home || locate(body, *value).root == source.root;
                Ok::<_, BadAlloc>(())
            }));
            if names_home {
                return Ok(false);
            }
            id = inst.next;
        }
        // This four-block diamond has one addressed path and a short return.
        // Move initialization to that call and write the same final bytes
        // straight into the destination when no address of the home is needed.
        let mut stores = Vec::new();
        if !crate::compat::cpp_try!(collect_guarded_stores(
            body,
            entry,
            source.root,
            copy.immediate as u32,
            &mut stores,
        )) {
            return Ok(false);
        }
        crate::compat::cpp_try!(distribute_guarded_stores(
            &mut context.body,
            entry,
            fast,
            slow,
            join,
            copy_id,
            &stores,
        ));
        context.invalidate_cfg();
        context.invalidate_block_of();
        Ok(true)
    }
}
