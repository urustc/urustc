use super::*;
impl<'a, 'ctx> Simplifier<'a, 'ctx> {
    pub(super) fn float_bound_facts(
        &mut self,
        test: &Instruction,
        taken: bool,
    ) -> Result<(), BadAlloc> {
        let mut pred = ComparePredicate(test.sub);
        if !taken {
            pred = match pred {
                ComparePredicate::Ult => ComparePredicate::Ge,
                ComparePredicate::Ule => ComparePredicate::Gt,
                ComparePredicate::Ugt => ComparePredicate::Le,
                ComparePredicate::Uge => ComparePredicate::Lt,
                _ => return Ok(()),
            };
        }
        let (s, k) = if pred == ComparePredicate::Lt || pred == ComparePredicate::Le {
            (test.ops[0], test.ops[1])
        } else if pred == ComparePredicate::Gt || pred == ComparePredicate::Ge {
            (test.ops[1], test.ops[0])
        } else {
            return Ok(());
        };
        if !self.finite(k) || !k.is(ValueKind::Float) {
            return Ok(());
        }
        let square = {
            #[inline(always)]
            |v| -> Option<Instruction> {
                let def = self.checked_producer(v);
                def.filter(|d| {
                    d.op == Opcode::Binary
                        && BinaryOp(d.sub) == BinaryOp::Mul
                        && d.ops[0] == d.ops[1]
                })
            }
        };
        let sum = self.checked_producer(s);
        let mut a = square(s);
        let mut b = None;
        if a.is_none()
            && let Some(sum) =
                sum.filter(|d| d.op == Opcode::Binary && BinaryOp(d.sub) == BinaryOp::Add)
        {
            a = square(sum.ops[0]);
            b = square(sum.ops[1]);
            if a.is_none() || b.is_none() {
                return Ok(());
            }
        }
        if a.is_none() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.mark_finite(s));
        for q in [a, b].into_iter().flatten() {
            crate::compat::cpp_try!(self.mark_finite(Value::temp(q.result)));
            crate::compat::cpp_try!(self.mark_finite(q.ops[0]));
        }
        Ok(())
    }
    pub(super) fn float_identity(&self, inst: &Instruction, out: &mut Value) -> bool {
        let kind = inst.r#type.kind();
        if kind != TypeKind::F32 && kind != TypeKind::F64 {
            return false;
        }
        let op = BinaryOp(inst.sub);
        let sign_kept = op == BinaryOp::Add || op == BinaryOp::Sub;
        let keeps = {
            #[inline(always)]
            |v: Value, sign: bool| {
                if !v.is(ValueKind::Float) || v.float_kind != kind {
                    return false;
                }
                let bits = self.body().literals[v.index as usize].low;
                if !sign_kept {
                    return bits
                        == if kind == TypeKind::F32 {
                            0x3f800000
                        } else {
                            0x3ff0000000000000
                        };
                }
                bits == if !sign {
                    0
                } else if kind == TypeKind::F32 {
                    0x80000000
                } else {
                    0x8000000000000000
                }
            }
        };
        let commutes = op == BinaryOp::Add || op == BinaryOp::Mul;
        if (op == BinaryOp::Mul || op == BinaryOp::Div || sign_kept)
            && keeps(inst.ops[1], op == BinaryOp::Add)
        {
            *out = inst.ops[0];
            return true;
        }
        if commutes && keeps(inst.ops[0], op == BinaryOp::Add) {
            *out = inst.ops[1];
            return true;
        }
        false
    }
    pub(super) fn low_lane_source(&mut self, mut v: Value, bytes: u32) -> Value {
        loop {
            let Some(def) = self.producer_view(v) else {
                return v;
            };
            if def.op != Opcode::Vector {
                return v;
            }
            let mut next = def.ops[0];
            match VectorOp(def.sub) {
                VectorOp::Fromf32 | VectorOp::Fromf64 | VectorOp::Fromi32 | VectorOp::Fromi64 => {
                    let to = lane_read(VectorOp(def.sub));
                    if bytes > lane_bytes_for_read(to) {
                        return v;
                    }
                    let Some(scalar) = self.producer_view(next) else {
                        return v;
                    };
                    if scalar.op != Opcode::Vector || VectorOp(scalar.sub) != to {
                        return v;
                    }
                    next = scalar.ops[0];
                }
                VectorOp::Shufpd => {
                    let mut selector = Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    };
                    if !literal_constant(self.body(), def.ops[2], &mut selector)
                        || selector.bits.low & 1 != 0
                    {
                        return v;
                    }
                }
                VectorOp::Unpcklps | VectorOp::Punpckldq => {
                    if bytes > 4 {
                        return v;
                    }
                }
                VectorOp::Unpcklpd | VectorOp::Movlhps | VectorOp::Punpcklqdq => {}
                _ => return v,
            }
            v = self.resolve(next);
        }
    }
    pub(super) fn vector_identity(
        &mut self,
        id: InstId,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let (op, mut ops) = {
            let inst = self.inst(id);
            (VectorOp(inst.sub), [inst.ops[0], inst.ops[1]])
        };
        if (op.0 >= VectorOp::Psllw.0 && op.0 <= VectorOp::Psllq.0)
            || (op.0 >= VectorOp::Psrlw.0 && op.0 <= VectorOp::Psrlq.0)
            || (op.0 >= VectorOp::Psraw.0 && op.0 <= VectorOp::Psrad.0)
        {
            let v = self.resolve(ops[1]);
            let count = self.producer(v);
            let mut bits = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            if let Some(count) = count
                && count.op == Opcode::Vector
                && matches!(VectorOp(count.sub), VectorOp::Fromi32 | VectorOp::Fromi64)
                && {
                    let amount = self.resolve(count.ops[0]);
                    literal_constant(self.body(), amount, &mut bits)
                }
                && bits.kind == ValueKind::Integer
            {
                let amount = if VectorOp(count.sub) == VectorOp::Fromi32 {
                    bits.bits.low & 0xffffffff
                } else {
                    bits.bits.low
                };
                let width = if op.0 <= VectorOp::Psllq.0 {
                    op.0 - VectorOp::Psllw.0
                } else if op.0 <= VectorOp::Psrlq.0 {
                    op.0 - VectorOp::Psrlw.0
                } else {
                    op.0 - VectorOp::Psraw.0
                };
                let limit = 16u64 << width;
                let arithmetic = op.0 >= VectorOp::Psraw.0;
                let base = if op.0 <= VectorOp::Psllq.0 {
                    VectorOp::Psllwi
                } else if op.0 <= VectorOp::Psrlq.0 {
                    VectorOp::Psrlwi
                } else {
                    VectorOp::Psrawi
                };
                let body = self.body_mut();
                let slot = body.instructions.get_mut(id as usize).must();
                slot.sub = if !arithmetic && amount >= limit {
                    VectorOp::Pzero.0
                } else {
                    base.0 + width
                };
                slot.ops[1] = Value::none();
                if !arithmetic && amount >= limit {
                    slot.ops[0] = Value::none();
                    slot.ops[2] = Value::none();
                } else {
                    let value = integer_value(
                        body,
                        Literal {
                            low: amount.min(limit - 1),
                            high: 0,
                        },
                    )?;
                    body.instructions.get_mut(id as usize).must().ops[2] = value;
                }
                self.changed = true;
                return Ok(false);
            }
        }
        match op {
            VectorOp::Tof32 | VectorOp::Tof64 | VectorOp::Toi32 | VectorOp::Toi64 => {
                let v = self.resolve(ops[0]);
                let source = self.low_lane_source(v, lane_bytes_for_read(op));
                if let Some(def) = self.producer(source)
                    && def.op == Opcode::Vector
                    && lane_read(VectorOp(def.sub)) == op
                {
                    *out = self.resolve(def.ops[0]);
                    return Ok(true);
                }
                if source != ops[0] {
                    self.inst_mut(id).ops[0] = source;
                    self.changed = true;
                }
                return Ok(false);
            }
            VectorOp::Unpcklpd
            | VectorOp::Unpcklps
            | VectorOp::Punpckldq
            | VectorOp::Punpcklqdq
            | VectorOp::Movlhps => {}
            _ => return Ok(false),
        }
        for (k, current) in ops.iter_mut().enumerate() {
            let v = self.resolve(*current);
            let source = self.low_lane_source(v, 8);
            if source != *current {
                self.inst_mut(id).ops[k] = source;
                *current = source;
                self.changed = true;
            }
        }
        let v = self.resolve(ops[1]);
        if op == VectorOp::Unpcklpd
            && let Some(high) = self.producer(v)
            && high.op == Opcode::Vector
            && VectorOp(high.sub) == VectorOp::Unpckhpd
        {
            let h0 = self.resolve(high.ops[0]);
            let h1 = self.resolve(high.ops[1]);
            if h0 == h1 {
                let slot = self.inst_mut(id);
                slot.sub = VectorOp::Shufpd.0;
                slot.ops[1] = h0;
                let v = crate::compat::cpp_try!(integer_value(
                    self.body_mut(),
                    Literal { low: 2, high: 0 },
                ));
                self.inst_mut(id).ops[2] = v;
                self.changed = true;
            }
        }
        Ok(false)
    }
    pub(super) fn narrow_truncation(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        // Facts borrow only scratch fields. Publish even on allocation failure
        // so every source prefix, including literal-pool edits, is retained.
        if self.body().instructions[id as usize].op != Opcode::Convert || self.c.level < 1 {
            return Ok(false);
        }
        let mut inst = self.body().instructions[id as usize];
        let (body, uses, mut facts) = self.pattern_parts();
        let result = simplify_integer_conversion(body, uses, &mut facts, &mut inst);
        body.instructions[id as usize] = inst;
        result
    }
    pub(super) fn unsigned_division(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        // The source sub opcode publishes before fallible literal insertion,
        // the flags only afterward.
        let inst = *self.inst(id);
        if inst.op != Opcode::Binary
            || !inst.r#type.is_integer()
            || inst.r#type.kind() == TypeKind::I128
        {
            return Ok(false);
        }
        let op = BinaryOp(inst.sub);
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = c.bits;
        if (op != BinaryOp::Div && op != BinaryOp::Mod)
            || !self.constant(inst.ops[1], inst.r#type, &mut c)
            || !integer_bits(inst.r#type, &c, &mut bits)
            || bits.high != 0
            || bits.low < 2
            || (bits.low & bits.low.wrapping_sub(1)) != 0
        {
            return Ok(false);
        }
        let sign = 1u64 << (8 * storage_bytes(inst.r#type) - 1);
        if bits.low >= sign
            || (self.possible_bits(inst.ops[0], inst.r#type, 0) & sign != 0 && {
                let value = self.resolve(inst.ops[0]);
                !tested_not_negative(self.c, self.current_block, value)
            })
        {
            return Ok(false);
        }
        let mut shift = 0u32;
        while (1u64 << shift) != bits.low {
            shift = shift.wrapping_add(1);
        }
        let operand = Literal {
            low: if op == BinaryOp::Div {
                shift as u64
            } else {
                bits.low.wrapping_sub(1)
            },
            high: 0,
        };
        let body = self.body_mut();
        body.instructions.get_mut(id as usize).must().sub = if op == BinaryOp::Div {
            BinaryOp::UShr.0
        } else {
            BinaryOp::And.0
        };
        let v = crate::compat::cpp_try!(integer_value(body, operand));
        let slot = body.instructions.get_mut(id as usize).must();
        slot.ops[1] = v;
        slot.flags &= !(IF_EXACT.0 | IF_NO_WRAP.0);
        Ok(true)
    }
    pub(super) fn even_product_halved(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let inst = *self.inst(id);
        if inst.op != Opcode::Binary
            || BinaryOp(inst.sub) != BinaryOp::Div
            || !inst.r#type.is_integer()
            || inst.r#type.kind() == TypeKind::I128
        {
            return Ok(false);
        }
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = c.bits;
        if !self.constant(inst.ops[1], inst.r#type, &mut c)
            || !integer_bits(inst.r#type, &c, &mut bits)
            || bits.high != 0
            || bits.low != 2
        {
            return Ok(false);
        }
        let Some(product) = self.producer(inst.ops[0]) else {
            return Ok(false);
        };
        if product.op != Opcode::Binary
            || BinaryOp(product.sub) != BinaryOp::Mul
            || product.r#type != inst.r#type
        {
            return Ok(false);
        }
        let odd_step = {
            #[inline(always)]
            |of, from| {
                let Some(step) = self.producer(of) else {
                    return false;
                };
                if step.op != Opcode::Binary
                    || step.r#type != inst.r#type
                    || !matches!(BinaryOp(step.sub), BinaryOp::Add | BinaryOp::Sub)
                {
                    return false;
                }
                step.ops[0] == from
                    && step.ops[1].is(ValueKind::Integer)
                    && self.body().literals[step.ops[1].index as usize].low & 1 != 0
            }
        };
        if !odd_step(product.ops[0], product.ops[1]) && !odd_step(product.ops[1], product.ops[0]) {
            return Ok(false);
        }
        let body = self.body_mut();
        body.instructions.get_mut(id as usize).must().sub = BinaryOp::Shr.0;
        let v = crate::compat::cpp_try!(integer_value(body, Literal { low: 1, high: 0 },));
        let slot = body.instructions.get_mut(id as usize).must();
        slot.ops[1] = v;
        slot.flags = (slot.flags & !IF_NO_WRAP.0) | IF_EXACT.0;
        Ok(true)
    }
    pub(super) fn is_live_rotate(&mut self, def: &Instruction) -> bool {
        if (self.c.level < 3 && !self.c.float_selects)
            || def.op != Opcode::Binary
            || BinaryOp(def.sub) != BinaryOp::Or
            || !matches!(def.r#type.kind(), TypeKind::I64 | TypeKind::U32)
            || def.result == kNoId
            || (def.result as usize) >= self.uses.len()
            || self.uses[def.result as usize] <= 1
        {
            return false;
        }
        let width = u64::from(super::super::lowir_types_h::integer_bits(def.r#type.kind()));
        let mut shift = |v: Value, want: BinaryOp| -> Option<(Value, u64)> {
            if !v.is(ValueKind::Temp)
                || (v.index as usize) >= self.uses.len()
                || self.uses[v.index as usize] != 1
            {
                return None;
            }
            let d = self.checked_producer(v)?;
            if d.op != Opcode::Binary || BinaryOp(d.sub) != want || d.r#type != def.r#type {
                return None;
            }
            let mut c = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut bits = Literal { low: 0, high: 0 };
            if !self.constant(d.ops[1], def.r#type, &mut c)
                || !integer_bits(def.r#type, &c, &mut bits)
                || bits.high != 0
                || bits.low == 0
                || bits.low >= width
            {
                return None;
            }
            Some((self.resolve(d.ops[0]), bits.low))
        };
        for k in 0..2 {
            if let Some((xl, left)) = shift(def.ops[k], BinaryOp::Shl)
                && let Some((xr, right)) = shift(def.ops[1 - k], BinaryOp::UShr)
                && xl == xr
                && left.wrapping_add(right) == width
            {
                return true;
            }
        }
        false
    }
    #[inline(never)]
    pub(super) fn packed_part_candidate(&mut self, id: InstId, truncation: bool) -> bool {
        let inst = *self.inst(id);
        let t = if truncation {
            convert_source_type(&inst)
        } else {
            inst.r#type
        };
        if !t.is_integer() || !inst.r#type.is_integer() {
            return false;
        }
        let left = !truncation && BinaryOp(inst.sub) == BinaryOp::Shl;
        if t.kind() == TypeKind::I128 {
            if left {
                return false;
            }
            let mut changed = inst;
            let body = self.body_mut();
            let result = simplify_packed_wide_part(body, &mut changed, truncation);
            *body.instructions.get_mut(id as usize).must() = changed;
            return result;
        }
        let Some(def) = self.checked_producer(inst.ops[0]) else {
            return false;
        };
        if def.op != Opcode::Binary
            || BinaryOp(def.sub) != BinaryOp::Or
            || def.r#type != t
            || self.is_live_rotate(&def)
        {
            return false;
        }
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = c.bits;
        if !truncation
            && (!self.constant(inst.ops[1], t, &mut c)
                || !integer_bits(t, &c, &mut bits)
                || bits.high != 0
                || bits.low >= 8 * storage_bytes(t))
        {
            return false;
        }
        let narrow = (8 * storage_bytes(inst.r#type)) as u32;
        let kept = if truncation {
            if narrow >= 64 {
                u64::MAX
            } else {
                (1u64 << narrow) - 1
            }
        } else if left {
            // Only the low width - shift bits survive a left shift.
            u64::MAX >> (64 - narrow as u64 + bits.low)
        } else {
            u64::MAX << bits.low
        };
        for k in 0..2 {
            if self.possible_bits(def.ops[k], t, 0) & kept == 0 {
                self.inst_mut(id).ops[0] = def.ops[1 - k];
                return true;
            }
        }
        false
    }
    pub(super) fn in_slot(&self, a: Value, n: i64) -> bool {
        let at = locate(self.body(), a);
        if !at.known || !at.root.is(ValueKind::Slot) || at.offset < 0 {
            return false;
        }
        let size = storage_bytes(self.body().slots[at.root.index as usize].r#type);
        at.offset as u64 <= size && n as u64 <= size.wrapping_sub(at.offset as u64)
    }
    #[inline(always)]
    pub(super) fn expression_key(&self, inst: &Instruction) -> ExprKey {
        let t = scalar_operand_type(inst);
        ExprKey {
            op: inst.op.0,
            sub: if inst.op == Opcode::Index {
                0
            } else {
                inst.sub
            },
            r#type: type_bits(inst.r#type),
            immediate: inst.immediate as u64,
            a: self.key_of(inst.ops[0], t),
            b: self.key_of(inst.ops[1], t),
            c: self.key_of(inst.ops[2], t),
        }
    }
    pub(super) fn reuse_quotient(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        const kReach: u32 = 8;
        let seen = *self.inst(id);
        if seen.op != Opcode::Binary
            || seen.r#type.kind() == TypeKind::I128
            || seen.result == kNoId
            || !matches!(BinaryOp(seen.sub), BinaryOp::Mod | BinaryOp::UMod)
        {
            return Ok(false);
        }
        let mut divisor = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = Literal { low: 0, high: 0 };
        if BinaryOp(seen.sub) == BinaryOp::UMod
            && self.constant(seen.ops[1], seen.r#type, &mut divisor)
            && integer_bits(seen.r#type, &divisor, &mut bits)
            && bits.high == 0
            && bits.low != 0
            && bits.low & (bits.low - 1) == 0
        {
            return Ok(false);
        }
        let remainder = seen;
        let mut quotient = make_instruction(Opcode::Binary, remainder.r#type);
        quotient.sub = if BinaryOp(remainder.sub) == BinaryOp::Mod {
            BinaryOp::Div.0
        } else {
            BinaryOp::UDiv.0
        };
        quotient.ops[0] = remainder.ops[0];
        quotient.ops[1] = remainder.ops[1];
        quotient.location = remainder.location;
        let key = self.expression_key(&quotient);
        let mut q = Value::none();
        let entry = self.table.get(&key).copied();
        if let Some(entry) = entry
            && self.c.cfg.dominates(entry.block, block)
            && !(self.handler_reached[block as usize] != 0
                && self.first_opener[entry.block as usize] != kNoId
                && entry.ordinal >= self.first_opener[entry.block as usize])
        {
            q = Value::temp(entry.temp);
        }
        let mut later = if q.is(ValueKind::None) {
            self.computes(remainder.next, &quotient, &key, kReach)
        } else {
            kNoId
        };
        if q.is(ValueKind::None) && later == kNoId {
            let mut join = kNoId;
            later = self.quotient_block(block, &quotient, &key, &mut join);
            if later != kNoId
                && (!self.c.cfg.dominates(block, join)
                    || self.walked[join as usize] != 0
                    || !self.always_reaches(block, join)
                    || (self.handler_reached[join as usize] != 0
                        && self.first_opener[block as usize] != kNoId
                        && self.ordinal[id as usize] >= self.first_opener[block as usize]))
            {
                later = kNoId;
            }
        }
        if later != kNoId {
            let body = &mut *self.c.body;
            let at = append_instruction(&mut *body, quotient)?;
            let temp = append_temp(body, remainder.r#type, at)?;
            body.instructions[at as usize].result = temp;
            insert_after(body, block, *prev, at);
            *prev = at;
            q = Value::temp(temp);
            let available = Available {
                temp: q.index,
                block,
                ordinal: self.ordinal[id as usize],
            };
            if entry.is_some() {
                if let Some(slot) = self.table.find_mut(&key) {
                    *slot = available;
                }
            } else {
                self.table.insert(&key, &available)?;
            }
            let copy = &mut body.instructions[later as usize];
            copy.op = Opcode::Copy;
            copy.sub = 0;
            copy.flags = 0;
            copy.ops[0] = q;
            copy.ops[1] = Value::none();
            self.readers.edited(later)?;
        }
        if q.is(ValueKind::None) {
            return Ok(false);
        }
        let mut product = make_instruction(Opcode::Binary, remainder.r#type);
        product.sub = BinaryOp::Mul.0;
        product.ops[0] = q;
        product.ops[1] = remainder.ops[1];
        product.location = remainder.location;
        let body = self.body_mut();
        let at = append_instruction(&mut *body, product)?;
        let temp = append_temp(body, remainder.r#type, at)?;
        body.instructions[at as usize].result = temp;
        insert_after(body, block, *prev, at);
        *prev = at;
        let difference = &mut body.instructions[id as usize];
        difference.sub = BinaryOp::Sub.0;
        difference.ops[1] = Value::temp(temp);
        difference.flags = 0;
        self.grow_facts()?;
        Ok(true)
    }
    pub(super) fn index_openers(&mut self) -> Result<(), BadAlloc> {
        let c = &*self.c;
        let body = &*c.body;
        let cfg = &c.cfg;
        crate::compat::cpp_try!(vector::assign(
            &mut self.ordinal,
            body.instructions.len(),
            0
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.first_opener,
            cfg.block_count as usize,
            kNoId,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.handler_reached,
            cfg.block_count as usize,
            0,
        ));
        let mut work_buf = Vec::new();
        let ordinal_vec = &mut self.ordinal;
        let first_opener_vec = &mut self.first_opener;
        let handler_reached_vec = &mut self.handler_reached;
        IndexSpace::with2(
            cfg.block_count as usize,
            body.instructions.len(),
            |blks, insts| -> Result<(), BadAlloc> {
                let mut ordinals = insts.slice_mut(ordinal_vec);
                let mut first_opener = blks.slice_mut(first_opener_vec);
                let mut handler_reached = blks.slice_mut(handler_reached_vec);
                let flags = blks.slice(&cfg.flags);
                let blocks = blks.slice(&body.blocks);
                let instructions = insts.slice(&body.instructions);
                let mut work = blks.bounded_vec(&mut work_buf);
                for &b_raw in &body.layout {
                    let b = blks.expect(b_raw);
                    let f = flags[b];
                    if f & BF_EH != 0 {
                        let mut ordinal = 0u32;
                        let mut opener = kNoId;
                        let mut i = blocks[b].first;
                        while let Some(id) = insts.next_link(i) {
                            ordinals[id] = ordinal;
                            let inst = &instructions[id];
                            if (inst.op == Opcode::EhTry || inst.op == Opcode::EhCleanup)
                                && opener == kNoId
                            {
                                opener = ordinal;
                            }
                            ordinal = ordinal.wrapping_add(1);
                            i = inst.next;
                        }
                        if opener != kNoId {
                            first_opener[b] = opener;
                        }
                    }
                    if f & BF_HANDLER != 0 {
                        handler_reached[b] = 1;
                        crate::compat::cpp_try!(work.push(b));
                    }
                }
                if !work.is_empty() {
                    let succ = cfg.succ.bind(blks, blks);
                    let handler = cfg.handler.bind(blks, blks);
                    while let Some(b) = work.pop() {
                        for &s in succ.row(b) {
                            if handler_reached[s] == 0 {
                                handler_reached[s] = 1;
                                crate::compat::cpp_try!(work.push(s));
                            }
                        }
                        for &s in handler.row(b) {
                            if handler_reached[s] == 0 {
                                handler_reached[s] = 1;
                                crate::compat::cpp_try!(work.push(s));
                            }
                        }
                    }
                }
                Ok(())
            },
        )
    }
    pub(super) fn available_in(&self, temp: TempId, block: BlockId) -> bool {
        let body = self.body();
        if self.handler_reached[block as usize] == 0
            || temp < body.parameter_count
            || body.temps[temp as usize].def == kNoId
        {
            return true;
        }
        let def = body.temps[temp as usize].def;
        let at = if (def as usize) < self.c.block_of.len() {
            self.c.block_of[def as usize]
        } else {
            kNoId
        };
        at != kNoId
            && (self.first_opener[at as usize] == kNoId
                || self.ordinal[def as usize] < self.first_opener[at as usize])
    }
    #[inline]
    pub(super) fn resolve(&mut self, v: Value) -> Value {
        Self::resolve_replacements(&mut self.repl, v)
    }
    #[inline(always)]
    pub(super) fn resolve_replacements(repl: &mut [Value], v: Value) -> Value {
        if !v.is(ValueKind::Temp) {
            return v;
        }
        let Some(&next) = repl.get(v.index as usize) else {
            return v;
        };
        if next.is(ValueKind::None) {
            return v;
        }
        if !next.is(ValueKind::Temp) {
            return next;
        }
        Self::resolve_replacement_chain(repl, v, next)
    }
    #[inline(never)]
    pub(super) fn resolve_replacement_chain(
        repl: &mut [Value],
        mut v: Value,
        first: Value,
    ) -> Value {
        IndexSpace::with(repl.len(), |temps| {
            let mut repl = temps.slice_mut(repl);
            let Some(first_idx) = temps.get(first.index) else {
                return first;
            };
            let second = repl[first_idx];
            if second.is(ValueKind::None) {
                return first;
            }
            let mut r = second;
            while r.is(ValueKind::Temp) {
                let Some(idx) = temps.get(r.index) else {
                    break;
                };
                let next = repl[idx];
                if next.is(ValueKind::None) {
                    break;
                }
                r = next;
            }
            while v.is(ValueKind::Temp) {
                let Some(idx) = temps.get(v.index) else {
                    break;
                };
                let slot = &mut repl[idx];
                let next = *slot;
                if next.is(ValueKind::None) {
                    break;
                }
                *slot = r;
                v = next;
            }
            r
        })
    }
    pub(super) fn pattern_parts(&mut self) -> (&mut FunctionBody, &[u32], SimplifierFacts<'_>) {
        let symbol = self.c.symbol;
        let (program, body) = self.c.program_and_body_mut();
        (
            body,
            &self.uses,
            SimplifierFacts {
                repl: &mut self.repl,
                returned_powers: &mut self.returned_powers,
                returned_power_count: &mut self.returned_power_count,
                program,
                symbol,
            },
        )
    }
    #[inline(always)]
    pub(super) fn constant(&self, v: Value, _type: Type, out: &mut Constant) -> bool {
        literal_constant(self.body(), v, out)
    }
    #[inline(never)]
    pub(super) fn key_of(&self, v: Value, r#type: Type) -> OperandKey {
        let mut key = OperandKey {
            kind: v.kind.0,
            float_kind: 0,
            low: v.index as u64,
            high: 0,
        };
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if self.constant(v, r#type, &mut c) {
            key.float_kind = c.float_kind.0;
            let mut bits = c.bits;
            if c.kind == ValueKind::Integer {
                bits = normalize_integer(r#type, bits);
            }
            key.low = bits.low;
            key.high = bits.high;
        }
        key
    }
    pub(super) fn boolean(&self, v: Value, depth: u32) -> bool {
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if literal_constant(self.body(), v, &mut c) {
            return c.kind == ValueKind::Integer && c.bits.low <= 1 && c.bits.high == 0;
        }
        let Some(def) = self.producer_view(v) else {
            return false;
        };
        if depth > 3 {
            return false;
        }
        match def.op {
            Opcode::Compare => true,
            Opcode::Unary => UnaryOp(def.sub) == UnaryOp::Not,
            Opcode::Copy => def.r#type.is_integer() && self.boolean(def.ops[0], depth + 1),
            Opcode::Binary => {
                if def.r#type.is_integer() && BinaryOp(def.sub) == BinaryOp::And {
                    for k in 0..2 {
                        if literal_constant(self.body(), def.ops[k], &mut c)
                            && c.kind == ValueKind::Integer
                            && c.bits.low <= 1
                            && c.bits.high == 0
                        {
                            return true;
                        }
                    }
                }
                false
            }
            Opcode::Convert => {
                matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::Trunc)
                    && self.boolean(def.ops[0], depth.wrapping_add(1))
            }
            Opcode::Phi => {
                let mut k = 1u32;
                while k < def.extra_count {
                    let input = self.body().operands[def.extra_first.wrapping_add(k) as usize];
                    if !(input.is(ValueKind::Temp) && input.index == def.result)
                        && !self.boolean(input, depth.wrapping_add(1))
                    {
                        return false;
                    }
                    k = k.wrapping_add(2);
                }
                true
            }
            Opcode::Select => {
                def.r#type.is_integer()
                    && self.boolean(def.ops[1], depth + 1)
                    && self.boolean(def.ops[2], depth + 1)
            }
            _ => false,
        }
    }
    /// One temporary operand through the replacement and equality tables.
    /// `equal`, when lent, has exactly `repl.len()` entries.
    #[inline(always)]
    pub(super) fn substitute_temp_operand(
        repl: &mut [Value],
        equal: Option<&[Value]>,
        op: Value,
    ) -> Value {
        let idx = op.index as usize;
        let Some(&next) = repl.get(idx) else {
            return op;
        };
        let r = if next.is(ValueKind::None) {
            if let Some(equal) = equal
                && let Some(&eq) = equal.get(idx)
                && !eq.is(ValueKind::None)
            {
                return eq;
            }
            return op;
        } else if !next.is(ValueKind::Temp) {
            return next;
        } else {
            Self::resolve_replacement_chain(repl, op, next)
        };
        if let Some(equal) = equal
            && r.is(ValueKind::Temp)
            && let Some(&eq) = equal.get(r.index as usize)
            && !eq.is(ValueKind::None)
        {
            return eq;
        }
        r
    }
    /// Whether substitute_temp_operand would change `op`: a temporary with
    /// a replacement, or with an equality while the table is lent. For any
    /// other operand it returns the operand and touches nothing.
    #[inline(always)]
    pub(super) fn operand_pending(repl: &[Value], equal: Option<&[Value]>, op: Value) -> bool {
        if !op.is(ValueKind::Temp) {
            return false;
        }
        let idx = op.index as usize;
        match repl.get(idx) {
            None => false,
            Some(next) => {
                !next.is(ValueKind::None)
                    || equal.is_some_and(|equal| {
                        equal.get(idx).is_some_and(|eq| !eq.is(ValueKind::None))
                    })
            }
        }
    }
    /// operand_pending while no equality table is lent.
    #[inline(always)]
    pub(super) fn operand_replaced(repl: &[Value], op: Value) -> bool {
        op.is(ValueKind::Temp)
            && repl
                .get(op.index as usize)
                .is_some_and(|next| !next.is(ValueKind::None))
    }
    /// Whether substitute_candidate has anything to do for `inst`. A call
    /// through a temporary always goes to the outline, which also resolves
    /// the callee. Any other instruction goes only when the caller's own
    /// condition (`armed`) holds, and then only with extra operands or a
    /// fixed operand that the tables would change: the outline leaves every
    /// other instruction, and the pass's state, as they are. The tests are
    /// free of effects, and the commonest one to hold comes first.
    #[inline(always)]
    pub(super) fn substitute_pending(&self, inst: &Instruction, armed: bool) -> bool {
        if armed {
            if inst.extra_count != 0 {
                return true;
            }
            let repl = self.repl.as_slice();
            let pending = if self.equal_count == 0 {
                // No equality is recorded, so none is lent.
                Self::operand_replaced(repl, inst.ops[0])
                    || Self::operand_replaced(repl, inst.ops[1])
                    || Self::operand_replaced(repl, inst.ops[2])
            } else {
                let equal = Self::equal_view(&self.equal, self.equal_count, repl.len());
                Self::operand_pending(repl, equal, inst.ops[0])
                    || Self::operand_pending(repl, equal, inst.ops[1])
                    || Self::operand_pending(repl, equal, inst.ops[2])
            };
            if pending {
                return true;
            }
        }
        inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Temp)
    }
    /// The equality table as substitute_temp_operand takes it: lent only
    /// while an edge equality is recorded, cut to the replacement table.
    #[inline(always)]
    pub(super) fn equal_view(equal: &[Value], equal_count: u32, temps: usize) -> Option<&[Value]> {
        if equal_count != 0 {
            equal.get(..temps)
        } else {
            None
        }
    }
    /// The fixed operands from `first` on and the extra operands of one
    /// instruction slot.
    #[inline(always)]
    pub(super) fn substitute_operands(
        inst: &mut Instruction,
        operands: &mut [Value],
        repl: &mut [Value],
        equal: Option<&[Value]>,
        edited: &mut bool,
        changed: &mut bool,
        callee_done: bool,
    ) {
        let mut did_edit = *edited;
        if !callee_done {
            let op0 = inst.ops[0];
            if op0.is(ValueKind::Temp) {
                let r = Self::substitute_temp_operand(repl, equal, op0);
                did_edit = did_edit || op0 != r;
                let op = inst.op;
                if r.is_literal() && (op == Opcode::Branch || op == Opcode::Switch) {
                    *changed = true;
                }
                inst.ops[0] = r;
            }
        }
        let op1 = inst.ops[1];
        if op1.is(ValueKind::Temp) {
            let r = Self::substitute_temp_operand(repl, equal, op1);
            did_edit = did_edit || op1 != r;
            inst.ops[1] = r;
        }
        let op2 = inst.ops[2];
        if op2.is(ValueKind::Temp) {
            let r = Self::substitute_temp_operand(repl, equal, op2);
            did_edit = did_edit || op2 != r;
            inst.ops[2] = r;
        }
        if inst.extra_count != 0 {
            let start = inst.extra_first as usize;
            let end = start + inst.extra_count as usize;
            if let Some(extra) = operands.get_mut(start..end) {
                for slot in extra {
                    let was = *slot;
                    if was.is(ValueKind::Temp) {
                        let v = Self::substitute_temp_operand(repl, equal, was);
                        *slot = v;
                        did_edit = did_edit || was != v;
                    }
                }
            }
        }
        *edited = did_edit;
    }
    #[inline(never)]
    pub(super) fn substitute_candidate(&mut self, id: InstId) {
        let body = &mut *self.c.body;
        let Some(inst) = body.instructions.get_mut(id as usize) else {
            return;
        };
        if inst.op == Opcode::Call && inst.ops[0].is(ValueKind::Temp) {
            return self.substitute_call_candidate(id);
        }
        let equal = Self::equal_view(&self.equal, self.equal_count, self.repl.len());
        Self::substitute_operands(
            inst,
            &mut body.operands,
            &mut self.repl,
            equal,
            &mut self.edited,
            &mut self.changed,
            false,
        );
    }
    /// substitute_candidate for a call through a temporary: the callee
    /// operand goes through substitute_call_target, the rest as usual.
    #[inline(never)]
    pub(super) fn substitute_call_candidate(&mut self, id: InstId) {
        let Some(inst) = self.c.body.instructions.get(id as usize) else {
            return;
        };
        let (flags, op0) = (inst.flags, inst.ops[0]);
        let r = Self::resolve_replacements(&mut self.repl, op0);
        if let Some(target) = self.substitute_call_target(flags, r) {
            self.edited = self.edited || op0 != target;
            if let Some(inst) = self.c.body.instructions.get_mut(id as usize) {
                inst.ops[0] = target;
            }
        }
        if !self.has_replacements && self.equal_count == 0 {
            return;
        }
        let body = &mut *self.c.body;
        let Some(inst) = body.instructions.get_mut(id as usize) else {
            return;
        };
        let equal = Self::equal_view(&self.equal, self.equal_count, self.repl.len());
        Self::substitute_operands(
            inst,
            &mut body.operands,
            &mut self.repl,
            equal,
            &mut self.edited,
            &mut self.changed,
            true,
        );
    }
    #[inline(never)]
    pub(super) fn substitute_call_target(&mut self, flags: u8, mut value: Value) -> Option<Value> {
        if value.is_literal() {
            self.has_literal_callees = true;
            return None;
        }
        // A temporary's initialized definition and a symbol's kind are only
        // read here.
        let body = self.body();
        if self.c.level >= 2 && value.is(ValueKind::Temp) {
            let id = body.temps[value.index as usize].def;
            if id != kNoId {
                let def = &body.instructions[id as usize];
                if def.op == Opcode::Addr
                    && def.ops[0].is(ValueKind::Symbol)
                    && is_function_kind(self.c.program().symbols[def.ops[0].index as usize].kind)
                    && flags & IF_SIGNATURE.0 != 0
                {
                    value = def.ops[0];
                }
            }
        }
        Some(value)
    }
    pub(super) fn materialize_callees(&mut self) -> Result<(), BadAlloc> {
        // Only copied ids and operands survive the instruction append.
        for at in 0..self.body().layout.len() {
            let block = self.body().layout[at];
            let mut prev = kNoId;
            let mut id = self.body().blocks[block as usize].first;
            while let Some(&call) = self.body().instructions.get(id as usize) {
                if call.op == Opcode::Call && call.ops[0].is(ValueKind::Temp) {
                    let address = self.resolve(call.ops[0]);
                    if address.is_literal() {
                        materialize_call_target(self.body_mut(), block, prev, id, address)?;
                        self.changed = true;
                    }
                }
                prev = id;
                id = self.inst(id).next;
            }
        }
        Ok(())
    }
    // Read the current instruction at its existing owner. Inserting the
    // resulting literal belongs to the caller after this borrow has ended.
    #[inline(always)]
    pub(super) fn fold(&self, inst: &Instruction) -> Result<Option<Constant>, BadAlloc> {
        if !inst.ops[0].is_literal() {
            return Ok(None);
        }
        self.fold_literal(inst)
    }
    #[inline(never)]
    pub(super) fn fold_literal(&self, inst: &Instruction) -> Result<Option<Constant>, BadAlloc> {
        let mut a = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut b = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut r = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let r#type = scalar_operand_type(inst);
        match inst.op {
            Opcode::Const => {
                if !self.constant(inst.ops[0], r#type, &mut a)
                    || !fold_copy(inst.r#type, &a, &mut r)
                {
                    return Ok(None);
                }
            }
            Opcode::Copy => {
                if !self.constant(inst.ops[0], r#type, &mut a)
                    || !fold_copy(inst.r#type, &a, &mut r)
                {
                    return Ok(None);
                }
            }
            Opcode::Unary => {
                if !self.constant(inst.ops[0], r#type, &mut a)
                    || !fold_unary(UnaryOp(inst.sub), inst.r#type, &a, &mut r)
                {
                    return Ok(None);
                }
            }
            Opcode::Binary => {
                if !self.constant(inst.ops[0], r#type, &mut a)
                    || !self.constant(inst.ops[1], r#type, &mut b)
                    || !crate::compat::cpp_try!(fold_binary(
                        BinaryOp(inst.sub),
                        inst.r#type,
                        &a,
                        &b,
                        &mut r
                    ))
                {
                    return Ok(None);
                }
            }
            Opcode::Compare => {
                if !self.constant(inst.ops[0], r#type, &mut a)
                    || !self.constant(inst.ops[1], r#type, &mut b)
                    || !crate::compat::cpp_try!(fold_compare(
                        ComparePredicate(inst.sub),
                        inst.r#type,
                        &a,
                        &b,
                        &mut r,
                    ))
                {
                    return Ok(None);
                }
            }
            Opcode::Convert => {
                if !self.constant(inst.ops[0], r#type, &mut a)
                    || !crate::compat::cpp_try!(fold_convert(
                        ConvertOp(inst.sub),
                        inst.r#type,
                        convert_source_type(inst),
                        &a,
                        &mut r,
                    ))
                {
                    return Ok(None);
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(r))
    }
    pub(super) fn select_phi(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        // Copy records, ids and the local pairs cross demands; graph slots are
        // indexed again after appending operands.
        let select = self.body().instructions[id as usize];
        if select.op != Opcode::Select
            || select.r#type.is_object()
            || self.handler_reached[block as usize] != 0
            || self.first_opener[block as usize] != kNoId
        {
            return Ok(false);
        }
        let Some(condition) = self.checked_producer(select.ops[0]) else {
            return Ok(false);
        };
        if condition.op != Opcode::Phi
            || !condition.r#type.is_integer()
            || condition.extra_count == 0
            || condition.extra_count > 16
            || self.body().temps[condition.result as usize].def as usize >= self.c.block_of.len()
            || self.c.block_of[self.body().temps[condition.result as usize].def as usize] != block
        {
            return Ok(false);
        }
        let mut pairs = Vec::new();
        for k in (0..condition.extra_count).step_by(2) {
            let pred = self.body().operands[(condition.extra_first + k) as usize].index;
            let mut input = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut normalized = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let operand = self.body().operands[(condition.extra_first + k + 1) as usize];
            let v = self.resolve(operand);
            if !literal_constant(self.body(), v, &mut input)
                || input.kind != ValueKind::Integer
                || !fold_copy(condition.r#type, &input, &mut normalized)
            {
                return Ok(false);
            }
            let mut value = select.ops[if normalized.bits.low | normalized.bits.high != 0 {
                1
            } else {
                2
            }];
            let definition = self.checked_producer(value);
            if definition.is_some()
                && (self.body().temps[value.index as usize].def as usize >= self.c.block_of.len()
                    || self.c.block_of[self.body().temps[value.index as usize].def as usize]
                        == kNoId)
            {
                return Ok(false);
            }
            if let Some(definition) = definition.filter(|d| {
                self.c.block_of[self.body().temps[d.result as usize].def as usize] == block
            }) {
                if definition.op != Opcode::Phi {
                    return Ok(false);
                }
                let incoming = phi_incoming(self.body(), &definition, pred);
                value = self.resolve(incoming);
            } else if value.is(ValueKind::Temp)
                && (!self.available_in(value.index, pred)
                    || (definition.is_some()
                        && !self.c.cfg.dominates(
                            self.c.block_of[self.body().temps[value.index as usize].def as usize],
                            pred,
                        )))
            {
                return Ok(false);
            }
            if value.is(ValueKind::None) {
                return Ok(false);
            }
            vector::push(&mut pairs, Value::block(pred))?;
            vector::push(&mut pairs, value)?;
        }
        let mut merged = make_instruction(Opcode::Phi, select.r#type);
        merged.result = select.result;
        merged.location = select.location;
        let body = &mut *self.c.body;
        merged.extra_first = append_operands(body, &pairs, pairs.len() as u32)?;
        merged.extra_count = pairs.len() as u32;
        for k in (1..pairs.len()).step_by(2) {
            if pairs[k].is(ValueKind::Temp) && self.uses[pairs[k].index as usize] != kManyReaders {
                self.uses[pairs[k].index as usize] =
                    self.uses[pairs[k].index as usize].wrapping_add(1);
            }
        }
        unlink_after(body, block, prev, id);
        body.instructions[id as usize] = merged;
        insert_after(body, block, kNoId, id);
        self.readers.edited(id)?;
        Ok(true)
    }
}
