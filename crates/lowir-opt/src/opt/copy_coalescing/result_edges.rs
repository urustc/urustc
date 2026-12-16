use super::super::lowir_local_kinds_h::BlockKind;
use super::*;

pub(crate) static SPLIT_RESULT_STORES: PassFunction = PassFunction { run: split_results };

// A common return can force both paths to hold a register per field
// until the stores. Specialize the stores when one path mostly clears
// the result. The native generator can then combine adjacent zeros.
fn sparse_return(
    body: &FunctionBody,
    block: BlockId,
    homes: &[BlockId],
    extent: u64,
) -> Option<([BlockId; 2], InstId)> {
    let b = &body.blocks[block as usize];
    let head = &body.instructions[b.first as usize];
    let pos = head.extra_first as usize;
    let preds = [body.operands[pos].index, body.operands[pos + 2].index];
    for p in preds {
        let term = body.blocks[p as usize].last;
        if !matches!(
            body.instructions[term as usize].op,
            Opcode::Jump | Opcode::Branch
        ) {
            return None;
        }
    }
    let mut i = b.first;
    while body.instructions[i as usize].op == Opcode::Phi {
        i = body.instructions[i as usize].next;
    }
    let start = i;
    let mut zeros = [0u64; 2];
    let mut bytes = 0;
    // Accept only consecutive integer stores to the result. Each
    // address is either the base or a single adjacent projection.
    while i != b.last {
        let mut ptr = Value::temp(0);
        let index = &body.instructions[i as usize];
        if index.op == Opcode::Index {
            if index.ops[0] != ptr
                || !index.ops[1].is(ValueKind::Integer)
                || body.literals[index.ops[1].index as usize]
                    .low
                    .checked_mul(storage_bytes(index.r#type))?
                    != bytes
            {
                return None;
            }
            ptr = Value::temp(index.result);
            i = index.next;
        } else if bytes != 0 {
            return None;
        }
        let store = &body.instructions[i as usize];
        if store.op != Opcode::Store
            || store.ops[1] != ptr
            || store.flags & IF_VOLATILE.0 != 0
            || !store.r#type.is_integer()
            || !store.ops[0].is(ValueKind::Temp)
        {
            return None;
        }
        let def = body.temps[store.ops[0].index as usize].def;
        let phi = body.instructions.get(def as usize)?;
        if phi.op != Opcode::Phi || homes[def as usize] != block {
            return None;
        }
        let width = storage_bytes(store.r#type);
        bytes += width;
        for side in 0..2 {
            let v = phi_incoming(body, phi, preds[side]);
            if v.is(ValueKind::None) {
                return None;
            }
            if v.is(ValueKind::Integer) {
                let lit = body.literals[v.index as usize];
                if lit.low == 0 && lit.high == 0 {
                    zeros[side] += width;
                }
            }
        }
        i = store.next;
    }
    // Require at least a vector's worth of zeros, and at least half
    // the written bytes, to pay for duplicating the return sequence.
    let clear = zeros[0].max(zeros[1]);
    (bytes <= extent && clear >= 16 && clear * 2 >= bytes).then_some((preds, start))
}

fn split_results(c: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let extent = exclusive_result_bytes(c.program(), c.symbol);
    if extent < 16 {
        return Ok(false);
    }
    let mut changed = false;
    let mut mapped = false;
    for j in 0..c.body.layout.len() {
        let block = c.body.layout[j];
        let b = &c.body.blocks[block as usize];
        let first = &c.body.instructions[b.first as usize];
        if first.op != Opcode::Phi
            || first.extra_count != 4
            || c.body.instructions[b.last as usize].op != Opcode::Return
        {
            continue;
        }
        // Only the original blocks are candidates. Appending a return
        // never changes which block defines any remaining phi.
        if !mapped {
            c.entry_block_of(Some(&SPLIT_RESULT_STORES), true)?;
            mapped = true;
        }
        let body = &mut *c.body;
        let Some(([left, right], mut i)) = sparse_return(body, block, &c.block_of, extent) else {
            continue;
        };
        let copy = append_block(body, BlockKind::Split)?;
        vector::push(&mut body.layout, copy)?;
        let term = body.blocks[right as usize].last;
        redirect_successors(body, term, block, copy);
        // Keep both exits on their original edges even when a
        // predecessor branches elsewhere. Preserve every stored byte.
        body.blocks[block as usize].first = i;
        let mut prev = kNoId;
        let mut address = Value::temp(0);
        while i != kNoId {
            let mut inst = body.instructions[i as usize];
            if inst.op == Opcode::Store {
                let def = body.temps[inst.ops[0].index as usize].def;
                let phi = body.instructions[def as usize];
                body.instructions[i as usize].ops[0] = phi_incoming(body, &phi, left);
                inst.ops[0] = phi_incoming(body, &phi, right);
                inst.ops[1] = address;
                address = Value::temp(0);
            }
            let id = append_instruction(body, inst)?;
            if inst.op == Opcode::Index {
                let t = append_temp(body, body.pointer_type(), id)?;
                body.instructions[id as usize].result = t;
                address = Value::temp(t);
            }
            insert_after(body, copy, prev, id);
            prev = id;
            i = inst.next;
        }
        changed = true;
    }
    if changed {
        c.invalidate_cfg();
    }
    Ok(changed)
}
