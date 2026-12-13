//! Translation of dev/src/aarch64/integer.cpp.
use super::aarch64_abi_h::memory_value;
use super::aarch64_logical_immediate_h::logical_immediate;
use super::aarch64_mir_h::{BitTest, Fixup, Op, nzcv_satisfying};
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::exact_division_h::odd_inverse;
use super::lowir_instruction_h::{BlockId, InstId, Instruction, TempId, Value, kNoId};
use super::lowir_model_h::IF_EXACT;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, UnaryOp, ValueKind, integer_bits,
};
use super::scalar_fold_h::same_literal;
use super::switch_plan_h::{
    CaseCluster, cluster_switch_cases, kNativeSearchGaps, kNativeSearchRuns, kNativeSwitchTargets,
    native_table,
};
use crate::compat::vector;

impl Selector<'_> {
    pub(super) fn operand_register(
        &mut self,
        operand: Value,
        r#type: Type,
        scratch: u32,
    ) -> Result<u32, Error> {
        if operand.is(ValueKind::Temp) && self.registers_[operand.index as usize] != kNoId {
            return Ok(self.registers_[operand.index as usize]);
        }
        self.value(scratch, operand, r#type)?;
        Ok(scratch)
    }

    pub(super) fn conditional_bit_edges(
        &mut self,
        block: BlockId,
        branch: &Instruction,
        test: Op,
        source: u32,
        bit: u32,
        width: u32,
    ) -> Result<(), Error> {
        let mut field = 0;
        logical_immediate(1u64 << bit, if width <= 32 { 32 } else { 64 }, &mut field);
        let pc = self.out_.code.len() as u32;
        self.out_.emit(
            if width <= 32 { Op::AndImmW } else { Op::AndImm },
            9,
            source,
            0,
            field,
        )?;
        self.conditional_edges(block, branch, test, 9)?;
        vector::push(&mut self.bit_tests_, BitTest { pc, bit })?;
        Ok(())
    }

    pub(super) fn bit_branch(
        &mut self,
        inst: &Instruction,
        block: BlockId,
        shift: Option<&Instruction>,
    ) -> Result<InstId, Error> {
        let width = integer_bits(inst.r#type.kind());
        if inst.next == kNoId || self.uses_[inst.result as usize] != 1 || width == 0 || width > 64 {
            return Ok(kNoId);
        }
        let mut edge = inst.next;
        let mut condition = Value::temp(inst.result);
        let mut test_zero = Op::Cbz;
        let test = &self.body_.instructions[edge as usize];
        if test.op == Opcode::Compare
            && test.r#type == inst.r#type
            && test.ops[0] == condition
            && test.ops[1].is(ValueKind::Integer)
            && self.body_.literals[test.ops[1].index as usize].low == 0
            && (test.sub == ComparePredicate::Ne.0 || test.sub == ComparePredicate::Eq.0)
            && self.uses_[test.result as usize] == 1
            && test.next != kNoId
        {
            test_zero = if test.sub == ComparePredicate::Eq.0 {
                Op::Cbnz
            } else {
                Op::Cbz
            };
            condition = Value::temp(test.result);
            edge = test.next;
        }
        let branch = &self.body_.instructions[edge as usize];
        if branch.op != Opcode::Branch || branch.ops[0] != condition {
            return Ok(kNoId);
        }
        let (mut operand, mut mask) = (inst.ops[0], inst.ops[1]);
        let (src, bit);
        if let Some(shift) = shift {
            if operand == Value::temp(shift.result) {
                std::mem::swap(&mut operand, &mut mask);
            }
            if mask != Value::temp(shift.result) || operand == mask || !operand.is(ValueKind::Temp)
            {
                return Ok(kNoId);
            }
            let word = self.operand_register(operand, inst.r#type, 10)?;
            let index = self.operand_register(shift.ops[1], shift.r#type, 11)?;
            self.out_.emit(
                if width == 32 { Op::LsrW } else { Op::Lsr },
                9,
                word,
                index,
                0,
            )?;
            src = 9;
            bit = 0;
        } else {
            if operand.is(ValueKind::Integer) {
                std::mem::swap(&mut operand, &mut mask);
            }
            if !mask.is(ValueKind::Integer) {
                return Ok(kNoId);
            }
            let value = self.body_.literals[mask.index as usize].low & (u64::MAX >> (64 - width));
            if value == 0 || value & (value - 1) != 0 {
                return Ok(kNoId);
            }
            bit = value.trailing_zeros();
            src = self.operand_register(operand, inst.r#type, 10)?;
        }
        self.conditional_bit_edges(block, branch, test_zero, src, bit, width)?;
        Ok(edge)
    }
}

// Literal division selection shared by the emitter and the allocator.
struct DivisionPlan {
    multiplier: u64,
    shift: u32,
    zeros: u32,
    sign: bool,
    remainder: bool,
    add: bool,
}

fn division_plan(op: BinaryOp, raw: u64, bits: u32) -> Option<DivisionPlan> {
    use super::constant_division_h::{
        narrow_unsigned_magic, signed_magic, unsigned_magic, word_magic,
    };

    let mut plan = DivisionPlan {
        multiplier: 0,
        shift: 0,
        zeros: 0,
        sign: op == BinaryOp::Div || op == BinaryOp::Mod,
        remainder: op == BinaryOp::Mod || op == BinaryOp::UMod,
        add: false,
    };
    if !plan.sign && op != BinaryOp::UDiv && op != BinaryOp::UMod {
        return None;
    }
    if bits == 32 {
        let divisor = raw as u32;
        if divisor <= 1 || divisor > i32::MAX as u32 || divisor & (divisor - 1) == 0 {
            return None;
        }
        let magic = word_magic(u64::from(divisor), if plan.sign { 31 } else { 32 });
        plan.multiplier = magic.multiplier;
        plan.shift = magic.shift;
        plan.add = plan.sign && magic.multiplier > i32::MAX as u64;
        return (magic.multiplier <= u32::MAX as u64).then_some(plan);
    }
    if bits != 64 {
        return None;
    }
    let magnitude = if plan.sign && (raw as i64) < 0 {
        raw.wrapping_neg()
    } else {
        raw
    };
    if magnitude <= 2 || magnitude & (magnitude - 1) == 0 {
        return None;
    }
    if plan.sign {
        let magic = signed_magic::<64>(raw as i64);
        plan.multiplier = magic.multiplier as u64;
        plan.shift = magic.shift;
        return Some(plan);
    }
    let mut magic = unsigned_magic::<64>(raw);
    if magic.add && raw & 1 == 0 {
        plan.zeros = raw.trailing_zeros();
        magic = narrow_unsigned_magic(raw >> plan.zeros, 64 - plan.zeros);
    }
    plan.multiplier = magic.multiplier;
    plan.shift = magic.shift;
    plan.add = magic.add;
    Some(plan)
}

pub(super) fn division_constants(inst: &Instruction, body: &FunctionBody) -> Option<(u64, u64)> {
    let op = BinaryOp(inst.sub);
    if inst.op != Opcode::Binary
        || !inst.r#type.is_integer()
        || !inst.ops[1].is(ValueKind::Integer)
        || ((op == BinaryOp::Div || op == BinaryOp::UDiv) && (inst.flags & IF_EXACT.0) != 0)
    {
        return None;
    }
    let bits = integer_bits(inst.r#type.kind());
    let raw = body.literals[inst.ops[1].index as usize].low;
    let plan = division_plan(op, raw, bits)?;
    let divisor = if plan.remainder {
        if bits == 32 {
            u64::from(raw as u32)
        } else {
            raw
        }
    } else {
        0
    };
    Some((plan.multiplier, divisor))
}

impl Selector<'_> {
    pub(super) fn condition_register(
        &mut self,
        operand: Value,
        scratch: u32,
    ) -> Result<u32, Error> {
        let ty = self.type_of(operand, Type::scalar(TypeKind::I64));
        if ty.kind() != TypeKind::I128 {
            return self.operand_register(operand, ty, scratch);
        }
        self.pair(operand, scratch, 15)?;
        self.out_.emit(Op::Orr, scratch, scratch, 15, 0)?;
        Ok(scratch)
    }

    pub(super) fn word_condition(&self, operand: Value) -> bool {
        integer_bits(self.type_of(operand, Type::scalar(TypeKind::I64)).kind()) == 32
    }

    pub(super) fn narrow_left(
        &mut self,
        src: Value,
        ty: Type,
        result: TempId,
        width: u32,
        count: u32,
    ) -> Result<(), Error> {
        if count >= width {
            return self.save(31, result, true);
        }
        let reg = self.registers_[result as usize];
        let dest = if reg == kNoId { 9 } else { reg };
        let source = self.operand_register(src, ty, 10)?;
        self.out_.emit(
            Op::UbfmW,
            dest,
            source,
            0,
            ((count.wrapping_neg() & 31) << 16) | ((width - count - 1) << 10),
        )?;
        self.save(dest, result, true)
    }

    fn constant_quotient(
        &mut self,
        inst: &Instruction,
        mut divisor: u64,
        bits: u32,
        lhs: u32,
        dst: u32,
    ) -> Result<bool, Error> {
        let op = BinaryOp(inst.sub);
        let sign = op == BinaryOp::Div;
        if (!sign && op != BinaryOp::UDiv) || (bits != 32 && bits != 64) {
            return Ok(false);
        }
        let w = bits == 32;
        if w {
            divisor = u64::from(divisor as u32);
        }
        if divisor == 0 {
            return Ok(false);
        }
        let negative = sign && divisor >> (bits - 1) != 0;
        let magnitude = if negative {
            if w {
                u64::from(divisor.wrapping_neg() as u32)
            } else {
                divisor.wrapping_neg()
            }
        } else {
            divisor
        };
        let shift = magnitude.trailing_zeros();
        let odd = magnitude >> shift;
        let exact = inst.flags & IF_EXACT.0 != 0;
        if odd != 1 && !exact {
            return Ok(false);
        }
        let mut from = lhs;
        if shift != 0 {
            if sign && !exact {
                self.out_.emit(
                    if w { Op::SbfmW } else { Op::Sbfm },
                    9,
                    lhs,
                    0,
                    ((bits - 1) << 16) | ((bits - 1) << 10),
                )?;
                self.out_.emit(
                    if w { Op::AddW } else { Op::Add },
                    9,
                    lhs,
                    9,
                    (1 << 22) | ((bits - shift) << 10),
                )?;
                from = 9;
            }
            let encoding = if sign {
                if w { Op::SbfmW } else { Op::Sbfm }
            } else if w {
                Op::UbfmW
            } else {
                Op::Ubfm
            };
            self.out_
                .emit(encoding, dst, from, 0, (shift << 16) | ((bits - 1) << 10))?;
            from = dst;
        }
        if odd != 1 {
            let mut inverse = odd_inverse(odd);
            if negative {
                inverse = inverse.wrapping_neg();
            }
            self.constant(
                11,
                if w {
                    u64::from(inverse as u32)
                } else {
                    inverse
                },
            )?;
            self.out_
                .emit(if w { Op::MulW } else { Op::Mul }, dst, from, 11, 0)?;
        } else if negative {
            self.out_
                .emit(if w { Op::SubW } else { Op::Sub }, dst, 31, from, 0)?;
        } else if from != dst {
            self.out_
                .emit(if w { Op::OrrW } else { Op::Orr }, dst, 31, from, 0)?;
        }
        self.save(dst, inst.result, true)?;
        Ok(true)
    }

    fn constant_division(
        &mut self,
        inst: &Instruction,
        raw: u64,
        bits: u32,
        lhs: u32,
        dst: u32,
    ) -> Result<bool, Error> {
        let Some(plan) = division_plan(BinaryOp(inst.sub), raw, bits) else {
            return Ok(false);
        };
        // Only an instruction in the live, shared body has a held-register entry.
        let address = std::ptr::from_ref(inst).addr();
        let start = self.body_.instructions.as_ptr().addr();
        let size = std::mem::size_of::<Instruction>();
        let offset = address.wrapping_sub(start);
        let id = if offset / size < self.body_.instructions.len() && offset.is_multiple_of(size) {
            (offset / size) as InstId
        } else {
            kNoId
        };
        let held = &self.held_divisions_;
        let position = crate::compat::algorithm::lower_bound(held, &(id, 0), &|a, b| a < b);
        let regs = if position < held.len() && held[position].0 == id {
            held[position].1
        } else {
            !0
        };
        let multiplier = regs & 255;
        let divisor_reg = (regs >> 8) & 255;
        let quotient = if plan.remainder { 9 } else { dst };
        let factor = if multiplier == 255 { 11 } else { multiplier };
        if multiplier == 255 {
            self.constant(11, plan.multiplier)?;
        }
        if bits == 32 {
            self.out_.emit(
                if plan.sign { Op::Smull } else { Op::Umull },
                9,
                lhs,
                factor,
                0,
            )?;
            if plan.add {
                self.out_.emit(Op::Add, 9, 9, lhs, 32 << 10)?;
            }
            self.out_.emit(
                if plan.sign { Op::Sbfm } else { Op::Ubfm },
                if plan.sign { 9 } else { quotient },
                9,
                0,
                (plan.shift << 16) | (63 << 10),
            )?;
            if plan.sign {
                self.out_
                    .emit(Op::AddW, quotient, 9, lhs, (1 << 22) | (31 << 10))?;
            }
        } else if plan.sign {
            self.out_.emit(Op::Smulh, 9, lhs, factor, 0)?;
            let positive = raw as i64 > 0;
            if positive != (plan.multiplier as i64 > 0) {
                self.out_
                    .emit(if positive { Op::Add } else { Op::Sub }, 9, 9, lhs, 0)?;
            }
            if plan.shift != 0 {
                self.out_
                    .emit(Op::Sbfm, 9, 9, 0, (plan.shift << 16) | (63 << 10))?;
            }
            self.out_
                .emit(Op::Add, quotient, 9, 9, (1 << 22) | (63 << 10))?;
        } else {
            if plan.zeros != 0 {
                self.out_
                    .emit(Op::Ubfm, 9, lhs, 0, (plan.zeros << 16) | (63 << 10))?;
            }
            self.out_.emit(
                Op::Umulh,
                9,
                if plan.zeros != 0 { 9 } else { lhs },
                factor,
                0,
            )?;
            let mut shift = plan.shift;
            if plan.add {
                self.out_.emit(Op::Sub, 11, lhs, 9, 0)?;
                self.out_.emit(Op::Add, 9, 9, 11, (1 << 22) | (1 << 10))?;
                shift -= 1;
            }
            if shift != 0 {
                self.out_
                    .emit(Op::Ubfm, quotient, 9, 0, (shift << 16) | (63 << 10))?;
            } else if quotient != 9 {
                self.out_.emit(Op::Orr, quotient, 31, 9, 0)?;
            }
        }
        if plan.remainder {
            if divisor_reg == 255 {
                self.constant(
                    11,
                    if bits == 32 {
                        u64::from(raw as u32)
                    } else {
                        raw
                    },
                )?;
            }
            self.out_.emit(
                if bits == 32 { Op::MsubW } else { Op::Msub },
                dst,
                quotient,
                if divisor_reg == 255 { 11 } else { divisor_reg },
                lhs << 10,
            )?;
        }
        self.save(dst, inst.result, true)?;
        Ok(true)
    }

    pub(super) fn build_held_constants(&mut self, block: BlockId) -> Result<(), Error> {
        for index in 0..self.held_constants_.len() {
            let held = &self.held_constants_[index];
            if held.block == block {
                self.constant(held.reg, held.value)?;
            }
        }
        Ok(())
    }

    pub(super) fn simple_binary(&mut self, inst: &Instruction) -> Result<bool, Error> {
        let op = BinaryOp(inst.sub);
        let ty = inst.r#type;
        let bits = if ty.is_pointer() {
            64
        } else {
            integer_bits(ty.kind())
        };
        let logical = matches!(op, BinaryOp::And | BinaryOp::Or | BinaryOp::Xor);
        let small = matches!(bits, 1 | 8 | 16);
        if small
            && matches!(op, BinaryOp::Shl | BinaryOp::UShr)
            && inst.ops[1].is(ValueKind::Integer)
        {
            let count = self.body_.literals[inst.ops[1].index as usize].low;
            if count >= u64::from(bits) {
                return Ok(false);
            }
            let count = count as u32;
            if op == BinaryOp::Shl {
                self.narrow_left(inst.ops[0], ty, inst.result, bits, count)?;
            } else {
                let reg = self.registers_[inst.result as usize];
                let dest = if reg == kNoId { 9 } else { reg };
                let src = self.operand_register(inst.ops[0], ty, 10)?;
                self.out_
                    .emit(Op::UbfmW, dest, src, 0, (count << 16) | ((bits - 1) << 10))?;
                self.save(dest, inst.result, true)?;
            }
            return Ok(true);
        }
        if bits != 32
            && bits != 64
            && !(small && (logical || op == BinaryOp::Add || op == BinaryOp::Sub))
        {
            return Ok(false);
        }
        let (mut lhs, mut rhs) = (inst.ops[0], inst.ops[1]);
        if matches!(
            op,
            BinaryOp::Add | BinaryOp::Mul | BinaryOp::And | BinaryOp::Or | BinaryOp::Xor
        ) && lhs.is(ValueKind::Integer)
        {
            std::mem::swap(&mut lhs, &mut rhs);
        }
        let left = self.operand_register(lhs, ty, 10)?;
        let reg = self.registers_[inst.result as usize];
        let dest = if reg == kNoId { 9 } else { reg };
        let w = bits <= 32;
        let canonical = |v: Value| {
            v.is(ValueKind::Integer)
                || (v.is(ValueKind::Temp)
                    && self.body_.temps[v.index as usize].r#type == ty
                    && !self.loose(v.index))
        };
        let normalized = bits >= 32 || (logical && canonical(lhs) && canonical(rhs));
        if matches!(op, BinaryOp::Add | BinaryOp::Sub) && rhs.is(ValueKind::Integer) {
            let raw = self.body_.literals[rhs.index as usize].low;
            let sign = 1u64 << (bits - 1);
            let value = if small {
                ((raw & (2 * sign - 1)) ^ sign).wrapping_sub(sign)
            } else {
                raw
            };
            let signed_value = if w {
                i64::from(value as i32)
            } else {
                value as i64
            };
            let magnitude = signed_value.unsigned_abs();
            let shift = if magnitude & 4095 == 0 { 12 } else { 0 };
            if (magnitude >> shift) <= 4095 {
                let sub = (op == BinaryOp::Sub) != (signed_value < 0);
                let encoding = if sub {
                    if w { Op::SubIW } else { Op::SubI }
                } else if w {
                    Op::AddIW
                } else {
                    Op::AddI
                };
                self.out_.emit(
                    encoding,
                    dest,
                    left,
                    0,
                    (if shift != 0 { 1 << 22 } else { 0 }) | ((magnitude >> shift) as u32) << 10,
                )?;
                self.save(dest, inst.result, normalized)?;
                return Ok(true);
            }
        }
        if rhs.is(ValueKind::Integer) {
            let raw = self.body_.literals[rhs.index as usize].low;
            let factor = if w { u64::from(raw as u32) } else { raw };
            if matches!(op, BinaryOp::Div | BinaryOp::UDiv)
                && self.constant_quotient(inst, raw, bits, left, dest)?
            {
                return Ok(true);
            }
            if self.level_ >= 3
                && !ty.is_pointer()
                && matches!(
                    op,
                    BinaryOp::Div | BinaryOp::Mod | BinaryOp::UDiv | BinaryOp::UMod
                )
                && self.constant_division(inst, raw, bits, left, dest)?
            {
                return Ok(true);
            }
            if op == BinaryOp::Mul && factor > 2 && (factor - 1) & (factor - 2) == 0 {
                self.out_.emit(
                    if w { Op::AddW } else { Op::Add },
                    dest,
                    left,
                    left,
                    (factor - 1).trailing_zeros() << 10,
                )?;
                self.save(dest, inst.result, true)?;
                return Ok(true);
            }
            let scale = op == BinaryOp::Mul
                && raw != 0
                && raw & (raw - 1) == 0
                && (!w || raw <= u64::from(u32::MAX));
            if scale || matches!(op, BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr) {
                let shift = if scale {
                    raw.trailing_zeros()
                } else {
                    raw as u32 & (bits - 1)
                };
                let insert = scale || op == BinaryOp::Shl;
                let r = if insert {
                    shift.wrapping_neg() & (bits - 1)
                } else {
                    shift
                };
                let end = if insert { bits - 1 - shift } else { bits - 1 };
                let encoding = if op == BinaryOp::Shr {
                    if w { Op::SbfmW } else { Op::Sbfm }
                } else if w {
                    Op::UbfmW
                } else {
                    Op::Ubfm
                };
                self.out_
                    .emit(encoding, dest, left, 0, (r << 16) | (end << 10))?;
                self.save(dest, inst.result, true)?;
                return Ok(true);
            }
            let mut field = 0;
            let mask = if bits < 32 {
                raw & ((1u64 << bits) - 1)
            } else {
                raw
            };
            if logical && logical_immediate(mask, if w { 32 } else { 64 }, &mut field) {
                let selected = if op == BinaryOp::And {
                    if w { Op::AndImmW } else { Op::AndImm }
                } else if op == BinaryOp::Or {
                    if w { Op::OrrImmW } else { Op::OrrImm }
                } else if w {
                    Op::EorImmW
                } else {
                    Op::EorImm
                };
                self.out_.emit(selected, dest, left, 0, field)?;
                self.save(dest, inst.result, normalized)?;
                return Ok(true);
            }
        }
        let right = self.operand_register(rhs, ty, 11)?;
        const NARROW: [Op; 13] = [
            Op::AddW,
            Op::SubW,
            Op::MulW,
            Op::SDivW,
            Op::SDivW,
            Op::UDivW,
            Op::UDivW,
            Op::AndW,
            Op::OrrW,
            Op::EorW,
            Op::LslW,
            Op::AsrW,
            Op::LsrW,
        ];
        const WIDE: [Op; 13] = [
            Op::Add,
            Op::Sub,
            Op::Mul,
            Op::SDiv,
            Op::SDiv,
            Op::UDiv,
            Op::UDiv,
            Op::And,
            Op::Orr,
            Op::Eor,
            Op::Lsl,
            Op::Asr,
            Op::Lsr,
        ];
        let remainder = matches!(op, BinaryOp::Mod | BinaryOp::UMod);
        self.out_.emit(
            if w { NARROW } else { WIDE }[inst.sub as usize],
            if remainder { 9 } else { dest },
            left,
            right,
            0,
        )?;
        if remainder {
            self.out_.emit(
                if w { Op::MsubW } else { Op::Msub },
                dest,
                9,
                right,
                left << 10,
            )?;
        }
        self.save(dest, inst.result, normalized)?;
        Ok(true)
    }
}

const conditions: [u32; 10] = [0, 1, 11, 13, 12, 10, 3, 9, 8, 2];

pub(super) fn integer_condition(predicate: u8) -> u32 {
    conditions[predicate as usize]
}

impl Selector<'_> {
    pub(super) fn compare_flags(&mut self, inst: &Instruction) -> Result<(), Error> {
        let ty = inst.r#type;
        let bits = integer_bits(ty.kind());
        if self.level_ != 0 && (matches!(bits, 8 | 16 | 32 | 64) || ty.is_pointer()) {
            let w = bits != 0 && bits <= 32;
            let pred = ComparePredicate(inst.sub);
            let sign = w
                && bits > 1
                && bits < 32
                && pred >= ComparePredicate::Lt
                && pred <= ComparePredicate::Ge;
            let mut lhs = self.operand_register(inst.ops[0], ty, 10)?;
            if sign {
                self.out_.emit(Op::SbfmW, 10, lhs, 0, (bits - 1) << 10)?;
                lhs = 10;
            }
            if inst.ops[1].is(ValueKind::Integer) {
                let mut raw = self.body_.literals[inst.ops[1].index as usize].low;
                if w && bits < 32 {
                    let top = 1u64 << (bits - 1);
                    raw &= 2 * top - 1;
                    if sign {
                        raw = (raw ^ top).wrapping_sub(top);
                    }
                }
                let value = if w { i64::from(raw as i32) } else { raw as i64 };
                let magnitude = value.unsigned_abs();
                let shift = if magnitude & 4095 == 0 { 12 } else { 0 };
                if (magnitude >> shift) <= 4095 {
                    let op = if value < 0 {
                        if w { Op::AddsIW } else { Op::AddsIX }
                    } else if w {
                        Op::SubsIW
                    } else {
                        Op::SubsIX
                    };
                    self.out_.emit(
                        op,
                        31,
                        lhs,
                        0,
                        (if shift != 0 { 1 << 22 } else { 0 })
                            | ((magnitude >> shift) as u32) << 10,
                    )?;
                    return Ok(());
                }
            }
            let rhs = self.operand_register(inst.ops[1], ty, 11)?;
            if sign {
                self.out_.emit(
                    Op::SubsW,
                    31,
                    lhs,
                    rhs,
                    (1 << 21) | ((if bits == 16 { 5 } else { 4 }) << 13),
                )?;
            } else {
                self.out_
                    .emit(if w { Op::SubsW } else { Op::Subs }, 31, lhs, rhs, 0)?;
            }
            return Ok(());
        }
        let pred = ComparePredicate(inst.sub);
        let sign = pred >= ComparePredicate::Lt && pred <= ComparePredicate::Ge;
        self.value(10, inst.ops[0], ty)?;
        self.value(11, inst.ops[1], ty)?;
        self.extend(10, bits, sign)?;
        self.extend(11, bits, sign)?;
        Ok(self.out_.emit(Op::Subs, 31, 10, 11, 0)?)
    }

    pub(super) fn compare(&mut self, inst: &Instruction, flags_ready: bool) -> Result<(), Error> {
        if !flags_ready {
            self.compare_flags(inst)?;
        }
        self.set_condition(inst.result, conditions[inst.sub as usize])
    }

    pub(super) fn set_condition(&mut self, result: TempId, condition: u32) -> Result<(), Error> {
        let reg = self.registers_[result as usize];
        let dest = if reg == kNoId { 9 } else { reg };
        self.out_
            .emit(Op::CsincW, dest, 31, 31, (condition ^ 1) << 12)?;
        self.save(dest, result, true)
    }

    pub(super) fn find_chosen_increments(&mut self) -> Result<(), Error> {
        self.increments_.clear();
        if self.level_ == 0 {
            return Ok(());
        }
        for block in &self.body_.blocks {
            let mut id = block.first;
            while id != kNoId {
                let select = &self.body_.instructions[id as usize];
                id = select.next;
                let bits = integer_bits(select.r#type.kind());
                if select.op != Opcode::Select || (bits != 32 && bits != 64) {
                    continue;
                }
                for k in 1..=2 {
                    let (up, same) = (select.ops[k], select.ops[3 - k]);
                    let up_index = up.index as usize;
                    if !up.is(ValueKind::Temp)
                        || !same.is(ValueKind::Temp)
                        || up == same
                        || self.uses_[up_index] != 1
                        || self.rematerialized(up.index)
                        || self.body_.temps[up_index].def == kNoId
                    {
                        continue;
                    }
                    let add = &self.body_.instructions[self.body_.temps[up_index].def as usize];
                    if add.op != Opcode::Binary
                        || add.sub != BinaryOp::Add.0
                        || add.r#type != select.r#type
                    {
                        continue;
                    }
                    let j = if add.ops[0] == same {
                        1
                    } else if add.ops[1] == same {
                        0
                    } else {
                        2
                    };
                    if j == 2
                        || !add.ops[j].is(ValueKind::Integer)
                        || self.body_.literals[add.ops[j].index as usize].low != 1
                    {
                        continue;
                    }
                    if self.increments_.is_empty() {
                        vector::assign(&mut self.increments_, self.body_.temps.len(), 0)?;
                    }
                    self.increments_[up_index] = 1;
                    break;
                }
            }
        }
        Ok(())
    }

    pub(super) fn choose(&mut self, inst: &Instruction, mut condition: u32) -> Result<(), Error> {
        let ty = inst.r#type;
        if ty.is_float() {
            return self.float_choice(inst, condition);
        }
        let (mut yes, mut no) = (inst.ops[1], inst.ops[2]);
        let reg = self.registers_[inst.result as usize];
        let dest = if reg == kNoId { 9 } else { reg };
        let bits = integer_bits(ty.kind());
        let up_yes = self.chosen_increment(yes);
        if up_yes || self.chosen_increment(no) {
            let source = self.zero_or_register(if up_yes { no } else { yes }, ty, 10)?;
            self.out_.emit(
                if bits == 32 { Op::CsincW } else { Op::Csinc },
                dest,
                source,
                source,
                (condition ^ u32::from(up_yes)) << 12,
            )?;
            return self.save(dest, inst.result, true);
        }
        let body = self.body_;
        let one = |v: Value| {
            bits != 0 && v.is(ValueKind::Integer) && body.literals[v.index as usize].low == 1
        };
        if one(yes) {
            std::mem::swap(&mut yes, &mut no);
            condition ^= 1;
        }
        let a = self.zero_or_register(yes, ty, 10)?;
        if one(no) {
            self.out_.emit(
                if bits <= 32 { Op::CsincW } else { Op::Csinc },
                dest,
                a,
                31,
                condition << 12,
            )?;
        } else {
            let b = self.zero_or_register(no, ty, 11)?;
            self.out_.emit(
                if bits == 32 { Op::CselW } else { Op::Csel },
                dest,
                a,
                b,
                condition << 12,
            )?;
        }
        let normalized = |v: Value| {
            v.is(ValueKind::Integer)
                || (v.is(ValueKind::Temp) && body.temps[v.index as usize].r#type == ty)
        };
        self.save(
            dest,
            inst.result,
            bits == 0 || bits >= 32 || (normalized(yes) && normalized(no)),
        )
    }

    pub(super) fn narrow_range_branch(
        &mut self,
        sub: &Instruction,
        block: BlockId,
    ) -> Result<InstId, Error> {
        let width = integer_bits(sub.r#type.kind());
        if (width != 8 && width != 16)
            || sub.sub != BinaryOp::Sub.0
            || sub.next == kNoId
            || self.uses_[sub.result as usize] != 1
            || !sub.ops[0].is(ValueKind::Temp)
            || self.body_.temps[sub.ops[0].index as usize].r#type != sub.r#type
            || !sub.ops[1].is(ValueKind::Integer)
            || self.loose(sub.ops[0].index)
        {
            return Ok(kNoId);
        }
        let cmp = &self.body_.instructions[sub.next as usize];
        if cmp.op != Opcode::Compare
            || cmp.next == kNoId
            || cmp.r#type != sub.r#type
            || self.uses_[cmp.result as usize] != 1
            || cmp.ops[0] != Value::temp(sub.result)
            || !cmp.ops[1].is(ValueKind::Integer)
        {
            return Ok(kNoId);
        }
        let pred = ComparePredicate(cmp.sub);
        let branch = &self.body_.instructions[cmp.next as usize];
        if (pred >= ComparePredicate::Lt && pred <= ComparePredicate::Ge)
            || branch.op != Opcode::Branch
            || branch.ops[0] != Value::temp(cmp.result)
        {
            return Ok(kNoId);
        }
        let limit = 1u32 << width;
        let base = self.body_.literals[sub.ops[1].index as usize].low as u32 & (limit - 1);
        let threshold = self.body_.literals[cmp.ops[1].index as usize].low as u32 & (limit - 1);
        if threshold >= limit - base || base > 4095 || threshold > 4095 {
            return Ok(kNoId);
        }
        let src = self.operand_register(sub.ops[0], sub.r#type, 10)?;
        self.out_.emit(Op::SubIW, 9, src, 0, base << 10)?;
        self.out_.emit(Op::SubsIW, 31, 9, 0, threshold << 10)?;
        self.conditional_edges(block, branch, Op::BCond, conditions[cmp.sub as usize] ^ 1)?;
        Ok(cmp.next)
    }
}

fn predicate_join(
    body: &FunctionBody,
    uses: &[u32],
    first: &Instruction,
    second: &Instruction,
) -> InstId {
    let (mut a, mut b) = (Value::temp(first.result), Value::temp(second.result));
    let mut id = second.next;
    for _ in 0..2 {
        if id == kNoId {
            break;
        }
        let cast = &body.instructions[id as usize];
        if cast.op != Opcode::Convert
            || cast.sub != ConvertOp::Trunc.0
            || !cast.r#type.is_integer()
            || uses[cast.result as usize] != 1
        {
            break;
        }
        if cast.ops[0] == a {
            a = Value::temp(cast.result);
        } else if cast.ops[0] == b {
            b = Value::temp(cast.result);
        } else {
            return kNoId;
        }
        id = cast.next;
    }
    if id == kNoId {
        return kNoId;
    }
    let join = &body.instructions[id as usize];
    if join.op != Opcode::Binary
        || (join.sub != BinaryOp::Or.0 && join.sub != BinaryOp::And.0)
        || !((join.ops[0] == a && join.ops[1] == b) || (join.ops[1] == a && join.ops[0] == b))
    {
        return kNoId;
    }
    id
}

fn direct_select(select: &Instruction, test: TempId) -> bool {
    select.op == Opcode::Select
        && select.ops[0] == Value::temp(test)
        && !memory_value(select.r#type)
        && !select.ops[1].is(ValueKind::Symbol)
        && !select.ops[2].is(ValueKind::Symbol)
}

impl Selector<'_> {
    pub(super) fn compare_pair(
        &mut self,
        first: &Instruction,
        block: BlockId,
    ) -> Result<InstId, Error> {
        if first.next == kNoId
            || self.uses_[first.result as usize] != 1
            || !(first.r#type.is_integer() || first.r#type.is_pointer())
            || integer_bits(first.r#type.kind()) > 64
            || first.ops[0].is(ValueKind::Symbol)
            || first.ops[1].is(ValueKind::Symbol)
        {
            return Ok(kNoId);
        }
        let second = &self.body_.instructions[first.next as usize];
        if second.op != Opcode::Compare
            || second.next == kNoId
            || self.uses_[second.result as usize] != 1
            || !second.ops[0].is(ValueKind::Temp)
            || !(second.ops[1].is(ValueKind::Temp) || second.ops[1].is(ValueKind::Integer))
        {
            return Ok(kNoId);
        }
        let width = integer_bits(second.r#type.kind());
        if (width == 0 && !second.r#type.is_pointer()) || width > 64 {
            return Ok(kNoId);
        }
        let pred = ComparePredicate(second.sub);
        let narrow = width != 0 && width < 32;
        if narrow
            && ((pred >= ComparePredicate::Lt && pred <= ComparePredicate::Ge)
                || self.body_.temps[second.ops[0].index as usize].r#type != second.r#type
                || (second.ops[1].is(ValueKind::Temp)
                    && self.body_.temps[second.ops[1].index as usize].r#type != second.r#type))
        {
            return Ok(kNoId);
        }
        let join_id = predicate_join(self.body_, &self.uses_, first, second);
        if join_id == kNoId {
            return Ok(kNoId);
        }
        let either = self.body_.instructions[join_id as usize].sub == BinaryOp::Or.0;
        self.compare_flags(first)?;
        let w = width != 0 && width <= 32;
        let lhs = self.operand_register(second.ops[0], second.r#type, 10)?;
        let rhs;
        let mut selected = if w { Op::CcmpW } else { Op::Ccmp };
        if second.ops[1].is(ValueKind::Integer) {
            let mut raw = self.body_.literals[second.ops[1].index as usize].low;
            if width != 0 && width < 64 {
                raw &= (1u64 << width) - 1;
            }
            if raw < 32 {
                selected = if w { Op::CcmpIW } else { Op::CcmpI };
                rhs = raw as u32;
            } else {
                self.constant(11, raw)?;
                rhs = 11;
            }
        } else {
            rhs = self.operand_register(second.ops[1], second.r#type, 11)?;
        }
        let cond = conditions[second.sub as usize];
        self.out_.emit(
            selected,
            nzcv_satisfying(cond ^ u32::from(!either)),
            lhs,
            rhs,
            (conditions[first.sub as usize] ^ u32::from(either)) << 12,
        )?;
        self.finish_condition(join_id, cond, block)
    }

    fn finish_condition(
        &mut self,
        mut id: InstId,
        mut condition: u32,
        block: BlockId,
    ) -> Result<InstId, Error> {
        let instructions = &self.body_.instructions;
        while instructions[id as usize].next != kNoId
            && self.uses_[instructions[id as usize].result as usize] == 1
        {
            let next_id = instructions[id as usize].next;
            let next = &instructions[next_id as usize];
            if next.ops[0] != Value::temp(instructions[id as usize].result) {
                break;
            }
            if next.op == Opcode::Branch {
                self.conditional_edges(block, next, Op::BCond, condition ^ 1)?;
                return Ok(next_id);
            }
            if next.op == Opcode::Compare
                && next.ops[1].is(ValueKind::Integer)
                && next.r#type.is_integer()
                && integer_bits(next.r#type.kind()) <= 64
                && self.body_.literals[next.ops[1].index as usize].low == 0
                && (next.sub == ComparePredicate::Eq.0 || next.sub == ComparePredicate::Ne.0)
            {
                condition ^= u32::from(next.sub == ComparePredicate::Eq.0);
            } else if next.op != Opcode::Convert
                || next.sub != ConvertOp::Trunc.0
                || !next.r#type.is_integer()
                || integer_bits(next.r#type.kind()) > 64
            {
                break;
            }
            id = next_id;
        }
        self.set_condition(instructions[id as usize].result, condition)?;
        Ok(id)
    }

    pub(super) fn compare_select_pair(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        let ty = inst.r#type;
        if inst.next == kNoId
            || self.uses_[inst.result as usize] != 1
            || !(ty.is_pointer() || (ty.is_integer() && integer_bits(ty.kind()) <= 64))
        {
            return Ok(kNoId);
        }
        let body = self.body_;
        let first = &body.instructions[inst.next as usize];
        if !direct_select(first, inst.result) || first.next == kNoId {
            return Ok(kNoId);
        }
        let bits = integer_bits(ty.kind());
        let any_predicate = ty.is_pointer() || bits == 32 || bits == 64;
        let same = |other: &Instruction, uses: &[u32]| {
            let same_operand = |k: usize| {
                inst.ops[k] == other.ops[k] || same_literal(body, ty, inst.ops[k], other.ops[k])
            };
            other.op == Opcode::Compare
                && other.next != kNoId
                && uses[other.result as usize] == 1
                && other.r#type == ty
                && (other.sub == inst.sub || any_predicate)
                && same_operand(0)
                && same_operand(1)
                && direct_select(&body.instructions[other.next as usize], other.result)
        };
        if !same(&body.instructions[first.next as usize], &self.uses_) {
            return Ok(kNoId);
        }
        self.compare_flags(inst)?;
        self.choose(first, conditions[inst.sub as usize])?;
        let mut last = inst.next;
        while body.instructions[last as usize].next != kNoId
            && same(
                &body.instructions[body.instructions[last as usize].next as usize],
                &self.uses_,
            )
        {
            let other = &body.instructions[body.instructions[last as usize].next as usize];
            self.choose(
                &body.instructions[other.next as usize],
                conditions[other.sub as usize],
            )?;
            last = other.next;
        }
        Ok(last)
    }

    pub(super) fn compare_consumer(
        &mut self,
        inst: &Instruction,
        block: BlockId,
        flags_ready: bool,
    ) -> Result<bool, Error> {
        let ty = inst.r#type;
        if inst.next == kNoId
            || self.uses_[inst.result as usize] != 1
            || !(ty.is_pointer() || (ty.is_integer() && integer_bits(ty.kind()) <= 64))
        {
            return Ok(false);
        }
        let next = &self.body_.instructions[inst.next as usize];
        if direct_select(next, inst.result) {
            if !flags_ready {
                self.compare_flags(inst)?;
            }
            self.choose(next, conditions[inst.sub as usize])?;
            return Ok(true);
        }
        if next.op != Opcode::Branch || next.ops[0] != Value::temp(inst.result) {
            return Ok(false);
        }
        let narrow = integer_bits(ty.kind());
        let pred = ComparePredicate(inst.sub);
        if !flags_ready
            && (narrow == 8 || narrow == 16)
            && (pred == ComparePredicate::Lt || pred == ComparePredicate::Ge)
            && inst.ops[1].is(ValueKind::Integer)
            && self.body_.literals[inst.ops[1].index as usize].low == 0
        {
            let source = self.operand_register(inst.ops[0], ty, 10)?;
            self.conditional_bit_edges(
                block,
                next,
                if pred == ComparePredicate::Lt {
                    Op::CbzW
                } else {
                    Op::CbnzW
                },
                source,
                narrow - 1,
                narrow,
            )?;
            return Ok(true);
        }
        let eq = inst.sub == ComparePredicate::Eq.0;
        if !flags_ready && (eq || inst.sub == ComparePredicate::Ne.0) {
            let (mut a, mut b) = (inst.ops[0], inst.ops[1]);
            if a.is(ValueKind::Integer) {
                std::mem::swap(&mut a, &mut b);
            }
            let bits = integer_bits(ty.kind());
            let canonical = bits >= 32
                || ty.is_pointer()
                || (a.is(ValueKind::Temp) && self.body_.temps[a.index as usize].r#type == ty);
            if canonical
                && b.is(ValueKind::Integer)
                && self.body_.literals[b.index as usize].low == 0
            {
                let w = bits != 0 && bits <= 32;
                let test = if eq {
                    if w { Op::CbnzW } else { Op::Cbnz }
                } else if w {
                    Op::CbzW
                } else {
                    Op::Cbz
                };
                let operand = self.operand_register(a, ty, 10)?;
                self.conditional_edges(block, next, test, operand)?;
                return Ok(true);
            }
        }
        if !flags_ready {
            self.compare_flags(inst)?;
        }
        self.conditional_edges(block, next, Op::BCond, conditions[inst.sub as usize] ^ 1)?;
        Ok(true)
    }

    pub(super) fn compare_before_increment(
        &mut self,
        inst: &Instruction,
        block: BlockId,
    ) -> Result<InstId, Error> {
        let ty = inst.r#type;
        let fp = matches!(ty.kind(), TypeKind::F32 | TypeKind::F64);
        if inst.next == kNoId
            || self.uses_[inst.result as usize] != 1
            || !(fp || ty.is_pointer() || (ty.is_integer() && integer_bits(ty.kind()) <= 64))
        {
            return Ok(kNoId);
        }
        let body = self.body_;
        let step = &body.instructions[inst.next as usize];
        let increment = step.op == Opcode::Binary
            && (step.sub == BinaryOp::Add.0 || step.sub == BinaryOp::Sub.0)
            && step.r#type.is_integer()
            && integer_bits(step.r#type.kind()) <= 64;
        if (!increment && step.op != Opcode::Index) || step.next == kNoId {
            return Ok(kNoId);
        }
        let branch = &body.instructions[step.next as usize];
        let chooses = direct_select(branch, inst.result);
        if (!chooses && branch.op != Opcode::Branch) || branch.ops[0] != Value::temp(inst.result) {
            return Ok(kNoId);
        }
        let condition = if fp {
            self.float_flags(inst)?
        } else {
            self.compare_flags(inst)?;
            conditions[inst.sub as usize]
        };
        let bits = integer_bits(step.r#type.kind());
        if chooses
            && increment
            && step.sub == BinaryOp::Add.0
            && (bits == 32 || bits == 64)
            && branch.r#type == step.r#type
            && self.uses_[step.result as usize] == 1
            && step.ops[0].is(ValueKind::Temp)
            && step.ops[1].is(ValueKind::Integer)
            && self.body_.literals[step.ops[1].index as usize].low == 1
        {
            let next = Value::temp(step.result);
            let on_true = branch.ops[1] == next && branch.ops[2] == step.ops[0];
            if on_true || (branch.ops[2] == next && branch.ops[1] == step.ops[0]) {
                let source = self.operand_register(step.ops[0], step.r#type, 10)?;
                let reg = self.registers_[branch.result as usize];
                let dest = if reg == kNoId { 9 } else { reg };
                self.out_.emit(
                    if bits == 32 { Op::CsincW } else { Op::Csinc },
                    dest,
                    source,
                    source,
                    (condition ^ u32::from(on_true)) << 12,
                )?;
                self.save(dest, branch.result, true)?;
                return Ok(step.next);
            }
        }
        if increment || self.address_sequence(inst.next)? == kNoId {
            self.select(step, block)?;
        }
        if chooses {
            self.choose(branch, condition)?;
        } else {
            self.conditional_edges(block, branch, Op::BCond, condition ^ 1)?;
        }
        Ok(step.next)
    }

    pub(super) fn added_condition(&mut self, cmp: &Instruction) -> Result<InstId, Error> {
        let ty = cmp.r#type;
        if cmp.next == kNoId
            || self.uses_[cmp.result as usize] != 1
            || !(ty.is_pointer() || (ty.is_integer() && integer_bits(ty.kind()) <= 64))
        {
            return Ok(kNoId);
        }
        let body = self.body_;
        let step = &body.instructions[cmp.next as usize];
        if step.next != kNoId
            && self.increment_choice(cmp, step, &body.instructions[step.next as usize])?
        {
            return Ok(step.next);
        }
        let mut flag = Value::temp(cmp.result);
        let mut id = cmp.next;
        for _ in 0..2 {
            let cast = &body.instructions[id as usize];
            if cast.op != Opcode::Convert
                || cast.ops[0] != flag
                || (cast.sub != ConvertOp::Trunc.0 && cast.sub != ConvertOp::ZExt.0)
                || !cast.r#type.is_integer()
                || integer_bits(cast.r#type.kind()) > 64
                || self.uses_[cast.result as usize] != 1
                || cast.next == kNoId
            {
                break;
            }
            flag = Value::temp(cast.result);
            id = cast.next;
        }
        let add = &body.instructions[id as usize];
        let bits = integer_bits(add.r#type.kind());
        if add.op != Opcode::Binary
            || add.sub != BinaryOp::Add.0
            || (bits != 32 && bits != 64)
            || (add.ops[0] == flag) == (add.ops[1] == flag)
        {
            return Ok(kNoId);
        }
        let other = add.ops[usize::from(add.ops[0] == flag)];
        if other.is(ValueKind::Symbol) {
            return Ok(kNoId);
        }
        self.compare_flags(cmp)?;
        let source = self.zero_or_register(other, add.r#type, 10)?;
        let reg = self.registers_[add.result as usize];
        let dest = if reg == kNoId { 9 } else { reg };
        self.out_.emit(
            if bits == 32 { Op::CsincW } else { Op::Csinc },
            dest,
            source,
            source,
            (conditions[cmp.sub as usize] ^ 1) << 12,
        )?;
        self.save(dest, add.result, true)?;
        Ok(id)
    }

    pub(super) fn integer_unary(&mut self, inst: &Instruction) -> Result<(), Error> {
        let bits = integer_bits(inst.r#type.kind());
        let op = UnaryOp(inst.sub);
        let mut src = self.operand_register(inst.ops[0], inst.r#type, 10)?;
        let reg = self.registers_[inst.result as usize];
        let dst = if reg == kNoId { 9 } else { reg };
        match op {
            UnaryOp::Neg => {
                self.out_
                    .emit(if bits <= 32 { Op::SubW } else { Op::Sub }, dst, 31, src, 0)?
            }
            UnaryOp::BitNot => {
                self.out_
                    .emit(if bits <= 32 { Op::OrnW } else { Op::Orn }, dst, 31, src, 0)?
            }
            UnaryOp::Not => {
                self.out_.emit(Op::Subs, 31, src, 31, 0)?;
                self.out_.emit(Op::CsincW, dst, 31, 31, 1 << 12)?;
            }
            UnaryOp::ByteSwap => self.out_.emit(
                if bits == 64 {
                    Op::Rev64
                } else if bits == 32 {
                    Op::Rev32
                } else {
                    Op::Rev16
                },
                dst,
                src,
                0,
                0,
            )?,
            UnaryOp::CountTrailingZeros | UnaryOp::CountLeadingZeros => {
                let width = if bits == 64 { 1 << 31 } else { 0 };
                if op == UnaryOp::CountTrailingZeros {
                    self.out_.emit(Op::Rbit, 10, src, 0, width)?;
                    src = 10;
                }
                self.out_.emit(Op::Clz, dst, src, 0, width)?;
            }
            UnaryOp::CountOnes => {
                self.r#move(10, src)?;
                self.extend(10, bits, false)?;
                self.out_.emit(Op::FmovDX, 16, 10, 0, 0)?;
                self.out_.emit(Op::Cnt8B, 16, 16, 0, 0)?;
                self.out_.emit(Op::Addv8B, 16, 16, 0, 0)?;
                self.out_.emit(Op::UmovB, dst, 16, 0, 0)?;
            }
            UnaryOp::IsConstant => {
                self.constant(dst, u64::from(inst.ops[0].is(ValueKind::Integer)))?
            }
            UnaryOp::Sqrt => {}
            _ => {}
        }
        self.save(dst, inst.result, bits == 32 || bits == 64)
    }
}

// Drop the three owned vectors in the same order as the C++ search record.
struct SwitchSearch {
    stubs: Vec<(BlockId, u32)>,
    labels: Vec<u32>,
    runs: Vec<CaseCluster>,
    fallback: BlockId,
    other: u32,
    source: u32,
    narrow: bool,
    sign: bool,
}

impl Selector<'_> {
    fn compare_key(
        &mut self,
        dest: u32,
        input: u32,
        amount: u64,
        narrow: bool,
    ) -> Result<(), Error> {
        let negative = (amount as i64) < 0;
        let magnitude = if negative {
            amount.wrapping_neg()
        } else {
            amount
        };
        let shift = if magnitude & 4095 == 0 { 12 } else { 0 };
        if (magnitude >> shift) <= 4095 {
            let op = if negative {
                if narrow { Op::AddsIW } else { Op::AddsIX }
            } else if narrow {
                Op::SubsIW
            } else {
                Op::SubsIX
            };
            self.out_.emit(
                op,
                dest,
                input,
                0,
                (if shift != 0 { 1 << 22 } else { 0 }) | ((magnitude >> shift) as u32) << 10,
            )?;
        } else {
            self.constant(10, amount)?;
            self.out_.emit(
                if narrow { Op::SubsW } else { Op::Subs },
                dest,
                input,
                10,
                0,
            )?;
        }
        Ok(())
    }

    fn search_switch(
        &mut self,
        search: &mut SwitchSearch,
        from: BlockId,
        ty: Type,
    ) -> Result<bool, Error> {
        let runs = &mut search.runs;
        runs.retain(|c| c.target != search.fallback);
        let mut gaps = 0;
        for i in 1..runs.len() {
            gaps += u32::from(runs[i].lo > runs[i - 1].hi + 1);
        }
        if runs.len() < kNativeSearchRuns as usize || gaps < kNativeSearchGaps {
            return Ok(false);
        }
        let mut label = |this: &mut Self, target| -> Result<u32, Error> {
            if this.edge_queries().empty_edge(from, target)? {
                return Ok(target);
            }
            for &(block, label) in &search.stubs {
                if block == target {
                    return Ok(label);
                }
            }
            let next = this.out_.labels.len() as u32;
            vector::push(&mut this.out_.labels, kNoId)?;
            vector::push(&mut search.stubs, (target, next))?;
            Ok(next)
        };
        search.other = label(self, search.fallback)?;
        for c in runs.iter() {
            let next = label(self, c.target)?;
            vector::push(&mut search.labels, next)?;
        }
        let bits = if ty.is_pointer() {
            64
        } else {
            integer_bits(ty.kind())
        };
        search.sign = bits == 64 || ty.kind() == TypeKind::I32;
        let lo = if bits == 64 {
            i64::MIN
        } else if search.sign {
            i64::from(i32::MIN)
        } else {
            0
        };
        let hi = if bits == 64 {
            i64::MAX
        } else if search.sign {
            i64::from(i32::MAX)
        } else {
            ((1u64 << bits) - 1) as i64
        };
        let past = runs.len() as u32;
        self.search_cases(search, 0, past, lo, hi, false)?;
        for (index, &(block, label)) in search.stubs.iter().enumerate() {
            self.out_.bind(label);
            self.edge(from, block, index + 1 == search.stubs.len())?;
        }
        Ok(true)
    }

    fn search_cases(
        &mut self,
        search: &SwitchSearch,
        first: u32,
        past: u32,
        mut lo: i64,
        mut hi: i64,
        compared: bool,
    ) -> Result<(), Error> {
        let runs = &search.runs;
        let narrow = search.narrow;
        let source = search.source;
        const Eq: u32 = 0;
        const Hs: u32 = 2;
        const Lo: u32 = 3;
        const Ls: u32 = 9;
        const Ge: u32 = 10;
        const Lt: u32 = 11;
        const Le: u32 = 13;
        if past - first >= 4 {
            let middle = (first + past) / 2;
            let pivot = runs[middle as usize].lo;
            let lower = self.out_.labels.len() as u32;
            vector::push(&mut self.out_.labels, kNoId)?;
            self.compare_key(31, source, pivot as u64, narrow)?;
            self.out_.reference(
                Op::BCond,
                Fixup::Block,
                lower,
                if search.sign { Lt } else { Lo },
                0,
            )?;
            self.search_cases(search, middle, past, pivot, hi, true)?;
            self.out_.bind(lower);
            return self.search_cases(search, first, middle, lo, pivot - 1, false);
        }
        let mut flags = compared;
        for (i, run_entry) in runs[..past as usize]
            .iter()
            .enumerate()
            .skip(first as usize)
        {
            let c = run_entry;
            let to = search.labels[i];
            if c.lo <= lo && c.hi >= hi {
                return Ok(self.out_.reference(Op::B, Fixup::Block, to, 0, 0)?);
            }
            if c.lo == c.hi && c.lo == 0 && !flags {
                self.out_.reference(
                    if narrow { Op::CbzW } else { Op::Cbz },
                    Fixup::Block,
                    to,
                    source,
                    0,
                )?;
            } else if c.lo == c.hi {
                if !flags {
                    self.compare_key(31, source, c.lo as u64, narrow)?;
                }
                self.out_.reference(Op::BCond, Fixup::Block, to, Eq, 0)?;
            } else if c.lo <= lo {
                self.compare_key(31, source, c.hi as u64, narrow)?;
                self.out_.reference(
                    Op::BCond,
                    Fixup::Block,
                    to,
                    if search.sign { Le } else { Ls },
                    0,
                )?;
            } else if c.hi >= hi {
                self.compare_key(31, source, c.lo as u64, narrow)?;
                self.out_.reference(
                    Op::BCond,
                    Fixup::Block,
                    to,
                    if search.sign { Ge } else { Hs },
                    0,
                )?;
            } else {
                self.compare_key(9, source, c.lo as u64, narrow)?;
                self.compare_key(31, 9, (c.hi as u64).wrapping_sub(c.lo as u64), narrow)?;
                self.out_.reference(Op::BCond, Fixup::Block, to, Ls, 0)?;
            }
            flags = false;
            if c.lo <= lo {
                lo = c.hi + 1;
            } else if c.hi >= hi {
                hi = c.lo - 1;
            }
        }
        Ok(self
            .out_
            .reference(Op::B, Fixup::Block, search.other, 0, 0)?)
    }

    fn switch_value_edges(
        &mut self,
        inst: &Instruction,
        from: BlockId,
        ty: Type,
    ) -> Result<(), Error> {
        let bits = if ty.is_pointer() {
            64
        } else {
            integer_bits(ty.kind())
        };
        let narrow = bits <= 32;
        for i in (0..inst.extra_count).step_by(2) {
            let mut source = self.operand_register(inst.ops[0], ty, 15)?;
            let operand = self.body_.operands[(inst.extra_first + i) as usize];
            let mut value = self.operand_register(operand, ty, 11)?;
            if bits < 32 {
                self.r#move(15, source)?;
                self.r#move(11, value)?;
                self.extend(15, bits, false)?;
                self.extend(11, bits, false)?;
                source = 15;
                value = 11;
            }
            self.out_.emit(
                if narrow { Op::SubsW } else { Op::Subs },
                31,
                source,
                value,
                0,
            )?;
            let target = self.body_.operands[(inst.extra_first + i + 1) as usize].index;
            if self.edge_queries().empty_edge(from, target)? {
                self.out_.reference(Op::BCond, Fixup::Block, target, 0, 0)?;
            } else {
                let next = self.out_.labels.len() as u32;
                vector::push(&mut self.out_.labels, kNoId)?;
                self.out_.reference(Op::BCond, Fixup::Block, next, 1, 0)?;
                self.edge(from, target, false)?;
                self.out_.bind(next);
            }
        }
        self.edge(from, inst.ops[1].index, true)
    }

    pub(super) fn switch_edges(&mut self, inst: &Instruction, from: BlockId) -> Result<(), Error> {
        let ty = self.type_of(inst.ops[0], Type::scalar(TypeKind::I64));
        // SSA case operands can hold constants or runtime values, including loads.
        for i in (0..inst.extra_count).step_by(2) {
            if !self.body_.operands[(inst.extra_first + i) as usize].is(ValueKind::Integer) {
                return self.switch_value_edges(inst, from, ty);
            }
        }
        let bits = if ty.is_pointer() {
            64
        } else {
            integer_bits(ty.kind())
        };
        let mask = if bits < 64 { (1u64 << bits) - 1 } else { !0 };
        let mut cases = Vec::new();
        for i in (0..inst.extra_count).step_by(2) {
            let operand = self.body_.operands[(inst.extra_first + i) as usize];
            let raw = self.body_.literals[operand.index as usize].low & mask;
            let key = if ty.kind() == TypeKind::I32 {
                i64::from(raw as i32)
            } else {
                raw as i64
            };
            vector::push(
                &mut cases,
                (
                    key,
                    self.body_.operands[(inst.extra_first + i + 1) as usize].index,
                ),
            )?;
        }
        let mut clusters = Vec::new();
        let mut targets = Vec::new();
        cluster_switch_cases(
            &mut cases,
            &mut clusters,
            &mut targets,
            kNativeSwitchTargets,
        )?;
        let source = self.operand_register(inst.ops[0], ty, 15)?;
        let narrow = bits <= 32;
        let subtract =
            |this: &mut Self, dest, input, amount| this.compare_key(dest, input, amount, narrow);
        let fallback = inst.ops[1].index;
        let first = cases.first().map_or(0, |case| case.0 as u64);
        let span = cases
            .last()
            .map_or(0, |case| (case.0 as u64).wrapping_sub(first));
        let masks = !cases.is_empty()
            && span < 64
            && !targets.is_empty()
            && targets.len() <= 2
            && clusters.len() > 2 * targets.len();
        if self.level_ != 0
            && (masks
                || (self.assembly_unavailable_ == 0
                    && span < (4 * cases.len()) as u64
                    && native_table(&cases, clusters.len() as u32, targets.len() as u32)))
        {
            let mut stubs = Vec::new();
            let mut label = |this: &mut Self, target| -> Result<u32, Error> {
                if this.edge_queries().empty_edge(from, target)? {
                    return Ok(target);
                }
                for &(block, label) in &stubs {
                    if block == target {
                        return Ok(label);
                    }
                }
                let next = this.out_.labels.len() as u32;
                vector::push(&mut this.out_.labels, kNoId)?;
                vector::push(&mut stubs, (target, next))?;
                Ok(next)
            };
            let other = label(self, fallback)?;
            let index = if first != 0 { 9 } else { source };
            if first != 0 {
                subtract(self, index, source, first)?;
            }
            subtract(self, 31, index, span)?;
            self.out_.reference(Op::BCond, Fixup::Block, other, 8, 0)?;
            if masks {
                for &target in &targets {
                    if target == fallback {
                        continue;
                    }
                    let mut members = 0;
                    for c in &clusters {
                        if c.target == target {
                            let lo = (c.lo as u64).wrapping_sub(first);
                            let hi = (c.hi as u64).wrapping_sub(first);
                            members |= (u64::MAX >> (63 - hi + lo)) << lo;
                        }
                    }
                    self.constant(10, members)?;
                    self.out_.emit(Op::Lsr, 11, 10, index, 0)?;
                    let mut field = 0;
                    logical_immediate(1, 64, &mut field);
                    let pc = self.out_.code.len() as u32;
                    self.out_.emit(Op::AndImm, 11, 11, 0, field)?;
                    let target_label = label(self, target)?;
                    self.out_
                        .reference(Op::Cbnz, Fixup::Block, target_label, 11, 0)?;
                    if self.out_.exceptions.is_null() {
                        vector::push(&mut self.bit_tests_, BitTest { pc, bit: 0 })?;
                    }
                }
                self.out_.reference(Op::B, Fixup::Block, other, 0, 0)?;
            } else {
                let table = self.out_.labels.len() as u32;
                vector::push(&mut self.out_.labels, kNoId)?;
                self.out_.reference(Op::Adr, Fixup::Block, table, 16, 0)?;
                self.out_.code.last_mut().unwrap().addend = (span + 1) as i32;
                self.out_.emit(
                    Op::LdrSWReg,
                    17,
                    16,
                    index,
                    ((if narrow { 2 } else { 3 }) << 13) | (1 << 12),
                )?;
                self.out_.emit(Op::Add, 16, 16, 17, 0)?;
                self.out_.emit(Op::Br, 0, 16, 0, 0)?;
                self.out_.bind(table);
                let mut cluster = 0;
                let mut destination = label(self, clusters[0].target)?;
                for i in 0..=span {
                    while (clusters[cluster].hi as u64).wrapping_sub(first) < i {
                        cluster += 1;
                        destination = label(self, clusters[cluster].target)?;
                    }
                    let to = if i < (clusters[cluster].lo as u64).wrapping_sub(first) {
                        other
                    } else {
                        destination
                    };
                    self.out_.reference(Op::B, Fixup::Block, to, 0, 0)?;
                }
            }
            for (index, &(block, label)) in stubs.iter().enumerate() {
                self.out_.bind(label);
                self.edge(from, block, index + 1 == stubs.len())?;
            }
            return Ok(());
        }
        let mut search = SwitchSearch {
            stubs: Vec::new(),
            labels: Vec::new(),
            runs: Vec::new(),
            fallback: kNoId,
            other: kNoId,
            source: 31,
            narrow: false,
            sign: false,
        };
        vector::assign_copy(&mut search.runs, &clusters)?;
        search.fallback = fallback;
        search.source = source;
        search.narrow = narrow;
        if self.level_ != 0 && self.search_switch(&mut search, from, ty)? {
            return Ok(());
        }
        for (index, c) in clusters.iter().enumerate() {
            let single = c.lo == c.hi;
            let zero = single && c.lo == 0;
            if !zero {
                if single {
                    subtract(self, 31, source, c.lo as u64)?;
                } else {
                    if c.lo != 0 {
                        subtract(self, 9, source, c.lo as u64)?;
                    }
                    subtract(
                        self,
                        31,
                        if c.lo != 0 { 9 } else { source },
                        (c.hi as u64).wrapping_sub(c.lo as u64),
                    )?;
                }
            }
            let last_falls = index + 1 == clusters.len()
                && c.target == self.fallthrough_
                && self.edge_queries().empty_edge(from, fallback)?;
            let direct = last_falls || self.edge_queries().empty_edge(from, c.target)?;
            let label = if last_falls {
                fallback
            } else if direct {
                c.target
            } else {
                self.out_.labels.len() as u32
            };
            let on_match = direct && !last_falls;
            if !direct {
                vector::push(&mut self.out_.labels, kNoId)?;
            }
            if zero {
                let op = if on_match {
                    if narrow { Op::CbzW } else { Op::Cbz }
                } else if narrow {
                    Op::CbnzW
                } else {
                    Op::Cbnz
                };
                self.out_.reference(op, Fixup::Block, label, source, 0)?;
            } else {
                self.out_.reference(
                    Op::BCond,
                    Fixup::Block,
                    label,
                    (if single { 0 } else { 9 }) ^ u32::from(!on_match),
                    0,
                )?;
            }
            if last_falls {
                return self.edge(from, c.target, true);
            }
            if !direct {
                self.edge(from, c.target, false)?;
                self.out_.bind(label);
            }
        }
        self.edge(from, inst.ops[1].index, true)
    }
}
