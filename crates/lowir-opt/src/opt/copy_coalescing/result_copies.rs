use super::*;

pub(crate) static FORWARD_RESULTS: PassFunction = PassFunction {
    run: forward_results,
};

// Only recognize a direct field projection. We account for every use of
// the base, so an unrecognized derivation must also fail the writer check.
fn field(body: &FunctionBody, value: Value, base: Value) -> Option<u64> {
    if value == base {
        return Some(0);
    }
    if !value.is(ValueKind::Temp) {
        return None;
    }
    let def = body
        .instructions
        .get(body.temps.get(value.index as usize)?.def as usize)?;
    if def.op != Opcode::Index || def.ops[0] != base || !def.ops[1].is(ValueKind::Integer) {
        return None;
    }
    body.literals[def.ops[1].index as usize]
        .low
        .checked_mul(storage_bytes(def.r#type))
}

fn word(ty: Type) -> bool {
    ty.is_integer() && ty.kind() != TypeKind::I1
}

// Prove this once per private writer when deriving its memory effects.
// A bounded write alone permits reading old bytes, comparing the address
// and returning a partial result. Require a complete sequence of stores
// on each exit, with no reads, calls or other visible effects.
pub(crate) fn initializes_result(body: &FunctionBody, bytes: u64) -> bool {
    let base = Value::temp(0);
    // A destination inside a larger record must also be disjoint from
    // other inputs on the new call boundary.
    if body.temps[1..body.parameter_count as usize]
        .iter()
        .any(|param| !word(param.r#type))
    {
        return false;
    }
    for &block in &body.layout {
        let mut offset = 0;
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            id = inst.next;
            match inst.op {
                Opcode::Store if word(inst.r#type) && inst.flags & IF_VOLATILE.0 == 0 => {
                    if field(body, inst.ops[1], base) != Some(offset) {
                        return false;
                    }
                    offset += storage_bytes(inst.r#type);
                    continue;
                }
                Opcode::Index if inst.ops[0] == base => {
                    if field(body, Value::temp(inst.result), base).is_none() {
                        return false;
                    }
                    continue;
                }
                Opcode::Return if offset == bytes => continue,
                Opcode::Jump | Opcode::Branch | Opcode::Switch if offset == 0 => {}
                _ if is_pure(inst) && inst.op != Opcode::FrameAddress => {}
                _ => return false,
            }
            if for_each_operand_const(body, inst, |v| {
                if v.is(ValueKind::Temp)
                    && body.temps[v.index as usize].r#type.is_pointer()
                    && field(body, *v, base).is_some()
                {
                    return Err(());
                }
                Ok(())
            })
            .is_err()
            {
                return false;
            }
        }
    }
    true
}

fn references(body: &FunctionBody, uses: &mut Vec<u32>) -> Result<bool, BadAlloc> {
    vector::assign(uses, body.temps.len() + body.slots.len(), 0)?;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.op == Opcode::FrameAddress || inst.op == Opcode::Asm {
                return Ok(false);
            }
            let Ok(()) = for_each_operand_const(body, inst, |v| {
                if v.is(ValueKind::Temp) {
                    uses[v.index as usize] += 1;
                } else if v.is(ValueKind::Slot) {
                    uses[body.temps.len() + v.index as usize] += 1;
                }
                Ok::<(), Infallible>(())
            });
            i = inst.next;
        }
    }
    Ok(true)
}

struct Transfer {
    destination: Value,
    end: InstId,
    header: InstId,
}

// The private address is defined immediately before the call. A load
// from it must therefore follow the call. Count each such load once,
// even if a trailing word was loaded before a leading bulk copy.
fn transfer(
    body: &FunctionBody,
    uses: &[u32],
    call: &Instruction,
    addr: Value,
    bytes: u64,
    extent: u64,
) -> Option<Transfer> {
    let mut destination = Value::none();
    let mut start = Rooted::default();
    let mut header = kNoId;
    let mut stored = 0;
    let mut refs = 1;
    let mut loads = 0u32;
    let mut i = call.next;
    while stored < bytes {
        let inst = body.instructions.get(i as usize)?;
        let id = i;
        i = inst.next;
        if inst.flags & IF_VOLATILE.0 != 0 {
            return None;
        }
        let (source, width) = match inst.op {
            Opcode::Addr | Opcode::Index => continue,
            Opcode::Load => {
                loads += 1;
                continue;
            }
            Opcode::CopyObject => (inst.ops[0], inst.immediate as u64),
            Opcode::Store if word(inst.r#type) => {
                let value = inst.ops[0];
                if value.is(ValueKind::Integer)
                    && stored == 0
                    && header == kNoId
                    && inst.ops[1] == Value::temp(0)
                {
                    header = id;
                    continue;
                }
                if !value.is(ValueKind::Temp) || uses[value.index as usize] != 1 {
                    return None;
                }
                let load = body
                    .instructions
                    .get(body.temps.get(value.index as usize)?.def as usize)?;
                if load.op != Opcode::Load
                    || load.r#type != inst.r#type
                    || load.flags & IF_VOLATILE.0 != 0
                {
                    return None;
                }
                loads = loads.checked_sub(1)?;
                (load.ops[0], storage_bytes(load.r#type))
            }
            _ => return None,
        };
        if width == 0
            || width > bytes - stored
            || field(body, source, addr) != Some(stored)
            || (source != addr && uses[source.index as usize] != 1)
        {
            return None;
        }
        refs += 1;
        let dest = rooted(body, inst.ops[1])?;
        if stored == 0 {
            destination = inst.ops[1];
            if !destination.is(ValueKind::Temp) || dest.offset < 0 {
                return None;
            }
            let capacity = if dest.root == Value::temp(0) {
                if header != kNoId
                    && (dest.offset as u64)
                        < storage_bytes(body.instructions[header as usize].r#type)
                {
                    return None;
                }
                extent
            } else if dest.root.is(ValueKind::Slot) && header == kNoId {
                storage_bytes(body.slots[dest.root.index as usize].r#type)
            } else {
                return None;
            };
            if (dest.offset as u64).checked_add(bytes)? > capacity {
                return None;
            }
            start = dest;
        }
        if dest.root != start.root || dest.offset.checked_sub(start.offset)? != stored as i64 {
            return None;
        }
        stored += width;
    }
    (loads == 0 && refs == uses[addr.index as usize]).then_some(Transfer {
        destination,
        end: i,
        header,
    })
}

fn forward_results(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut uses = Vec::new();
    let mut changed = false;
    let extent = exclusive_result_bytes(context.program(), context.symbol);
    for bi in 0..context.body.layout.len() {
        let block = context.body.layout[bi];
        let mut prev = kNoId;
        let mut i = context.body.blocks[block as usize].first;
        while i != kNoId {
            let body = &*context.body;
            let call = &body.instructions[i as usize];
            let address = prev;
            prev = i;
            i = call.next;
            if call.op != Opcode::Call || address == kNoId {
                continue;
            }
            let a = &body.instructions[address as usize];
            if a.op != Opcode::Addr || !a.ops[0].is(ValueKind::Slot) {
                continue;
            }
            let Some(writes) = bounded_call_writes(context.program(), call) else {
                continue;
            };
            let addr = Value::temp(a.result);
            let arg = call.extra_first as usize;
            let slot = a.ops[0].index as usize;
            if !writes.initializes_result
                || body.operands[arg] != addr
                || storage_bytes(body.slots[slot].r#type) != writes.bytes
            {
                continue;
            }
            if uses.is_empty() && !references(body, &mut uses)? {
                return Ok(false);
            }
            if uses[body.temps.len() + slot] != 1 {
                continue;
            }
            let Some(t) = transfer(body, &uses, call, addr, writes.bytes, extent) else {
                continue;
            };
            // Leave only address calculations in front of the call. This
            // also handles a destination field first named after the call.
            let body = &mut *context.body;
            let writer = prev;
            unlink_after(body, block, address, writer);
            prev = address;
            while i != t.end {
                let inst = &body.instructions[i as usize];
                let next = inst.next;
                if matches!(inst.op, Opcode::Index | Opcode::Addr) {
                    prev = i;
                } else {
                    if i != t.header && inst.op != Opcode::Load {
                        stores_removed(context.stats);
                    }
                    unlink_after(body, block, prev, i);
                }
                i = next;
            }
            body.operands[arg] = t.destination;
            uses[t.destination.index as usize] += 1;
            insert_after(body, block, prev, writer);
            prev = writer;
            if t.header != kNoId {
                insert_after(body, block, prev, t.header);
                prev = t.header;
            }
            changed = true;
        }
    }
    Ok(changed)
}
