//! Translation of dev/src/aarch64/bitfields.cpp.
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{InstId, Instruction, Value, convert_source_type, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{BinaryOp, ConvertOp, Opcode, Type, ValueKind, integer_bits};

fn binary_of(inst: &Instruction, op: BinaryOp, r#type: Type) -> bool {
    inst.op == Opcode::Binary && inst.sub == op.0 && inst.r#type == r#type
}

fn operand(v: Value) -> bool {
    !v.is(ValueKind::Integer) && !v.is(ValueKind::Symbol)
}

fn literal(body: &FunctionBody, v: Value, bits: u32) -> Option<u64> {
    if !v.is(ValueKind::Integer) {
        return None;
    }
    let low = body.literals[v.index as usize].low;
    Some(if bits == 64 { low } else { low & 0xffffffff })
}

fn count(body: &FunctionBody, v: Value, bits: u32) -> Option<u32> {
    if !v.is(ValueKind::Integer)
        || body.literals[v.index as usize].high != 0
        || body.literals[v.index as usize].low >= u64::from(bits)
    {
        return None;
    }
    Some(body.literals[v.index as usize].low as u32)
}

fn run(mask: u64, bits: u32) -> Option<(u32, u32)> {
    if mask == 0 {
        return None;
    }
    let lsb = mask.trailing_zeros();
    let ones = mask >> lsb;
    if ones & ones.wrapping_add(1) != 0 {
        return None;
    }
    let width = ones.count_ones();
    (lsb + width <= bits).then_some((lsb, width))
}

fn masked(
    body: &FunctionBody,
    inst: &Instruction,
    r#type: Type,
    complement: bool,
) -> Option<(Value, u32, u32)> {
    let bits = integer_bits(r#type.kind());
    if !binary_of(inst, BinaryOp::And, r#type) {
        return None;
    }
    let k = usize::from(inst.ops[1].is(ValueKind::Integer));
    let mut mask = literal(body, inst.ops[k], bits)?;
    if !operand(inst.ops[1 - k]) {
        return None;
    }
    if complement {
        mask = !mask & if bits == 64 { u64::MAX } else { 0xffffffff };
    }
    let (lsb, width) = run(mask, bits)?;
    Some((inst.ops[1 - k], lsb, width))
}

impl Selector<'_> {
    pub(super) fn bitfield(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let bits = integer_bits(first.r#type.kind());
        let first_op = BinaryOp(first.sub);
        if first.op != Opcode::Binary
            || (bits != 32 && bits != 64)
            || first.next == kNoId
            || self.uses_[first.result as usize] != 1
            || (first_op != BinaryOp::Shl
                && first_op != BinaryOp::And
                && first_op != BinaryOp::Shr
                && first_op != BinaryOp::UShr)
        {
            return Ok(kNoId);
        }
        if first_op == BinaryOp::Shl || first_op == BinaryOp::And {
            let inserted = self.inserted_field(first)?;
            if inserted != kNoId {
                return Ok(inserted);
            }
        }
        let body = self.body_;
        let next = &body.instructions[first.next as usize];
        let produced = Value::temp(first.result);
        let w = bits == 32;
        let mut emit =
            |last: &Instruction, source, sign, immr: u32, imms: u32| -> Result<(), Error> {
                let src = self.operand_register(source, first.r#type, 10)?;
                let dest = self.registers_[last.result as usize];
                let dest = if dest == kNoId { 9 } else { dest };
                let op = match (sign, w) {
                    (true, true) => Op::SbfmW,
                    (true, false) => Op::Sbfm,
                    (false, true) => Op::UbfmW,
                    (false, false) => Op::Ubfm,
                };
                self.out_
                    .emit(op, dest, src, 0, (immr << 16) | (imms << 10))?;
                self.save(dest, last.result, true)
            };
        if first.sub == BinaryOp::Shl.0
            && let Some(shift) = count(body, first.ops[1], bits)
            && shift != 0
            && operand(first.ops[0])
            && next.op == Opcode::Binary
            && next.r#type == first.r#type
            && next.ops[0] == produced
        {
            let sign = next.sub == BinaryOp::Shr.0;
            if !sign && next.sub != BinaryOp::UShr.0 {
                return Ok(kNoId);
            }
            let Some(right) = count(body, next.ops[1], bits) else {
                return Ok(kNoId);
            };
            emit(
                next,
                first.ops[0],
                sign,
                right.wrapping_sub(shift) & (bits - 1),
                bits - 1 - shift,
            )?;
            return Ok(first.next);
        }
        if let Some((source, lsb, width)) = masked(body, first, first.r#type, false)
            && next.op == Opcode::Binary
            && next.r#type == first.r#type
            && next.ops[0] == produced
            && let Some(shift) = count(body, next.ops[1], bits)
        {
            let op = BinaryOp(next.sub);
            if op == BinaryOp::Shl && lsb == 0 && shift != 0 && width < bits {
                emit(
                    next,
                    source,
                    false,
                    bits - shift,
                    width.min(bits - shift) - 1,
                )?;
                return Ok(first.next);
            }
            if (op == BinaryOp::UShr || op == BinaryOp::Shr) && lsb <= shift && shift < lsb + width
            {
                emit(
                    next,
                    source,
                    op == BinaryOp::Shr && lsb + width == bits,
                    shift,
                    lsb + width - 1,
                )?;
                return Ok(first.next);
            }
            return Ok(kNoId);
        }
        if (first.sub == BinaryOp::Shr.0 || first.sub == BinaryOp::UShr.0)
            && let Some(shift) = count(body, first.ops[1], bits)
            && operand(first.ops[0])
            && next.op == Opcode::Convert
            && next.sub == ConvertOp::Trunc.0
            && next.ops[0] == produced
            && next.next != kNoId
            && self.uses_[next.result as usize] == 1
        {
            let n = integer_bits(next.r#type.kind());
            let extension = &body.instructions[next.next as usize];
            let to = integer_bits(extension.r#type.kind());
            if n != 0
                && shift + n <= bits
                && extension.op == Opcode::Convert
                && extension.sub == ConvertOp::SExt.0
                && extension.ops[0] == Value::temp(next.result)
                && (to == 64 || (to == 32 && shift + n <= 32))
            {
                let src = self.operand_register(first.ops[0], first.r#type, 10)?;
                let dest = self.registers_[extension.result as usize];
                let dest = if dest == kNoId { 9 } else { dest };
                self.out_.emit(
                    if to == 32 { Op::SbfmW } else { Op::Sbfm },
                    dest,
                    src,
                    0,
                    (shift << 16) | ((shift + n - 1) << 10),
                )?;
                self.save(dest, extension.result, true)?;
                return Ok(next.next);
            }
        }
        Ok(kNoId)
    }

    fn inserted_field(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let r#type = first.r#type;
        let bits = integer_bits(r#type.kind());
        let body = self.body_;
        let mut producers = [first; 4];
        let mut n = 0;
        let mut at = first;
        while n < 4 && at.next != kNoId {
            let current = at;
            if current.result == kNoId || self.uses_[current.result as usize] != 1 {
                return Ok(kNoId);
            }
            producers[n] = current;
            n += 1;
            let join = &body.instructions[current.next as usize];
            at = join;
            let op = BinaryOp(join.sub);
            if n < 2
                || join.op != Opcode::Binary
                || join.r#type != r#type
                || (op != BinaryOp::Or && op != BinaryOp::Xor && op != BinaryOp::Add)
            {
                continue;
            }
            let find = |v| {
                producers[..n]
                    .iter()
                    .copied()
                    .find(|inst| v == Value::temp(inst.result))
            };
            let x = find(join.ops[0]);
            let y = find(join.ops[1]);
            let (Some(x), Some(y)) = (x, y) else {
                return Ok(kNoId);
            };
            if std::ptr::eq(x, y) {
                return Ok(kNoId);
            }
            for swap in [false, true] {
                let (keep, field) = if swap { (y, x) } else { (x, y) };
                let Some((a, lsb, width)) = masked(body, keep, r#type, true) else {
                    continue;
                };
                let mut b;
                let mut btype = r#type;
                let mut consumed = 2;
                if binary_of(field, BinaryOp::Shl, r#type)
                    && let Some(shift) = count(body, field.ops[1], bits)
                    && shift == lsb
                    && shift != 0
                    && operand(field.ops[0])
                {
                    let inner = find(field.ops[0]);
                    b = field.ops[0];
                    if let Some(inner) = inner
                        && let Some((masked_source, low, ones)) = masked(body, inner, r#type, false)
                        && low == 0
                        && ones.min(bits - lsb) == width
                    {
                        b = masked_source;
                        consumed = 3;
                    } else if let Some(inner) = inner
                        && inner.op == Opcode::Convert
                        && inner.sub == ConvertOp::ZExt.0
                        && inner.r#type == r#type
                        && bits == 64
                        && integer_bits(convert_source_type(inner).kind()) == 32
                        && lsb >= 32
                        && lsb + width == bits
                        && operand(inner.ops[0])
                    {
                        b = inner.ops[0];
                        btype = convert_source_type(inner);
                        consumed = 3;
                    } else if lsb + width != bits {
                        continue;
                    }
                } else {
                    let Some((source, low, ones)) = masked(body, field, r#type, false) else {
                        continue;
                    };
                    if low != 0 || lsb != 0 || ones != width {
                        continue;
                    }
                    b = source;
                }
                if consumed != n {
                    continue;
                }
                let ra = self.operand_register(a, r#type, 10)?;
                let rb = self.operand_register(b, btype, 11)?;
                let dest = self.registers_[join.result as usize];
                let dest = if dest == kNoId { 9 } else { dest };
                let work = if dest == rb && dest != ra { 9 } else { dest };
                self.r#move(work, ra)?;
                self.out_.emit(
                    if bits == 32 { Op::BfmW } else { Op::Bfm },
                    work,
                    rb,
                    0,
                    (((bits - lsb) & (bits - 1)) << 16) | ((width - 1) << 10),
                )?;
                self.r#move(dest, work)?;
                self.save(dest, join.result, true)?;
                return Ok(current.next);
            }
            return Ok(kNoId);
        }
        Ok(kNoId)
    }
}
