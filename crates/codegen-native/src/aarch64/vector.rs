use super::aarch64_abi_h::memory_value;
use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::aarch64_vector_sequences::Lanes;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{InstId, Instruction, TempId, Value, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{
    Opcode, Type, TypeKind, ValueKind, VectorOp, VectorShape, shape_of, spelling_VectorOp,
    storage_bytes, vector_scalar_kind,
};
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

impl Selector<'_> {
    pub(super) fn vector_move(&mut self, to: u32, from: u32) -> Result<(), BadAlloc> {
        if to != from {
            self.out_.emit(Op::VOrr, to, from, from, 0)?;
        }
        Ok(())
    }

    pub(super) fn vector_combination(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        match VectorOp(inst.sub) {
            VectorOp::Fromi32 => self.scalar_splat(inst),
            VectorOp::Tof32 | VectorOp::Tof64 => self.scalar_lane_binary(inst),
            VectorOp::Fromf32 | VectorOp::Fromf64 => {
                let splat = self.scalar_splat(inst)?;
                if splat == kNoId {
                    self.combine_float_pair(inst)
                } else {
                    Ok(splat)
                }
            }
            VectorOp::Pmullw | VectorOp::Pmulld => self.packed_multiply_accumulate(inst, None, 0),
            VectorOp::Minps | VectorOp::Minpd | VectorOp::Maxps | VectorOp::Maxpd => {
                self.lane_bound(inst)
            }
            VectorOp::Punpcklbw | VectorOp::Punpcklwd => self.vector_extension(inst),
            VectorOp::Toi64 => self.vector_store(inst),
            VectorOp::Paddw | VectorOp::Paddd => self.halving_add(inst),
            VectorOp::Psrlwi
            | VectorOp::Psrldi
            | VectorOp::Psrlqi
            | VectorOp::Psrawi
            | VectorOp::Psradi => self.shift_accumulate(inst),
            VectorOp::Pshufd => {
                let pair = self.horizontal_double_sum(inst)?;
                if pair != kNoId {
                    return Ok(pair);
                }
                let sum = self.horizontal_word_sum(inst)?;
                if sum == kNoId {
                    self.packed_lane_multiply(inst)
                } else {
                    Ok(sum)
                }
            }
            _ => Ok(kNoId),
        }
    }

    // Keep scalar addition's lane order, including NaN propagation.
    fn horizontal_double_sum(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        let body = self.body_;
        if !inst.ops[2].is(ValueKind::Integer)
            || body.literals[inst.ops[2].index as usize].low != 0x4e
            || inst.next == kNoId
            || self.uses_[inst.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let added = &body.instructions[inst.next as usize];
        if added.op != Opcode::Vector
            || added.sub != VectorOp::Addpd.0
            || added.ops[0] != inst.ops[0]
            || added.ops[1] != Value::temp(inst.result)
            || added.next == kNoId
            || self.uses_[added.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let result = &body.instructions[added.next as usize];
        if result.op != Opcode::Vector
            || result.sub != VectorOp::Tof64.0
            || result.ops[0] != Value::temp(added.result)
        {
            return Ok(kNoId);
        }
        let source = self.vector_value(inst.ops[0], 16)?;
        let dest = self.vectors_[result.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        self.out_.emit(Op::VFaddpD, dest, source, 0, 0)?;
        self.save_fp(dest, result.result)?;
        Ok(added.next)
    }

    // A shuffle/add tree extracting its low word is an all-lane sum.
    fn horizontal_word_sum(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let body = self.body_;
        let matches =
            |inst: &Instruction, op: VectorOp| inst.op == Opcode::Vector && inst.sub == op.0;
        let mask_is = |inst: &Instruction, mask| {
            inst.ops[2].is(ValueKind::Integer)
                && body.literals[inst.ops[2].index as usize].low == mask
        };
        let added = |inst: &Instruction, a, b| {
            (inst.ops[0] == a && inst.ops[1] == b) || (inst.ops[0] == b && inst.ops[1] == a)
        };
        if !mask_is(first, 0x4e) || first.next == kNoId || self.uses_[first.result as usize] != 1 {
            return Ok(kNoId);
        }
        let pair = &body.instructions[first.next as usize];
        if !matches(pair, VectorOp::Paddd)
            || !added(pair, first.ops[0], Value::temp(first.result))
            || pair.next == kNoId
            || self.uses_[pair.result as usize] != 2
        {
            return Ok(kNoId);
        }
        let swap = &body.instructions[pair.next as usize];
        if !matches(swap, VectorOp::Pshufd)
            || swap.ops[0] != Value::temp(pair.result)
            || !mask_is(swap, 0xb1)
            || swap.next == kNoId
            || self.uses_[swap.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let sum = &body.instructions[swap.next as usize];
        if !matches(sum, VectorOp::Paddd)
            || !added(sum, Value::temp(pair.result), Value::temp(swap.result))
            || sum.next == kNoId
            || self.uses_[sum.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let word = &body.instructions[sum.next as usize];
        if !matches(word, VectorOp::Toi32) || word.ops[0] != Value::temp(sum.result) {
            return Ok(kNoId);
        }
        let source = self.vector_value(first.ops[0], 16)?;
        self.out_.emit(Op::VAddvS, 16, source, 0, 0)?;
        self.extract_integer(16, word.result, true)?;
        Ok(sum.next)
    }

    // Find the accumulator of a single-use adjacent product's MLA or MLS.
    fn fused_accumulator(&self, sum: InstId) -> Value {
        let body = self.body_;
        let inst = &body.instructions[sum as usize];
        if inst.op != Opcode::Vector {
            return Value::none();
        }
        let op = VectorOp(inst.sub);
        let words = op == VectorOp::Paddw || op == VectorOp::Psubw;
        let minus = op == VectorOp::Psubd || op == VectorOp::Psubw;
        if !words && op != VectorOp::Paddd && !minus {
            return Value::none();
        }
        for side in usize::from(minus)..2 {
            let product = inst.ops[side];
            let acc = inst.ops[1 - side];
            if !product.is(ValueKind::Temp)
                || self.uses_[product.index as usize] != 1
                || acc == product
                || !acc.is(ValueKind::Temp)
                || self.vectors_[inst.result as usize] == kNoId
                || self.vectors_[acc.index as usize] != self.vectors_[inst.result as usize]
            {
                continue;
            }
            let def = body.temps[product.index as usize].def;
            if def == kNoId
                || body.instructions[def as usize].next != sum
                || body.instructions[def as usize].op != Opcode::Vector
                || VectorOp(body.instructions[def as usize].sub)
                    != if words {
                        VectorOp::Pmullw
                    } else {
                        VectorOp::Pmulld
                    }
            {
                continue;
            }
            return acc;
        }
        Value::none()
    }

    // Exceeding the lookback budget counts as a dependency.
    fn computed_from(&self, value: Value, result: TempId, budget: u32) -> Result<bool, BadAlloc> {
        let mut pending = Vec::new();
        vector::push(&mut pending, value.index)?;
        let mut seen = Vec::new();
        while let Some(temp) = pending.pop() {
            if temp == result {
                return Ok(true);
            }
            if seen.contains(&temp) {
                continue;
            }
            if seen.len() == budget as usize {
                return Ok(true);
            }
            vector::push(&mut seen, temp)?;
            let def = self.body_.temps[temp as usize].def;
            if def == kNoId {
                continue;
            }
            let inst = &self.body_.instructions[def as usize];
            let mut look = |value: Value| -> Result<(), BadAlloc> {
                if value.is(ValueKind::Temp) {
                    vector::push(&mut pending, value.index)?;
                }
                Ok(())
            };
            for &value in &inst.ops {
                look(value)?;
            }
            for k in 0..inst.extra_count {
                look(self.body_.operands[inst.extra_first.wrapping_add(k) as usize])?;
            }
        }
        Ok(false)
    }

    // Follow phi inputs and adjacent MLA/MLS accumulators for loop latency.
    fn accumulates_late(&self, acc: Value, result: TempId, offset: bool) -> Result<bool, BadAlloc> {
        const BUDGET: u32 = 32;
        let mut pending = Vec::new();
        vector::push(&mut pending, acc)?;
        let mut seen = Vec::new();
        while let Some(value) = pending.pop() {
            if !value.is(ValueKind::Temp) {
                continue;
            }
            if value.index == result {
                if offset {
                    return Ok(false);
                }
                continue;
            }
            if seen.contains(&value.index) {
                continue;
            }
            if seen.len() == BUDGET as usize {
                return Ok(false);
            }
            vector::push(&mut seen, value.index)?;
            let def = self.body_.temps[value.index as usize].def;
            if def == kNoId {
                continue;
            }
            let inst = &self.body_.instructions[def as usize];
            if inst.op == Opcode::Phi {
                for k in (1..inst.extra_count).step_by(2) {
                    let operand = self.body_.operands[inst.extra_first.wrapping_add(k) as usize];
                    vector::push(&mut pending, operand)?;
                }
                continue;
            }
            let inner = self.fused_accumulator(def);
            if !inner.is(ValueKind::None) {
                vector::push(&mut pending, inner)?;
            } else if self.computed_from(value, result, BUDGET)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    // Fuse in place only if the accumulator does not wait on a product chain.
    fn packed_multiply_accumulate(
        &mut self,
        inst: &Instruction,
        splat: Option<&Instruction>,
        lane_field: u32,
    ) -> Result<InstId, Error> {
        if inst.next == kNoId || self.uses_[inst.result as usize] != 1 {
            return Ok(kNoId);
        }
        let words = inst.sub == VectorOp::Pmullw.0;
        let adds = |sum: &Instruction, term, other: &mut Value| {
            if sum.op != Opcode::Vector
                || VectorOp(sum.sub)
                    != if words {
                        VectorOp::Paddw
                    } else {
                        VectorOp::Paddd
                    }
            {
                return false;
            }
            let right = sum.ops[1] == term;
            *other = sum.ops[usize::from(!right)];
            right || sum.ops[0] == term
        };
        let in_place = |acc: Value, result: TempId| {
            acc.is(ValueKind::Temp)
                && self.vectors_[result as usize] != kNoId
                && self.vectors_[acc.index as usize] == self.vectors_[result as usize]
        };
        let body = self.body_;
        let next = &body.instructions[inst.next as usize];
        let product = Value::temp(inst.result);
        let minus = next.op == Opcode::Vector
            && VectorOp(next.sub)
                == if words {
                    VectorOp::Psubw
                } else {
                    VectorOp::Psubd
                }
            && next.ops[1] == product
            && next.ops[0] != product;
        let mut acc = if minus { next.ops[0] } else { Value::none() };
        let mut addend = Value::none();
        if !minus && !adds(next, product, &mut acc) {
            return Ok(kNoId);
        }
        let mut last = inst.next;
        if !minus
            && !in_place(acc, next.result)
            && self.uses_[next.result as usize] == 1
            && next.next != kNoId
            && adds(
                &body.instructions[next.next as usize],
                Value::temp(next.result),
                &mut addend,
            )
        {
            std::mem::swap(&mut acc, &mut addend);
            last = next.next;
        }
        let result = body.instructions[last as usize].result;
        let dest = self.vectors_[result as usize];
        if !in_place(acc, result)
            || (last != inst.next
                && (!addend.is(ValueKind::Temp)
                    || self.vectors_[addend.index as usize] == kNoId
                    || self.vectors_[addend.index as usize] == dest))
            || !self.accumulates_late(acc, result, last != inst.next)?
        {
            return Ok(kNoId);
        }
        let left_splat = splat.is_some_and(|splat| inst.ops[0] == Value::temp(splat.result));
        let left = self.vector_value(inst.ops[usize::from(left_splat)], 16)?;
        let factor = self.vector_value(splat.map_or(inst.ops[1], |splat| splat.ops[0]), 17)?;
        let size = (if words { 1 } else { 2 }) << 22;
        let fused = if splat.is_some() {
            if minus { Op::VMlsLaneS } else { Op::VMlaLaneS }
        } else if minus {
            Op::VMls
        } else {
            Op::VMla
        };
        self.out_.emit(
            fused,
            dest,
            left,
            factor,
            if splat.is_some() { lane_field } else { size },
        )?;
        if last != inst.next {
            self.out_.emit(
                Op::VAdd,
                dest,
                dest,
                self.vectors_[addend.index as usize],
                size,
            )?;
        }
        Ok(last)
    }

    // Read a repeated i32 lane directly, including in a fused accumulation.
    fn packed_lane_multiply(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        if inst.next == kNoId
            || self.uses_[inst.result as usize] != 1
            || !inst.ops[2].is(ValueKind::Integer)
        {
            return Ok(kNoId);
        }
        let mask = self.body_.literals[inst.ops[2].index as usize].low;
        if mask > 255 || !mask.is_multiple_of(0x55) {
            return Ok(kNoId);
        }
        let mul = &self.body_.instructions[inst.next as usize];
        let splat = Value::temp(inst.result);
        let left = mul.ops[0] == splat;
        if mul.op != Opcode::Vector
            || mul.sub != VectorOp::Pmulld.0
            || left == (mul.ops[1] == splat)
        {
            return Ok(kNoId);
        }
        let lane = mask as u32 / 0x55;
        let field = ((lane & 1) << 21) | ((lane & 2) << 10);
        let combined = self.packed_multiply_accumulate(mul, Some(inst), field)?;
        if combined != kNoId {
            return Ok(combined);
        }
        let dest = self.vectors_[mul.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        let input = self.vector_value(mul.ops[usize::from(left)], 16)?;
        let factor = self.vector_value(inst.ops[0], 17)?;
        self.out_.emit(Op::VMulLaneS, dest, input, factor, field)?;
        self.save_vector(dest, mul.result)?;
        Ok(inst.next)
    }

    pub(super) fn vector_value(&mut self, src: Value, scratch: u32) -> Result<u32, Error> {
        let index = src.index as usize;
        if src.is(ValueKind::Temp) && self.vectors_[index] != kNoId {
            return Ok(self.vectors_[index]);
        }
        if src.is(ValueKind::Integer) {
            let bits = self.body_.literals[index];
            self.constant(16, bits.low)?;
            self.out_.emit(Op::FmovDX, scratch, 16, 0, 0)?;
            if bits.high != 0 {
                self.constant(16, bits.high)?;
                self.out_.emit(Op::VInsHi, scratch, 16, 0, 0)?;
            }
        } else if src.is(ValueKind::Temp) && memory_value(self.body_.temps[index].r#type) {
            self.vector_home(false, scratch, src.index)?;
        } else {
            self.address(16, src)?;
            self.out_.emit(Op::LdrQ, scratch, 16, 0, 0)?;
        }
        Ok(scratch)
    }

    pub(super) fn save_vector(&mut self, reg: u32, id: TempId) -> Result<(), Error> {
        if self.vectors_[id as usize] != kNoId {
            self.vector_move(self.vectors_[id as usize], reg)?;
        } else {
            self.vector_home(true, reg, id)?;
        }
        Ok(())
    }

    pub(super) fn vector_home(&mut self, store: bool, reg: u32, id: TempId) -> Result<(), Error> {
        let op = if store { Op::StrQ } else { Op::LdrQ };
        let offset = self.homes_[id as usize];
        if (self.call_result_slots_.is_empty() || self.call_result_slots_[id as usize] == kNoId)
            && offset.is_multiple_of(16)
            && offset / 16 < 4096
        {
            self.out_
                .emit(op, reg, self.frame_base(), 0, (offset / 16) << 10)?;
        } else {
            self.home_address(16, id)?;
            self.out_.emit(op, reg, 16, 0, 0)?;
        }
        Ok(())
    }

    fn vector_shift(
        &mut self,
        op: VectorOp,
        dest: u32,
        source: u32,
        count: u64,
    ) -> Result<(), BadAlloc> {
        let left = op.0 < VectorOp::Psrlwi.0;
        let arithmetic = op.0 >= VectorOp::Psrawi.0;
        let first = if left {
            VectorOp::Psllwi
        } else if arithmetic {
            VectorOp::Psrawi
        } else {
            VectorOp::Psrlwi
        };
        let width = 16u64 << (u32::from(op.0) - u32::from(first.0));
        if count == 0 {
            self.vector_move(dest, source)?;
        } else if count >= width && !arithmetic {
            self.out_.emit(Op::VEor, dest, dest, dest, 0)?;
        } else {
            let shift = if left {
                width + count
            } else {
                2 * width - count.min(width)
            };
            let op = if left {
                Op::VShl
            } else if arithmetic {
                Op::VSshr
            } else {
                Op::VUshr
            };
            self.out_.emit(op, dest, source, 0, (shift as u32) << 16)?;
        }
        Ok(())
    }

    // MOVI can broadcast a single byte in each word. A following multiply
    // can instead read a broadcast floating value directly by element.
    fn scalar_splat(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        if inst.next == kNoId || self.uses_[inst.result as usize] != 1 {
            return Ok(kNoId);
        }
        let op = VectorOp(inst.sub);
        let wide = op == VectorOp::Fromf64;
        let body = self.body_;
        let shuffle = &body.instructions[inst.next as usize];
        if shuffle.op != Opcode::Vector
            || shuffle.sub != VectorOp::Pshufd.0
            || shuffle.ops[0] != Value::temp(inst.result)
            || !shuffle.ops[2].is(ValueKind::Integer)
            || body.literals[shuffle.ops[2].index as usize].low != if wide { 0x44 } else { 0 }
        {
            return Ok(kNoId);
        }
        let dest = self.vectors_[shuffle.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        if op != VectorOp::Fromi32 {
            let source = self.fp_operand(
                inst.ops[0],
                Type::scalar(if wide { TypeKind::F64 } else { TypeKind::F32 }),
                16,
            )?;
            let splat = Value::temp(shuffle.result);
            let mul = &body.instructions[if shuffle.next == kNoId {
                inst.next
            } else {
                shuffle.next
            } as usize];
            if shuffle.next != kNoId
                && self.uses_[shuffle.result as usize] == 1
                && mul.op == Opcode::Vector
                && VectorOp(mul.sub)
                    == if wide {
                        VectorOp::Mulpd
                    } else {
                        VectorOp::Mulps
                    }
                && (mul.ops[0] == splat) != (mul.ops[1] == splat)
            {
                let input = self.vector_value(mul.ops[usize::from(mul.ops[0] == splat)], 17)?;
                let product = self.vectors_[mul.result as usize];
                let product = if product == kNoId { 16 } else { product };
                self.out_
                    .emit(Op::VFmulElem, product, input, source, u32::from(wide) << 22)?;
                self.save_vector(product, mul.result)?;
                return Ok(shuffle.next);
            }
            self.out_
                .emit(if wide { Op::VDupD } else { Op::VDupS }, dest, source, 0, 0)?;
            self.save_vector(dest, shuffle.result)?;
            return Ok(inst.next);
        }
        if inst.ops[0].is(ValueKind::Integer) {
            let bits = body.literals[inst.ops[0].index as usize].low as u32;
            for byte in 0..4 {
                if bits & !(0xff << (8 * byte)) == 0 {
                    let imm = bits >> (8 * byte);
                    self.out_.emit(
                        Op::VMovIS,
                        dest,
                        0,
                        0,
                        (1 << 30) | ((imm & 0xe0) << 11) | ((imm & 31) << 5) | (byte << 13),
                    )?;
                    self.save_vector(dest, shuffle.result)?;
                    return Ok(inst.next);
                }
            }
        }
        let reg = self.operand_register(inst.ops[0], Type::scalar(TypeKind::I32), 9)?;
        self.out_.emit(Op::VDupWS, dest, reg, 0, 0)?;
        self.save_vector(dest, shuffle.result)?;
        Ok(inst.next)
    }

    fn vector_shuffle(&mut self, inst: &Instruction, source: u32) -> Result<(), Error> {
        let mask = self.body_.literals[inst.ops[2].index as usize].low as u32;
        let op = VectorOp(inst.sub);
        if op == VectorOp::Pshuflw || op == VectorOp::Pshufhw {
            let first = if op == VectorOp::Pshufhw { 4 } else { 0 };
            self.vector_move(17, source)?;
            for i in 0..4 {
                let lane = (mask >> (2 * i)) & 3;
                if i != lane {
                    self.out_.emit(
                        Op::VInsH,
                        17,
                        source,
                        0,
                        ((first + i) << 18) | ((first + lane) << 12),
                    )?;
                }
            }
        } else if (mask & 3) * 0x55 == mask || mask == 0x44 || mask == 0xee {
            let dest = self.vectors_[inst.result as usize];
            let dest = if dest == kNoId { 17 } else { dest };
            if mask == 0x44 || mask == 0xee {
                self.out_
                    .emit(Op::VDupD, dest, source, 0, u32::from(mask == 0xee) << 20)?;
            } else {
                self.out_
                    .emit(Op::VDupS, dest, source, 0, (mask & 3) << 19)?;
            }
            self.save_vector(dest, inst.result)?;
            return Ok(());
        } else if mask == 0x08 || mask == 0x88 {
            let dest = self.vectors_[inst.result as usize];
            let dest = if dest == kNoId { 17 } else { dest };
            self.out_.emit(Op::VUzp1, dest, source, source, 2 << 22)?;
            if mask == 0x08 {
                self.out_.emit(Op::VInsS, dest, dest, 0, 3 << 19)?;
            }
            self.save_vector(dest, inst.result)?;
            return Ok(());
        } else {
            for i in 0..4 {
                self.out_.emit(
                    Op::VInsS,
                    17,
                    source,
                    0,
                    (i << 19) | (((mask >> (2 * i)) & 3) << 13),
                )?;
            }
        }
        self.save_vector(17, inst.result)
    }
}

struct Pattern {
    first: VectorOp,
    last: VectorOp,
    op: Op,
    first_size: u32,
}

const PATTERNS: [Pattern; 24] = [
    Pattern {
        first: VectorOp::Punpcklbw,
        last: VectorOp::Punpcklqdq,
        op: Op::VZip1,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Punpckhbw,
        last: VectorOp::Punpckhqdq,
        op: Op::VZip2,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Unpcklps,
        last: VectorOp::Unpcklpd,
        op: Op::VZip1,
        first_size: 2,
    },
    Pattern {
        first: VectorOp::Unpckhps,
        last: VectorOp::Unpckhpd,
        op: Op::VZip2,
        first_size: 2,
    },
    Pattern {
        first: VectorOp::Movlhps,
        last: VectorOp::Movlhps,
        op: Op::VZip1,
        first_size: 3,
    },
    Pattern {
        first: VectorOp::Addps,
        last: VectorOp::Addpd,
        op: Op::VFadd,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Subps,
        last: VectorOp::Subpd,
        op: Op::VFsub,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Mulps,
        last: VectorOp::Mulpd,
        op: Op::VFmul,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Divps,
        last: VectorOp::Divpd,
        op: Op::VFdiv,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Sqrtps,
        last: VectorOp::Sqrtpd,
        op: Op::VFsqrt,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Paddb,
        last: VectorOp::Paddq,
        op: Op::VAdd,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Psubb,
        last: VectorOp::Psubq,
        op: Op::VSub,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Pmullw,
        last: VectorOp::Pmulld,
        op: Op::VMul,
        first_size: 1,
    },
    Pattern {
        first: VectorOp::Pcmpeqb,
        last: VectorOp::Pcmpeqq,
        op: Op::VCmeq,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Pcmpgtb,
        last: VectorOp::Pcmpgtq,
        op: Op::VCmgt,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Pmaxsb,
        last: VectorOp::Pmaxsd,
        op: Op::VSmax,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Pmaxub,
        last: VectorOp::Pmaxud,
        op: Op::VUmax,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Pminsb,
        last: VectorOp::Pminsd,
        op: Op::VSmin,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Pminub,
        last: VectorOp::Pminud,
        op: Op::VUmin,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Paddsb,
        last: VectorOp::Paddsw,
        op: Op::VSqadd,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Paddusb,
        last: VectorOp::Paddusw,
        op: Op::VUqadd,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Psubsb,
        last: VectorOp::Psubsw,
        op: Op::VSqsub,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Psubusb,
        last: VectorOp::Psubusw,
        op: Op::VUqsub,
        first_size: 0,
    },
    Pattern {
        first: VectorOp::Pavgb,
        last: VectorOp::Pavgw,
        op: Op::VUrhadd,
        first_size: 0,
    },
];

// A nonzero literal number lets FMINNM/FMAXNM implement the bound.
fn number_bound(body: &FunctionBody, value: Value, wide: bool) -> bool {
    if !value.is(ValueKind::Float) {
        return false;
    }
    let bits = body.literals[value.index as usize].low;
    let magnitude = bits & if wide { !(1u64 << 63) } else { 0x7fffffff };
    let infinity = if wide { 0x7ffu64 << 52 } else { 0x7f800000 };
    magnitude != 0 && magnitude <= infinity
}

impl Selector<'_> {
    fn combine_float_pair(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let from = VectorOp(first.sub);
        let wide = from == VectorOp::Fromf64;
        if (from != VectorOp::Fromf32 && !wide)
            || first.next == kNoId
            || self.uses_[first.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let body = self.body_;
        let second = &body.instructions[first.next as usize];
        if second.op != Opcode::Vector
            || second.sub != first.sub
            || second.next == kNoId
            || self.uses_[second.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let merge = &body.instructions[second.next as usize];
        let reversed = merge.ops[0] == Value::temp(second.result);
        if merge.op != Opcode::Vector
            || merge.ops[usize::from(reversed)] != Value::temp(first.result)
            || merge.ops[usize::from(!reversed)] != Value::temp(second.result)
        {
            return Ok(kNoId);
        }
        let op = VectorOp(merge.sub);
        if wide && op == VectorOp::Unpcklpd && !reversed {
            let r#type = Type::scalar(TypeKind::F64);
            let lhs = self.fp_operand(first.ops[0], r#type, 16)?;
            let rhs = self.fp_operand(second.ops[0], r#type, 17)?;
            let dest = self.vectors_[merge.result as usize];
            let dest = if dest == kNoId { 16 } else { dest };
            self.out_.emit(Op::VZip1, dest, lhs, rhs, 3 << 22)?;
            self.save_vector(dest, merge.result)?;
            return Ok(second.next);
        }
        if merge.next == kNoId || self.uses_[merge.result as usize] != 1 {
            return Ok(kNoId);
        }
        let maximum = op
            == if wide {
                VectorOp::Maxpd
            } else {
                VectorOp::Maxps
            };
        if !maximum
            && op
                != if wide {
                    VectorOp::Minpd
                } else {
                    VectorOp::Minps
                }
        {
            return Ok(kNoId);
        }
        let extract = &body.instructions[merge.next as usize];
        if extract.op != Opcode::Vector
            || VectorOp(extract.sub)
                != if wide {
                    VectorOp::Tof64
                } else {
                    VectorOp::Tof32
                }
            || extract.ops[0] != Value::temp(merge.result)
        {
            return Ok(kNoId);
        }
        let r#type = extract.r#type;
        let left = if reversed { second } else { first };
        let right = if reversed { first } else { second };
        let lhs = self.fp_operand(left.ops[0], r#type, 16)?;
        let rhs = self.fp_operand(right.ops[0], r#type, 17)?;
        let dest = self.vectors_[extract.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        self.scalar_bound(
            maximum,
            wide,
            dest,
            lhs,
            rhs,
            number_bound(body, right.ops[0], wide),
        )?;
        self.save_fp(dest, extract.result)?;
        Ok(merge.next)
    }

    pub(super) fn scalar_bound(
        &mut self,
        maximum: bool,
        wide: bool,
        dest: u32,
        lhs: u32,
        rhs: u32,
        number: bool,
    ) -> Result<(), BadAlloc> {
        let precision = u32::from(wide) << 22;
        if number {
            self.out_.emit(
                if maximum { Op::Fmaxnm } else { Op::Fminnm },
                dest,
                lhs,
                rhs,
                precision,
            )?;
        } else {
            self.out_.emit(Op::Fcmp, 0, lhs, rhs, precision)?;
            self.out_.emit(
                Op::Fcsel,
                dest,
                lhs,
                rhs,
                precision | ((if maximum { 12 } else { 4 }) << 12),
            )?;
        }
        Ok(())
    }

    pub(super) fn low_lane_only(&self, made: &Instruction) -> bool {
        if self.uses_[made.result as usize] != 1 {
            return false;
        }
        let value = Value::temp(made.result);
        let mut id = made.next;
        for _ in 0..4 {
            if id == kNoId {
                break;
            }
            let inst = &self.body_.instructions[id as usize];
            if inst.ops[0] != value && inst.ops[1] != value && inst.ops[2] != value {
                id = inst.next;
                continue;
            }
            let op = VectorOp(inst.sub);
            let wide = op == VectorOp::Minpd || op == VectorOp::Maxpd;
            if inst.op != Opcode::Vector
                || (!wide && op != VectorOp::Minps && op != VectorOp::Maxps)
                || inst.next == kNoId
                || self.uses_[inst.result as usize] != 1
            {
                return false;
            }
            let extract = &self.body_.instructions[inst.next as usize];
            return extract.op == Opcode::Vector
                && VectorOp(extract.sub)
                    == if wide {
                        VectorOp::Tof64
                    } else {
                        VectorOp::Tof32
                    }
                && extract.ops[0] == Value::temp(inst.result);
        }
        false
    }

    fn lane_bound(&mut self, merge: &Instruction) -> Result<InstId, Error> {
        let op = VectorOp(merge.sub);
        let wide = op == VectorOp::Minpd || op == VectorOp::Maxpd;
        if merge.next == kNoId || self.uses_[merge.result as usize] != 1 {
            return Ok(kNoId);
        }
        let body = self.body_;
        let extract = &body.instructions[merge.next as usize];
        if extract.op != Opcode::Vector
            || VectorOp(extract.sub)
                != if wide {
                    VectorOp::Tof64
                } else {
                    VectorOp::Tof32
                }
            || extract.ops[0] != Value::temp(merge.result)
        {
            return Ok(kNoId);
        }
        let second = merge.ops[1];
        let made = if second.is(ValueKind::Temp) {
            body.temps[second.index as usize].def
        } else {
            kNoId
        };
        let from = if wide {
            VectorOp::Fromf64
        } else {
            VectorOp::Fromf32
        };
        let number = made != kNoId
            && body.instructions[made as usize].op == Opcode::Vector
            && VectorOp(body.instructions[made as usize].sub) == from
            && number_bound(body, body.instructions[made as usize].ops[0], wide);
        // A vector read only by lane bounds can share the scalar's home.
        let mut lane = |value: Value, scratch| {
            if value.is(ValueKind::Temp)
                && !self.aliases_.is_empty()
                && self.aliases_[value.index as usize] != value.index
            {
                self.fp_operand(
                    Value::temp(self.aliases_[value.index as usize]),
                    extract.r#type,
                    scratch,
                )
            } else {
                self.vector_value(value, scratch)
            }
        };
        let lhs = lane(merge.ops[0], 16)?;
        let rhs = lane(second, 17)?;
        let dest = self.vectors_[extract.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        self.scalar_bound(
            op == VectorOp::Maxps || op == VectorOp::Maxpd,
            wide,
            dest,
            lhs,
            rhs,
            number,
        )?;
        self.save_fp(dest, extract.result)?;
        Ok(merge.next)
    }

    // Ties, signed zero, and unordered inputs keep the second operand's bits.
    fn vector_minmax(
        &mut self,
        op: VectorOp,
        dest: u32,
        left: u32,
        right: u32,
    ) -> Result<(), BadAlloc> {
        let maximum = op == VectorOp::Maxps || op == VectorOp::Maxpd;
        let wide = op == VectorOp::Minpd || op == VectorOp::Maxpd;
        let mut mask = dest;
        let available = |reg| reg != left && reg != right;
        if !available(mask) {
            mask = if available(16) {
                16
            } else if available(17) {
                17
            } else {
                0
            };
        }
        let borrowed = !available(dest) && mask == 0;
        if borrowed {
            self.out_.emit(Op::FmovXD, 10, 0, 0, 0)?;
            self.out_.emit(Op::VUmovDHi, 11, 0, 0, 0)?;
        }
        self.out_.emit(
            Op::VFcmgt,
            mask,
            if maximum { left } else { right },
            if maximum { right } else { left },
            u32::from(wide) << 22,
        )?;
        if dest == right {
            self.out_.emit(Op::VBit, dest, left, mask, 0)?;
        } else if dest == left {
            self.out_.emit(Op::VBif, dest, right, mask, 0)?;
        } else {
            self.out_.emit(Op::VBsl, dest, left, right, 0)?;
        }
        if borrowed {
            self.out_.emit(Op::FmovDX, 0, 10, 0, 0)?;
            self.out_.emit(Op::VInsHi, 0, 11, 0, 0)?;
        }
        Ok(())
    }

    fn extract_integer(&mut self, source: u32, result: TempId, narrow: bool) -> Result<(), Error> {
        let reg = self.registers_[result as usize];
        let dest = if reg == kNoId { 9 } else { reg };
        let op = if narrow { Op::FmovWS } else { Op::FmovXD };
        self.out_.emit(op, dest, source, 0, 0)?;
        // Writing Wd already clears the upper half of Xd.
        self.save(dest, result, true)
    }

    pub(super) fn vector_instruction(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let shape = shape_of(op);
        let dest = self.vectors_[inst.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        if shape == VectorShape::Zero {
            self.out_.emit(Op::VEor, dest, dest, dest, 0)?;
        } else if shape == VectorShape::FromScalar || shape == VectorShape::ToScalar {
            let r#type = Type::scalar(vector_scalar_kind(op));
            let narrow = storage_bytes(r#type) == 4;
            if shape == VectorShape::ToScalar {
                let source = self.vector_value(inst.ops[0], 16)?;
                if r#type.is_float() {
                    self.save_fp(source, inst.result)?;
                } else {
                    self.extract_integer(source, inst.result, narrow)?;
                }
                return Ok(());
            }
            if r#type.is_float() {
                let held = inst.ops[0].is(ValueKind::Temp)
                    && self.vectors_[inst.ops[0].index as usize] != kNoId;
                let source = self.fp_operand(inst.ops[0], r#type, dest)?;
                if source != dest || (held && !self.low_lane_only(inst)) {
                    self.out_
                        .emit(Op::FmovFP, dest, source, 0, u32::from(!narrow) << 22)?;
                }
            } else {
                let source = self.operand_register(inst.ops[0], r#type, 9)?;
                let op = if narrow { Op::FmovSW } else { Op::FmovDX };
                self.out_.emit(op, dest, source, 0, 0)?;
            }
        } else {
            let left = self.vector_value(inst.ops[0], 16)?;
            if op.0 >= VectorOp::Psllwi.0 && op.0 <= VectorOp::Psradi.0 {
                self.vector_shift(
                    op,
                    dest,
                    left,
                    self.body_.literals[inst.ops[2].index as usize].low,
                )?;
                self.save_vector(dest, inst.result)?;
                return Ok(());
            }
            if matches!(op, VectorOp::Pshufd | VectorOp::Pshuflw | VectorOp::Pshufhw)
                || (op == VectorOp::Shufps && inst.ops[0] == inst.ops[1])
            {
                return self.vector_shuffle(inst, left);
            }
            if shape == VectorShape::Mask {
                self.vector_signs(op, left)?;
                return self.save(9, inst.result, true);
            }
            let right = if shape == VectorShape::Binary || shape == VectorShape::BinaryImmediate {
                self.vector_value(inst.ops[1], 17)?
            } else {
                0
            };
            if op.0 >= VectorOp::Packsswb.0 && op.0 <= VectorOp::Packusdw.0 {
                let narrow = if op.0 < VectorOp::Packuswb.0 {
                    Op::VSqxtn
                } else {
                    Op::VSqxtun
                };
                let size = u32::from(op == VectorOp::Packssdw || op == VectorOp::Packusdw) << 22;
                // Keep both inputs live until the upper half has been inserted.
                let body = self.body_;
                let low_half = inst.ops[0] == inst.ops[1]
                    && inst.next != kNoId
                    && self.uses_[inst.result as usize] == 1
                    && body.instructions[inst.next as usize].op == Opcode::Vector
                    && body.instructions[inst.next as usize].sub == VectorOp::Toi64.0
                    && body.instructions[inst.next as usize].ops[0] == Value::temp(inst.result);
                let packed = if dest == right && !low_half { 16 } else { dest };
                self.out_.emit(narrow, packed, left, 0, size)?;
                if !low_half {
                    self.out_.emit(narrow, packed, right, 0, size | (1 << 30))?;
                }
                self.save_vector(packed, inst.result)?;
                return Ok(());
            }
            for pattern in &PATTERNS {
                if op.0 >= pattern.first.0 && op.0 <= pattern.last.0 {
                    self.out_.emit(
                        pattern.op,
                        dest,
                        left,
                        right,
                        (pattern.first_size + u32::from(op.0) - u32::from(pattern.first.0)) << 22,
                    )?;
                    self.save_vector(dest, inst.result)?;
                    return Ok(());
                }
            }
            match op {
                VectorOp::Minps | VectorOp::Minpd | VectorOp::Maxps | VectorOp::Maxpd => {
                    self.vector_minmax(op, dest, left, right)?;
                }
                VectorOp::Pmaddwd => {
                    // Sign-extend both halves before adding adjacent pairs.
                    let dest_is_input = dest == left || dest == right;
                    let low = if dest_is_input {
                        dest
                    } else if dest == 16 {
                        17
                    } else {
                        16
                    };
                    let mut high = dest;
                    if dest_is_input {
                        high = if left != 17 && right != 17 {
                            17
                        } else if left != 16 && right != 16 {
                            16
                        } else {
                            0
                        };
                    }
                    if high == 0 && dest_is_input {
                        self.out_.emit(Op::FmovXD, 10, 0, 0, 0)?;
                        self.out_.emit(Op::VUmovDHi, 11, 0, 0, 0)?;
                    }
                    self.out_.emit(Op::VSmullH, high, left, right, 1 << 30)?;
                    self.out_.emit(Op::VSmullH, low, left, right, 0)?;
                    self.out_.emit(Op::VAddpS, dest, low, high, 0)?;
                    if high == 0 && dest_is_input {
                        self.out_.emit(Op::FmovDX, 0, 10, 0, 0)?;
                        self.out_.emit(Op::VInsHi, 0, 11, 0, 0)?;
                    }
                }
                VectorOp::Cvtdq2pd => {
                    self.out_.emit(Op::VSxtl2d, dest, left, 0, 0)?;
                    self.out_.emit(Op::VScvtf, dest, dest, 0, 1 << 22)?;
                }
                VectorOp::Cvtdq2ps => self.out_.emit(Op::VScvtf, dest, left, 0, 0)?,
                VectorOp::Cvtps2pd | VectorOp::Cvtpd2ps => {
                    self.out_.emit(
                        if op == VectorOp::Cvtps2pd {
                            Op::VFcvtl
                        } else {
                            Op::VFcvtn
                        },
                        dest,
                        left,
                        0,
                        0,
                    )?;
                }
                VectorOp::Movhlps => self.out_.emit(Op::VZip2, dest, right, left, 3 << 22)?,
                VectorOp::Pand | VectorOp::Andps | VectorOp::Andpd => {
                    self.out_.emit(Op::VAnd, dest, left, right, 0)?;
                }
                VectorOp::Pandn | VectorOp::Andnps | VectorOp::Andnpd => {
                    self.out_.emit(Op::VBic, dest, right, left, 0)?;
                }
                VectorOp::Por | VectorOp::Orps | VectorOp::Orpd => {
                    self.out_.emit(Op::VOrr, dest, left, right, 0)?;
                }
                VectorOp::Pxor | VectorOp::Xorps | VectorOp::Xorpd => {
                    self.out_.emit(Op::VEor, dest, left, right, 0)?;
                }
                _ => {
                    let immediate = if inst.ops[2].is(ValueKind::Integer) {
                        self.body_.literals[inst.ops[2].index as usize].low as u32
                    } else {
                        0
                    };
                    let lanes = Lanes {
                        dest,
                        left,
                        right,
                        immediate,
                    };
                    if let Some(place) = self.vector_sequence(op, lanes)? {
                        return self.save_vector(place, inst.result);
                    }
                    let mut message =
                        ByteString::from_bytes(b"unsupported AArch64 vector operation: ")?;
                    message.append(spelling_VectorOp(op).to_bytes())?;
                    return Err(AArch64Error::new(&message)?.into());
                }
            }
        }
        self.save_vector(dest, inst.result)
    }
}
