use super::aarch64_error_h::AArch64Error;
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::aarch64_words::{Word, WordPair};
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{InstId, Instruction, TempId, Value, convert_source_type, kNoId};
use super::lowir_types_h::{
    BinaryOp, ConvertOp, Opcode, Type, TypeKind, UnaryOp, ValueKind, integer_bits,
};
use crate::compat::{BadAlloc, byte_string::ByteString};

impl Selector<'_> {
    fn word(&mut self, reg: u32, word: Word) -> Result<(), Error> {
        match word {
            Word::Constant(bits) => Ok(self.constant(reg, bits)?),
            Word::Temp(temp) => self.value(reg, Value::temp(temp), Type::scalar(TypeKind::I64)),
        }
    }

    /// The register that holds `word`, if there is one.
    pub(super) fn word_register(&self, word: Word) -> Option<u32> {
        let Word::Temp(temp) = word else {
            return None;
        };
        let reg = self.registers_[temp as usize];
        (reg != kNoId && !self.rematerialized(temp)).then_some(reg)
    }

    /// Stores two words at the address in `base`.
    pub(super) fn store_words(&mut self, words: WordPair, base: u32) -> Result<(), Error> {
        let mut regs = [11, 15];
        for (reg, word) in regs.iter_mut().zip(words) {
            if word == Word::Constant(0) {
                *reg = 31;
            } else if let Some(held) = self.word_register(word) {
                *reg = held;
            } else {
                self.word(*reg, word)?;
            }
        }
        self.access(true, regs[0], base, 0, 8)?;
        self.access(true, regs[1], base, 8, 8)
    }

    pub(super) fn pair(&mut self, src: Value, lo: u32, hi: u32) -> Result<(), Error> {
        if let Some(words) = self.words_.of(src) {
            if self.word_register(words[1]) != Some(lo) {
                self.word(lo, words[0])?;
                return self.word(hi, words[1]);
            }
            // The high word is where the low word goes.
            if self.word_register(words[0]) == Some(hi) {
                self.r#move(9, hi)?;
                self.r#move(hi, lo)?;
                return Ok(self.r#move(lo, 9)?);
            }
            self.word(hi, words[1])?;
            return self.word(lo, words[0]);
        }
        if src.is(ValueKind::Integer) {
            let bits = self.body_.literals[src.index as usize];
            self.constant(lo, bits.low)?;
            self.constant(hi, bits.high)?;
            return Ok(());
        }
        self.address(16, src)?;
        if hi == 16 {
            self.access(false, lo, 16, 0, 8)?;
            self.access(false, hi, 16, 8, 8)?;
        } else {
            self.access(false, hi, 16, 8, 8)?;
            self.access(false, lo, 16, 0, 8)?;
        }
        Ok(())
    }

    pub(super) fn save_pair(&mut self, dest: TempId, lo: u32, hi: u32) -> Result<(), Error> {
        self.home_address(17, dest)?;
        self.access(true, lo, 17, 0, 8)?;
        self.access(true, hi, 17, 8, 8)?;
        Ok(())
    }

    /// Shifts the pair in x9 and x10 by a constant below 128.
    fn wide_shift_by(&mut self, op: BinaryOp, count: u32) -> Result<(), BadAlloc> {
        let left = op == BinaryOp::Shl;
        // Bits move from the near word to the far word.
        let (near, far) = if left { (9, 10) } else { (10, 9) };
        let shift = |this: &mut Self, dest, src, count: u32| {
            if count == 0 {
                this.r#move(dest, src)
            } else if left {
                let fields = ((64 - count) << 16) | ((63 - count) << 10);
                this.out_.emit(Op::Ubfm, dest, src, 0, fields)
            } else {
                let signed = op == BinaryOp::Shr;
                let op = if signed { Op::Sbfm } else { Op::Ubfm };
                this.out_.emit(op, dest, src, 0, (count << 16) | (63 << 10))
            }
        };
        if count >= 64 {
            shift(self, far, near, count - 64)?;
            return if op == BinaryOp::Shr {
                shift(self, near, near, 63)
            } else {
                self.constant(near, 0)
            };
        }
        if count != 0 {
            let low = if left { 64 - count } else { count };
            self.out_.emit(Op::Extr, far, 10, 9, low << 10)?;
        }
        shift(self, near, near, count)
    }

    fn wide_shift(&mut self, op: BinaryOp) -> Result<(), Error> {
        let left = op == BinaryOp::Shl;
        let (near, far) = if left { (9, 10) } else { (10, 9) };
        let logical = if left { Op::Lsl } else { Op::Lsr };
        let outer = if op == BinaryOp::Shr {
            Op::Asr
        } else {
            logical
        };
        // One bit plus ~count mod 64 keeps the cross bits zero at multiples of 64.
        self.constant(16, 1)?;
        self.out_
            .emit(if left { Op::Lsr } else { Op::Lsl }, 16, near, 16, 0)?;
        self.out_.emit(Op::Orn, 15, 31, 11, 0)?;
        self.out_
            .emit(if left { Op::Lsr } else { Op::Lsl }, 16, 16, 15, 0)?;
        self.out_.emit(logical, far, far, 11, 0)?;
        self.out_.emit(Op::Orr, far, far, 16, 0)?;
        self.out_.emit(outer, 16, near, 11, 0)?;
        self.constant(17, 64)?;
        self.out_.emit(Op::Subs, 31, 11, 17, 0)?;
        self.out_.emit(Op::Csel, far, far, 16, 3 << 12)?;
        if op == BinaryOp::Shr {
            self.constant(17, 63)?;
            self.out_.emit(Op::Asr, 17, near, 17, 0)?;
        }
        self.out_.emit(
            Op::Csel,
            near,
            16,
            if op == BinaryOp::Shr { 17 } else { 31 },
            3 << 12,
        )?;
        Ok(())
    }

    fn wide_binary(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = BinaryOp(inst.sub);
        self.pair(inst.ops[0], 9, 10)?;
        if (op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr)
            && inst.ops[1].is(ValueKind::Integer)
            && let bits = self.body_.literals[inst.ops[1].index as usize]
            && (bits.high, bits.low / 128) == (0, 0)
        {
            self.wide_shift_by(op, bits.low as u32)?;
            return self.save_pair(inst.result, 9, 10);
        }
        self.pair(inst.ops[1], 11, 15)?;
        if op == BinaryOp::Add || op == BinaryOp::Sub {
            self.out_.emit(
                if op == BinaryOp::Add {
                    Op::Adds
                } else {
                    Op::Subs
                },
                9,
                9,
                11,
                0,
            )?;
            self.out_.emit(
                if op == BinaryOp::Add {
                    Op::Adc
                } else {
                    Op::Sbc
                },
                10,
                10,
                15,
                0,
            )?;
        } else if op == BinaryOp::And || op == BinaryOp::Or || op == BinaryOp::Xor {
            let logical = if op == BinaryOp::And {
                Op::And
            } else if op == BinaryOp::Or {
                Op::Orr
            } else {
                Op::Eor
            };
            self.out_.emit(logical, 9, 9, 11, 0)?;
            self.out_.emit(logical, 10, 10, 15, 0)?;
        } else if op == BinaryOp::Mul {
            self.out_.emit(Op::Umulh, 16, 9, 11, 0)?;
            self.out_.emit(Op::Mul, 10, 10, 11, 0)?;
            self.out_.emit(Op::Add, 10, 10, 16, 0)?;
            self.out_.emit(Op::Mul, 16, 9, 15, 0)?;
            self.out_.emit(Op::Add, 10, 10, 16, 0)?;
            self.out_.emit(Op::Mul, 9, 9, 11, 0)?;
        } else if op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr {
            self.wide_shift(op)?;
        } else {
            return Err(AArch64Error::new(&ByteString::from_bytes(
                b"unsupported AArch64 i128 division",
            )?)?
            .into());
        }
        self.save_pair(inst.result, 9, 10)
    }

    pub(super) fn wide_high_product(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let body = self.body_;
        let following = |inst: &Instruction| {
            (inst.next != kNoId).then(|| &body.instructions[inst.next as usize])
        };
        let widened = |inst: &Instruction| {
            inst.op == Opcode::Convert
                && inst.r#type.kind() == TypeKind::I128
                && inst.sub == ConvertOp::ZExt.0
                && self.uses_[inst.result as usize] == 1
                && integer_bits(convert_source_type(inst).kind()) == 64
                && inst.ops[0].is(ValueKind::Temp)
        };
        let operation = |inst: &Instruction, op: BinaryOp, bits| {
            inst.op == Opcode::Binary
                && inst.sub == op.0
                && integer_bits(inst.r#type.kind()) == bits
        };
        let same_pair = |inst: &Instruction, a, b| {
            (inst.ops[0] == a && inst.ops[1] == b) || (inst.ops[1] == a && inst.ops[0] == b)
        };
        let second = following(first);
        if !widened(first) {
            return Ok(kNoId);
        }
        let Some(second) = second.filter(|inst| widened(inst)) else {
            return Ok(kNoId);
        };
        let Some(product) = following(second).filter(|inst| operation(inst, BinaryOp::Mul, 128))
        else {
            return Ok(kNoId);
        };
        if self.uses_[product.result as usize] != 1
            || !same_pair(
                product,
                Value::temp(first.result),
                Value::temp(second.result),
            )
        {
            return Ok(kNoId);
        }
        let (left, right) = (first.ops[0], second.ops[0]);
        let mut shift = following(product);
        let low =
            shift.filter(|inst| operation(inst, BinaryOp::Mul, 64) && same_pair(inst, left, right));
        if let Some(low) = low {
            shift = following(low);
        }
        let Some(shift) = shift.filter(|inst| operation(inst, BinaryOp::UShr, 128)) else {
            return Ok(kNoId);
        };
        if self.uses_[shift.result as usize] != 1
            || shift.ops[0] != Value::temp(product.result)
            || !shift.ops[1].is(ValueKind::Integer)
            || body.literals[shift.ops[1].index as usize].low != 64
            || body.literals[shift.ops[1].index as usize].high != 0
        {
            return Ok(kNoId);
        }
        let Some(high) = following(shift) else {
            return Ok(kNoId);
        };
        if high.op != Opcode::Convert
            || high.sub != ConvertOp::Trunc.0
            || integer_bits(high.r#type.kind()) != 64
            || high.ops[0] != Value::temp(shift.result)
            || convert_source_type(high).kind() != TypeKind::I128
        {
            return Ok(kNoId);
        }
        let a = self.operand_register(left, convert_source_type(first), 10)?;
        let b = self.operand_register(right, convert_source_type(second), 11)?;
        self.out_.emit(Op::Umulh, 15, a, b, 0)?;
        if let Some(low) = low {
            let dest = self.registers_[low.result as usize];
            let dest = if dest == kNoId { 9 } else { dest };
            self.out_.emit(Op::Mul, dest, a, b, 0)?;
            self.save(dest, low.result, true)?;
        }
        self.save(15, high.result, true)?;
        Ok(shift.next)
    }

    pub(super) fn wide(&mut self, inst: &Instruction) -> Result<bool, Error> {
        match inst.op {
            Opcode::Binary => self.wide_binary(inst)?,
            Opcode::Unary => {
                self.pair(inst.ops[0], 9, 10)?;
                match UnaryOp(inst.sub) {
                    UnaryOp::Neg => {
                        self.out_.emit(Op::Subs, 9, 31, 9, 0)?;
                        self.out_.emit(Op::Sbc, 10, 31, 10, 0)?;
                    }
                    UnaryOp::BitNot => {
                        self.out_.emit(Op::Orn, 9, 31, 9, 0)?;
                        self.out_.emit(Op::Orn, 10, 31, 10, 0)?;
                    }
                    UnaryOp::Not => {
                        self.out_.emit(Op::Orr, 9, 9, 10, 0)?;
                        self.out_.emit(Op::Subs, 31, 9, 31, 0)?;
                        self.out_.emit(Op::Csinc, 9, 31, 31, 1 << 12)?;
                        self.constant(10, 0)?;
                    }
                    _ => {
                        return Err(AArch64Error::new(&ByteString::from_bytes(
                            b"unsupported AArch64 i128 unary operation",
                        )?)?
                        .into());
                    }
                }
                self.save_pair(inst.result, 9, 10)?;
            }
            Opcode::Compare => {
                self.pair(inst.ops[0], 9, 10)?;
                self.pair(inst.ops[1], 11, 15)?;
                let low = [0, 1, 3, 9, 8, 2, 3, 9, 8, 2];
                let high = [0, 1, 11, 13, 12, 10, 3, 9, 8, 2];
                self.out_.emit(Op::Subs, 31, 9, 11, 0)?;
                self.out_
                    .emit(Op::Csinc, 9, 31, 31, (low[inst.sub as usize] ^ 1) << 12)?;
                self.out_.emit(Op::Subs, 31, 10, 15, 0)?;
                self.out_
                    .emit(Op::Csinc, 10, 31, 31, (high[inst.sub as usize] ^ 1) << 12)?;
                self.out_.emit(Op::Csel, 9, 9, 10, 0)?;
                self.save(9, inst.result, false)?;
            }
            Opcode::Convert | Opcode::FenvConvert => {
                let op = ConvertOp(inst.sub);
                let from = convert_source_type(inst);
                if op == ConvertOp::Trunc {
                    self.pair(inst.ops[0], 9, 10)?;
                    self.save(9, inst.result, false)?;
                } else if op == ConvertOp::SExt || op == ConvertOp::ZExt {
                    self.value(9, inst.ops[0], from)?;
                    self.extend(9, integer_bits(from.kind()), op == ConvertOp::SExt)?;
                    if op == ConvertOp::SExt {
                        self.constant(10, 63)?;
                        self.out_.emit(Op::Asr, 10, 9, 10, 0)?;
                    } else {
                        self.constant(10, 0)?;
                    }
                    self.save_pair(inst.result, 9, 10)?;
                } else {
                    return Err(AArch64Error::new(&ByteString::from_bytes(
                        b"unsupported AArch64 i128 floating conversion",
                    )?)?
                    .into());
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
}
