use super::*;

// Only compare ranges wholly within one half of a bit period. The
// second interval then differs by precisely that bit at every point.
fn matching_bit(a: &Test, b: &Test) -> Option<u64> {
    let bit = a.low ^ b.low;
    (a.kind == TestKind::Run
        && b.kind == TestKind::Run
        && a.value == b.value
        && a.r#type == b.r#type
        && a.span == b.span
        && bit.is_power_of_two()
        && a.span < bit - (a.low & (bit - 1)))
        .then_some(bit)
}

impl TestMerging<'_, '_> {
    // A select on an i1 can use the condition itself. Wider conditions
    // test for nonzero and must not be truncated.
    pub(super) fn boolean_select(&mut self, id: InstId) -> bool {
        let inst = &self.body().instructions[id as usize];
        let [cond, yes, no] = inst.ops;
        if !cond.is(ValueKind::Temp)
            || self.body().temps[cond.index as usize].r#type.kind() != TypeKind::I1
        {
            return false;
        }
        let mut n = 0;
        let on = yes == cond || (self.literal_bits(yes, u64::MAX, &mut n) && n == 1);
        let off = no == cond || (self.literal_bits(no, u64::MAX, &mut n) && n == 0);
        if !on && !off {
            return false;
        }
        let slot = &mut self.body_mut().instructions[id as usize];
        slot.ops[2] = Value::none();
        if on && off {
            slot.op = Opcode::Copy;
            slot.ops[1] = Value::none();
        } else {
            slot.op = Opcode::Binary;
            slot.sub = if on { BinaryOp::Or } else { BinaryOp::And }.0;
            slot.ops[1] = if on { no } else { yes };
        }
        true
    }

    fn bool_test(&self, v: Value) -> Option<Test> {
        if !self.used_once(v) {
            return None;
        }
        let cast = self.producer(v)?;
        let condition = cast.ops[0];
        let mut test = Test::default();
        // LowIR comparisons return an i64 zero or one. A truncation of
        // an arbitrary word would only tell us about its bottom bit.
        if cast.op == Opcode::Convert
            && ConvertOp(cast.sub) == ConvertOp::Trunc
            && self.used_once(condition)
            && self.test_of(condition, false, &mut test)
            && test.value.is(ValueKind::Temp)
        {
            return Some(test);
        }
        None
    }

    pub(super) fn merge_boolean(
        &mut self,
        block: BlockId,
        mut before: InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let inst = self.body().instructions[id as usize];
        let and = BinaryOp(inst.sub) == BinaryOp::And;
        let mut left = self.bool_test(inst.ops[0]);
        let mut right = self.bool_test(inst.ops[1]);
        let mut other = None;
        // In (a | b) | c the last two tests may differ in just one bit.
        if !and && left.is_some() != right.is_some() {
            let (v, side) = if left.is_some() {
                (inst.ops[1], 0)
            } else {
                (inst.ops[0], 1)
            };
            let Some(pair) = self.producer(v) else {
                return Ok(false);
            };
            if pair.op != Opcode::Binary || BinaryOp(pair.sub) != BinaryOp::Or || !self.used_once(v)
            {
                return Ok(false);
            }
            right = right.or(left);
            left = self.bool_test(pair.ops[side]);
            other = Some(pair.ops[1 - side]);
        }
        let (Some(a), Some(b)) = (left, right) else {
            return Ok(false);
        };
        let mut combined = Test::default();
        if and {
            // The complement of the union of failures is the intersection.
            if !unite(&complement(a), &complement(b), &mut combined) {
                return Ok(false);
            }
            combined = complement(combined);
        } else if !unite(&a, &b, &mut combined) {
            let Some(bit) = matching_bit(&a, &b) else {
                return Ok(false);
            };
            let mut or = make_instruction(Opcode::Binary, a.r#type);
            or.location = inst.location;
            or.sub = BinaryOp::Or.0;
            or.ops[0] = a.value;
            or.ops[1] = integer_value(
                self.body_mut(),
                normalize_integer(a.r#type, Literal { low: bit, high: 0 }),
            )?;
            combined = a;
            combined.value = self.add(block, &mut before, or, a.r#type)?;
            combined.low |= bit;
        }
        let cmp = self.emit(block, &mut before, &combined, inst.location)?;
        let word = Type::scalar(TypeKind::I64);
        let mut cast = make_instruction(Opcode::Convert, inst.r#type);
        cast.location = inst.location;
        cast.sub = ConvertOp::Trunc.0;
        set_convert_source_type(&mut cast, word);
        cast.ops[0] = self.add(block, &mut before, cmp, word)?;
        if let Some(keep) = other {
            let merged = self.add(block, &mut before, cast, inst.r#type)?;
            let out = &mut self.body_mut().instructions[id as usize];
            out.ops[0] = keep;
            out.ops[1] = merged;
        } else {
            cast.result = inst.result;
            cast.next = inst.next;
            self.body_mut().instructions[id as usize] = cast;
        }
        Ok(true)
    }
}
