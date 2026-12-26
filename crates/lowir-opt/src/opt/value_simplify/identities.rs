use super::*;
impl<'a, 'ctx> Simplifier<'a, 'ctx> {
    pub(super) fn select_equal_arm(&mut self, id: InstId) {
        // Only Copy producer records are retained, and the final field write
        // cannot relocate the graph.
        let inst = self.body().instructions[id as usize];
        if !(inst.r#type.is_integer() || inst.r#type.is_pointer()) {
            return;
        }
        let mut x = inst.ops[0];
        let mut value = Value::none();
        let mut arm = 2;
        if let Some(test) = self.checked_producer(x)
            && test.op == Opcode::Compare
            && test.r#type == inst.r#type
            && matches!(
                ComparePredicate(test.sub),
                ComparePredicate::Eq | ComparePredicate::Ne
            )
        {
            x = test.ops[0];
            value = test.ops[1];
            arm = if ComparePredicate(test.sub) == ComparePredicate::Eq {
                1
            } else {
                2
            };
        }
        if value.is(ValueKind::None)
            && (!x.is(ValueKind::Temp) || x.index >= self.body().parameter_count)
        {
            return;
        }
        if !x.is(ValueKind::Temp)
            || self.body().temps[x.index as usize].r#type != inst.r#type
            || !inst.ops[arm].is(ValueKind::Integer)
        {
            return;
        }
        let mut selected = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut compared = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if !self.constant(inst.ops[arm], inst.r#type, &mut selected)
            || (if value.is(ValueKind::None) {
                !is_integer(inst.r#type, &selected, 0)
            } else {
                !self.constant(value, inst.r#type, &mut compared)
                    || !same_constant(inst.r#type, &selected, &compared)
            })
        {
            return;
        }
        self.body_mut().instructions[id as usize].ops[arm] = x;
        if self.uses[x.index as usize] != kManyReaders {
            self.uses[x.index as usize] = self.uses[x.index as usize].wrapping_add(1);
        }
        self.changed = true;
    }
    pub(super) fn readonly_global_address(&mut self, id: InstId, target: SymbolId) -> bool {
        // Read-only metadata and Copy instruction fields end before the
        // replacement write. No growth occurs.
        if !is_global_kind(self.c.program().symbols[target as usize].kind) {
            return false;
        }
        let body = self.body_mut();
        let inst = body.instructions[id as usize];
        let mut addr = make_instruction(Opcode::Addr, body.pointer_type());
        addr.ops[0] = Value::symbol(target);
        addr.result = inst.result;
        addr.next = inst.next;
        addr.location = inst.location;
        body.instructions[id as usize] = addr;
        true
    }
    /// A field of a field: `trunc T (x >> a) >> b` is `trunc T (x >> (a + b))`
    /// when `x`, but for operands that give the outer field no bits, has none
    /// above it. The one shift then meets what placed the inner field in `x`.
    /// Without an outer shift, `x` is an `or` of what is placed in it.
    pub(super) fn read_nested_field(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let seen = self.body().instructions[id as usize];
        let inner = seen.r#type;
        let Some(cut) = self.checked_producer(seen.ops[0]) else {
            return Ok(false);
        };
        if cut.op != Opcode::Convert
            || ConvertOp(cut.sub) != ConvertOp::Trunc
            || !inner.is_integer()
            || matches!(inner.kind(), TypeKind::I1 | TypeKind::I128)
        {
            return Ok(false);
        }
        let outer = convert_source_type(&cut);
        let Some(read) = self.checked_producer(cut.ops[0]) else {
            return Ok(false);
        };
        if read.op != Opcode::Binary
            || !matches!(BinaryOp(read.sub), BinaryOp::UShr | BinaryOp::Or)
            || read.r#type != outer
            || !outer.is_integer()
            || outer.kind() == TypeKind::I128
        {
            return Ok(false);
        }
        let shifted = BinaryOp(read.sub) == BinaryOp::UShr;
        let (width, inner_width) = (8 * storage_bytes(outer), 8 * storage_bytes(inner));
        let count = |this: &Self, v: Value, ty: Type, width: u64| {
            let mut c = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut bits = c.bits;
            (this.constant(v, ty, &mut c)
                && integer_bits(ty, &c, &mut bits)
                && bits.high == 0
                && bits.low < width)
                .then_some(bits.low)
        };
        let outer_count = match shifted {
            true => count(self, read.ops[1], outer, width),
            false => Some(0),
        };
        let inner_count = count(self, seen.ops[1], inner, inner_width);
        let (Some(a), Some(b)) = (outer_count, inner_count) else {
            return Ok(false);
        };
        if self.turns(*prev, id, inner_width - b) {
            return Ok(false);
        }
        if a + inner_width > width {
            return Ok(false);
        }
        // The bits of the outer value that the result shows.
        let kept = (u64::MAX >> (64 - inner_width) << a) & (u64::MAX << (a + b));
        let (ir, _, mut facts) = self.pattern_parts();
        let whole = if shifted { read.ops[0] } else { cut.ops[0] };
        let input = projected_or_input(ir, &mut facts, whole, outer, kept);
        let above = u64::MAX.checked_shl((a + inner_width) as u32).unwrap_or(0);
        if self.possible_bits(input, outer, 0) & above != 0 {
            return Ok(false);
        }
        let amount = integer_constant(
            outer,
            Literal {
                low: a + b,
                high: 0,
            },
        );
        let mut shift = make_instruction(Opcode::Binary, outer);
        shift.location = seen.location;
        shift.sub = BinaryOp::UShr.0;
        shift.ops[0] = input;
        shift.ops[1] = self.literal(amount)?;
        let at = append_instruction(self.body_mut(), shift)?;
        let temp = append_temp(self.body_mut(), outer, at)?;
        self.c.body.instructions[at as usize].result = temp;
        insert_after(self.body_mut(), block, *prev, at);
        *prev = at;
        let result = &mut self.body_mut().instructions[id as usize];
        let mut narrow = cut;
        narrow.result = result.result;
        narrow.next = result.next;
        narrow.location = result.location;
        narrow.ops[0] = Value::temp(temp);
        *result = narrow;
        Ok(true)
    }
    /// Whether the right shift `id` is one half of a rotate: an instruction
    /// beside it shifts the same value left by the other `count` bits.
    fn turns(&self, prev: InstId, id: InstId, count: u64) -> bool {
        const NEAR: usize = 4;
        let body = self.body();
        let value = body.instructions[id as usize].ops[0];
        let other_half = |at: InstId| {
            body.instructions.get(at as usize).is_some_and(|shift| {
                shift.op == Opcode::Binary
                    && BinaryOp(shift.sub) == BinaryOp::Shl
                    && shift.ops[0] == value
                    && shift.ops[1].is(ValueKind::Integer)
                    && body.literals[shift.ops[1].index as usize].low == count
            })
        };
        let next = |at: &InstId| Some(body.instructions.get(*at as usize)?.next);
        other_half(prev)
            || std::iter::successors(next(&id), next)
                .take(NEAR)
                .any(other_half)
    }
    pub(super) fn project_or(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let seen = self.body().instructions[id as usize];
        let t = seen.r#type;
        if seen.op != Opcode::Binary
            || BinaryOp(seen.sub) != BinaryOp::UShr
            || !t.is_integer()
            || matches!(t.kind(), TypeKind::I1 | TypeKind::I128)
        {
            return Ok(false);
        }
        let Some(source) = self.checked_producer(seen.ops[0]) else {
            return Ok(false);
        };
        if source.op != Opcode::Copy
            && (source.op != Opcode::Binary || BinaryOp(source.sub) != BinaryOp::Or)
        {
            return Ok(false);
        }
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = Literal { low: 0, high: 0 };
        let width = (8 * storage_bytes(t)) as u32;
        if !self.constant(seen.ops[1], t, &mut c)
            || !integer_bits(t, &c, &mut bits)
            || bits.high != 0
            || bits.low == 0
            || bits.low >= width as u64
        {
            return Ok(false);
        }
        let right = bits.low as u32;
        let kept = u64::MAX << right;
        let (ir, _, mut facts) = self.pattern_parts();
        let input = projected_or_input(ir, &mut facts, seen.ops[0], t, kept);
        let projected = input != seen.ops[0];
        if !projected && (source.op != Opcode::Binary || source.r#type != t) {
            return Ok(false);
        }
        #[derive(Clone, Copy)]
        struct Part {
            value: Value,
            shift: u32,
            left: bool,
        }
        let mut parts = [Part {
            value: Value::none(),
            shift: 0,
            left: false,
        }; 8];
        let mut pending = [Value::none(); 8];
        pending[0] = input;
        let (mut pending_count, mut count, mut work, mut removed, mut created) =
            (1usize, 0usize, 0u32, 1u32, 0u32);
        while pending_count != 0 {
            work += 1;
            if work > 16 {
                break;
            }
            pending_count -= 1;
            let v = self.resolve(pending[pending_count]);
            let part_type = if v.is(ValueKind::Temp) {
                self.body().temps[v.index as usize].r#type
            } else {
                t
            };
            if !part_type.is_integer()
                || super::super::lowir_types_h::integer_bits(part_type.kind())
                    != super::super::lowir_types_h::integer_bits(t.kind())
            {
                return Ok(false);
            }
            if self.possible_bits(v, part_type, 0) & kept == 0 {
                continue;
            }
            let Some(def) = self.checked_producer(v) else {
                return Ok(false);
            };
            if def.op != Opcode::Binary || def.r#type != part_type {
                return Ok(false);
            }
            let unique =
                (def.result as usize) < self.uses.len() && self.uses[def.result as usize] == 1;
            if BinaryOp(def.sub) == BinaryOp::Or && unique && pending_count + 2 <= 8 {
                pending[pending_count] = def.ops[1];
                pending_count += 1;
                pending[pending_count] = def.ops[0];
                pending_count += 1;
                removed += 1;
                continue;
            }
            let mut shift = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut amount = Literal { low: 0, high: 0 };
            if BinaryOp(def.sub) != BinaryOp::Shl
                || count == 8
                || !self.constant(def.ops[1], part_type, &mut shift)
                || !integer_bits(part_type, &shift, &mut amount)
                || amount.high != 0
                || amount.low == 0
                || amount.low >= width as u64
                || self.possible_bits(def.ops[0], part_type, 0) >> (width as u64 - amount.low) != 0
            {
                return Ok(false);
            }
            let left = amount.low as u32;
            let by = left.abs_diff(right);
            parts[count] = Part {
                value: self.resolve(def.ops[0]),
                shift: by,
                left: left >= right,
            };
            count += 1;
            created += u32::from(by != 0);
            removed += u32::from(unique);
        }
        if pending_count != 0
            || count == 0
            || created + count as u32 - 1 > removed
            || (created + count as u32 - 1 == removed && !(projected && count == 1))
        {
            return Ok(false);
        }
        let location = seen.location;
        let mut value = Value::none();
        for part_facts in &parts[..count] {
            let mut part = part_facts.value;
            let mut inst = make_instruction(Opcode::Binary, t);
            inst.location = location;
            if part_facts.shift != 0 {
                inst.sub = if part_facts.left {
                    BinaryOp::Shl.0
                } else {
                    BinaryOp::UShr.0
                };
                inst.ops[0] = part;
                inst.ops[1] = self.literal(integer_constant(
                    t,
                    Literal {
                        low: part_facts.shift as u64,
                        high: 0,
                    },
                ))?;
                let at = append_instruction(self.body_mut(), inst)?;
                let temp = append_temp(self.body_mut(), t, at)?;
                self.c.body.instructions[at as usize].result = temp;
                insert_after(self.body_mut(), block, *prev, at);
                *prev = at;
                part = Value::temp(self.body().instructions[at as usize].result);
            }
            if value.is(ValueKind::None) {
                value = part;
            } else {
                inst.sub = BinaryOp::Or.0;
                inst.ops[0] = value;
                inst.ops[1] = part;
                let at = append_instruction(self.body_mut(), inst)?;
                let temp = append_temp(self.body_mut(), t, at)?;
                self.c.body.instructions[at as usize].result = temp;
                insert_after(self.body_mut(), block, *prev, at);
                *prev = at;
                value = Value::temp(self.body().instructions[at as usize].result);
            }
        }
        let result = &mut self.body_mut().instructions[id as usize];
        result.op = Opcode::Copy;
        result.sub = 0;
        result.ops[0] = value;
        result.ops[1] = Value::none();
        result.flags = 0;
        Ok(true)
    }
    pub(super) fn quotient_block(
        &mut self,
        block: BlockId,
        quotient: &Instruction,
        key: &ExprKey,
        join: &mut BlockId,
    ) -> InstId {
        // The graph and the body stay fixed during the bounded breadth-first
        // walk; computes changes only replacement scratch.
        const kJoinReach: u32 = 32;
        let mut order = [0; kRegion as usize];
        let mut count = 1;
        order[0] = block;
        let mut k = 0;
        while k < count {
            let b = order[k];
            let at = if k != 0 {
                let first = self.body().blocks[b as usize].first;
                self.computes(first, quotient, key, kJoinReach)
            } else {
                kNoId
            };
            if at != kNoId {
                *join = b;
                return at;
            }
            let cfg = &self.c.cfg;
            for e in cfg.succ.offsets()[b as usize]..cfg.succ.offsets()[b as usize + 1] {
                let s = cfg.succ.targets()[e as usize];
                if cfg.rpo_index[s as usize] == kNoId
                    || cfg.rpo_index[s as usize] <= cfg.rpo_index[b as usize]
                    || order[..count].contains(&s)
                {
                    continue;
                }
                if count == kRegion as usize {
                    return kNoId;
                }
                order[count] = s;
                count += 1;
            }
            k += 1;
        }
        kNoId
    }
    pub(super) fn always_reaches(&self, block: BlockId, target: BlockId) -> bool {
        // The initialized prefix of order is the source's twelve-block region.
        let cfg = &self.c.cfg;
        let body = self.body();
        let mut order = [0; kRegion as usize];
        let mut count = 1;
        order[0] = block;
        let mut k = 0;
        while k < count {
            let b = order[k];
            let last = body.blocks[b as usize].last;
            if cfg.succ_count(b) == 0
                && (last == kNoId || body.instructions[last as usize].op != Opcode::Unreachable)
            {
                return false;
            }
            for e in cfg.succ.offsets()[b as usize]..cfg.succ.offsets()[b as usize + 1] {
                let s = cfg.succ.targets()[e as usize];
                if s == target {
                    continue;
                }
                if cfg.rpo_index[s as usize] == kNoId
                    || cfg.rpo_index[s as usize] <= cfg.rpo_index[b as usize]
                {
                    return false;
                }
                if order[..count].contains(&s) {
                    continue;
                }
                if count == kRegion as usize {
                    return false;
                }
                order[count] = s;
                count += 1;
            }
            k += 1;
        }
        true
    }
    pub(super) fn same_value(&mut self, a: Value, b: Value, t: Type, depth: u32) -> bool {
        let a = self.resolve(a);
        let b = self.resolve(b);
        if self.key_of(a, t) == self.key_of(b, t) {
            return true;
        }
        if depth == 0 {
            return false;
        }
        let (Some(x), Some(y)) = (self.checked_producer(a), self.checked_producer(b)) else {
            return false;
        };
        if x.op != y.op
            || x.sub != y.sub
            || x.r#type != y.r#type
            || x.immediate != y.immediate
            || !is_pure(&x)
            || matches!(x.op, Opcode::Phi | Opcode::Const)
            || x.extra_count != 0
            || y.extra_count != 0
        {
            return false;
        }
        let operand = scalar_operand_type(&x);
        for i in 0..3 {
            if !self.same_value(x.ops[i], y.ops[i], operand, depth - 1) {
                return false;
            }
        }
        true
    }
    pub(super) fn computes(
        &mut self,
        mut from: InstId,
        quotient: &Instruction,
        key: &ExprKey,
        reach: u32,
    ) -> InstId {
        const kDepth: u32 = 2;
        let has_equal = self.equal_count != 0;
        let mut k = 0;
        while k < reach
            && let Some(&inst) = self.body().instructions.get(from as usize)
        {
            if inst.op == Opcode::Binary
                && inst.sub == quotient.sub
                && type_bits(inst.r#type) == key.r#type
                && inst.result != kNoId
            {
                let mut read = inst;
                debug_assert_eq!(read.extra_count, 0);
                for slot in &mut read.ops {
                    let operand = *slot;
                    if !operand.is(ValueKind::Temp) {
                        continue;
                    }
                    let mut r = self.resolve(operand);
                    if has_equal
                        && r.is(ValueKind::Temp)
                        && let Some(&equal) = self.equal.get(r.index as usize)
                        && !equal.is(ValueKind::None)
                    {
                        r = equal;
                    }
                    self.edited = self.edited || operand != r;
                    *slot = r;
                }
                if self.expression_key(&read) == *key
                    || (self.same_value(read.ops[0], quotient.ops[0], quotient.r#type, kDepth)
                        && self.same_value(read.ops[1], quotient.ops[1], quotient.r#type, kDepth))
                {
                    return from;
                }
            }
            from = inst.next;
            k += 1;
        }
        kNoId
    }
    fn select_tagged(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let seen = *self.inst(id);
        let Some((x, shift, bias)) = tagged_payload(self.body(), &seen) else {
            return Ok(false);
        };
        let add = self
            .producer_view(seen.ops[1])
            .expect("matched payload bias");
        if self.uses[add.result as usize] != 1 || self.uses[add.ops[0].index as usize] != 1 {
            return Ok(false);
        }
        // An arithmetic shift produces all ones for the tagged arm.
        let mut operands = [Value::none(); 3];
        for (i, (op, offset)) in [(BinaryOp::Shr, shift), (BinaryOp::Add, bias)]
            .into_iter()
            .enumerate()
        {
            let mut inst = make_instruction(Opcode::Binary, seen.r#type);
            inst.sub = op.0;
            inst.location = seen.location;
            inst.ops[0] = x;
            inst.ops[1] = self.literal(integer_constant(
                seen.r#type,
                Literal {
                    low: offset,
                    high: 0,
                },
            ))?;
            let at = append_instruction(self.body_mut(), inst)?;
            let temp = append_temp(self.body_mut(), seen.r#type, at)?;
            self.c.body.instructions[at as usize].result = temp;
            insert_after(self.body_mut(), block, *prev, at);
            *prev = at;
            operands[i] = Value::temp(temp);
        }
        let result = self.inst_mut(id);
        result.op = Opcode::Binary;
        result.sub = BinaryOp::And.0;
        result.flags = 0;
        result.ops = operands;
        self.grow_facts()?;
        Ok(true)
    }
    pub(super) fn shifted_truth_mask(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let seen = self.body().instructions[id as usize];
        if !matches!(seen.op, Opcode::Branch | Opcode::Select | Opcode::Compare) {
            return Ok(false);
        }
        let Some(mask) = self.checked_producer(seen.ops[0]) else {
            return Ok(false);
        };
        if mask.op != Opcode::Binary
            || BinaryOp(mask.sub) != BinaryOp::And
            || !mask.r#type.is_integer()
            || mask.r#type.kind() == TypeKind::I128
            || self.uses[mask.result as usize] != 1
        {
            return Ok(false);
        }
        if seen.op == Opcode::Select && self.select_tagged(block, prev, id)? {
            return Ok(true);
        }
        let t = mask.r#type;
        let mut zero = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if seen.op == Opcode::Compare
            && (seen.r#type != t
                || !matches!(
                    ComparePredicate(seen.sub),
                    ComparePredicate::Eq | ComparePredicate::Ne
                )
                || !self.constant(seen.ops[1], t, &mut zero)
                || !is_integer(t, &zero, 0))
        {
            return Ok(false);
        }
        for k in 0..2 {
            let Some(shift) = self.checked_producer(mask.ops[k]) else {
                continue;
            };
            if shift.op != Opcode::Binary
                || shift.r#type != t
                || self.uses[shift.result as usize] != 1
                || !matches!(BinaryOp(shift.sub), BinaryOp::Shr | BinaryOp::UShr)
            {
                continue;
            }
            let mut c = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut m = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut count = Literal { low: 0, high: 0 };
            let mut bits = Literal { low: 0, high: 0 };
            let width = super::super::lowir_types_h::integer_bits(t.kind());
            if !self.constant(shift.ops[1], t, &mut c)
                || !integer_bits(t, &c, &mut count)
                || count.high != 0
                || count.low == 0
                || count.low >= width as u64
                || !self.constant(mask.ops[1 - k], t, &mut m)
                || !integer_bits(t, &m, &mut bits)
                || bits.low == 0
                || bits.low >> (width as u64 - count.low) != 0
            {
                continue;
            }
            let mut direct = make_instruction(Opcode::Binary, t);
            direct.sub = BinaryOp::And.0;
            direct.ops[0] = shift.ops[0];
            direct.ops[1] = self.literal(integer_constant(
                t,
                Literal {
                    low: bits.low << count.low,
                    high: 0,
                },
            ))?;
            direct.location = mask.location;
            let at = append_instruction(self.body_mut(), direct)?;
            let temp = append_temp(self.body_mut(), t, at)?;
            self.body_mut().instructions[at as usize].result = temp;
            insert_after(self.body_mut(), block, *prev, at);
            *prev = at;
            self.body_mut().instructions[id as usize].ops[0] = Value::temp(temp);
            self.grow_facts()?;
            self.uses[temp as usize] = 1;
            if direct.ops[0].is(ValueKind::Temp)
                && self.uses[direct.ops[0].index as usize] != kManyReaders
            {
                self.uses[direct.ops[0].index as usize] =
                    self.uses[direct.ops[0].index as usize].wrapping_add(1);
            }
            return Ok(true);
        }
        Ok(false)
    }
    pub(super) fn identity(
        &mut self,
        id: InstId,
        out: &mut Value,
        before_fatal_exit: &mut dyn FnMut(),
    ) -> Result<bool, BadAlloc> {
        let inst = self.inst(id);
        match inst.op {
            Opcode::Select => {
                let mut condition = inst.ops[0];
                let yes = inst.ops[1];
                let no = inst.ops[2];
                if (self.c.level >= 3 || self.c.float_selects)
                    && let Some(def) = self.producer(condition)
                    && def.op == Opcode::Convert
                    && ConvertOp(def.sub) == ConvertOp::Trunc
                    && def.ops[0].is(ValueKind::Temp)
                {
                    let orig = convert_source_type(&def);
                    let narrow_bits = super::super::lowir_types_h::integer_bits(def.r#type.kind());
                    let orig_bits = super::super::lowir_types_h::integer_bits(orig.kind());
                    if orig.is_integer()
                        && narrow_bits > 0
                        && narrow_bits < orig_bits
                        && (32..=64).contains(&orig_bits)
                        && (self.possible_bits(def.ops[0], orig, 0) >> narrow_bits) == 0
                    {
                        let old = condition;
                        condition = def.ops[0];
                        self.inst_mut(id).ops[0] = condition;
                        if old.is(ValueKind::Temp)
                            && let Some(c) = self.uses.get_mut(old.index as usize)
                            && *c != kManyReaders
                            && *c != 0
                        {
                            *c -= 1;
                        }
                        if condition.is(ValueKind::Temp)
                            && let Some(c) = self.uses.get_mut(condition.index as usize)
                            && *c != kManyReaders
                        {
                            *c = c.wrapping_add(1);
                        }
                        self.changed = true;
                    }
                }
                if self.known_nonzero(condition) {
                    *out = yes;
                    return Ok(true);
                }
                let mut c = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                if literal_constant(&self.c.body, condition, &mut c) && c.kind == ValueKind::Integer
                {
                    *out = if c.bits.low | c.bits.high != 0 {
                        yes
                    } else {
                        no
                    };
                    return Ok(true);
                }
                self.select_equal_arm(id);
                let body = &*self.c.body;
                let inst = body.instructions.get(id as usize).must();
                if inst.ops[1] == inst.ops[2]
                    || same_literal(body, inst.r#type, inst.ops[1], inst.ops[2])
                {
                    *out = inst.ops[1];
                    return Ok(true);
                }
                Ok(false)
            }
            Opcode::Copy => {
                let (source, typ, flags) = (inst.ops[0], inst.r#type, inst.flags);
                if flags & IF_NONNULL.0 != 0 && !self.known_nonzero(source) {
                    return Ok(false);
                }
                if source.is(ValueKind::Temp)
                    && self.c.body.temps.get(source.index as usize).must().r#type == typ
                {
                    *out = source;
                    return Ok(true);
                }
                if let Some(retype) = self.producer_view(source)
                    && retype.op == Opcode::Copy
                    && retype.ops[0].is(ValueKind::Temp)
                    && (float_twins(retype.r#type, typ)
                        || (retype.r#type.is_integer() && typ.is_integer())
                        || (retype.r#type.is_pointer() && typ.kind() == TypeKind::I64)
                        || (retype.r#type.kind() == TypeKind::I64 && typ.is_pointer()))
                    && self
                        .c
                        .body
                        .temps
                        .get(retype.ops[0].index as usize)
                        .must()
                        .r#type
                        == typ
                {
                    *out = retype.ops[0];
                    return Ok(true);
                }
                let loaded = if source.is(ValueKind::Temp) {
                    source.index
                } else {
                    kNoId
                };
                let load = if loaded != kNoId
                    && (loaded as usize) < self.uses.len()
                    && self.uses[loaded as usize] == 1
                {
                    self.producer_view(source)
                } else {
                    None
                };
                let Some(load) = load else {
                    return Ok(false);
                };
                // The bits of a loaded float stay a copy: a target may have an
                // instruction for what follows, as for an absolute value.
                let same_class = typ.is_integer();
                let ok = load.op == Opcode::Load
                    && load.flags & IF_VOLATILE.0 == 0
                    && (same_class || matches!(typ.kind(), TypeKind::F32 | TypeKind::F64))
                    && load.r#type.is_integer()
                    && storage_bytes(load.r#type) == storage_bytes(typ)
                    && typ.kind() != TypeKind::I128
                    && load.r#type.kind() != TypeKind::I128;
                if !ok
                    || self.readers.readers(
                        &self.c.body,
                        &mut self.repl,
                        loaded,
                        id,
                        (self.current_block, &self.c.cfg),
                        (self.c.verify, before_fatal_exit),
                    )? != 1
                {
                    return Ok(false);
                }
                let body = &mut *self.c.body;
                let temp = body.temps.get_mut(loaded as usize).must();
                let def = temp.def;
                temp.r#type = typ;
                let load = body.instructions.get_mut(def as usize).must();
                load.r#type = typ;
                if !same_class {
                    // They are different types to a typed access.
                    load.flags &= !IF_TYPED.0;
                }
                self.uses[loaded as usize] = kManyReaders;
                *out = source;
                Ok(true)
            }
            Opcode::Index => {
                let word = Type::scalar(TypeKind::I64);
                let mut offset = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                let (op0, op1) = (inst.ops[0], inst.ops[1]);
                if op0.is(ValueKind::Temp)
                    && self
                        .c
                        .body
                        .temps
                        .get(op0.index as usize)
                        .must()
                        .r#type
                        .is_pointer()
                    && self.constant(op1, word, &mut offset)
                    && is_integer(word, &offset, 0)
                {
                    *out = op0;
                    return Ok(true);
                }
                if !op0.is(ValueKind::Integer)
                    || !fold_numeric_index(&self.c.body, inst, &mut offset)
                {
                    return Ok(false);
                }
                *out = self.literal(offset)?;
                Ok(true)
            }
            Opcode::Load => {
                let snapshot = *inst;
                self.readonly_load(&snapshot, out)
            }
            Opcode::Call => {
                if inst.ops[0].is(ValueKind::Symbol)
                    && inst.extra_count == 1
                    && inst.r#type.is_integer()
                {
                    let snapshot = *inst;
                    self.known_strlen(&snapshot, out)
                } else {
                    Ok(false)
                }
            }
            Opcode::Unary => {
                if self.c.level >= 2
                    && UnaryOp(inst.sub) == UnaryOp::CountTrailingZeros
                    && inst.r#type.is_integer()
                    && inst.r#type.kind() != TypeKind::I128
                {
                    let ty = inst.r#type;
                    let width = super::super::lowir_types_h::integer_bits(ty.kind());
                    let all = if width >= 64 {
                        u64::MAX
                    } else {
                        (1u64 << width) - 1
                    };
                    let old_src = inst.ops[0];
                    if let Some(or_def) = self.producer(old_src)
                        && or_def.op == Opcode::Binary
                        && BinaryOp(or_def.sub) == BinaryOp::Or
                        && or_def.r#type == ty
                    {
                        let mut c = Constant {
                            kind: ValueKind::None,
                            float_kind: TypeKind::Void,
                            bits: Literal { low: 0, high: 0 },
                        };
                        let mut bits = Literal { low: 0, high: 0 };
                        let mut narrowed = Value::none();
                        for side in 0..2 {
                            let v = or_def.ops[side];
                            let k = or_def.ops[1 - side];
                            if v.is(ValueKind::Temp)
                                && self.known_nonzero(v)
                                && self.constant(k, ty, &mut c)
                                && integer_bits(ty, &c, &mut bits)
                            {
                                let mask = bits.low & all;
                                if mask != 0
                                    && (self.possible_bits(v, ty, 0) >> mask.trailing_zeros()) <= 1
                                {
                                    narrowed = v;
                                    break;
                                }
                            }
                        }
                        if !narrowed.is(ValueKind::None) {
                            self.inst_mut(id).ops[0] = narrowed;
                            if old_src.is(ValueKind::Temp)
                                && let Some(u) = self.uses.get_mut(old_src.index as usize)
                                && *u != kManyReaders
                                && *u != 0
                            {
                                *u -= 1;
                            }
                            if let Some(u) = self.uses.get_mut(narrowed.index as usize)
                                && *u != kManyReaders
                            {
                                *u = u.wrapping_add(1);
                            }
                            self.changed = true;
                        }
                    }
                }
                Ok(false)
            }
            Opcode::Binary => {
                let snapshot = *inst;
                if self.binary_identity(&snapshot, out)? {
                    return Ok(true);
                }
                if self.c.level >= 2
                    && snapshot.r#type.is_pointer()
                    && BinaryOp(snapshot.sub) == BinaryOp::Sub
                    && snapshot.result != kNoId
                {
                    let peel_ptr_copy = |mut v: Value| {
                        for _ in 0..4 {
                            let Some(def) = self.producer_view(v) else {
                                break;
                            };
                            if def.op != Opcode::Copy || !def.r#type.is_pointer() {
                                break;
                            }
                            v = def.ops[0];
                        }
                        v
                    };
                    let lhs = peel_ptr_copy(snapshot.ops[0]);
                    let rhs = peel_ptr_copy(snapshot.ops[1]);
                    if let Some(idx) = self.producer_view(lhs)
                        && idx.op == Opcode::Index
                        && storage_bytes(idx.r#type) == 1
                        && peel_ptr_copy(idx.ops[0]) == rhs
                        && idx.ops[1].is(ValueKind::Temp)
                    {
                        let off = idx.ops[1];
                        let off_ty = self.c.body.temps[off.index as usize].r#type;
                        let res_ty = self.c.body.temps[snapshot.result as usize].r#type;
                        if off_ty == res_ty {
                            *out = off;
                            return Ok(true);
                        }
                        if (off_ty.is_integer() || off_ty.is_pointer())
                            && storage_bytes(off_ty) == storage_bytes(res_ty)
                        {
                            let old0 = snapshot.ops[0];
                            let old1 = snapshot.ops[1];
                            let slot = self.inst_mut(id);
                            slot.op = Opcode::Copy;
                            slot.sub = 0;
                            slot.r#type = res_ty;
                            slot.flags = 0;
                            slot.ops[0] = off;
                            slot.ops[1] = Value::none();
                            slot.ops[2] = Value::none();
                            for old in [old0, old1] {
                                if old.is(ValueKind::Temp)
                                    && let Some(u) = self.uses.get_mut(old.index as usize)
                                    && *u != kManyReaders
                                    && *u != 0
                                {
                                    *u -= 1;
                                }
                            }
                            if let Some(u) = self.uses.get_mut(off.index as usize)
                                && *u != kManyReaders
                            {
                                *u = u.wrapping_add(1);
                            }
                            self.changed = true;
                        }
                    }
                }
                Ok(false)
            }
            Opcode::Compare => self.compare_identity(id, out),
            Opcode::Convert => Ok(self.convert_identity(id, out)),
            Opcode::Vector => self.vector_identity(id, out),
            Opcode::Phi => {
                if fold_identical_phi(&self.c.body, inst, out) {
                    return Ok(true);
                }
                if inst.extra_count == 4 {
                    let snapshot = *inst;
                    self.select_identity(&snapshot, self.current_block, out)
                } else {
                    Ok(false)
                }
            }
            _ => Ok(false),
        }
    }
    pub(super) fn readonly_base(&self, address: Value, base: &mut Value, offset: &mut i64) -> bool {
        *base = address;
        *offset = 0;
        let mut step = 0;
        while step < 8 && base.is(ValueKind::Temp) {
            let Some(def) = self.producer_view(*base) else {
                return false;
            };
            if def.op == Opcode::Addr || (def.op == Opcode::Copy && def.r#type.is_pointer()) {
                *base = def.ops[0];
            } else if def.op == Opcode::Index && def.ops[1].is(ValueKind::Integer) {
                let low = self.c.body.literals[def.ops[1].index as usize].low;
                *offset = offset
                    .wrapping_add((low as i64).wrapping_mul(storage_bytes(def.r#type) as i64));
                *base = def.ops[0];
            } else {
                return false;
            }
            step += 1;
        }
        base.is(ValueKind::Symbol)
    }
    /// `inst` is the instruction at `id` as the caller has just read it.
    pub(super) fn readonly_table_address(
        &mut self,
        id: InstId,
        inst: Instruction,
    ) -> Result<bool, BadAlloc> {
        if inst.op != Opcode::Load || inst.flags & IF_VOLATILE.0 != 0 || !inst.r#type.is_pointer() {
            return Ok(false);
        }
        let mut base = Value::none();
        let mut offset = 0;
        let mut target = kNoId;
        let mut addend = 0;
        if !self.readonly_base(inst.ops[0], &mut base, &mut offset)
            || !read_readonly_address(
                self.c.program(),
                base.index,
                offset,
                self.c.unwritten().map(|v| v.as_slice()),
                &mut target,
                Some(&mut addend),
            )?
        {
            return Ok(false);
        }
        if addend == 0 {
            return Ok(self.readonly_global_address(id, target));
        }
        let slot = self.inst_mut(id);
        slot.op = Opcode::Index;
        slot.r#type = Type::scalar(TypeKind::I8);
        slot.sub = super::super::ir_symbol_model_h::IPK_NONE.0;
        slot.flags = 0;
        slot.set_index_bounds(IndexBounds::None);
        slot.ops[0] = Value::symbol(target);
        let value = crate::compat::cpp_try!(integer_value(
            self.body_mut(),
            Literal {
                low: addend as u64,
                high: if addend < 0 { u64::MAX } else { 0 },
            },
        ));
        self.inst_mut(id).ops[1] = value;
        Ok(true)
    }
    pub(super) fn readonly_load(
        &mut self,
        inst: &Instruction,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let kind = inst.r#type.kind();
        if inst.flags & IF_VOLATILE.0 != 0
            || !(inst.r#type.is_integer()
                || inst.r#type.is_pointer()
                || kind == TypeKind::F32
                || kind == TypeKind::F64)
        {
            return Ok(false);
        }
        let mut base = Value::none();
        let mut offset = 0;
        if !self.readonly_base(inst.ops[0], &mut base, &mut offset) {
            return Ok(false);
        }
        if inst.r#type.is_pointer() {
            let mut target = kNoId;
            if !read_readonly_address(
                self.c.program(),
                base.index,
                offset,
                self.c.unwritten().map(|v| v.as_slice()),
                &mut target,
                None,
            )? {
                return Ok(false);
            }
            *out = Value::symbol(target);
            return Ok(true);
        }
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if !base.is(ValueKind::Symbol)
            || !read_readonly_scalar(
                self.c.program(),
                base.index,
                offset,
                inst.r#type,
                &mut c,
                self.c.unwritten().map(|v| v.as_slice()),
            )?
        {
            return Ok(false);
        }
        *out = crate::compat::cpp_try!(self.literal(if c.kind == ValueKind::Float {
            c
        } else {
            integer_constant(inst.r#type, c.bits)
        }));
        Ok(true)
    }
    pub(super) fn known_strlen(
        &mut self,
        inst: &Instruction,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let program = self.c.program();
        if !inst.ops[0].is(ValueKind::Symbol)
            || inst.extra_count != 1
            || !inst.r#type.is_integer()
            || !program.strlen_function(inst.ops[0].index)
        {
            return Ok(false);
        }
        let mut v = *self.body().operands.get(inst.extra_first as usize).must();
        let mut step = 0;
        while step < 4 && v.is(ValueKind::Temp) {
            let Some(def) = self.producer(v) else {
                return Ok(false);
            };
            if !(def.op == Opcode::Addr || (def.op == Opcode::Copy && def.r#type.is_pointer())) {
                return Ok(false);
            }
            v = def.ops[0];
            step += 1;
        }
        if !v.is(ValueKind::Symbol) {
            return Ok(false);
        }
        let detail = program.symbols.get(v.index as usize).must().detail;
        let unwritten = self.c.unwritten().map(|v| v.as_slice());
        if !constant_contents(program, v.index, unwritten) {
            return Ok(false);
        }
        let g = &program.globals[detail as usize];
        if g.init != GlobalInit::Data || g.item_count > 4096 {
            return Ok(false);
        }
        let mut found = None;
        for k in 0..g.item_count {
            let item = &program.data_items[g.first_item.wrapping_add(k) as usize];
            let byte = item.kind == DataItemKind::Scalar
                && item.constant.kind == ValueKind::Integer
                && matches!(item.r#type.kind(), TypeKind::I8 | TypeKind::U8);
            if !byte && !(item.kind == DataItemKind::Zero && item.amount > 0) {
                return Ok(false);
            }
            if item.kind == DataItemKind::Zero || item.constant.bits.low & 0xff == 0 {
                found = Some(k);
                break;
            }
        }
        if let Some(k) = found {
            *out = crate::compat::cpp_try!(
                self.literal(integer_constant(inst.r#type, integer_literal(k as i64)))
            );
            return Ok(true);
        }
        Ok(false)
    }
    #[inline(never)]
    pub(super) fn merge_index_candidate(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let inst = *self.inst(id);
        let Some(def) = self.producer(inst.ops[0]) else {
            return Ok(false);
        };
        if def.op != Opcode::Index || !def.ops[1].is(ValueKind::Integer) {
            return Ok(false);
        }
        let inner = (self.body().literals[def.ops[1].index as usize].low as i64)
            .wrapping_mul(storage_bytes(def.r#type) as i64);
        let outer = (self.body().literals[inst.ops[1].index as usize].low as i64)
            .wrapping_mul(storage_bytes(inst.r#type) as i64);
        {
            let slot = self.inst_mut(id);
            slot.set_index_bounds(
                if inst.index_bounds() == IndexBounds::InBounds
                    && def.index_bounds() == IndexBounds::InBounds
                {
                    IndexBounds::InBounds
                } else {
                    IndexBounds::None
                },
            );
            slot.r#type = Type::scalar(TypeKind::I8);
            slot.ops[0] = def.ops[0];
        }
        let value = crate::compat::cpp_try!(integer_value(
            self.body_mut(),
            Literal {
                low: inner.wrapping_add(outer) as u64,
                high: if inner.wrapping_add(outer) < 0 {
                    u64::MAX
                } else {
                    0
                },
            },
        ));
        self.inst_mut(id).ops[1] = value;
        Ok(true)
    }
    pub(super) fn binary_identity(
        &mut self,
        inst: &Instruction,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        if inst.r#type.is_pointer() {
            if BinaryOp(inst.sub) != BinaryOp::Sub {
                return Ok(false);
            }
            let a = locate(self.body(), inst.ops[0]);
            let b = locate(self.body(), inst.ops[1]);
            let mut bytes = a.offset.wrapping_sub(b.offset);
            if !a.known
                || !b.known
                || a.root != b.root
                || !(a.root.is(ValueKind::Temp)
                    || a.root.is(ValueKind::Slot)
                    || a.root.is(ValueKind::Symbol))
            {
                let (ir, _, mut facts) = self.pattern_parts();
                if !index_difference(ir, &mut facts, inst, &mut bytes) {
                    return Ok(false);
                }
            }
            *out = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                Literal {
                    low: bytes as u64,
                    high: if bytes < 0 { u64::MAX } else { 0 },
                },
            ));
            return Ok(true);
        }
        if !inst.r#type.is_integer() {
            return Ok(self.float_identity(inst, out));
        }
        let r#type = inst.r#type;
        let op = BinaryOp(inst.sub);
        let x = inst.ops[0];
        let y = inst.ops[1];
        let mut cy = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let literal_y = self.constant(y, r#type, &mut cy);
        if literal_y && self.binary_literal_identity(inst, cy, out)? {
            return Ok(true);
        }
        if x == y && x.is(ValueKind::Temp) {
            if matches!(op, BinaryOp::And | BinaryOp::Or) {
                *out = x;
                return Ok(true);
            }
            if matches!(op, BinaryOp::Sub | BinaryOp::Xor) {
                *out = crate::compat::cpp_try!(
                    self.literal(integer_constant(r#type, Literal { low: 0, high: 0 }))
                );
                return Ok(true);
            }
        }
        let mut difference = 0;
        if op == BinaryOp::Sub {
            if let Some(add_def) = self.producer(x)
                && add_def.op == Opcode::Binary
                && BinaryOp(add_def.sub) == BinaryOp::Add
                && add_def.r#type == r#type
            {
                if add_def.ops[0] == y {
                    *out = add_def.ops[1];
                    return Ok(true);
                }
                if add_def.ops[1] == y {
                    *out = add_def.ops[0];
                    return Ok(true);
                }
            }
            if let Some(sub_def) = self.producer(y)
                && sub_def.op == Opcode::Binary
                && BinaryOp(sub_def.sub) == BinaryOp::Sub
                && sub_def.r#type == r#type
                && sub_def.ops[0] == x
            {
                // a - (a - b) == b in modular two's-complement arithmetic.
                *out = sub_def.ops[1];
                return Ok(true);
            }
            if storage_bytes(r#type) == u64::from(self.c.body.pointer_type().pointer_bytes())
                && let Some(cx) = self.producer(x)
                && let Some(cy) = self.producer(y)
                && cx.op == Opcode::Copy
                && cy.op == Opcode::Copy
                && cx.r#type == r#type
                && cy.r#type == r#type
                && let Some(idx) = self.producer(cx.ops[0])
                && idx.op == Opcode::Index
                && storage_bytes(idx.r#type) == 1
                && idx.ops[0] == cy.ops[0]
            {
                let off = idx.ops[1];
                if off.is(ValueKind::Integer)
                    || (off.is(ValueKind::Temp)
                        && self.c.body.temps[off.index as usize].r#type == r#type)
                {
                    *out = off;
                    return Ok(true);
                }
            }
            let (ir, _, mut facts) = self.pattern_parts();
            if affine_difference(ir, &mut facts, x, y, r#type, &mut difference) {
                *out = self.literal(integer_constant(
                    r#type,
                    Literal {
                        low: difference,
                        high: 0,
                    },
                ))?;
                return Ok(true);
            }
        }
        if op == BinaryOp::Or
            && r#type.kind() == TypeKind::I128
            && x.is(ValueKind::Temp)
            && y.is(ValueKind::Temp)
            && self.rejoined_halves(r#type, x, y, out)
        {
            return Ok(true);
        }
        self.binary_compare_identity(inst, out)
    }
    fn binary_compare_identity(
        &mut self,
        inst: &Instruction,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let r#type = inst.r#type;
        let op = BinaryOp(inst.sub);
        let x = inst.ops[0];
        let y = inst.ops[1];

        if self.c.level >= 2
            && matches!(op, BinaryOp::Or | BinaryOp::And)
            && x.is(ValueKind::Temp)
            && y.is(ValueKind::Temp)
        {
            let unwrap_cmp = |v: Value| -> Option<Instruction> {
                let d = self.producer(v)?;
                if d.op == Opcode::Compare {
                    return Some(d);
                }
                if d.op == Opcode::Convert
                    && matches!(ConvertOp(d.sub), ConvertOp::Trunc | ConvertOp::ZExt)
                    && let Some(inner) = self.producer(d.ops[0])
                {
                    if inner.op == Opcode::Compare {
                        return Some(inner);
                    }
                    if inner.op == Opcode::Convert
                        && ConvertOp(inner.sub) == ConvertOp::Trunc
                        && let Some(cmp) = self.producer(inner.ops[0])
                        && cmp.op == Opcode::Compare
                    {
                        return Some(cmp);
                    }
                }
                None
            };
            if let (Some(c1), Some(c2)) = (unwrap_cmp(x), unwrap_cmp(y))
                && c1.r#type == c2.r#type
                && !c1.r#type.is_float()
            {
                let (p1, p2_opt) = if c1.ops[0] == c2.ops[0] && c1.ops[1] == c2.ops[1] {
                    (ComparePredicate(c1.sub), Some(ComparePredicate(c2.sub)))
                } else if c1.ops[0] == c2.ops[1] && c1.ops[1] == c2.ops[0] {
                    (
                        ComparePredicate(c1.sub),
                        Some(swapped(ComparePredicate(c2.sub))),
                    )
                } else {
                    (ComparePredicate(c1.sub), None)
                };
                if let Some(p2) = p2_opt {
                    let mask_of = |p: ComparePredicate, signed: bool| -> u8 {
                        match (p, signed) {
                            (ComparePredicate::Eq, _) => 0b010,
                            (ComparePredicate::Ne, _) => 0b101,
                            (ComparePredicate::Lt, true) | (ComparePredicate::Ult, false) => 0b001,
                            (ComparePredicate::Le, true) | (ComparePredicate::Ule, false) => 0b011,
                            (ComparePredicate::Gt, true) | (ComparePredicate::Ugt, false) => 0b100,
                            (ComparePredicate::Ge, true) | (ComparePredicate::Uge, false) => 0b110,
                            _ => 0,
                        }
                    };
                    for signed in [false, true] {
                        let m1 = mask_of(p1, signed);
                        let m2 = mask_of(p2, signed);
                        if m1 != 0 && m2 != 0 {
                            let combined = if op == BinaryOp::Or { m1 | m2 } else { m1 & m2 };
                            if combined == 0 || combined == 7 {
                                *out = self.literal(integer_constant(
                                    r#type,
                                    Literal {
                                        low: u64::from(combined == 7),
                                        high: 0,
                                    },
                                ))?;
                                return Ok(true);
                            }
                            if combined == m1 {
                                *out = x;
                                return Ok(true);
                            }
                            if combined == m2 {
                                *out = y;
                                return Ok(true);
                            }
                            break;
                        }
                    }
                } else {
                    // Fold (v != 0) & (v == w) -> (v == w) and (v == 0) | (v != w) -> (v != w)
                    // when w is known nonzero (e.g. Option<&T> / NonNull equality).
                    let is_zero_val = |v: Value| -> bool {
                        v.is(ValueKind::Integer)
                            && self.body().literals[v.index as usize].low == 0
                            && self.body().literals[v.index as usize].high == 0
                    };
                    let zero_cmp = |c: &Instruction| -> Option<(Value, bool)> {
                        let is_eq = match ComparePredicate(c.sub) {
                            ComparePredicate::Eq => true,
                            ComparePredicate::Ne => false,
                            _ => return None,
                        };
                        if is_zero_val(c.ops[1]) {
                            Some((c.ops[0], is_eq))
                        } else if is_zero_val(c.ops[0]) {
                            Some((c.ops[1], is_eq))
                        } else {
                            None
                        }
                    };
                    let eq_other = |c: &Instruction, target: Value| -> Option<(Value, bool)> {
                        let is_eq = match ComparePredicate(c.sub) {
                            ComparePredicate::Eq => true,
                            ComparePredicate::Ne => false,
                            _ => return None,
                        };
                        if c.ops[0] == target {
                            Some((c.ops[1], is_eq))
                        } else if c.ops[1] == target {
                            Some((c.ops[0], is_eq))
                        } else {
                            None
                        }
                    };
                    for (zc, oc, o_val) in [(c1, c2, y), (c2, c1, x)] {
                        if let Some((v, z_is_eq)) = zero_cmp(&zc)
                            && let Some((w, o_is_eq)) = eq_other(&oc, v)
                            && self.known_nonzero(w)
                        {
                            if op == BinaryOp::And && !z_is_eq && o_is_eq {
                                *out = o_val;
                                return Ok(true);
                            }
                            if op == BinaryOp::Or && z_is_eq && !o_is_eq {
                                *out = o_val;
                                return Ok(true);
                            }
                        }
                    }
                }
            }
        }
        Ok(false)
    }
    fn binary_literal_identity(
        &mut self,
        inst: &Instruction,
        cy: Constant,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let r#type = inst.r#type;
        let op = BinaryOp(inst.sub);
        let x = inst.ops[0];
        let y = inst.ops[1];

        let mut bits = Literal { low: 0, high: 0 };
        let integral = integer_bits(r#type, &{ cy }, &mut bits);
        let zero = integral && bits.low == 0 && bits.high == 0;
        let one = integral && bits.low == 1 && bits.high == 0;
        if zero
            && matches!(
                op,
                BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Or
                    | BinaryOp::Xor
                    | BinaryOp::Shl
                    | BinaryOp::Shr
                    | BinaryOp::UShr
            )
        {
            *out = x;
            return Ok(true);
        }
        if one && matches!(op, BinaryOp::Mul | BinaryOp::Div | BinaryOp::UDiv) {
            *out = x;
            return Ok(true);
        }
        if op == BinaryOp::And && is_all_ones(r#type, &{ cy }) {
            *out = x;
            return Ok(true);
        }
        let up = if op == BinaryOp::UShr {
            self.producer(x)
        } else {
            None
        };
        let mut cu = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut by = Literal { low: 0, high: 0 };
        if let Some(up) = up
            && up.op == Opcode::Binary
            && BinaryOp(up.sub) == BinaryOp::Shl
            && up.r#type == r#type
            && integral
            && r#type.kind() != TypeKind::I128
            && self.constant(up.ops[1], r#type, &mut cu)
            && integer_bits(r#type, &cu, &mut by)
            && by.low == bits.low
            && by.high == bits.high
            && bits.high == 0
            && bits.low != 0
            && bits.low < 8 * storage_bytes(r#type)
            && up.ops[0].is(ValueKind::Temp)
            && (self.possible_bits(up.ops[0], r#type, 0) >> (8 * storage_bytes(r#type) - bits.low))
                == 0
        {
            *out = up.ops[0];
            return Ok(true);
        }
        if zero && matches!(op, BinaryOp::Mul | BinaryOp::And) {
            *out = crate::compat::cpp_try!(self.literal(integer_constant(r#type, cy.bits)));
            return Ok(true);
        }
        if op == BinaryOp::Or && is_all_ones(r#type, &{ cy }) {
            *out = y;
            return Ok(true);
        }
        if op == BinaryOp::And && integral && r#type.kind() != TypeKind::I128 {
            let possible = self.possible_bits(x, r#type, 0);
            if possible & !bits.low == 0 {
                *out = x;
                return Ok(true);
            }
            if possible & bits.low == 0 {
                *out = crate::compat::cpp_try!(
                    self.literal(integer_constant(r#type, Literal { low: 0, high: 0 }))
                );
                return Ok(true);
            }
            let value = self.producer(x);
            let mut known = Literal { low: 0, high: 0 };
            if value.is_some_and(|v| v.op == Opcode::Binary && v.sub == BinaryOp::Add.0)
                && crate::compat::cpp_try!(known_integer(
                    self.body(),
                    Value::temp(inst.result),
                    r#type,
                    &mut known,
                ))
            {
                *out = crate::compat::cpp_try!(self.literal(integer_constant(r#type, known)));
                return Ok(true);
            }
        }
        if matches!(
            op,
            BinaryOp::Div | BinaryOp::UDiv | BinaryOp::Mod | BinaryOp::UMod
        ) && integral
            && bits.high == 0
            && r#type.kind() != TypeKind::I128
            && (bits.low >> (8 * storage_bytes(r#type) - 1)) == 0
            && self.possible_bits(x, r#type, 0) < bits.low
        {
            *out = if op == BinaryOp::Div || op == BinaryOp::UDiv {
                crate::compat::cpp_try!(
                    self.literal(integer_constant(r#type, Literal { low: 0, high: 0 }))
                )
            } else {
                x
            };
            return Ok(true);
        }
        let ext = self.producer(x);
        if op == BinaryOp::UShr
            && let Some(ext) = ext
            && ext.op == Opcode::Convert
            && ConvertOp(ext.sub) == ConvertOp::ZExt
            && cy.bits.high == 0
            && cy.bits.low >= 8 * storage_bytes(convert_source_type(&ext))
            && cy.bits.low < 8 * storage_bytes(r#type)
            && convert_source_type(&ext).is_integer()
        {
            *out = crate::compat::cpp_try!(
                self.literal(integer_constant(r#type, Literal { low: 0, high: 0 }))
            );
            return Ok(true);
        }

        Ok(false)
    }
    fn rejoined_halves(&self, r#type: Type, x: Value, y: Value, out: &mut Value) -> bool {
        let strip_plain_copy = |mut v: Value| -> Value {
            for _ in 0..4 {
                let Some(d) = self.producer(v) else {
                    break;
                };
                if d.op == Opcode::Copy
                    && d.flags == 0
                    && storage_bytes(d.r#type) == 8
                    && d.ops[0].is(ValueKind::Temp)
                    && storage_bytes(self.c.body.temps[d.ops[0].index as usize].r#type) == 8
                {
                    v = d.ops[0];
                } else {
                    break;
                }
            }
            v
        };
        let wide_trunc_src = |v: Value| -> Option<Value> {
            let d = self.producer(strip_plain_copy(v))?;
            if d.op == Opcode::Convert
                && ConvertOp(d.sub) == ConvertOp::Trunc
                && storage_bytes(d.r#type) == 8
                && convert_source_type(&d).kind() == TypeKind::I128
            {
                Some(d.ops[0])
            } else {
                None
            }
        };
        for (lo_side, hi_side) in [(x, y), (y, x)] {
            let Some(lo_ext) = self.producer(lo_side) else {
                continue;
            };
            if lo_ext.op != Opcode::Convert
                || ConvertOp(lo_ext.sub) != ConvertOp::ZExt
                || storage_bytes(convert_source_type(&lo_ext)) != 8
            {
                continue;
            }
            let Some(orig) = wide_trunc_src(lo_ext.ops[0]) else {
                continue;
            };
            let Some(hi_shl) = self.producer(hi_side) else {
                continue;
            };
            let mut shift = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            if hi_shl.op != Opcode::Binary
                || BinaryOp(hi_shl.sub) != BinaryOp::Shl
                || !self.constant(hi_shl.ops[1], r#type, &mut shift)
                || shift.bits.high != 0
                || shift.bits.low != 64
            {
                continue;
            }
            let Some(hi_ext) = self.producer(hi_shl.ops[0]) else {
                continue;
            };
            if hi_ext.op != Opcode::Convert
                || ConvertOp(hi_ext.sub) != ConvertOp::ZExt
                || storage_bytes(convert_source_type(&hi_ext)) != 8
            {
                continue;
            }
            let Some(hi_ushr_val) = wide_trunc_src(hi_ext.ops[0]) else {
                continue;
            };
            let Some(hi_ushr) = self.producer(hi_ushr_val) else {
                continue;
            };
            let mut rshift = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            if hi_ushr.op == Opcode::Binary
                && BinaryOp(hi_ushr.sub) == BinaryOp::UShr
                && hi_ushr.ops[0] == orig
                && self.constant(hi_ushr.ops[1], r#type, &mut rshift)
                && rshift.bits.high == 0
                && rshift.bits.low == 64
            {
                *out = orig;
                return true;
            }
        }

        false
    }

    pub(super) fn combine_compare_logic(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let seen = self.body().instructions[id as usize];
        let op = BinaryOp(seen.sub);
        if self.c.level < 2
            || !seen.r#type.is_integer()
            || seen.r#type.kind() == TypeKind::I128
            || !matches!(op, BinaryOp::Or | BinaryOp::And)
            || !seen.ops[0].is(ValueKind::Temp)
            || !seen.ops[1].is(ValueKind::Temp)
        {
            return Ok(false);
        }
        let unwrap_cmp = |v: Value| -> Option<Instruction> {
            let d = self.producer(v)?;
            if d.op == Opcode::Compare {
                return Some(d);
            }
            if d.op == Opcode::Convert
                && matches!(ConvertOp(d.sub), ConvertOp::Trunc | ConvertOp::ZExt)
                && let Some(inner) = self.producer(d.ops[0])
            {
                if inner.op == Opcode::Compare {
                    return Some(inner);
                }
                if inner.op == Opcode::Convert
                    && ConvertOp(inner.sub) == ConvertOp::Trunc
                    && let Some(cmp) = self.producer(inner.ops[0])
                    && cmp.op == Opcode::Compare
                {
                    return Some(cmp);
                }
            }
            None
        };
        let (Some(c1), Some(c2)) = (unwrap_cmp(seen.ops[0]), unwrap_cmp(seen.ops[1])) else {
            return Ok(false);
        };
        // Fold branchless disjoint bitfield equality/inequality on a single integer word:
        //   ((x & m1) == b1) & ((x & m2) == b2) -> x == (b1 | b2) when m1|m2 == all_bits
        //   ((x & m1) != b1) | ((x & m2) != b2) -> x != (b1 | b2) when m1|m2 == all_bits
        if self.c.level >= 3
            && !c1.r#type.is_float()
            && !c2.r#type.is_float()
            && c1.r#type.is_integer()
            && c2.r#type.is_integer()
        {
            let target_pred = if op == BinaryOp::And {
                ComparePredicate::Eq
            } else {
                ComparePredicate::Ne
            };
            if ComparePredicate(c1.sub) == target_pred && ComparePredicate(c2.sub) == target_pred {
                let extract = |cmp: &Instruction| -> Option<(Value, Type, u64, u64)> {
                    let mut ty = cmp.r#type;
                    if storage_bytes(ty) > 8 || ty.kind() == TypeKind::I1 {
                        return None;
                    }
                    let all_of = |t: Type| u64::MAX >> (64 - 8 * storage_bytes(t));
                    let mut lit_c = Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    };
                    let (mut cur, mut bits) = if self.constant(cmp.ops[1], ty, &mut lit_c)
                        && lit_c.kind == ValueKind::Integer
                    {
                        (cmp.ops[0], lit_c.bits.low & all_of(ty))
                    } else if self.constant(cmp.ops[0], ty, &mut lit_c)
                        && lit_c.kind == ValueKind::Integer
                    {
                        (cmp.ops[1], lit_c.bits.low & all_of(ty))
                    } else {
                        return None;
                    };
                    let mut mask = all_of(ty);
                    for _ in 0..4 {
                        let Some(def) = self.producer(cur) else {
                            break;
                        };
                        match def.op {
                            // (A copy can also hold a float's bits.)
                            Opcode::Copy
                                if def.r#type == ty
                                    && def.ops[0].is(ValueKind::Temp)
                                    && self.body().temps[def.ops[0].index as usize]
                                        .r#type
                                        .is_integer() =>
                            {
                                cur = def.ops[0]
                            }
                            Opcode::Binary
                                if BinaryOp(def.sub) == BinaryOp::And && def.r#type == ty =>
                            {
                                let mut mc = Constant {
                                    kind: ValueKind::None,
                                    float_kind: TypeKind::Void,
                                    bits: Literal { low: 0, high: 0 },
                                };
                                if !self.constant(def.ops[1], ty, &mut mc)
                                    || mc.kind != ValueKind::Integer
                                {
                                    break;
                                }
                                let m = mc.bits.low & all_of(ty);
                                if m == 0 || (bits & !m) != 0 {
                                    return None;
                                }
                                mask &= m;
                                cur = def.ops[0];
                            }
                            Opcode::Convert if ConvertOp(def.sub) == ConvertOp::Trunc => {
                                let src_ty = convert_source_type(&def);
                                if !src_ty.is_integer()
                                    || storage_bytes(src_ty) > 8
                                    || storage_bytes(src_ty) <= storage_bytes(ty)
                                {
                                    break;
                                }
                                ty = src_ty;
                                cur = def.ops[0];
                            }
                            Opcode::Binary
                                if BinaryOp(def.sub) == BinaryOp::UShr && def.r#type == ty =>
                            {
                                let mut sc = Constant {
                                    kind: ValueKind::None,
                                    float_kind: TypeKind::Void,
                                    bits: Literal { low: 0, high: 0 },
                                };
                                if !self.constant(def.ops[1], ty, &mut sc)
                                    || sc.kind != ValueKind::Integer
                                {
                                    break;
                                }
                                let s = sc.bits.low;
                                let width = (8 * storage_bytes(ty)) as u64;
                                if s == 0 || s >= width {
                                    break;
                                }
                                let top_zero = all_of(ty) >> s;
                                if (bits & !top_zero) != 0 {
                                    return None;
                                }
                                mask = (mask & top_zero) << s;
                                bits <<= s;
                                cur = def.ops[0];
                            }
                            _ => break,
                        }
                    }
                    if !cur.is(ValueKind::Temp) || mask == 0 || mask == all_of(ty) {
                        return None;
                    }
                    Some((cur, ty, mask, bits))
                };
                if let (Some((r1, t1, m1, b1)), Some((r2, t2, m2, b2))) =
                    (extract(&c1), extract(&c2))
                    && r1 == r2
                    && t1 == t2
                    && (m1 & m2) == 0
                    && (m1 | m2) == (u64::MAX >> (64 - 8 * storage_bytes(t1)))
                {
                    let cbits = b1 | b2;
                    let lit_val = self.literal(integer_constant(
                        t1,
                        Literal {
                            low: cbits,
                            high: 0,
                        },
                    ))?;
                    for old in [seen.ops[0], seen.ops[1]] {
                        if old.is(ValueKind::Temp) && (old.index as usize) < self.uses.len() {
                            self.uses[old.index as usize] =
                                self.uses[old.index as usize].saturating_sub(1);
                        }
                    }
                    if r1.is(ValueKind::Temp) && (r1.index as usize) < self.uses.len() {
                        self.uses[r1.index as usize] =
                            self.uses[r1.index as usize].saturating_add(1);
                    }
                    if seen.r#type.kind() == TypeKind::I64 {
                        let slot = self.inst_mut(id);
                        slot.op = Opcode::Compare;
                        slot.sub = target_pred.0;
                        slot.r#type = t1;
                        slot.flags = 0;
                        slot.ops[0] = r1;
                        slot.ops[1] = lit_val;
                        return Ok(true);
                    }
                    let mut cmp = make_instruction(Opcode::Compare, t1);
                    cmp.sub = target_pred.0;
                    cmp.location = seen.location;
                    cmp.ops[0] = r1;
                    cmp.ops[1] = lit_val;
                    let cmp_id = append_instruction(self.body_mut(), cmp)?;
                    let cmp_temp =
                        append_temp(self.body_mut(), Type::scalar(TypeKind::I64), cmp_id)?;
                    self.c.body.instructions[cmp_id as usize].result = cmp_temp;
                    insert_after(self.body_mut(), block, *prev, cmp_id);
                    *prev = cmp_id;
                    let slot = self.inst_mut(id);
                    slot.op = Opcode::Convert;
                    slot.sub = ConvertOp::Trunc.0;
                    slot.flags = 0;
                    set_convert_source_type(slot, Type::scalar(TypeKind::I64));
                    slot.ops[0] = Value::temp(cmp_temp);
                    slot.ops[1] = Value::none();
                    self.grow_facts()?;
                    self.uses[cmp_temp as usize] = 1;
                    return Ok(true);
                }
            }
        }
        if c1.r#type != c2.r#type || c1.r#type.is_float() {
            return Ok(false);
        }
        let (p1, p2) = if c1.ops[0] == c2.ops[0] && c1.ops[1] == c2.ops[1] {
            (ComparePredicate(c1.sub), ComparePredicate(c2.sub))
        } else if c1.ops[0] == c2.ops[1] && c1.ops[1] == c2.ops[0] {
            (ComparePredicate(c1.sub), swapped(ComparePredicate(c2.sub)))
        } else {
            return Ok(false);
        };
        let mask_of = |p: ComparePredicate, signed: bool| -> u8 {
            match (p, signed) {
                (ComparePredicate::Eq, _) => 0b010,
                (ComparePredicate::Ne, _) => 0b101,
                (ComparePredicate::Lt, true) | (ComparePredicate::Ult, false) => 0b001,
                (ComparePredicate::Le, true) | (ComparePredicate::Ule, false) => 0b011,
                (ComparePredicate::Gt, true) | (ComparePredicate::Ugt, false) => 0b100,
                (ComparePredicate::Ge, true) | (ComparePredicate::Uge, false) => 0b110,
                _ => 0,
            }
        };
        let mut chosen: Option<ComparePredicate> = None;
        for signed in [false, true] {
            let m1 = mask_of(p1, signed);
            let m2 = mask_of(p2, signed);
            if m1 != 0 && m2 != 0 {
                let combined = if op == BinaryOp::Or { m1 | m2 } else { m1 & m2 };
                if combined == 0 || combined == 7 || combined == m1 || combined == m2 {
                    return Ok(false);
                }
                chosen = match (combined, signed) {
                    (0b010, _) => Some(ComparePredicate::Eq),
                    (0b101, _) => Some(ComparePredicate::Ne),
                    (0b001, true) => Some(ComparePredicate::Lt),
                    (0b001, false) => Some(ComparePredicate::Ult),
                    (0b011, true) => Some(ComparePredicate::Le),
                    (0b011, false) => Some(ComparePredicate::Ule),
                    (0b100, true) => Some(ComparePredicate::Gt),
                    (0b100, false) => Some(ComparePredicate::Ugt),
                    (0b110, true) => Some(ComparePredicate::Ge),
                    (0b110, false) => Some(ComparePredicate::Uge),
                    _ => None,
                };
                break;
            }
        }
        let Some(new_pred) = chosen else {
            return Ok(false);
        };
        let a = c1.ops[0];
        let b = c1.ops[1];
        for old in [seen.ops[0], seen.ops[1]] {
            if old.is(ValueKind::Temp) && (old.index as usize) < self.uses.len() {
                self.uses[old.index as usize] = self.uses[old.index as usize].saturating_sub(1);
            }
        }
        for opv in [a, b] {
            if opv.is(ValueKind::Temp) && (opv.index as usize) < self.uses.len() {
                self.uses[opv.index as usize] = self.uses[opv.index as usize].saturating_add(1);
            }
        }
        if seen.r#type.kind() == TypeKind::I64 {
            let slot = self.inst_mut(id);
            slot.op = Opcode::Compare;
            slot.sub = new_pred.0;
            slot.r#type = c1.r#type;
            slot.flags = 0;
            slot.ops[0] = a;
            slot.ops[1] = b;
            return Ok(true);
        }
        let mut cmp = make_instruction(Opcode::Compare, c1.r#type);
        cmp.sub = new_pred.0;
        cmp.location = seen.location;
        cmp.ops[0] = a;
        cmp.ops[1] = b;
        let cmp_id = append_instruction(self.body_mut(), cmp)?;
        let cmp_temp = append_temp(self.body_mut(), Type::scalar(TypeKind::I64), cmp_id)?;
        self.c.body.instructions[cmp_id as usize].result = cmp_temp;
        insert_after(self.body_mut(), block, *prev, cmp_id);
        *prev = cmp_id;
        let slot = self.inst_mut(id);
        slot.op = Opcode::Convert;
        slot.sub = ConvertOp::Trunc.0;
        slot.flags = 0;
        set_convert_source_type(slot, Type::scalar(TypeKind::I64));
        slot.ops[0] = Value::temp(cmp_temp);
        slot.ops[1] = Value::none();
        self.grow_facts()?;
        self.uses[cmp_temp as usize] = 1;
        Ok(true)
    }
    pub(super) fn edge_facts(&mut self, block: BlockId) -> Result<(), BadAlloc> {
        let (p, ops) = {
            let cfg = &self.c.cfg;
            let body = &*self.c.body;
            let preds = cfg.pred.row_slice(block);
            if preds.len() != 1 {
                return Ok(());
            }
            let p = *cfg.idom.get(block as usize).must();
            if preds[0] != p {
                return Ok(());
            }
            let t = body.blocks.get(p as usize).must().last;
            let Some(term) = body.instructions.get(t as usize) else {
                return Ok(());
            };
            if term.op != Opcode::Branch {
                return Ok(());
            }
            (p, term.ops)
        };
        if ops[1].index == ops[2].index {
            return Ok(());
        }
        let taken = ops[1].index == block;
        if self.drop_covered_test(p, block, taken)? {
            return Ok(());
        }
        let mark = {
            #[inline(always)]
            |this: &mut Self, mut v: Value| -> Result<(), BadAlloc> {
                for _ in 0..4 {
                    if !v.is(ValueKind::Temp) {
                        break;
                    }
                    if let Some(slot) = this.nonzero.get_mut(v.index as usize)
                        && *slot == 0
                    {
                        *slot = 1;
                        crate::compat::cpp_try!(vector::push(&mut this.nonzero_undo, v.index,));
                    }
                    let Some(d) = this.producer_view(v) else {
                        break;
                    };
                    if (d.op == Opcode::Convert
                        && matches!(
                            ConvertOp(d.sub),
                            ConvertOp::ZExt | ConvertOp::SExt | ConvertOp::Trunc
                        )
                        && d.r#type.is_integer()
                        && convert_source_type(d).is_integer())
                        || (d.op == Opcode::Copy
                            && (d.r#type.is_integer() || d.r#type.is_pointer()))
                    {
                        v = d.ops[0];
                    } else {
                        break;
                    }
                }
                Ok(())
            }
        };
        if taken {
            crate::compat::cpp_try!(mark(self, ops[0]));
        } else if ops[0].is(ValueKind::Temp)
            && self
                .equal
                .get(ops[0].index as usize)
                .is_some_and(|v| v.is(ValueKind::None))
            && !self
                .c
                .body
                .temps
                .get(ops[0].index as usize)
                .must()
                .r#type
                .is_float()
        {
            let zero = integer_value(&mut self.c.body, Literal { low: 0, high: 0 })?;
            self.equal[ops[0].index as usize] = zero;
            self.equal_count = self.equal_count.wrapping_add(1);
            vector::push(&mut self.equal_undo, ops[0].index)?;
        }
        let mut x = Value::none();
        let mut y = Value::none();
        if crate::compat::cpp_try!(self.edge_equality(p, block, &mut x, &mut y))
            && x.is(ValueKind::Temp)
            && y.is_literal()
            && let Some(slot) = self.equal.get_mut(x.index as usize)
            && slot.is(ValueKind::None)
        {
            *slot = y;
            self.equal_count = self.equal_count.wrapping_add(1);
            crate::compat::cpp_try!(vector::push(&mut self.equal_undo, x.index));
        }
        let Some(def) = self
            .producer_view(ops[0])
            .filter(|def| def.op == Opcode::Compare)
            .copied()
        else {
            return Ok(());
        };
        if def.r#type.is_float() {
            crate::compat::cpp_try!(self.float_bound_facts(&def, taken));
        }
        let mut zero = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if !(def.r#type.is_integer() || def.r#type.is_pointer()) {
            return Ok(());
        }
        let pred = ComparePredicate(def.sub);
        let eff = if taken { pred } else { inverted(pred) };
        if eff == ComparePredicate::Ugt {
            crate::compat::cpp_try!(mark(self, def.ops[0]));
        } else if eff == ComparePredicate::Ult {
            crate::compat::cpp_try!(mark(self, def.ops[1]));
        }
        if literal_constant(&self.c.body, def.ops[1], &mut zero) {
            if is_integer(def.r#type, &{ zero }, 0) && eff == ComparePredicate::Ne {
                crate::compat::cpp_try!(mark(self, def.ops[0]));
            }
            self.bound_at_edge(def.r#type, eff, def.ops[0], zero.bits.low)?;
        }
        Ok(())
    }
    pub(super) fn edge_equality(
        &mut self,
        from: BlockId,
        to: BlockId,
        x: &mut Value,
        y: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let ops = {
            let body = &*self.c.body;
            let t = body.blocks.get(from as usize).must().last;
            let Some(term) = body.instructions.get(t as usize) else {
                return Ok(false);
            };
            if term.op != Opcode::Branch {
                return Ok(false);
            }
            term.ops
        };
        if ops[1].index == ops[2].index || (ops[1].index != to && ops[2].index != to) {
            return Ok(false);
        }
        let taken = ops[1].index == to;
        let Some((def_type, pred, op0, op1)) = self
            .producer_view(ops[0])
            .filter(|d| d.op == Opcode::Compare)
            .map(|d| (d.r#type, ComparePredicate(d.sub), d.ops[0], d.ops[1]))
        else {
            if !taken
                && ops[0].is(ValueKind::Temp)
                && let Some(temp) = self.c.body.temps.get(ops[0].index as usize)
                && temp.r#type.is_integer()
            {
                let ty = temp.r#type;
                *x = ops[0];
                *y = self.literal(integer_constant(ty, Literal { low: 0, high: 0 }))?;
                return Ok(true);
            }
            return Ok(false);
        };
        if def_type.is_float() {
            return Ok(false);
        }
        *x = op0;
        *y = op1;
        if (taken && pred == ComparePredicate::Eq) || (!taken && pred == ComparePredicate::Ne) {
            if x.is_literal() {
                mem::swap(x, y);
            }
            return Ok(true);
        }
        if !def_type.is_integer() {
            return Ok(false);
        }
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if !literal_constant(&self.c.body, *y, &mut c) {
            return Ok(false);
        }
        let mut bits = Literal { low: 0, high: 0 };
        if !taken && pred == ComparePredicate::Ult && is_all_ones(def_type, &{ c }) {
            bits = normalize_integer(
                def_type,
                Literal {
                    low: u64::MAX,
                    high: u64::MAX,
                },
            );
        } else if !((!taken && pred == ComparePredicate::Ugt && is_integer(def_type, &{ c }, 0))
            || (taken && pred == ComparePredicate::Ule && is_integer(def_type, &{ c }, 0))
            || (taken && pred == ComparePredicate::Ult && is_integer(def_type, &{ c }, 1)))
        {
            return Ok(false);
        }
        let constant = integer_constant(def_type, bits);
        *y = crate::compat::cpp_try!(self.literal(constant));
        Ok(true)
    }
}
