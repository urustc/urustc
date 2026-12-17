use super::super::lowir_local_kinds_h::SlotKind;
use super::*;

impl FieldMoves<'_, '_> {
    // Redirect only a private projection, defined beside its load and
    // wholly inside the bytes copied. No call argument may change address.
    fn snapshot_field(&self, load: &Instruction, home: Value, id: InstId) -> bool {
        let field = load.ops[0];
        let Some(index) = self.producer(field) else {
            return false;
        };
        let bytes = storage_bytes(load.r#type);
        load.flags & IF_VOLATILE.0 == 0
            && index.op == Opcode::Index
            && index.ops[0] == home
            && index.ops[1].is(ValueKind::Integer)
            && storage_bytes(index.r#type) == 1
            && bytes <= 16
            && self.body().literals[index.ops[1].index as usize].low <= 16 - bytes
            && self.c.context().uses[field.index as usize] == 1
            && self.reads_reach(self.body().temps[field.index as usize].def, id)
    }

    // A callback can remember the local address across iterations. Require
    // the only observable memory accesses to be the incoming record reads
    // and the callback itself, always preceded by a full initialization.
    pub(super) fn delay_snapshot(
        &mut self,
        block: BlockId,
        lo: InstId,
        hi: InstId,
    ) -> Result<bool, BadAlloc> {
        let body = self.body();
        let branch = &body.instructions[body.blocks[block as usize].last as usize];
        if branch.op != Opcode::Branch || !body.code_labels.is_empty() {
            return Ok(false);
        }
        let low = body.instructions[lo as usize];
        let high = body.instructions[hi as usize];
        let home = low.ops[1];
        let Some(addr) = self.producer(home) else {
            return Ok(false);
        };
        if addr.op != Opcode::Addr || !addr.ops[0].is(ValueKind::Slot) {
            return Ok(false);
        }
        let slot = body.slots[addr.ops[0].index as usize];
        if slot.kind != SlotKind::Plain
            || !slot.r#type.is_object()
            || storage_bytes(slot.r#type) != 16
        {
            return Ok(false);
        }
        let x = body.temps[low.ops[0].index as usize].def;
        let y = body.temps[high.ops[0].index as usize].def;
        let source = body.instructions[x as usize].ops[0];
        let base = self.place_of(source).root;
        if !base.is(ValueKind::Temp) || base.index >= body.parameter_count {
            return Ok(false);
        }
        let mut slow = branch.ops[1].index;
        let mut fast = branch.ops[2].index;
        if body.instructions[body.blocks[slow as usize].first as usize].op != Opcode::Call {
            std::mem::swap(&mut slow, &mut fast);
        }
        let call = body.blocks[slow as usize].first;
        let visit = &body.instructions[call as usize];
        let favored = if branch.ops[1].index == slow {
            BranchPrediction::Likely
        } else {
            BranchPrediction::Unlikely
        };
        if branch.sub == favored.0
            || visit.op != Opcode::Call
            || visit.extra_count != 1
            || body.operands[visit.extra_first as usize] != home
            || slow == fast
            || slow == body.layout[0]
            || slow == block
            || fast == block
        {
            return Ok(false);
        }
        self.c.ensure_cfg_light()?;
        let body = self.body();
        let cfg = &self.c.context().cfg;
        if cfg.pred_count(slow) != 1 {
            return Ok(false);
        }
        // A read on the other arm also needs the same dominating copy.
        let fast_private = fast != body.layout[0] && cfg.pred_count(fast) == 1;
        let mut guard_read = false;
        for &b in &body.layout {
            let mut stores = 0;
            let mut reads = 0;
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if i == x || i == y {
                    reads += 1;
                } else if i == lo || i == hi {
                    if reads != 2 {
                        return Ok(false);
                    }
                    stores += 1;
                } else if inst.op == Opcode::Load {
                    if !(stores == 2 || (b == fast && fast_private))
                        || !self.snapshot_field(inst, home, i)
                    {
                        return Ok(false);
                    }
                    guard_read |= stores == 2;
                } else if i != call
                    && (!is_pure(inst) || inst.op == Opcode::FrameAddress)
                    && !matches!(inst.op, Opcode::Jump | Opcode::Branch | Opcode::Return)
                {
                    return Ok(false);
                }
                i = inst.next;
            }
        }
        if !guard_read {
            return Ok(false);
        }
        // The unshared word can become a wide load beside the call. The
        // other word remains available to all its existing scalar users.
        let wide = if self.c.context().uses[low.ops[0].index as usize] == 1 {
            x
        } else {
            y
        };
        let body = self.body_mut();
        for b in [block, fast] {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Load && i != x && i != y {
                    let field = body.temps[inst.ops[0].index as usize].def;
                    body.instructions[field as usize].ops[0] = source;
                    body.instructions[i as usize].flags &= !IF_TYPED.0;
                }
                i = body.instructions[i as usize].next;
            }
        }
        for id in [lo, hi, wide] {
            unlink_after(body, block, previous_in_block(body, block, id), id);
        }
        let ty = Type::scalar(TypeKind::V128);
        let load = &mut body.instructions[wide as usize];
        load.r#type = ty;
        load.ops[0] = source;
        load.flags = 0;
        body.temps[load.result as usize].r#type = ty;
        let result = load.result;
        let store = &mut body.instructions[hi as usize];
        store.ops[0] = Value::temp(result);
        store.r#type = ty;
        store.ops[1] = home;
        store.flags &= !IF_TYPED.0;
        insert_after(body, slow, kNoId, wide);
        insert_after(body, slow, wide, hi);
        Ok(true)
    }
}
