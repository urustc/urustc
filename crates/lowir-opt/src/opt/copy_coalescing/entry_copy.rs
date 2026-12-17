use super::*;

pub(crate) static FORWARD_ENTRY_COPY: PassFunction = PassFunction { run: forward_entry };

// Consider one full snapshot in the entry block. The incoming pointer
// already dominates every possible use. A partial copy would not give
// us this equivalence for every byte of the slot.
fn candidate(body: &FunctionBody) -> Option<(InstId, Value)> {
    let entry = &body.blocks[body.layout[0] as usize];
    let mut i = entry.first;
    while i != entry.last {
        let copy = &body.instructions[i as usize];
        if copy.op == Opcode::CopyObject
            && copy.flags & IF_VOLATILE.0 == 0
            && copy.immediate > 16
            && copy.ops[0].is(ValueKind::Temp)
            && copy.ops[0].index < body.parameter_count
            && body.temps[copy.ops[0].index as usize].r#type.is_pointer()
        {
            let mut dst = copy.ops[1];
            if dst.is(ValueKind::Temp) {
                let def = body.temps[dst.index as usize].def;
                if def != kNoId && body.instructions[def as usize].op == Opcode::Addr {
                    dst = body.instructions[def as usize].ops[0];
                }
            }
            if dst.is(ValueKind::Slot) {
                let ty = body.slots[dst.index as usize].r#type;
                if ty.is_object() && storage_bytes(ty) == copy.immediate as u64 {
                    return Some((i, dst));
                }
            }
        }
        i = copy.next;
    }
    None
}

const BASE: u8 = 1;
const PROJECTED: u8 = 2;

fn derived(v: Value, slot: Value, pointers: &[u8]) -> u8 {
    if v == slot {
        BASE
    } else if v.is(ValueKind::Temp) {
        pointers[v.index as usize]
    } else {
        0
    }
}

fn forward_entry(c: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let Some((id, slot)) = candidate(&c.body) else {
        return Ok(false);
    };
    c.ensure_cfg()?;
    let body = &mut *c.body;
    let cfg = &c.cfg;
    let entry = body.layout[0];
    if cfg.rpo.len() != body.layout.len()
        || cfg.pred_count(entry) != 0
        || !cfg.handler.targets().is_empty()
        || !body.code_labels.is_empty()
    {
        return Ok(false);
    }
    // Mark just the addresses we understand. Do this before checking
    // uses so that an escape through a loop phi cannot be missed.
    let mut pointers = Vec::new();
    vector::assign(&mut pointers, body.temps.len(), 0u8)?;
    for &b in &cfg.rpo {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if matches!(inst.op, Opcode::Addr | Opcode::Index)
                && derived(inst.ops[0], slot, &pointers) != 0
            {
                pointers[inst.result as usize] = if inst.op == Opcode::Addr {
                    BASE
                } else {
                    PROJECTED
                };
            }
            i = inst.next;
        }
    }
    // A private copy may be replaced by its source only until the
    // first possible clobber. First check instruction order within
    // each block. Reject even comparisons of a derived address.
    let mut reads = Vec::new();
    let mut dirty = Vec::new();
    let mut work = Vec::new();
    vector::assign(&mut reads, body.blocks.len(), false)?;
    vector::assign(&mut dirty, body.blocks.len(), false)?;
    for &b in &cfg.rpo {
        let mut initialized = b != entry;
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if i == id {
                initialized = true;
            } else {
                let mut escape = false;
                for_each_operand_const(body, inst, |v| {
                    if derived(*v, slot, &pointers) != 0 {
                        if *v != inst.ops[0]
                            || !matches!(inst.op, Opcode::Index | Opcode::Addr | Opcode::Load)
                        {
                            escape = true;
                        }
                        if inst.op == Opcode::Load {
                            if !initialized || inst.flags & IF_VOLATILE.0 != 0 || dirty[b as usize]
                            {
                                escape = true;
                            }
                            reads[b as usize] = true;
                        }
                    }
                    Ok::<_, BadAlloc>(())
                })?;
                if escape || inst.op == Opcode::FrameAddress {
                    return Ok(false);
                }
                if initialized
                    && !dirty[b as usize]
                    && !is_pure(inst)
                    && !matches!(
                        inst.op,
                        Opcode::Jump | Opcode::Branch | Opcode::Switch | Opcode::Return
                    )
                    && !(inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0)
                {
                    dirty[b as usize] = true;
                    vector::push(&mut work, b)?;
                }
            }
            i = inst.next;
        }
    }
    // Propagate from all clobbers, including calls, along successors.
    // A backedge to a read is unsafe even if the write follows that
    // read in the same block.
    while let Some(b) = work.pop() {
        let j = b as usize;
        for k in cfg.succ.offsets()[j]..cfg.succ.offsets()[j + 1] {
            let t = cfg.succ.targets()[k as usize] as usize;
            if reads[t] {
                return Ok(false);
            }
            if !dirty[t] {
                dirty[t] = true;
                vector::push(&mut work, t as u32)?;
            }
        }
    }
    // Change only the base of each projection. Its offset and every
    // dynamic index stay in place. Type-based facts about private
    // storage need not hold for the parameter.
    let source = body.instructions[id as usize].ops[0];
    let prev = previous_in_block(body, entry, id);
    unlink_after(body, entry, prev, id);
    for &b in &cfg.rpo {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &mut body.instructions[i as usize];
            if matches!(inst.op, Opcode::Load | Opcode::Index) {
                let kind = derived(inst.ops[0], slot, &pointers);
                if kind == BASE {
                    inst.ops[0] = source;
                }
                if kind != 0 && inst.op == Opcode::Load {
                    inst.flags &= !IF_TYPED.0;
                }
            }
            i = inst.next;
        }
    }
    Ok(true)
}
