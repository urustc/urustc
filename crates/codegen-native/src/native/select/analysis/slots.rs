use super::*;
impl<'q> Selecting<'q> {
    pub fn analyze_slots(&mut self) -> Result<(), Error> {
        let body = self.body();
        let count = body.slots.len();
        if count == 0 {
            return Ok(());
        }
        IndexSpace::with4(
            body.instructions.len(),
            count,
            body.blocks.len(),
            body.temps.len(),
            |insts, slots, body_blks, temps| -> Result<(), Error> {
                #[inline(always)]
                fn name_slot<'s>(
                    slot_blocks: &mut Vec<(u32, u32)>,
                    slot: ValidIdx<'s>,
                    b: u32,
                    named_in: &mut Option<DenseSliceMut<'s, '_, u32>>,
                ) -> Result<(), BadAlloc> {
                    if let Some(named_in) = named_in
                        && named_in[slot] != b
                    {
                        named_in[slot] = b;
                        vector::push(slot_blocks, (slot.raw(), b))?;
                    }
                    Ok(())
                }
                let body_insts = insts.slice(&body.instructions);
                let body_slots = slots.slice(&body.slots);
                let body_blocks = body_blks.slice(&body.blocks);
                let body_temps = temps.slice(&body.temps);
                let mut loads = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut loads, count, 0u32));
                let mut stores = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut stores, count, 0u32));
                let mut escaped = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut escaped, count, 0u8));
                let mut stored_in_entry = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut stored_in_entry, count, 0u8));
                let entry_has_preds =
                    self.state_.blocks_.is_empty() || self.state_.blocks_[0].preds != 0;
                let mut named_in = Vec::new();
                vector::assign(
                    &mut named_in,
                    if self.state_.level_ >= 1 { count } else { 0 },
                    kNoId,
                )?;
                let sites = self.state_.level_ >= 1
                    && self.state_.eh_model_ == EhModel::Host
                    && !self.state_.eh_.eh_sites_.is_empty();
                let mut loads_d = slots.slice_mut(&mut loads);
                let mut stores_d = slots.slice_mut(&mut stores);
                let mut escaped_d = slots.slice_mut(&mut escaped);
                let mut stored_in_entry_d = slots.slice_mut(&mut stored_in_entry);
                let mut named_in_d =
                    (self.state_.level_ >= 1).then(|| slots.slice_mut(&mut named_in));
                let program = self.program();
                let (stats, s) = self.stats_state();
                let mut slot_state_d = slots.slice_mut(&mut s.slot_state_);
                {
                    let eh_sites = sites.then(|| insts.slice(&s.eh_.eh_sites_));
                    let blocks = &s.blocks_;
                    let slot_blocks = &mut s.slot_blocks_;
                    let landing_sites = &mut s.landing_sites_;
                    let mut slot_store_d = slots.slice_mut(&mut s.slot_store_);
                    for (b_idx, block) in blocks.iter().enumerate() {
                        if !block.reachable {
                            continue;
                        }
                        let b = b_idx as u32;
                        let mut i = body_blocks[body_blks.expect(block.id)].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &body_insts[id];
                            if let Some(eh_sites) = eh_sites
                                && eh_sites[id] != 0
                            {
                                vector::push(landing_sites, (b, id.raw()))?;
                            }
                            let is_volatile = inst.flags & IF_VOLATILE != 0;
                            if inst.op == Opcode::Load && inst.ops[0].kind == ValueKind::Slot {
                                let slot = slots.expect(inst.ops[0].index);
                                name_slot(slot_blocks, slot, b, &mut named_in_d)?;
                                slot_state_d[slot] = SS_NORMAL;
                                loads_d[slot] = loads_d[slot].wrapping_add(1);
                                if is_volatile
                                    || inst.r#type != body_slots[slot].r#type
                                    || (b == 0 && stored_in_entry_d[slot] == 0)
                                {
                                    escaped_d[slot] = 1;
                                }
                                i = inst.next;
                                continue;
                            }
                            if inst.op == Opcode::Store && inst.ops[1].kind == ValueKind::Slot {
                                let slot = slots.expect(inst.ops[1].index);
                                name_slot(slot_blocks, slot, b, &mut named_in_d)?;
                                slot_state_d[slot] = SS_NORMAL;
                                let new_stores = stores_d[slot].wrapping_add(1);
                                stores_d[slot] = new_stores;
                                if b == 0 {
                                    stored_in_entry_d[slot] = 1;
                                }
                                slot_store_d[slot] = if new_stores == 1 && b == 0 {
                                    id.raw()
                                } else {
                                    kNoId
                                };
                                if is_volatile || inst.r#type != body_slots[slot].r#type {
                                    escaped_d[slot] = 2;
                                }
                                if inst.ops[0].kind == ValueKind::Slot {
                                    let src_slot = slots.expect(inst.ops[0].index);
                                    name_slot(slot_blocks, src_slot, b, &mut named_in_d)?;
                                    escaped_d[src_slot] = 1;
                                }
                                i = inst.next;
                                continue;
                            }
                            for_each_operand(body, inst, |v, _| {
                                if v.kind == ValueKind::Slot {
                                    let slot = slots.expect(v.index);
                                    name_slot(slot_blocks, slot, b, &mut named_in_d)?;
                                    slot_state_d[slot] = SS_NORMAL;
                                    escaped_d[slot] = 1;
                                }
                                Ok::<_, Error>(())
                            })?;
                            i = inst.next;
                        }
                    }
                }
                if s.level_ == 0
                    && let Some(debug) = program.debug.get()
                    && let Some(func) = debug.functions.get(s.symbol_ as usize)
                {
                    for local in &func.locals {
                        if let Some(slot) = slots.get(local.slot) {
                            escaped_d[slot] = 1;
                            slot_state_d[slot] = SS_NORMAL;
                        }
                    }
                }
                let slot_store_d = slots.slice(&s.slot_store_);
                let mut slot_value_d = slots.slice_mut(&mut s.slot_value_);
                let mut marks_d = insts.slice_mut(&mut s.marks_);
                for sl in slots.iter() {
                    if slot_state_d[sl] == SS_UNUSED || escaped_d[sl] == 1 {
                        continue;
                    }
                    let ty = body_slots[sl].r#type;
                    let scalar = if ty.is_integer() {
                        ty.kind() != TypeKind::I128
                    } else {
                        ty.is_pointer() || ty.kind() == TypeKind::F32 || ty.kind() == TypeKind::F64
                    };
                    let store_id = insts.next_link(slot_store_d[sl]);
                    let stored = match store_id {
                        Some(id) => body_insts[id].ops[0],
                        None => Value::none(),
                    };
                    let stands_for = stored.kind != ValueKind::Slot
                        && (stored.kind != ValueKind::Temp
                            || alias_compatible_types(
                                ty,
                                body_temps[temps.expect(stored.index)].r#type,
                            ));
                    if loads_d[sl] == 0 && escaped_d[sl] == 0 {
                        slot_state_d[sl] = SS_DEAD;
                    } else if let Some(id) = store_id
                        && escaped_d[sl] == 0
                        && stores_d[sl] == 1
                        && !entry_has_preds
                        && scalar
                        && stands_for
                    {
                        slot_state_d[sl] = SS_PROMOTED;
                        slot_value_d[sl] = stored;
                        marks_d[id] |= IM_DEAD;
                        #[cfg(not(feature = "telemetry-off"))]
                        {
                            stats.promoted_slots = stats.promoted_slots.wrapping_add(1);
                        }
                        #[cfg(feature = "telemetry-off")]
                        {
                            stats.promoted_slots.pre_increment();
                        }
                        continue;
                    } else {
                        continue;
                    }
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        stats.dead_slots = stats.dead_slots.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        stats.dead_slots.pre_increment();
                    }
                }
                for block in &s.blocks_ {
                    if !block.reachable {
                        continue;
                    }
                    let mut i = body_blocks[body_blks.expect(block.id)].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &body_insts[id];
                        if inst.op == Opcode::Store
                            && inst.ops[1].kind == ValueKind::Slot
                            && slot_state_d[slots.expect(inst.ops[1].index)] == SS_DEAD
                        {
                            marks_d[id] |= IM_DEAD;
                        }
                        i = inst.next;
                    }
                }
                Ok(())
            },
        )
    }
    pub fn alias_compatible(&self, to: Type, from: Type) -> bool {
        alias_compatible_types(to, from)
    }
    pub fn known_boolean(&self, temp: u32, depth: u32) -> bool {
        {
            let body = self.body();
            let t = &body.temps[temp as usize];
            if t.def == kNoId || temp < body.parameter_count {
                return false;
            }
            let def = &body.instructions[t.def as usize];
            if def.op == Opcode::Phi
                && depth < 4
                && t.r#type.is_integer()
                && t.r#type.kind() != TypeKind::I128
            {
                let mut k = 0u32;
                while k.wrapping_add(1) < def.extra_count {
                    let v = body.operands[def.extra_first.wrapping_add(k).wrapping_add(1) as usize];
                    if if v.kind == ValueKind::Integer {
                        self.literal(v).high != 0 || self.literal(v).low > 1
                    } else {
                        v.kind != ValueKind::Temp || !self.known_boolean(v.index, depth + 1)
                    } {
                        return false;
                    }
                    k = k.wrapping_add(2);
                }
                return def.extra_count != 0;
            }
            if def.op == Opcode::Select && depth < 4 {
                for k in 1..3 {
                    let v = def.ops[k];
                    if if v.kind == ValueKind::Integer {
                        self.literal(v).high != 0 || self.literal(v).low > 1
                    } else {
                        v.kind != ValueKind::Temp || !self.known_boolean(v.index, depth + 1)
                    } {
                        return false;
                    }
                }
                return true;
            }
            if self.state_.level_ >= 1
                && def.op == Opcode::Binary
                && depth < 4
                && t.r#type.is_integer()
                && t.r#type.kind() != TypeKind::I128
            {
                let joined = BinaryOp(def.sub);
                if joined == BinaryOp::And || joined == BinaryOp::Or || joined == BinaryOp::Xor {
                    for k in 0..2 {
                        let v = def.ops[k];
                        if if v.kind == ValueKind::Integer {
                            self.literal(v).high != 0 || self.literal(v).low > 1
                        } else {
                            v.kind != ValueKind::Temp || !self.known_boolean(v.index, depth + 1)
                        } {
                            return false;
                        }
                    }
                    return true;
                }
            }
            let op = def.op;
            op == Opcode::Compare
                || op == Opcode::AtomicCompareExchange
                || (t.r#type.kind() == TypeKind::I1
                    && op != Opcode::Call
                    && op != Opcode::Load
                    && op != Opcode::AtomicLoad)
        }
    }
    pub fn magnitude_source(&self, copy: &Instruction, masked: &mut u32) -> u32 {
        {
            let body = self.body();
            let kind = copy.r#type.kind();
            if kind != TypeKind::F32 && kind != TypeKind::F64 {
                return kNoId;
            }
            let bits = self.resolve(copy.ops[0]);
            let defined_by = |v: Value, op: Opcode| -> Option<&Instruction> {
                if v.kind != ValueKind::Temp
                    || v.index < body.parameter_count
                    || body.temps[v.index as usize].def == kNoId
                {
                    return None;
                }
                let def = &body.instructions[body.temps[v.index as usize].def as usize];
                if def.op == op { Some(def) } else { None }
            };
            let Some(mask) = defined_by(bits, Opcode::Binary) else {
                return kNoId;
            };
            if BinaryOp(mask.sub) != BinaryOp::And
                || !mask.r#type.is_integer()
                || width_bits(mask.r#type.kind()) != if kind == TypeKind::F32 { 32 } else { 64 }
            {
                return kNoId;
            }
            let constant = if mask.ops[0].kind == ValueKind::Integer {
                0
            } else {
                1
            };
            let limit = self.resolve(mask.ops[constant]);
            let below_sign = if kind == TypeKind::F32 {
                0x7fffffff
            } else {
                0x7fffffffffffffff
            };
            if limit.kind != ValueKind::Integer
                || self.literal(limit).high != 0
                || self.literal(limit).low != below_sign
            {
                return kNoId;
            }
            let Some(carrier) = defined_by(self.resolve(mask.ops[1 - constant]), Opcode::Copy)
            else {
                return kNoId;
            };
            let source = self.resolve(carrier.ops[0]);
            if source.kind != ValueKind::Temp
                || body.temps[source.index as usize].r#type.kind() != kind
            {
                return kNoId;
            }
            *masked = bits.index;
            source.index
        }
    }
}
pub(super) fn normalize_literal(kind: TypeKind, mut bits: Literal) -> Literal {
    match kind {
        TypeKind::I1 => {
            bits.low &= 1;
            bits.high = 0;
        }
        TypeKind::I8 => bits.low = bits.low as i8 as i64 as u64,
        TypeKind::U8 => bits.low &= 0xff,
        TypeKind::I16 => bits.low = bits.low as i16 as i64 as u64,
        TypeKind::U16 => bits.low &= 0xffff,
        TypeKind::I32 => bits.low = bits.low as i32 as i64 as u64,
        TypeKind::U32 => bits.low &= 0xffffffff,
        _ => return bits,
    }
    bits.high = if (bits.low as i64) < 0 { u64::MAX } else { 0 };
    bits
}
pub(super) fn width_bits(kind: TypeKind) -> u32 {
    match kind {
        TypeKind::I1 => 1,
        TypeKind::I8 | TypeKind::U8 => 8,
        TypeKind::I16 | TypeKind::U16 => 16,
        TypeKind::I32 | TypeKind::U32 => 32,
        TypeKind::I64 => 64,
        _ => 0,
    }
}
pub(super) fn truncates_integer(inst: &Instruction) -> bool {
    inst.op == Opcode::Convert
        && ConvertOp(inst.sub) == ConvertOp::Trunc
        && inst.r#type.is_integer()
        && inst.r#type.kind() != TypeKind::I128
        && inst.r#type.kind() != TypeKind::I1
        && convert_source_type(inst).is_integer()
        && convert_source_type(inst).kind() != TypeKind::I128
}
impl<'q> Selecting<'q> {
    pub fn find_low_reads(&mut self) -> Result<(), Error> {
        let body = self.body();
        let len = if self.state_.level_ >= 1 {
            self.state_.temps_.len()
        } else {
            0
        };
        crate::compat::cpp_try!(vector::assign(&mut self.state_.low_read_, len, 0u8));
        if self.state_.level_ < 1 {
            return Ok(());
        }
        IndexSpace::with2(
            body.instructions.len(),
            self.state_.temps_.len(),
            |insts, temps| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                {
                    let s = &mut *self.state_;
                    let marks = insts.slice(&s.marks_);
                    let mut low_read = temps.slice_mut(&mut s.low_read_);
                    for block in &s.blocks_ {
                        if !block.reachable {
                            continue;
                        }
                        let mut i = body.blocks[block.id as usize].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &body_insts[id];
                            if marks[id] & IM_DEAD == 0
                                && narrow_integer(inst.r#type.kind())
                                && inst.r#type.kind() != TypeKind::I1
                                && let Some(res) = temps.next_link(inst.result)
                            {
                                low_read[res] = 1;
                            }
                            i = inst.next;
                        }
                    }
                }
                let mut full = Vec::new();
                let read_in_full =
                    |this: &mut Self, full: &mut Vec<u32>, v: Value| -> Result<(), Error> {
                        if v.kind == ValueKind::Temp
                            && (v.index as usize) < this.state_.low_read_.len()
                            && this.state_.low_read_[v.index as usize] != 0
                        {
                            this.state_.low_read_[v.index as usize] = 0;
                            crate::compat::cpp_try!(vector::push(full, v.index));
                        }
                        Ok(())
                    };
                #[derive(Clone, Copy)]
                struct Passed {
                    value: u32,
                    next: u32,
                }
                let mut passed = Vec::new();
                let mut first = Vec::new();
                crate::compat::cpp_try!(vector::assign(
                    &mut first,
                    self.state_.temps_.len(),
                    kNoId,
                ));
                let mut read_as = |this: &mut Self,
                                   full: &mut Vec<u32>,
                                   v: Value,
                                   reader: u32|
                 -> Result<(), Error> {
                    if v.kind != ValueKind::Temp
                        || (v.index as usize) >= this.state_.low_read_.len()
                        || this.state_.low_read_[v.index as usize] == 0
                    {
                        return Ok(());
                    }
                    if this.state_.low_read_[reader as usize] == 0 {
                        crate::compat::cpp_try!(read_in_full(this, full, v));
                        return Ok(());
                    }
                    crate::compat::cpp_try!(vector::push(
                        &mut passed,
                        Passed {
                            value: v.index,
                            next: first[reader as usize],
                        },
                    ));
                    first[reader as usize] = (passed.len() - 1) as u32;
                    Ok(())
                };
                let mut walk = Vec::new();

                for s in 0..self.state_.slot_state_.len() {
                    if self.state_.slot_state_[s] == SS_PROMOTED {
                        crate::compat::cpp_try!(read_in_full(
                            self,
                            &mut full,
                            self.state_.slot_value_[s],
                        ));
                    }
                }
                crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, _| {
                    let inst = &body_insts[id];
                    if this.state_.marks_[id.usize()] & IM_DEAD != 0 {
                        return Ok::<_, Error>(());
                    }
                    if inst.op == Opcode::Phi {
                        let mut k = 1u32;
                        while k < inst.extra_count {
                            crate::compat::cpp_try!(read_as(
                                this,
                                &mut full,
                                body.operands[inst.extra_first.wrapping_add(k) as usize],
                                inst.result,
                            ));
                            k = k.wrapping_add(2);
                        }
                        return Ok(());
                    }
                    let mut position = 0u32;
                    super::super::operand_roles_h::for_each_operand(body, inst, |v, _| {
                        let k = position;
                        position = position.wrapping_add(1);
                        if v.kind != ValueKind::Temp
                            || (v.index as usize) >= this.state_.low_read_.len()
                            || this.state_.low_read_[v.index as usize] == 0
                        {
                            return Ok::<_, Error>(());
                        }
                        let kind = body.temps[v.index as usize].r#type.kind();
                        let bits = width_bits(kind);
                        let same = inst.r#type.kind() == kind;
                        let (mut low, mut passes) = (false, false);
                        match inst.op {
                            Opcode::Copy => {
                                passes = same;
                                low = !same
                                    && inst.r#type.is_integer()
                                    && inst.r#type.kind() != TypeKind::I128
                                    && width_bits(inst.r#type.kind()) == bits;
                            }
                            Opcode::Select => passes = same && (k == 1 || k == 2),
                            Opcode::Return => {
                                low = k == 0
                                    && inst.r#type.is_integer()
                                    && width_bits(inst.r#type.kind()) == bits
                            }
                            Opcode::Unary => {
                                let op = UnaryOp(inst.sub);
                                low = same && op == UnaryOp::Neg;
                                passes = same && op == UnaryOp::BitNot;
                            }
                            Opcode::Call => {
                                low =
                                    this.state_.eh_model_ == EhModel::Host && width_bits(kind) == 32
                            }
                            Opcode::Binary => {
                                let op = BinaryOp(inst.sub);
                                let wraps = op == BinaryOp::Add
                                    || op == BinaryOp::Sub
                                    || op == BinaryOp::Mul
                                    || (op == BinaryOp::Shl && k == 0);
                                let bitwise = op == BinaryOp::And
                                    || op == BinaryOp::Or
                                    || op == BinaryOp::Xor;
                                let no_wrap = inst.flags & IF_NO_WRAP != 0;
                                let divides = (op == BinaryOp::Div
                                    || op == BinaryOp::Mod
                                    || op == BinaryOp::UDiv
                                    || op == BinaryOp::UMod)
                                    && (kind == TypeKind::I32 || kind == TypeKind::U32)
                                    && this.resolve(inst.ops[1]).kind != ValueKind::Integer;
                                let count = k == 1
                                    && (op == BinaryOp::Shl
                                        || op == BinaryOp::Shr
                                        || op == BinaryOp::UShr);
                                let word = same && k < 2 && kind == TypeKind::U32 && bitwise;
                                let shift = same
                                    && k == 0
                                    && (op == BinaryOp::Shl
                                        || op == BinaryOp::Shr
                                        || op == BinaryOp::UShr)
                                    && this.word_shift(inst);
                                low = count
                                    || word
                                    || shift
                                    || (same && k < 2 && ((wraps && !no_wrap) || divides));
                                passes = !word && same && k < 2 && (bitwise || (wraps && no_wrap));
                            }
                            Opcode::Store => {
                                low = k == 0
                                    && inst.r#type.is_integer()
                                    && width_bits(inst.r#type.kind()) <= bits
                                    && inst.flags & IF_VOLATILE == 0
                            }
                            Opcode::Compare => low = k < 2 && same,
                            Opcode::Branch => low = true,
                            Opcode::Convert => {
                                let op = ConvertOp(inst.sub);
                                let extends = (op == ConvertOp::SExt || op == ConvertOp::ZExt)
                                    && inst.r#type.is_integer()
                                    && inst.r#type.kind() != TypeKind::I128
                                    && convert_source_type(inst).kind() == kind
                                    && kind != TypeKind::U32
                                    && crate::compat::cpp_try!(Self::extended_arithmetic(
                                        body, &mut walk, v.index
                                    ));
                                low = k == 0
                                    && ((truncates_integer(inst)
                                        && width_bits(inst.r#type.kind()) <= bits)
                                        || extends);
                            }
                            _ => {}
                        }
                        if passes {
                            crate::compat::cpp_try!(read_as(this, &mut full, v, inst.result));
                        } else if !low {
                            crate::compat::cpp_try!(read_in_full(this, &mut full, v));
                        }
                        Ok(())
                    })
                }));
                while let Some(reader) = full.pop() {
                    let mut e = first[reader as usize];
                    while e != kNoId {
                        crate::compat::cpp_try!(read_in_full(
                            self,
                            &mut full,
                            Value::temp(passed[e as usize].value),
                        ));
                        e = passed[e as usize].next;
                    }
                }
                Ok(())
            },
        )
    }

    fn extended_arithmetic(
        body: &FunctionBody,
        walk: &mut Vec<u32>,
        temp: u32,
    ) -> Result<bool, Error> {
        crate::compat::cpp_try!(vector::assign(walk, 1, temp));
        let mut n = 0usize;
        while n < walk.len() && n < kExtendedWalk {
            let def = body.temps[walk[n] as usize].def;
            if walk[n] < body.parameter_count || def == kNoId {
                n += 1;
                continue;
            }
            let d = &body.instructions[def as usize];
            let mut visit = |x: Value| -> Result<(), Error> {
                if x.kind == ValueKind::Temp && !walk.contains(&x.index) {
                    crate::compat::cpp_try!(vector::push(walk, x.index));
                }
                Ok(())
            };
            let op = BinaryOp(d.sub);
            if d.op == Opcode::Binary
                && d.flags & IF_NO_WRAP == 0
                && (op == BinaryOp::Add
                    || op == BinaryOp::Sub
                    || op == BinaryOp::Mul
                    || op == BinaryOp::Shl)
            {
                return Ok(true);
            }
            if d.op == Opcode::Unary && UnaryOp(d.sub) == UnaryOp::Neg {
                return Ok(true);
            }
            if d.op == Opcode::Phi {
                let mut k = 1u32;
                while k < d.extra_count {
                    crate::compat::cpp_try!(visit(
                        body.operands[d.extra_first.wrapping_add(k) as usize],
                    ));
                    k = k.wrapping_add(2);
                }
            } else if d.op == Opcode::Select {
                crate::compat::cpp_try!(visit(d.ops[1]));
                crate::compat::cpp_try!(visit(d.ops[2]));
            } else if d.op == Opcode::Copy
                || (d.op == Opcode::Binary
                    && (op == BinaryOp::And || op == BinaryOp::Or || op == BinaryOp::Xor))
            {
                crate::compat::cpp_try!(visit(d.ops[0]));
                if d.op == Opcode::Binary {
                    crate::compat::cpp_try!(visit(d.ops[1]));
                }
            }
            n += 1;
        }
        Ok(false)
    }

    pub fn resolve_aliases(&mut self) -> Result<(), Error> {
        let body = self.body();
        IndexSpace::with2(
            body.instructions.len(),
            self.state_.temps_.len(),
            |insts, temps| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                crate::compat::cpp_try!(vector::assign(&mut self.state_.fits_, temps.len(), 64u8,));
                let mut done = Vec::new();
                crate::compat::cpp_try!(vector::assign(
                    &mut done,
                    if self.state_.level_ >= 1 {
                        temps.len()
                    } else {
                        0
                    },
                    0u8,
                ));
                self.track_integer_widths(body, insts, temps, &body_insts, &mut done);
                crate::compat::cpp_try!(self.find_low_reads());
                let mut reads = Vec::new();

                crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, _| {
                    let inst = &body_insts[id];
                    if this.state_.marks_[id.usize()] & IM_DEAD != 0 || inst.result == kNoId {
                        return Ok::<_, Error>(());
                    }
                    if this.state_.level_ >= 1
                        && inst.op == Opcode::Binary
                        && inst.r#type.is_integer()
                        && inst.r#type.kind() != TypeKind::I128
                        && matches!(
                            BinaryOp(inst.sub),
                            BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr
                        )
                    {
                        crate::compat::cpp_try!(this.unmask_shift_count(
                            body,
                            insts,
                            &body_insts,
                            inst,
                            &mut reads
                        ));
                    }
                    let r = inst.result as usize;
                    let mut to = Value::none();
                    if inst.op == Opcode::Const {
                        to = inst.ops[0];
                        if to.kind == ValueKind::Integer
                            && inst.r#type.is_integer()
                            && inst.r#type.kind() != TypeKind::I128
                        {
                            let norm = normalize_literal(inst.r#type.kind(), this.literal(to));
                            let old = this.literal(to);
                            if norm.low != old.low || norm.high != old.high {
                                to = crate::compat::cpp_try!(this.add_literal(norm));
                            }
                        }
                    } else if inst.op == Opcode::Copy {
                        let mut masked = kNoId;
                        let magnitude = if this.state_.level_ >= 1 {
                            this.magnitude_source(inst, &mut masked)
                        } else {
                            kNoId
                        };
                        if magnitude != kNoId
                            && crate::compat::cpp_try!(this.alias_read_once(
                                body,
                                insts,
                                &body_insts,
                                masked,
                                &mut reads
                            ))
                        {
                            this.state_.alias_[masked as usize] = Value::temp(magnitude);
                            this.state_.temps_[masked as usize].flags |= TF_ALIAS;
                            this.state_.temps_[r].flags |= TF_MAGNITUDE;
                            return Ok(());
                        }
                        let src = this.resolve(inst.ops[0]);
                        let hold_wide_int = this.state_.level_ >= 3
                            && !this.state_.i386_
                            && src.kind == ValueKind::Integer
                            && inst.r#type.kind() == TypeKind::I64
                            && {
                                let raw = this.literal(src).low;
                                raw as i32 as u64 != raw
                            };
                        if !hold_wide_int
                            && src.kind == ValueKind::Integer
                            && (inst.r#type.is_integer() || inst.r#type.is_pointer())
                            && inst.r#type.kind() != TypeKind::I128
                        {
                            let norm = normalize_literal(inst.r#type.kind(), this.literal(src));
                            to = if norm.low == this.literal(src).low
                                && norm.high == this.literal(src).high
                            {
                                src
                            } else {
                                crate::compat::cpp_try!(this.add_literal(norm))
                            };
                        } else if src.kind == ValueKind::Float
                            && inst.r#type.is_float()
                            && this.state_.level_ < 2
                            || src.kind == ValueKind::Temp
                                && (this.alias_compatible(
                                    inst.r#type,
                                    body.temps[src.index as usize].r#type,
                                ) || ((inst.r#type.is_integer()
                                    && inst.r#type.kind() != TypeKind::I128)
                                    && (this.known_boolean(src.index, 0)
                                        || (this.low_read(r as u32)
                                            && body.temps[src.index as usize]
                                                .r#type
                                                .is_integer()
                                            && width_bits(
                                                body.temps[src.index as usize].r#type.kind(),
                                            ) == width_bits(inst.r#type.kind()))
                                        || this.state_.fits_[src.index as usize] as u32
                                            <= canonical_bits(inst.r#type.kind()).min(
                                                canonical_bits(
                                                    body.temps[src.index as usize].r#type.kind(),
                                                ),
                                            ))))
                        {
                            to = src;
                        }
                    } else if inst.op == Opcode::Load
                        && inst.ops[0].kind == ValueKind::Slot
                        && this.state_.slot_state_[inst.ops[0].index as usize] == SS_PROMOTED
                    {
                        to = this.resolve(this.state_.slot_value_[inst.ops[0].index as usize]);
                        if to.kind == ValueKind::Integer
                            && inst.r#type.is_integer()
                            && inst.r#type.kind() != TypeKind::I128
                        {
                            let norm = normalize_literal(inst.r#type.kind(), this.literal(to));
                            if norm.low != this.literal(to).low
                                || norm.high != this.literal(to).high
                            {
                                to = crate::compat::cpp_try!(this.add_literal(norm));
                            }
                        }
                    } else if inst.op == Opcode::Index {
                        let off = this.resolve(inst.ops[1]);
                        let base = this.resolve(inst.ops[0]);
                        if off.kind == ValueKind::Integer
                            && this.literal(off).low == 0
                            && base.kind == ValueKind::Temp
                            && body.temps[base.index as usize].r#type.is_pointer()
                        {
                            to = base;
                        }
                    } else if inst.op == Opcode::Convert {
                        let src = this.resolve(inst.ops[0]);
                        let from = convert_source_type(inst).kind();
                        let dest = inst.r#type.kind();
                        let op = ConvertOp(inst.sub);
                        let ints = (inst.r#type.is_integer() || inst.r#type.is_pointer())
                            && dest != TypeKind::I128
                            && from != TypeKind::I128
                            && (convert_source_type(inst).is_integer()
                                || convert_source_type(inst).is_pointer());
                        if src.kind == ValueKind::Integer && ints {
                            to = crate::compat::cpp_try!(this.literal_operation(inst));
                        } else if src.kind == ValueKind::Temp && ints {
                            let boolean = this.known_boolean(src.index, 0)
                                && !(op == ConvertOp::SExt && from == TypeKind::I1);
                            let extension = (op == ConvertOp::ZExt
                                && (from == TypeKind::U8
                                    || from == TypeKind::U16
                                    || from == TypeKind::U32
                                    || from == TypeKind::I1)
                                && this.alias_compatible(inst.r#type, convert_source_type(inst)))
                                || (op == ConvertOp::SExt
                                    && signed_narrow(from)
                                    && this
                                        .alias_compatible(inst.r#type, convert_source_type(inst)));
                            let other_form = inst.ops[0].kind == ValueKind::Temp
                                && this.low_read(inst.ops[0].index)
                                && !this.alias_compatible(
                                    convert_source_type(inst),
                                    body.temps[src.index as usize].r#type,
                                );
                            let canonical = !this.low_read(src.index) && !other_form;
                            let kept = if op == ConvertOp::ZExt {
                                width_bits(from)
                            } else if op == ConvertOp::SExt {
                                width_bits(from).wrapping_sub(1)
                            } else if op == ConvertOp::Trunc {
                                64
                            } else {
                                0
                            };
                            let same = this.state_.fits_[src.index as usize] as u32
                                <= kept.min(canonical_bits(dest));
                            let low = truncates_integer(inst) && this.low_read(r as u32);
                            let exact = op == ConvertOp::Trunc && inst.flags & IF_EXACT != 0;
                            if boolean || ((extension || same) && canonical) || low || exact {
                                to = src;
                            }
                        }
                    } else if inst.op == Opcode::Unary || inst.op == Opcode::Binary {
                        to = crate::compat::cpp_try!(this.literal_operation(inst));
                    }
                    if to.kind == ValueKind::None {
                        return Ok(());
                    }
                    this.state_.alias_[r] = to;
                    this.state_.temps_[r].flags |= TF_ALIAS;
                    Ok(())
                }));
                Ok(())
            },
        )
    }

    fn unmask_shift_count<'i>(
        &mut self,
        body: &FunctionBody,
        insts: IndexSpace<'i>,
        body_insts: &DenseSlice<'i, '_, Instruction>,
        shift: &Instruction,
        reads: &mut Vec<u32>,
    ) -> Result<(), Error> {
        let mut c = shift.ops[1];
        for step in 0..2 {
            if c.kind != ValueKind::Temp
                || c.index < body.parameter_count
                || body.temps[c.index as usize].def == kNoId
            {
                return Ok(());
            }
            let def = body.temps[c.index as usize].def as usize;
            let d = &body.instructions[def];
            if self.state_.marks_[def] & IM_DEAD != 0
                || !d.r#type.is_integer()
                || d.r#type.kind() == TypeKind::I128
                || d.r#type.kind() == TypeKind::I1
                || !crate::compat::cpp_try!(
                    self.alias_read_once(body, insts, body_insts, c.index, reads)
                )
            {
                return Ok(());
            }
            let from = if d.op == Opcode::Convert {
                convert_source_type(d)
            } else {
                d.r#type
            };
            if d.op == Opcode::Convert
                && step == 0
                && from.is_integer()
                && from.kind() != TypeKind::I128
                && from.kind() != TypeKind::I1
            {
                c = d.ops[0];
                continue;
            }
            if d.op != Opcode::Binary || self.state_.temps_[c.index as usize].flags & TF_ALIAS != 0
            {
                return Ok(());
            }
            let op = BinaryOp(d.sub);
            let k = self.resolve(d.ops[1]);
            let masked = self.resolve(d.ops[0]);
            if k.kind != ValueKind::Integer
                || self.literal(k).high != 0
                || masked.kind != ValueKind::Temp
            {
                return Ok(());
            }
            let bits = self.literal(k).low;
            if !(op == BinaryOp::And && bits & 63 == 63)
                && !(op == BinaryOp::UMod && bits >= 64 && bits & (bits - 1) == 0)
            {
                return Ok(());
            }
            self.state_.alias_[c.index as usize] = masked;
            self.state_.temps_[c.index as usize].flags |= TF_ALIAS;
            return Ok(());
        }
        Ok(())
    }

    fn alias_read_once<'i>(
        &mut self,
        body: &FunctionBody,
        insts: IndexSpace<'i>,
        body_insts: &DenseSlice<'i, '_, Instruction>,
        temp: u32,
        reads: &mut Vec<u32>,
    ) -> Result<bool, Error> {
        if reads.is_empty() {
            crate::compat::cpp_try!(vector::assign(reads, self.state_.temps_.len(), 0u32,));
            crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, _| {
                let inst = &body_insts[id];
                let mut count = |v: Value| {
                    if v.kind == ValueKind::Temp {
                        reads[v.index as usize] = reads[v.index as usize].wrapping_add(1);
                    }
                };
                if this.state_.marks_[id.usize()] & IM_DEAD != 0 {
                    return Ok::<_, Error>(());
                }
                if inst.op == Opcode::Phi {
                    let mut k = 1u32;
                    while k < inst.extra_count {
                        count(body.operands[inst.extra_first.wrapping_add(k) as usize]);
                        k = k.wrapping_add(2);
                    }
                } else {
                    crate::compat::cpp_try!(super::super::operand_roles_h::for_each_operand(
                        body,
                        inst,
                        |v, _| {
                            count(v);
                            Ok::<_, Error>(())
                        },
                    ));
                }
                Ok(())
            }));
            for s in 0..self.state_.slot_state_.len() {
                if self.state_.slot_state_[s] == SS_PROMOTED
                    && self.state_.slot_value_[s].kind == ValueKind::Temp
                {
                    let t = self.state_.slot_value_[s].index as usize;
                    reads[t] = reads[t].wrapping_add(1);
                }
            }
        }
        Ok(reads[temp as usize] == 1)
    }

    fn track_integer_widths<'i>(
        &mut self,
        body: &FunctionBody,
        insts: IndexSpace<'i>,
        temps: IndexSpace<'_>,
        body_insts: &DenseSlice<'i, '_, Instruction>,
        done: &mut [u8],
    ) {
        if self.state_.level_ >= 1 {
            let s = &mut *self.state_;
            let marks = insts.slice(&s.marks_);
            let extra_literals = &s.extra_literals_;
            let mut fits = temps.slice_mut(&mut s.fits_);
            let mut done_slice = temps.slice_mut(done);
            let bits = |fits: &[u8], done: &[u8], v: Value| -> u32 {
                if v.kind == ValueKind::Integer {
                    let l = Self::literal_from(body, extra_literals, v);
                    return if l.high != 0 || (l.low as i64) < 0 {
                        64
                    } else if l.low == 0 {
                        0
                    } else {
                        64 - l.low.leading_zeros()
                    };
                }
                if v.kind == ValueKind::Temp
                    && (v.index as usize) < done.len()
                    && done[v.index as usize] != 0
                {
                    fits[v.index as usize] as u32
                } else {
                    64
                }
            };
            let shift_count = |v: Value| -> i32 {
                if v.kind == ValueKind::Integer {
                    let l = Self::literal_from(body, extra_literals, v);
                    if l.high == 0 && l.low < 64 {
                        return l.low as i32;
                    }
                }
                -1
            };
            for block in &s.blocks_ {
                if !block.reachable {
                    continue;
                }
                let mut i = body.blocks[block.id as usize].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &body_insts[id];
                    if marks[id] & IM_DEAD != 0
                        || !inst.r#type.is_integer()
                        || inst.r#type.kind() == TypeKind::I128
                    {
                        i = inst.next;
                        continue;
                    }
                    let Some(res) = temps.next_link(inst.result) else {
                        i = inst.next;
                        continue;
                    };
                    let kind = inst.r#type.kind();
                    let width = width_bits(kind);
                    let mut r = 64u32;
                    match inst.op {
                        Opcode::Load => {
                            r = if unsigned_narrow(kind) || kind == TypeKind::I1 {
                                width
                            } else {
                                64
                            }
                        }
                        Opcode::Compare => r = 1,
                        Opcode::Unary => {
                            if UnaryOp(inst.sub) == UnaryOp::CountOnes {
                                r = if width == 64 { 7 } else { 6 };
                            }
                            if UnaryOp(inst.sub) == UnaryOp::CountTrailingZeros
                                || UnaryOp(inst.sub) == UnaryOp::CountLeadingZeros
                            {
                                r = 6;
                            }
                        }
                        Opcode::Copy => {
                            r = bits(fits.as_slice(), done_slice.as_slice(), inst.ops[0])
                        }
                        Opcode::Convert => {
                            let op = ConvertOp(inst.sub);
                            let from = width_bits(convert_source_type(inst).kind());
                            let b = bits(fits.as_slice(), done_slice.as_slice(), inst.ops[0]);
                            if from != 0 {
                                if op == ConvertOp::ZExt {
                                    r = b.min(from);
                                } else if op == ConvertOp::SExt {
                                    r = if b < from { b } else { 64 };
                                } else if op == ConvertOp::Trunc {
                                    r = if b <= width { b } else { 64 };
                                }
                            }
                        }
                        Opcode::Binary => {
                            let a = bits(fits.as_slice(), done_slice.as_slice(), inst.ops[0]);
                            let c = bits(fits.as_slice(), done_slice.as_slice(), inst.ops[1]);
                            let k = shift_count(inst.ops[1]);
                            match BinaryOp(inst.sub) {
                                BinaryOp::And => r = a.min(c),
                                BinaryOp::Or | BinaryOp::Xor => r = a.max(c),
                                BinaryOp::Add => r = if a.max(c) < 63 { a.max(c) + 1 } else { 64 },
                                BinaryOp::Mul => r = if a + c <= 63 { a + c } else { 64 },
                                BinaryOp::Shl => {
                                    r = if k >= 0 && a + (k as u32) <= 63 {
                                        a + k as u32
                                    } else {
                                        64
                                    }
                                }
                                BinaryOp::UShr => {
                                    if k >= 0 {
                                        let input = a.min(width);
                                        r = input.saturating_sub(k as u32);
                                    }
                                }
                                BinaryOp::Shr if k >= 0 && a < width => {
                                    r = a.saturating_sub(k as u32);
                                }
                                _ => {}
                            }
                        }
                        Opcode::Phi => {
                            r = 0;
                            let mut k = 0u32;
                            while k.wrapping_add(1) < inst.extra_count && r < 64 {
                                r = r.max(bits(
                                    fits.as_slice(),
                                    done_slice.as_slice(),
                                    body.operands
                                        [inst.extra_first.wrapping_add(k).wrapping_add(1) as usize],
                                ));
                                k = k.wrapping_add(2);
                            }
                        }
                        Opcode::Select => {
                            r = bits(fits.as_slice(), done_slice.as_slice(), inst.ops[1]).max(bits(
                                fits.as_slice(),
                                done_slice.as_slice(),
                                inst.ops[2],
                            ))
                        }
                        _ => {}
                    }
                    if unsigned_narrow(kind) && r > width {
                        r = width;
                    }
                    if r > canonical_bits(kind) && !unsigned_narrow(kind) {
                        r = 64;
                    }
                    fits[res] = r as u8;
                    done_slice[res] = 1;
                    i = inst.next;
                }
            }
        }
    }

    pub fn find_scaled_offsets(&mut self) -> Result<(), Error> {
        let body = self.body();
        self.state_.shift_of_.clear();
        if self.state_.level_ < 1 {
            self.state_.scale_of_.clear();
            return Ok(());
        }
        IndexSpace::with2(
            body.instructions.len(),
            self.state_.temps_.len(),
            |insts, temps| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                crate::compat::cpp_try!(vector::assign(
                    &mut self.state_.scale_of_,
                    temps.len(),
                    0u8,
                ));
                let mut candidates = Vec::new();
                let mut state = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut state, temps.len(), 0u8,));
                let mut source = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut source, temps.len(), Value::none(),));
                let mut factor = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut factor, temps.len(), 0u64,));
                crate::compat::cpp_try!(self.collect_scaled_offsets(
                    insts,
                    &body_insts,
                    &mut state,
                    &mut source,
                    &mut factor,
                    &mut candidates
                ));
                if candidates.is_empty() {
                    return Ok(());
                }
                {
                    let s = &*self.state_;
                    let marks = insts.slice(&s.marks_);
                    let temp_info = temps.slice(&s.temps_);
                    let alias = temps.slice(&s.alias_);
                    let mut state_slice = temps.slice_mut(&mut state);
                    let factor_slice = temps.slice(&factor);
                    let source_slice = temps.slice(&source);
                    for block in &s.blocks_ {
                        if !block.reachable {
                            continue;
                        }
                        let mut i = body.blocks[block.id as usize].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &body_insts[id];
                            if marks[id] & IM_DEAD != 0
                                || temps
                                    .next_link(inst.result)
                                    .is_some_and(|res| temp_info[res].flags & TF_ALIAS != 0)
                            {
                                i = inst.next;
                                continue;
                            }
                            let index = inst.op == Opcode::Index
                                && Self::resolve_alias(alias.as_slice(), inst.ops[0]).kind
                                    != ValueKind::Symbol;
                            let bytes = if index {
                                crate::compat::cpp_try!(value_bytes(inst.r#type))
                            } else {
                                0
                            };
                            let mut check = |v: Value, position: u32| {
                                let Some(ri) = resolve_temp(temps, alias, v) else {
                                    return;
                                };
                                if state_slice[ri] != 1 {
                                    return;
                                }
                                let width = if factor_slice[ri] != 0 {
                                    bytes == 1
                                } else {
                                    bytes == 1 || bytes == 2 || bytes == 4 || bytes == 8
                                };
                                let scaling = factor_slice[ri] == 0
                                    && inst.op == Opcode::Binary
                                    && temps.next_link(inst.result).is_some_and(|res| {
                                        factor_slice[res] != 0
                                            && source_slice[res] == Value::temp(ri.raw())
                                    });
                                if !scaling
                                    && !(width
                                        && position == 1
                                        && v.kind == ValueKind::Temp
                                        && v.index == ri.raw())
                                {
                                    state_slice[ri] = 2;
                                }
                            };
                            if inst.op == Opcode::Phi {
                                let mut k = 1u32;
                                while k < inst.extra_count {
                                    check(
                                        body.operands[inst.extra_first.wrapping_add(k) as usize],
                                        0,
                                    );
                                    k = k.wrapping_add(2);
                                }
                                i = inst.next;
                                continue;
                            }
                            if inst.op == Opcode::Index {
                                check(inst.ops[0], 0);
                                check(inst.ops[1], 1);
                                i = inst.next;
                                continue;
                            }
                            super::super::operand_roles_h::for_each_operand(body, inst, |v, _| {
                                check(v, 0);
                                Ok::<_, Error>(())
                            })?;
                            i = inst.next;
                        }
                    }
                }
                let constant = |this: &Self, m: u32| {
                    let def = &body.instructions[body.temps[m as usize].def as usize];
                    let k = this.resolve(def.ops[1]);
                    if k.kind == ValueKind::Integer {
                        k
                    } else {
                        this.resolve(def.ops[0])
                    }
                };
                let multiplier = |this: &Self, m: u32| {
                    let k = constant(this, m);
                    if BinaryOp(body.instructions[body.temps[m as usize].def as usize].sub)
                        == BinaryOp::Shl
                    {
                        1u64 << this.literal(k).low
                    } else {
                        this.literal(k).low
                    }
                };
                for &m in &candidates {
                    let m = m as usize;
                    if factor[m] != 0
                        && state[source[m].index as usize] == 1
                        && factor[source[m].index as usize] == 0
                        && (state[m] != 1 || multiplier(self, m as u32) != factor[m])
                    {
                        state[source[m].index as usize] = 2;
                    }
                }
                for &m in &candidates {
                    let m = m as usize;
                    if state[m] != 1 || factor[m] != 0 {
                        continue;
                    }
                    let c = self.literal(constant(self, m as u32)).low as i64 as i32;
                    if self.state_.shift_of_.is_empty() {
                        crate::compat::cpp_try!(vector::assign(
                            &mut self.state_.shift_of_,
                            self.state_.temps_.len(),
                            0,
                        ));
                    }
                    self.state_.shift_of_[m] =
                        if BinaryOp(body.instructions[body.temps[m].def as usize].sub)
                            == BinaryOp::Sub
                        {
                            c.wrapping_neg()
                        } else {
                            c
                        };
                    self.state_.alias_[m] = source[m];
                    self.state_.temps_[m].flags |= TF_ALIAS;
                }
                for &m in &candidates {
                    let m = m as usize;
                    if state[m] != 1 || factor[m] == 0 {
                        continue;
                    }
                    self.state_.scale_of_[m] = factor[m] as u8;
                    if multiplier(self, m as u32) != factor[m] {
                        continue;
                    }
                    self.state_.alias_[m] = source[m];
                    self.state_.temps_[m].flags |= TF_ALIAS;
                    if !self.state_.shift_of_.is_empty()
                        && self.state_.temps_[source[m].index as usize].flags & TF_ALIAS != 0
                    {
                        self.state_.shift_of_[m] = self.state_.shift_of_[source[m].index as usize]
                            .wrapping_mul(factor[m] as i32);
                    }
                }
                Ok(())
            },
        )
    }

    fn collect_scaled_offsets<'i>(
        &mut self,
        insts: IndexSpace<'i>,
        body_insts: &DenseSlice<'i, '_, Instruction>,
        state: &mut [u8],
        source: &mut [Value],
        factor: &mut [u64],
        candidates: &mut Vec<u32>,
    ) -> Result<(), Error> {
        crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, _| {
            let inst = &body_insts[id];
            let kind = inst.r#type.kind();
            let wide = kind == TypeKind::I64 || kind == TypeKind::Ptr;
            let word = (kind == TypeKind::I32 || kind == TypeKind::U32)
                && inst.flags & IF_NO_WRAP != 0
                && !this.low_read(inst.result);
            if this.state_.marks_[id.usize()] & IM_DEAD != 0
                || inst.op != Opcode::Binary
                || inst.result == kNoId
                || this.state_.temps_[inst.result as usize].flags & TF_ALIAS != 0
                || (!wide && !word)
            {
                return Ok::<_, Error>(());
            }
            let op = BinaryOp(inst.sub);
            let mut x = this.resolve(inst.ops[0]);
            let mut k = this.resolve(inst.ops[1]);
            if (op == BinaryOp::Mul || op == BinaryOp::Add) && x.kind == ValueKind::Integer {
                std::mem::swap(&mut x, &mut k);
            }
            if x.kind != ValueKind::Temp || k.kind != ValueKind::Integer {
                return Ok(());
            }
            if op == BinaryOp::Add || op == BinaryOp::Sub {
                let bits = this.literal(k).low;
                let c = match kind {
                    TypeKind::I32 => bits as i32 as i64,
                    TypeKind::U32 => bits as u32 as i64,
                    _ => bits as i64,
                };
                if !(-kShiftLimit..=kShiftLimit).contains(&c) {
                    return Ok(());
                }
                state[inst.result as usize] = 1;
                source[inst.result as usize] = x;
                crate::compat::cpp_try!(vector::push(candidates, inst.result));
                return Ok(());
            }
            if !wide || (op != BinaryOp::Mul && op != BinaryOp::Shl) || this.literal(k).high != 0 {
                return Ok(());
            }
            let K = if op == BinaryOp::Shl {
                if this.literal(k).low < 7 {
                    1u64 << this.literal(k).low
                } else {
                    0
                }
            } else {
                this.literal(k).low
            };
            if !(2..=72).contains(&K) {
                return Ok(());
            }
            let mut scale = 0u8;
            let mut s = 8u8;
            while s >= 2 && scale == 0 {
                let c = if K % s as u64 == 0 { K / s as u64 } else { 0 };
                if c == 1 || c == 2 || c == 3 || c == 4 || c == 5 || c == 8 || c == 9 {
                    scale = s;
                }
                s /= 2;
            }
            if scale == 0 {
                return Ok(());
            }
            state[inst.result as usize] = 1;
            source[inst.result as usize] = x;
            factor[inst.result as usize] = scale as u64;
            crate::compat::cpp_try!(vector::push(candidates, inst.result));
            Ok(())
        }));

        Ok(())
    }
}
