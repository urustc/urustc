//! Translation of dev/src/aarch64/products.cpp.
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{InstId, Instruction, Value, convert_source_type, kNoId};
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, Type, TypeKind, ValueKind, integer_bits};

const kSignedLong: u32 = 1 << 21;
const kUnsignedLong: u32 = 5 << 21;

fn extension(inst: &Instruction) -> bool {
    inst.op == Opcode::Convert
        && inst.r#type.kind() == TypeKind::I64
        && (inst.sub == ConvertOp::SExt.0 || inst.sub == ConvertOp::ZExt.0)
        && integer_bits(convert_source_type(inst).kind()) == 32
        && inst.ops[0].is(ValueKind::Temp)
}

fn word_operation(inst: &Instruction, op: BinaryOp) -> bool {
    inst.op == Opcode::Binary && inst.sub == op.0 && inst.r#type.kind() == TypeKind::I64
}

impl Selector<'_> {
    pub(super) fn widening_product(&mut self, first: &Instruction) -> Result<InstId, Error> {
        if !extension(first) || first.next == kNoId {
            return Ok(kNoId);
        }
        let sign = first.sub == ConvertOp::SExt.0;
        let second = &self.body_.instructions[first.next as usize];
        let second = if !extension(second) || second.sub != first.sub || second.next == kNoId {
            None
        } else {
            Some(second)
        };
        let at = second.map_or(first.next, |inst| inst.next);
        let product = &self.body_.instructions[at as usize];
        if !word_operation(product, BinaryOp::Mul) {
            return Ok(kNoId);
        }
        let (a, x, y) = (Value::temp(first.result), product.ops[0], product.ops[1]);
        let left = first.ops[0];
        let right;
        let mut shift = 0;
        if let Some(second) = second {
            let b = Value::temp(second.result);
            if !((x == a && y == b) || (x == b && y == a))
                || self.uses_[first.result as usize] != 1
                || self.uses_[second.result as usize] != 1
            {
                return Ok(kNoId);
            }
            right = second.ops[0];
        } else if x == a && y == a {
            if self.uses_[first.result as usize] != 2 {
                return Ok(kNoId);
            }
            right = left;
        } else {
            right = if x == a { y } else { x };
            if (x != a && y != a)
                || self.uses_[first.result as usize] != 1
                || !right.is(ValueKind::Integer)
            {
                return Ok(kNoId);
            }
            let value = self.body_.literals[right.index as usize].low;
            if (2..=1u64 << 32).contains(&value) && value & (value - 1) == 0 {
                while 1u64 << shift != value {
                    shift += 1;
                }
            } else if value < 2
                || if sign {
                    value as i64 != i64::from(value as u32 as i32)
                } else {
                    value > u64::from(u32::MAX)
                }
            {
                return Ok(kNoId);
            }
        }
        let mut sum =
            (product.next != kNoId).then(|| &self.body_.instructions[product.next as usize]);
        let p = Value::temp(product.result);
        if let Some(next) = sum
            && (self.uses_[product.result as usize] != 1
                || !((word_operation(next, BinaryOp::Add)
                    && (next.ops[0] == p) != (next.ops[1] == p))
                    || (word_operation(next, BinaryOp::Sub)
                        && next.ops[1] == p
                        && next.ops[0] != p))
                || next.ops[usize::from(next.ops[0] == p)].is(ValueKind::Symbol))
        {
            sum = None;
        }
        let word = Type::scalar(TypeKind::I32);
        let lhs = self.operand_register(left, word, 10)?;
        if shift != 0
            && let Some(sum) = sum
            && shift <= 4
        {
            let acc =
                self.operand_register(sum.ops[usize::from(sum.ops[0] == p)], sum.r#type, 15)?;
            let dest = self.registers_[sum.result as usize];
            let dest = if dest == kNoId { 9 } else { dest };
            self.out_.emit(
                if sum.sub == BinaryOp::Sub.0 {
                    Op::Sub
                } else {
                    Op::Add
                },
                dest,
                acc,
                lhs,
                (1 << 21) | ((if sign { 6 } else { 2 }) << 13) | (shift << 10),
            )?;
            self.save(dest, sum.result, true)?;
            return Ok(product.next);
        }
        if shift != 0 {
            let dest = self.registers_[product.result as usize];
            let dest = if dest == kNoId { 9 } else { dest };
            self.out_.emit(
                if sign { Op::Sbfm } else { Op::Ubfm },
                dest,
                lhs,
                0,
                (((64 - shift) & 63) << 16) | (31 << 10),
            )?;
            self.save(dest, product.result, true)?;
            return Ok(at);
        }
        let rhs = self.operand_register(right, word, 11)?;
        if let Some(sum) = sum {
            let acc =
                self.operand_register(sum.ops[usize::from(sum.ops[0] == p)], sum.r#type, 15)?;
            let dest = self.registers_[sum.result as usize];
            let dest = if dest == kNoId { 9 } else { dest };
            self.out_.emit(
                if sum.sub == BinaryOp::Sub.0 {
                    Op::Msub
                } else {
                    Op::Madd
                },
                dest,
                lhs,
                rhs,
                (if sign { kSignedLong } else { kUnsignedLong }) | (acc << 10),
            )?;
            self.save(dest, sum.result, true)?;
            return Ok(product.next);
        }
        let dest = self.registers_[product.result as usize];
        let dest = if dest == kNoId { 9 } else { dest };
        self.out_
            .emit(if sign { Op::Smull } else { Op::Umull }, dest, lhs, rhs, 0)?;
        self.save(dest, product.result, true)?;
        Ok(at)
    }
}
