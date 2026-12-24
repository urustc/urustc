//! Forward large snapshots over a checked edge. The two original copies
//! involve a private slot. Their endpoints can overlap each other, so the
//! replacement must use an actual memmove, never copyobj or memcpy.
use super::*;
use crate::passes_h::{FunctionContext, PassFunction};

#[derive(Clone, Copy, Default)]
struct Snapshot {
    first: Option<(BlockId, InstId)>,
    last: Option<(BlockId, InstId)>,
    uses: u8,
}

fn hosted_move(c: &FunctionContext) -> Option<SymbolId> {
    let p = c.program();
    if p.target != crate::target_model_h::Target::Linux
        || c.body.pointer_bytes != 8
        || p.symbols[c.symbol as usize].metadata.facts.no_builtin
        || !p.debug.is_null()
        || !c.body.code_labels.is_empty()
    {
        return None;
    }
    let name = p.names().find_bytes(b"memmove");
    if name == 0 {
        return None;
    }
    let id = p.find_symbol(name);
    if id == kNoId
        || p.symbols[id as usize].kind != SymbolKind::FunctionDeclaration
        // A weak declaration can be unresolved. Do not invent a call to
        // it, or assume that a private symbol names the hosted routine.
        || !matches!(
            p.symbols[id as usize].metadata.facts.binding,
            ir_model::SBM_DEFAULT | ir_model::SBM_STRONG
        )
        || p.symbols[id as usize].metadata.facts.visibility != ir_model::SV_DEFAULT
        || !p.memmove_function(id)
    {
        return None;
    }
    let ptr = c.body.pointer_type();
    let mut call = make_instruction(Opcode::Call, ptr);
    call.ops[0] = Value::symbol(id);
    let sig = p.call_signature(&call)?;
    if sig.result != ptr
        || sig.parameter_count != 3
        || sig.boundary.arity != ir_model::CAM_FIXED
        || sig.boundary.unwind != ir_model::CUM_NO
        || sig.boundary.effects != ir_model::CFXM_DEFAULT
        || sig.boundary.returns != ir_model::CRM_DEFAULT
        || sig.boundary.noalias_result
        || sig.boundary.this_return
    {
        return None;
    }
    for (param, ty) in p
        .parameter_list(sig)
        .iter()
        .zip([ptr, ptr, Type::scalar(TypeKind::I64)])
    {
        if param.r#type != ty
            || param.metadata.alias != ir_model::PALM_DEFAULT
            || param.metadata.pass != ir_model::PPM_DIRECT
            || param.metadata.object_bytes != 0
        {
            return None;
        }
    }
    Some(id)
}

/// The slot that `value` names, itself or by its address.
fn slot_of(body: &FunctionBody, value: Value) -> Option<u32> {
    if value.is(ValueKind::Slot) {
        return Some(value.index);
    }
    let def = value
        .is(ValueKind::Temp)
        .then(|| body.temps[value.index as usize].def)
        .filter(|&def| def != kNoId)?;
    let inst = &body.instructions[def as usize];
    (inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot)).then_some(inst.ops[0].index)
}

fn census(body: &FunctionBody) -> Result<Vec<Snapshot>, BadAlloc> {
    let mut slots = Vec::new();
    vector::assign(&mut slots, body.slots.len(), Snapshot::default())?;
    for &block in &body.layout {
        let mut at = body.blocks[block as usize].first;
        while at != kNoId {
            let inst = &body.instructions[at as usize];
            // The uses of an address count, not the address itself.
            if inst.op != Opcode::Addr {
                for_each_operand_const(body, inst, |&v| {
                    if let Some(slot) = slot_of(body, v) {
                        let entry = &mut slots[slot as usize];
                        entry.uses = entry.uses.saturating_add(1);
                    }
                    Ok::<_, BadAlloc>(())
                })?;
            }
            if long_copy(body, inst, 512, 3072) {
                match (slot_of(body, inst.ops[0]), slot_of(body, inst.ops[1])) {
                    (None, Some(to)) => slots[to as usize].first = Some((block, at)),
                    (Some(from), None) => slots[from as usize].last = Some((block, at)),
                    _ => {}
                }
            }
            at = inst.next;
        }
    }
    Ok(slots)
}

fn clean_path(body: &FunctionBody, mut at: InstId, end: InstId) -> bool {
    while at != end {
        if at == kNoId {
            return false;
        }
        let inst = &body.instructions[at as usize];
        if inst.flags & IF_VOLATILE.0 != 0
            || !matches!(
                inst.op,
                Opcode::Load
                    | Opcode::Convert
                    | Opcode::Compare
                    | Opcode::Binary
                    | Opcode::Index
                    | Opcode::Addr
                    | Opcode::EhCleanup
                    | Opcode::EhEnd
                    | Opcode::Branch
                    | Opcode::Jump
            )
        {
            return false;
        }
        at = inst.next;
    }
    true
}

pub fn has_snapshot_slot(body: &FunctionBody) -> bool {
    body.slots
        .iter()
        .any(|slot| slot.r#type.is_object() && (512..3072).contains(&storage_bytes(slot.r#type)))
}

fn run(c: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let Some(callee) = hosted_move(c) else {
        return Ok(false);
    };
    let mut changed = false;
    for (slot, entry) in census(&c.body)?.into_iter().enumerate() {
        let (Some((a, save)), Some((b, emit))) = (entry.first, entry.last) else {
            continue;
        };
        if entry.uses != 2 || a == b || b == c.body.layout[0] {
            continue;
        }
        let first = c.body.instructions[save as usize];
        let last = c.body.instructions[emit as usize];
        if first.immediate != last.immediate
            || first.immediate as u64 != storage_bytes(c.body.slots[slot].r#type)
        {
            continue;
        }
        c.ensure_cfg()?;
        let pred = &c.cfg.pred;
        let lo = pred.offsets()[b as usize] as usize;
        let hi = pred.offsets()[b as usize + 1] as usize;
        if hi != lo + 1
            || pred.targets()[lo] != a
            || !c.cfg.reachable(a)
            || c.cfg.flags[b as usize] & (BF_HANDLER | BF_ADDRESS) != 0
            || !c.cfg.dominates(a, b)
            || !clean_path(&c.body, first.next, kNoId)
            || !clean_path(&c.body, c.body.blocks[b as usize].first, emit)
        {
            continue;
        }
        let body = &mut *c.body;
        let ptr = body.pointer_type();
        let bytes = integer_value(body, integer_literal(first.immediate))?;
        let args = [last.ops[1], first.ops[0], bytes];
        let mut call = make_instruction(Opcode::Call, ptr);
        call.ops[0] = Value::symbol(callee);
        call.extra_first = append_operands(body, &args, 3)?;
        call.extra_count = 3;
        call.result = append_temp(body, ptr, emit)?;
        call.next = last.next;
        call.location = last.location;
        body.instructions[emit as usize] = call;
        let prev = previous_in_block(body, a, save);
        unlink_after(body, a, prev, save);
        changed = true;
    }
    Ok(changed)
}

pub static JOIN_CHECKED_MOVES: PassFunction = PassFunction { run };
