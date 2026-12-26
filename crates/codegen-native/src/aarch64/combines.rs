use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{BlockId, InstId, Instruction, Value, convert_source_type, kNoId};
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, ValueKind, integer_bits};

impl Selector<'_> {
    pub(super) fn truncated_operand(
        &mut self,
        trunc: &Instruction,
        block: BlockId,
    ) -> Result<InstId, Error> {
        if trunc.sub != ConvertOp::Trunc.0
            || integer_bits(trunc.r#type.kind()) != 32
            || trunc.next == kNoId
            || self.uses_[trunc.result as usize] != 1
            || !trunc.ops[0].is(ValueKind::Temp)
        {
            return Ok(kNoId);
        }
        let mut next = self.body_.instructions[trunc.next as usize];
        let result = Value::temp(trunc.result);
        if next.op == Opcode::Branch && next.ops[0] == result {
            let source = self.operand_register(trunc.ops[0], convert_source_type(trunc), 10)?;
            self.conditional_edges(block, &next, Op::CbzW, source)?;
            return Ok(trunc.next);
        }
        if integer_bits(next.r#type.kind()) != 32
            || (next.op != Opcode::Compare && next.op != Opcode::Binary)
        {
            return Ok(kNoId);
        }
        if next.ops[0] == result {
            next.ops[0] = trunc.ops[0];
        } else if next.ops[1] == result {
            next.ops[1] = trunc.ops[0];
        } else {
            return Ok(kNoId);
        }
        if next.op == Opcode::Compare {
            if self.compare_consumer(&next, block, false)? {
                return Ok(next.next);
            }
            let branch = self.compare_before_increment(&next, block)?;
            if branch != kNoId {
                return Ok(branch);
            }
            self.compare(&next, false)?;
        } else {
            self.simple_binary(&next)?;
        }
        Ok(trunc.next)
    }

    /// Joins the low bits of one word and the high bits of another: a rotation
    /// if both are the same.
    fn rotated_operand(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let bits = integer_bits(first.r#type.kind());
        let second = &self.body_.instructions[first.next as usize];
        let (left, right) = (BinaryOp::Shl.0, BinaryOp::UShr.0);
        if !first.ops[0].is(ValueKind::Temp)
            || second.op != Opcode::Binary
            || second.r#type != first.r#type
            || !second.ops[0].is(ValueKind::Temp)
            || !second.ops[1].is(ValueKind::Integer)
            || self.uses_[second.result as usize] != 1
            || second.next == kNoId
            || !((first.sub == left && second.sub == right)
                || (first.sub == right && second.sub == left))
        {
            return Ok(kNoId);
        }
        let a = self.body_.literals[first.ops[1].index as usize];
        let b = self.body_.literals[second.ops[1].index as usize];
        if a.high != 0
            || b.high != 0
            || a.low == 0
            || a.low >= u64::from(bits)
            || b.low != u64::from(bits) - a.low
        {
            return Ok(kNoId);
        }
        let join = &self.body_.instructions[second.next as usize];
        let op = BinaryOp(join.sub);
        if join.op != Opcode::Binary
            || join.r#type != first.r#type
            || !matches!(op, BinaryOp::Or | BinaryOp::Xor | BinaryOp::Add)
            || !((join.ops[0] == Value::temp(first.result)
                && join.ops[1] == Value::temp(second.result))
                || (join.ops[1] == Value::temp(first.result)
                    && join.ops[0] == Value::temp(second.result)))
        {
            return Ok(kNoId);
        }
        let count = (if first.sub == right { a.low } else { b.low }) as u32;
        let w = bits == 32;
        let source = self.operand_register(first.ops[0], first.r#type, 10)?;
        let rotation = first.ops[0] == second.ops[0];
        if rotation && join.next != kNoId && self.uses_[join.result as usize] == 1 {
            let consumer = &self.body_.instructions[join.next as usize];
            let logic = BinaryOp(consumer.sub);
            if consumer.op == Opcode::Binary
                && consumer.r#type == join.r#type
                && !consumer.ops[0].is(ValueKind::Symbol)
                && !consumer.ops[1].is(ValueKind::Symbol)
                && matches!(logic, BinaryOp::Xor | BinaryOp::And | BinaryOp::Or)
                && (consumer.ops[0] == Value::temp(join.result)
                    || consumer.ops[1] == Value::temp(join.result))
            {
                let other = consumer.ops[usize::from(consumer.ops[0] == Value::temp(join.result))];
                let reg = self.operand_register(other, join.r#type, 11)?;
                let mut selected = if w { Op::OrrW } else { Op::Orr };
                if logic == BinaryOp::Xor {
                    selected = if w { Op::EorW } else { Op::Eor };
                } else if logic == BinaryOp::And {
                    selected = if w { Op::AndW } else { Op::And };
                }
                let home = self.registers_[consumer.result as usize];
                let dest = if home == kNoId { 9 } else { home };
                self.out_
                    .emit(selected, dest, reg, source, (3 << 22) | (count << 10))?;
                self.save(dest, consumer.result, true)?;
                return Ok(join.next);
            }
        }
        let mut words = [source; 2];
        if !rotation {
            words[1] = self.operand_register(second.ops[0], second.r#type, 11)?;
            if first.sub == right {
                words.reverse();
            }
        }
        let home = self.registers_[join.result as usize];
        let dest = if home == kNoId { 9 } else { home };
        let op = if w { Op::ExtrW } else { Op::Extr };
        self.out_.emit(op, dest, words[0], words[1], count << 10)?;
        self.save(dest, join.result, true)?;
        Ok(second.next)
    }

    pub(super) fn shifted_operand(
        &mut self,
        shift: &Instruction,
        block: BlockId,
    ) -> Result<InstId, Error> {
        let op = BinaryOp(shift.sub);
        let bits = integer_bits(shift.r#type.kind());
        if (bits != 32 && bits != 64)
            || shift.next == kNoId
            || self.uses_[shift.result as usize] != 1
            || !matches!(op, BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr)
        {
            return Ok(kNoId);
        }
        if !shift.ops[1].is(ValueKind::Integer) {
            let mask = &self.body_.instructions[shift.next as usize];
            if op == BinaryOp::Shl
                && shift.ops[0].is(ValueKind::Integer)
                && self.body_.literals[shift.ops[0].index as usize].low == 1
                && shift.ops[1].is(ValueKind::Temp)
                && mask.op == Opcode::Binary
                && mask.r#type == shift.r#type
                && mask.sub == BinaryOp::And.0
            {
                return self.bit_branch(mask, block, Some(shift));
            }
            return Ok(kNoId);
        }
        let rotated = self.rotated_operand(shift)?;
        if rotated != kNoId {
            return Ok(rotated);
        }
        let next = &self.body_.instructions[shift.next as usize];
        let count = self.body_.literals[shift.ops[1].index as usize].low as u32 & (bits - 1);
        let kind = if op == BinaryOp::Shl {
            0
        } else if op == BinaryOp::UShr {
            1
        } else {
            2
        };
        let extract = |this: &mut Self, width: u32, encoding| -> Result<InstId, Error> {
            let src = this.operand_register(shift.ops[0], shift.r#type, 11)?;
            let home = this.registers_[next.result as usize];
            let dest = if home == kNoId { 9 } else { home };
            this.out_.emit(
                encoding,
                dest,
                src,
                0,
                (count << 16) | ((count + width - 1) << 10),
            )?;
            this.save(dest, next.result, true)?;
            Ok(shift.next)
        };
        if next.op == Opcode::Compare
            && next.r#type == shift.r#type
            && next.ops[1] == Value::temp(shift.result)
            && next.ops[0] != next.ops[1]
            && !next.ops[0].is(ValueKind::Symbol)
            && !shift.ops[0].is(ValueKind::Symbol)
        {
            let lhs = self.operand_register(next.ops[0], next.r#type, 10)?;
            let rhs = self.operand_register(shift.ops[0], shift.r#type, 11)?;
            self.out_.emit(
                if bits == 32 { Op::SubsW } else { Op::Subs },
                31,
                lhs,
                rhs,
                (kind << 22) | (count << 10),
            )?;
            if self.compare_consumer(next, block, true)? {
                return Ok(next.next);
            }
            self.compare(next, true)?;
            return Ok(shift.next);
        }
        if next.op == Opcode::Convert
            && next.sub == ConvertOp::Trunc.0
            && next.ops[0] == Value::temp(shift.result)
            && convert_source_type(next) == shift.r#type
        {
            let width = integer_bits(next.r#type.kind());
            if op == BinaryOp::Shl && width != 0 && width < bits && width <= 32 {
                self.narrow_left(shift.ops[0], shift.r#type, next.result, width, count)?;
                return Ok(shift.next);
            }
            if op != BinaryOp::Shl && width != 0 && width < bits && count + width <= bits {
                return extract(self, width, Op::Ubfm);
            }
        }
        if next.op != Opcode::Binary || next.r#type != shift.r#type {
            return Ok(kNoId);
        }
        let combine = BinaryOp(next.sub);
        let w = bits == 32;
        let selected = match combine {
            BinaryOp::Add => {
                if w {
                    Op::AddW
                } else {
                    Op::Add
                }
            }
            BinaryOp::Sub => {
                if w {
                    Op::SubW
                } else {
                    Op::Sub
                }
            }
            BinaryOp::And => {
                if w {
                    Op::AndW
                } else {
                    Op::And
                }
            }
            BinaryOp::Or => {
                if w {
                    Op::OrrW
                } else {
                    Op::Orr
                }
            }
            BinaryOp::Xor => {
                if w {
                    Op::EorW
                } else {
                    Op::Eor
                }
            }
            _ => return Ok(kNoId),
        };
        let result = Value::temp(shift.result);
        let other = if next.ops[1] == result {
            next.ops[0]
        } else {
            next.ops[1]
        };
        if next.ops[1] != result && (next.ops[0] != result || combine == BinaryOp::Sub) {
            return Ok(kNoId);
        }
        if combine == BinaryOp::And && op != BinaryOp::Shl && other.is(ValueKind::Integer) {
            let literal = self.body_.literals[other.index as usize].low;
            let mask = if w {
                u64::from(literal as u32)
            } else {
                literal
            };
            if mask != 0 && mask & mask.wrapping_add(1) == 0 {
                let width = 64 - mask.leading_zeros();
                if count + width <= bits {
                    return extract(self, width, if w { Op::UbfmW } else { Op::Ubfm });
                }
            }
        }
        let a = self.operand_register(other, shift.r#type, 10)?;
        let b = self.operand_register(shift.ops[0], shift.r#type, 11)?;
        let home = self.registers_[next.result as usize];
        let dest = if home == kNoId { 9 } else { home };
        self.out_
            .emit(selected, dest, a, b, (kind << 22) | (count << 10))?;
        self.save(dest, next.result, true)?;
        Ok(shift.next)
    }

    pub(super) fn arithmetic_operand(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        if self.contract_float_ && inst.r#type.is_float() {
            return self.contracted_float_sum(inst);
        }
        let bits = integer_bits(inst.r#type.kind());
        if (bits != 32 && bits != 64) || inst.next == kNoId || self.uses_[inst.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let next = &self.body_.instructions[inst.next as usize];
        if next.op != Opcode::Binary || next.r#type != inst.r#type {
            return Ok(kNoId);
        }
        let v = Value::temp(inst.result);
        let right = next.ops[1] == v;
        if !right && next.ops[0] != v {
            return Ok(kNoId);
        }
        let other = next.ops[usize::from(!right)];
        if other.is(ValueKind::Symbol)
            || inst.ops[0].is(ValueKind::Symbol)
            || inst.ops[1].is(ValueKind::Symbol)
        {
            return Ok(kNoId);
        }
        let op = BinaryOp(next.sub);
        let home = self.registers_[next.result as usize];
        let dest = if home == kNoId { 9 } else { home };
        if inst.op == Opcode::Unary {
            if !matches!(op, BinaryOp::And | BinaryOp::Or | BinaryOp::Xor) {
                return Ok(kNoId);
            }
            let lhs = self.operand_register(other, next.r#type, 10)?;
            let rhs = self.operand_register(inst.ops[0], inst.r#type, 11)?;
            let selected = if op == BinaryOp::And {
                if bits == 32 { Op::BicW } else { Op::Bic }
            } else if op == BinaryOp::Or {
                if bits == 32 { Op::OrnW } else { Op::Orn }
            } else if bits == 32 {
                Op::EonW
            } else {
                Op::Eon
            };
            self.out_.emit(selected, dest, lhs, rhs, 0)?;
        } else {
            if op != BinaryOp::Add && (op != BinaryOp::Sub || !right) {
                return Ok(kNoId);
            }
            let literal = inst.ops[1].is(ValueKind::Integer);
            if literal || inst.ops[0].is(ValueKind::Integer) {
                let raw = self.body_.literals[inst.ops[usize::from(literal)].index as usize].low;
                let factor = if bits == 32 {
                    u64::from(raw as u32)
                } else {
                    raw
                };
                let negated = if bits == 32 {
                    u64::from(raw.wrapping_neg() as u32)
                } else {
                    raw.wrapping_neg()
                };
                if factor > 2 && (factor - 1) & (factor - 2) == 0 {
                    return Ok(kNoId);
                }
                let negative = negated > 1 && negated & (negated - 1) == 0;
                if (factor > 1 && factor & (factor - 1) == 0) || negative {
                    if other.is(ValueKind::Integer) {
                        return Ok(kNoId);
                    }
                    let acc = self.operand_register(other, next.r#type, 15)?;
                    let scaled =
                        self.operand_register(inst.ops[usize::from(!literal)], inst.r#type, 10)?;
                    let subtract = (op == BinaryOp::Sub) != negative;
                    let selected = if subtract {
                        if bits == 32 { Op::SubW } else { Op::Sub }
                    } else if bits == 32 {
                        Op::AddW
                    } else {
                        Op::Add
                    };
                    self.out_.emit(
                        selected,
                        dest,
                        acc,
                        scaled,
                        (if negative { negated } else { factor }).trailing_zeros() << 10,
                    )?;
                    self.save(dest, next.result, true)?;
                    return Ok(inst.next);
                }
            }
            let lhs = self.operand_register(inst.ops[0], inst.r#type, 10)?;
            let rhs = self.operand_register(inst.ops[1], inst.r#type, 11)?;
            let acc = self.operand_register(other, inst.r#type, 15)?;
            let selected = if op == BinaryOp::Sub {
                if bits == 32 { Op::MsubW } else { Op::Msub }
            } else if bits == 32 {
                Op::MaddW
            } else {
                Op::Madd
            };
            self.out_.emit(selected, dest, lhs, rhs, acc << 10)?;
        }
        self.save(dest, next.result, true)?;
        Ok(inst.next)
    }
}
