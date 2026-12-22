//! An integer can be borrowed for the first time after its last scalar use.
//! Keep the original, observable slot and materialize it at that address.
//! The private prefix can then be promoted by the ordinary SSA pass.
use super::*;

#[derive(Clone, Copy, Default)]
struct Uses {
    address: Option<(BlockId, InstId)>,
    init: Option<BlockId>,
    loaded: bool,
    updated: bool,
    blocked: bool,
}

fn eligible(s: &Slot) -> bool {
    s.kind == SlotKind::Plain
        && matches!(
            s.r#type.kind(),
            TypeKind::I32 | TypeKind::U32 | TypeKind::I64
        )
}

fn collect(body: &FunctionBody) -> Result<Vec<Uses>, BadAlloc> {
    let mut uses = Vec::new();
    vector::assign(&mut uses, body.slots.len(), Uses::default())?;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            for_each_operand_const(body, inst, |&v| {
                if !v.is(ValueKind::Slot) {
                    return Ok::<_, BadAlloc>(());
                }
                let u = &mut uses[v.index as usize];
                let ty = body.slots[v.index as usize].r#type;
                if inst.op == Opcode::Addr && inst.ops[0] == v && u.address.is_none() {
                    u.address = Some((b, i));
                } else if inst.r#type != ty || inst.flags & IF_VOLATILE.0 != 0 {
                    u.blocked = true;
                } else if inst.op == Opcode::Load && inst.ops[0] == v {
                    u.loaded = true;
                } else if inst.op == Opcode::Store
                    && inst.ops[1] == v
                    && !inst.ops[0].is(ValueKind::Slot)
                {
                    u.updated |= u.init.is_some();
                    u.init.get_or_insert(b);
                } else {
                    u.blocked = true;
                }
                Ok(())
            })?;
            i = inst.next;
        }
    }
    Ok(uses)
}

// A block-level dominator can still start a cleanup before its first store.
// Check that neither entry nor a handler reaches the address without crossing
// the initialization block on a normal edge.
fn initialized(
    body: &FunctionBody,
    cfg: &Cfg,
    init: BlockId,
    block: BlockId,
) -> Result<bool, BadAlloc> {
    if cfg.handler.is_empty() {
        return Ok(true);
    }
    let mut seen = Vec::new();
    vector::assign(&mut seen, body.blocks.len(), false)?;
    let mut work = Vec::new();
    vector::push(&mut work, block)?;
    while let Some(b) = work.pop() {
        if b == init {
            continue;
        }
        if b == body.layout[0] || cfg.flags[b as usize] & BF_HANDLER != 0 {
            return Ok(false);
        }
        let k = b as usize;
        for &from in
            &cfg.pred.targets()[cfg.pred.offsets()[k] as usize..cfg.pred.offsets()[k + 1] as usize]
        {
            if !seen[from as usize] {
                seen[from as usize] = true;
                vector::push(&mut work, from)?;
            }
        }
    }
    Ok(true)
}

// Include the regions already active at the address block's entry and any
// opened in the reachable suffix. An unrelated cleanup that reaches an
// earlier initialization need not keep the whole prefix in memory.
fn last_use(
    c: &FunctionContext,
    slot: Value,
    block: BlockId,
    addr: InstId,
) -> Result<bool, BadAlloc> {
    let body = &*c.body;
    let cfg = &c.cfg;
    let mut seen = Vec::new();
    vector::assign(&mut seen, body.blocks.len(), false)?;
    let mut work = Vec::new();
    if !cfg.handler.is_empty() {
        let Some(stacks) = super::super::eh_regions_cpp::collect_eh_stacks(c.program(), body, cfg)?
        else {
            return Ok(false);
        };
        let mut k = stacks.entry[block as usize];
        if k == kNoId {
            return Ok(false);
        }
        while k != 0 {
            let frame = stacks.nodes[k as usize];
            vector::push(&mut work, frame.handler)?;
            seen[frame.handler as usize] = true;
            k = frame.parent;
        }
    }
    vector::push(&mut work, block)?;
    let mut first = true;
    while let Some(b) = work.pop() {
        let mut i = if first {
            first = false;
            body.instructions[addr as usize].next
        } else {
            if b == block {
                return Ok(false);
            }
            body.blocks[b as usize].first
        };
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            // Collection rejected all uses except one address and direct accesses.
            if inst.ops[0] == slot || inst.ops[1] == slot {
                return Ok(false);
            }
            i = inst.next;
        }
        for edges in [&cfg.succ, &cfg.handler] {
            let k = b as usize;
            for &target in
                &edges.targets()[edges.offsets()[k] as usize..edges.offsets()[k + 1] as usize]
            {
                if !seen[target as usize] {
                    seen[target as usize] = true;
                    vector::push(&mut work, target)?;
                }
            }
        }
    }
    Ok(true)
}

fn split(
    body: &mut FunctionBody,
    index: SlotId,
    block: BlockId,
    addr: InstId,
) -> Result<(), BadAlloc> {
    let ty = body.slots[index as usize].r#type;
    let visible = Value::slot(index);
    let private = Value::slot(body.slots.len() as SlotId);
    vector::push(
        &mut body.slots,
        Slot {
            kind: SlotKind::Demote,
            name: 0,
            index: 0,
            reserved: 0,
            r#type: ty,
        },
    )?;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &mut body.instructions[i as usize];
            if inst.op == Opcode::Load && inst.ops[0] == visible {
                inst.ops[0] = private;
            } else if inst.op == Opcode::Store && inst.ops[1] == visible {
                inst.ops[1] = private;
            }
            i = inst.next;
        }
    }
    let prev = previous_in_block(body, block, addr);
    let mut load = make_instruction(Opcode::Load, ty);
    load.ops[0] = private;
    let read = append_instruction(body, load)?;
    let result = append_temp(body, ty, read)?;
    body.instructions[read as usize].result = result;
    insert_after(body, block, prev, read);
    let mut store = make_instruction(Opcode::Store, ty);
    store.ops[0] = Value::temp(result);
    store.ops[1] = visible;
    let write = append_instruction(body, store)?;
    insert_after(body, block, read, write);
    Ok(())
}

// Most functions have no borrowed scalar. Avoid allocating a use table
// or walking operand lists until an eligible address is present.
pub fn has_final_address_candidate(c: &FunctionContext) -> bool {
    let body = &c.body;
    body.layout.len() > 1
        && !body.slots.is_empty()
        && c.program().debug.is_null()
        && body.code_labels.is_empty()
        && body.slots.iter().any(eligible)
        && body
            .instructions
            .iter()
            .any(|inst| inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot))
}

fn run(c: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let uses = collect(&c.body)?;
    let mut trials = 0;
    let mut changed = false;
    for (s, u) in uses.into_iter().enumerate() {
        let (Some((block, addr)), Some(init)) = (u.address, u.init) else {
            continue;
        };
        if u.blocked || !u.loaded || !u.updated || !eligible(&c.body.slots[s]) || init == block {
            continue;
        }
        if trials == 4 {
            break;
        }
        trials += 1;
        c.ensure_cfg()?;
        if c.cfg.reachable(init)
            && c.cfg.reachable(block)
            && c.cfg.dominates(init, block)
            && initialized(&c.body, &c.cfg, init, block)?
            && last_use(c, Value::slot(s as SlotId), block, addr)?
        {
            split(&mut c.body, s as SlotId, block, addr)?;
            changed = true;
        }
    }
    Ok(changed)
}

pub static SPLIT_FINAL_ADDRESSES: PassFunction = PassFunction { run };
