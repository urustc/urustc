use super::aarch64_abi_h::memory_value;
use super::aarch64_error_h::AArch64Error;
use super::aarch64_integer_cpp::integer_condition;
use super::aarch64_mir_h::Op;
use super::aarch64_selector_h::Selector;
use super::allocation_cpp::Error;
use super::lowir_instruction_h::{
    BlockId, InstId, Instruction, TempId, Value, convert_source_type, kNoId,
};
use super::lowir_types_h::{
    BinaryOp, ConvertOp, Opcode, Type, TypeKind, UnaryOp, ValueKind, VectorOp, integer_bits,
    is_compare, is_conversion, is_fenv_compare,
};
use super::scalar_fold_h::float_multiply_addend;
use crate::compat::{BadAlloc, byte_string::ByteString};

const kFloatConditions: [u32; 10] = [0, 1, 4, 9, 12, 10, 11, 13, 8, 2];
const kFloatBinary: [Op; 4] = [Op::Fadd, Op::Fsub, Op::Fmul, Op::Fdiv];

impl Selector<'_> {
    pub(super) fn floating(&self, inst: &Instruction) -> bool {
        if is_conversion(inst.op) {
            return inst.r#type.is_float() || convert_source_type(inst).is_float();
        }
        inst.r#type.is_float()
            && (is_compare(inst.op)
                || matches!(
                    inst.op,
                    Opcode::Binary | Opcode::FenvBinary | Opcode::Unary | Opcode::FusedMultiplyAdd
                ))
    }

    pub(super) fn fp_operand(
        &mut self,
        operand: Value,
        r#type: Type,
        scratch: u32,
    ) -> Result<u32, Error> {
        let index = operand.index as usize;
        if operand.is(ValueKind::Temp) && self.body_.temps[index].r#type == r#type {
            if self.vectors_[index] != kNoId {
                return Ok(self.vectors_[index]);
            }
            if self.registers_[index] == kNoId {
                self.fp_home(false, scratch, operand.index)?;
                return Ok(scratch);
            }
        }
        if operand.is(ValueKind::Float) {
            let bits = self.body_.literals[index].low;
            if bits == 0 {
                self.fp_move(true, scratch, 31, r#type)?;
                return Ok(scratch);
            }
            let single = r#type.kind() == TypeKind::F32;
            let fraction = if single { 23 } else { 52 };
            let midpoint = if single { 128 } else { 1024 };
            let exponent = ((bits >> fraction) as u32) & (2 * midpoint - 1);
            if exponent >= midpoint - 4
                && exponent < midpoint + 4
                && bits & ((1u64 << (fraction - 4)) - 1) == 0
            {
                let imm = ((bits >> if single { 31 } else { 63 }) as u32) << 7
                    | (u32::from(exponent < midpoint) << 6)
                    | ((exponent & 3) << 4)
                    | (((bits >> (fraction - 4)) as u32) & 15);
                self.out_.emit(
                    Op::FmovI,
                    scratch,
                    0,
                    0,
                    (imm << 13) | if single { 0 } else { 1 << 22 },
                )?;
                return Ok(scratch);
            }
        }
        let reg = self.operand_register(operand, r#type, 9)?;
        self.fp_move(true, scratch, reg, r#type)?;
        Ok(scratch)
    }

    pub(super) fn fp_home(&mut self, store: bool, reg: u32, temp: TempId) -> Result<(), BadAlloc> {
        self.fp_stack_access(
            store,
            reg,
            self.homes_[temp as usize],
            self.body_.temps[temp as usize].r#type.kind() == TypeKind::F32,
        )
    }

    pub(super) fn fp_stack_access(
        &mut self,
        store: bool,
        reg: u32,
        offset: u32,
        single: bool,
    ) -> Result<(), BadAlloc> {
        let bytes = if single { 4 } else { 8 };
        let op = if single {
            if store { Op::StrS } else { Op::LdrS }
        } else if store {
            Op::StrD
        } else {
            Op::LdrD
        };
        if offset.is_multiple_of(bytes) && offset / bytes < 4096 {
            self.out_
                .emit(op, reg, self.frame_base(), 0, (offset / bytes) << 10)
        } else {
            self.base_address(9, self.frame_base(), offset, 1)?;
            self.out_.emit(op, reg, 9, 0, 0)
        }
    }

    pub(super) fn save_fp(&mut self, reg: u32, temp: TempId) -> Result<(), BadAlloc> {
        let index = temp as usize;
        if self.vectors_[index] != kNoId {
            self.vector_move(self.vectors_[index], reg)
        } else if self.registers_[index] != kNoId {
            self.fp_move(
                false,
                reg,
                self.registers_[index],
                self.body_.temps[index].r#type,
            )
        } else {
            self.fp_home(true, reg, temp)
        }
    }
    pub(super) fn float_choice(&mut self, inst: &Instruction, condition: u32) -> Result<(), Error> {
        let a = self.fp_operand(inst.ops[1], inst.r#type, 16)?;
        let b = self.fp_operand(inst.ops[2], inst.r#type, 17)?;
        let reg = self.vectors_[inst.result as usize];
        let dest = if reg == kNoId { 16 } else { reg };
        let precision = if inst.r#type.kind() == TypeKind::F64 {
            1 << 22
        } else {
            0
        };
        self.out_
            .emit(Op::Fcsel, dest, a, b, precision | (condition << 12))?;
        Ok(self.save_fp(dest, inst.result)?)
    }

    fn float_compare(&mut self, inst: &Instruction) -> Result<(), Error> {
        let a = self.fp_operand(inst.ops[0], inst.r#type, 16)?;
        let wide = inst.r#type.kind() == TypeKind::F64;
        let precision = if wide { 1 << 22 } else { 0 };
        let signaling = if inst.op == Opcode::FenvCompareSignal {
            1 << 4
        } else {
            0
        };
        let right = inst.ops[1];
        let sign = 1u64 << if wide { 63 } else { 31 };
        if right.is(ValueKind::Float) && self.body_.literals[right.index as usize].low & !sign == 0
        {
            self.out_
                .emit(Op::FcmpZero, 0, a, 0, precision | signaling)?;
        } else {
            let b = if right == inst.ops[0] {
                a
            } else {
                self.fp_operand(right, inst.r#type, 17)?
            };
            self.out_.emit(Op::Fcmp, 0, a, b, precision | signaling)?;
        }
        self.out_.code.last_mut().unwrap().preserve_fenv = is_fenv_compare(inst.op);
        Ok(())
    }

    pub(super) fn float_flags(&mut self, inst: &Instruction) -> Result<u32, Error> {
        self.float_compare(inst)?;
        Ok(kFloatConditions[inst.sub as usize])
    }

    pub(super) fn float_consumer(
        &mut self,
        inst: &Instruction,
        block: BlockId,
    ) -> Result<bool, Error> {
        if inst.next == kNoId || self.uses_[inst.result as usize] != 1 {
            return Ok(false);
        }
        let next = &self.body_.instructions[inst.next as usize];
        if next.ops[0] != Value::temp(inst.result)
            || (next.op != Opcode::Branch
                && (next.op != Opcode::Select
                    || memory_value(next.r#type)
                    || next.ops[1].is(ValueKind::Symbol)
                    || next.ops[2].is(ValueKind::Symbol)))
        {
            return Ok(false);
        }
        let condition = kFloatConditions[inst.sub as usize];
        self.float_compare(inst)?;
        if next.op == Opcode::Branch {
            self.conditional_edges(block, next, Op::BCond, condition ^ 1)?;
        } else {
            self.choose(next, condition)?;
        }
        Ok(true)
    }

    pub(super) fn increment_choice(
        &mut self,
        cmp: &Instruction,
        add: &Instruction,
        select: &Instruction,
    ) -> Result<bool, Error> {
        let bits = integer_bits(add.r#type.kind());
        if add.op != Opcode::Binary
            || add.sub != BinaryOp::Add.0
            || (bits != 32 && bits != 64)
            || self.uses_[add.result as usize] != 1
            || !add.ops[0].is(ValueKind::Temp)
            || !add.ops[1].is(ValueKind::Integer)
            || self.body_.literals[add.ops[1].index as usize].low != 1
        {
            return Ok(false);
        }
        let fp = matches!(cmp.r#type.kind(), TypeKind::F32 | TypeKind::F64);
        if (!fp
            && !cmp.r#type.is_pointer()
            && !(cmp.r#type.is_integer() && integer_bits(cmp.r#type.kind()) <= 64))
            || self.uses_[cmp.result as usize] != 1
        {
            return Ok(false);
        }
        if select.op != Opcode::Select
            || select.r#type != add.r#type
            || select.ops[0] != Value::temp(cmp.result)
        {
            return Ok(false);
        }
        let next = Value::temp(add.result);
        let on_true = select.ops[1] == next && select.ops[2] == add.ops[0];
        if !on_true && !(select.ops[2] == next && select.ops[1] == add.ops[0]) {
            return Ok(false);
        }
        if fp {
            self.float_compare(cmp)?;
        } else {
            self.compare_flags(cmp)?;
        }
        let condition = if fp {
            kFloatConditions[cmp.sub as usize]
        } else {
            integer_condition(cmp.sub)
        };
        let source = self.operand_register(add.ops[0], add.r#type, 10)?;
        let reg = self.registers_[select.result as usize];
        let dest = if reg == kNoId { 9 } else { reg };
        self.out_.emit(
            if bits == 32 { Op::CsincW } else { Op::Csinc },
            dest,
            source,
            source,
            (condition ^ u32::from(on_true)) << 12,
        )?;
        self.save(dest, select.result, true)?;
        Ok(true)
    }

    pub(super) fn contracted_float_sum(&mut self, multiply: &Instruction) -> Result<InstId, Error> {
        let mut addend = Value::none();
        if !float_multiply_addend(self.body_, &self.uses_, multiply, &mut addend) {
            return Ok(kNoId);
        }
        let (left, right) = (multiply.ops[0], multiply.ops[1]);
        let needs_scratch =
            |v: Value| !v.is(ValueKind::Temp) || self.vectors_[v.index as usize] == kNoId;
        if left != right
            && left != addend
            && right != addend
            && needs_scratch(left)
            && needs_scratch(right)
            && needs_scratch(addend)
        {
            return Ok(kNoId);
        }
        self.fused_multiply_add(
            multiply.r#type,
            self.body_.instructions[multiply.next as usize].result,
            left,
            right,
            addend,
        )?;
        Ok(multiply.next)
    }

    fn fused_multiply_add(
        &mut self,
        ty: Type,
        result: TempId,
        left: Value,
        right: Value,
        addend: Value,
    ) -> Result<(), Error> {
        let first = self.fp_operand(left, ty, 16)?;
        let second = if right == left {
            first
        } else {
            self.fp_operand(right, ty, 17)?
        };
        let mut third = first;
        if addend == right {
            third = second;
        } else if addend != left {
            let scratch = if first != 16 {
                16
            } else if second != 17 {
                17
            } else {
                18
            };
            third = self.fp_operand(addend, ty, scratch)?;
        }
        let reg = self.vectors_[result as usize];
        let dest = if reg == kNoId { 16 } else { reg };
        let width = if ty.kind() == TypeKind::F64 {
            1 << 22
        } else {
            0
        };
        self.out_
            .emit(Op::Fmadd, dest, first, second, width | (third << 10))?;
        Ok(self.save_fp(dest, result)?)
    }

    fn cleared_sign(&self, bits: &Instruction) -> InstId {
        if bits.op != Opcode::Copy
            || bits.next == kNoId
            || self.uses_[bits.result as usize] != 1
            || !bits.ops[0].is(ValueKind::Temp)
        {
            return kNoId;
        }
        let ty = self.body_.temps[bits.ops[0].index as usize].r#type;
        let wide = ty.kind() == TypeKind::F64;
        if (!wide && ty.kind() != TypeKind::F32)
            || bits.r#type.kind() != if wide { TypeKind::I64 } else { TypeKind::I32 }
        {
            return kNoId;
        }
        let mask = &self.body_.instructions[bits.next as usize];
        let v = Value::temp(bits.result);
        let other = if mask.ops[0] == v {
            mask.ops[1]
        } else {
            mask.ops[0]
        };
        if mask.op != Opcode::Binary
            || mask.sub != BinaryOp::And.0
            || mask.r#type != bits.r#type
            || mask.next == kNoId
            || self.uses_[mask.result as usize] != 1
            || self.rematerialized(mask.result)
            || (mask.ops[0] != v && mask.ops[1] != v)
            || !other.is(ValueKind::Integer)
            || self.body_.literals[other.index as usize].low
                != if wide { !(1u64 << 63) } else { 0x7fffffff }
        {
            return kNoId;
        }
        let back = &self.body_.instructions[mask.next as usize];
        if back.op != Opcode::Copy
            || back.r#type != ty
            || back.ops[0] != Value::temp(mask.result)
            || self.rematerialized(back.result)
        {
            return kNoId;
        }
        mask.next
    }

    pub(super) fn magnitude(&mut self, first: &Instruction) -> Result<InstId, Error> {
        let difference = first.op == Opcode::Binary;
        if first.next == kNoId
            || (difference
                && (first.sub != BinaryOp::Sub.0 || self.uses_[first.result as usize] != 1))
        {
            return Ok(kNoId);
        }
        let bits = if difference {
            &self.body_.instructions[first.next as usize]
        } else {
            first
        };
        if difference && bits.ops[0] != Value::temp(first.result) {
            return Ok(kNoId);
        }
        let last = self.cleared_sign(bits);
        if last == kNoId {
            return Ok(kNoId);
        }
        let back = &self.body_.instructions[last as usize];
        let precision = if back.r#type.kind() == TypeKind::F64 {
            1 << 22
        } else {
            0
        };
        let reg = self.vectors_[back.result as usize];
        let dest = if reg == kNoId { 16 } else { reg };
        if difference {
            let a = self.fp_operand(first.ops[0], first.r#type, 16)?;
            let b = if first.ops[1] == first.ops[0] {
                a
            } else {
                self.fp_operand(first.ops[1], first.r#type, 17)?
            };
            self.out_.emit(Op::Fabd, dest, a, b, precision)?;
        } else {
            let a = self.fp_operand(bits.ops[0], back.r#type, 16)?;
            self.out_.emit(Op::Fabs, dest, a, 0, precision)?;
        }
        self.save_fp(dest, back.result)?;
        Ok(last)
    }

    pub(super) fn scalar_lane_binary(&mut self, inst: &Instruction) -> Result<InstId, Error> {
        let op = VectorOp(inst.sub);
        if (op != VectorOp::Tof32 && op != VectorOp::Tof64)
            || inst.next == kNoId
            || self.uses_[inst.result as usize] != 1
        {
            return Ok(kNoId);
        }
        let next = &self.body_.instructions[inst.next as usize];
        if next.op != Opcode::Binary || next.r#type != inst.r#type || next.sub >= 4 {
            return Ok(kNoId);
        }
        let lane = Value::temp(inst.result);
        let right = next.ops[1] == lane;
        if !right && next.ops[0] != lane {
            return Ok(kNoId);
        }
        let source = self.vector_value(inst.ops[0], 16)?;
        let other = self.fp_operand(next.ops[usize::from(!right)], next.r#type, 17)?;
        let dest = self.vectors_[next.result as usize];
        let dest = if dest == kNoId { 16 } else { dest };
        let precision = u32::from(next.r#type.kind() == TypeKind::F64) << 22;
        self.out_.emit(
            kFloatBinary[next.sub as usize],
            dest,
            if right { other } else { source },
            if right { source } else { other },
            precision,
        )?;
        self.save_fp(dest, next.result)?;
        Ok(inst.next)
    }
}

impl Selector<'_> {
    pub(super) fn float_instruction(&mut self, inst: &Instruction) -> Result<(), Error> {
        if inst.op == Opcode::FusedMultiplyAdd {
            return self.fused_multiply_add(
                inst.r#type,
                inst.result,
                inst.ops[0],
                inst.ops[1],
                inst.ops[2],
            );
        }
        if is_compare(inst.op) {
            self.float_compare(inst)?;
            return self.set_condition(inst.result, kFloatConditions[inst.sub as usize]);
        }
        let from = if is_conversion(inst.op) {
            convert_source_type(inst)
        } else {
            inst.r#type
        };
        let to = inst.r#type;
        let precision = if from.kind() == TypeKind::F64 {
            1 << 22
        } else {
            0
        };
        let reg = self.vectors_[inst.result as usize];
        let dest = if reg == kNoId { 16 } else { reg };
        let a = if from.is_float() {
            self.fp_operand(inst.ops[0], from, 16)?
        } else {
            0
        };
        if inst.op == Opcode::Binary || inst.op == Opcode::FenvBinary {
            if inst.sub >= 4 {
                return Err(AArch64Error::new(&ByteString::from_bytes(
                    b"unsupported floating binary operation",
                )?)?
                .into());
            }
            let b = if inst.ops[1] == inst.ops[0] {
                a
            } else {
                self.fp_operand(inst.ops[1], from, 17)?
            };
            self.out_
                .emit(kFloatBinary[inst.sub as usize], dest, a, b, precision)?;
            return Ok(self.save_fp(dest, inst.result)?);
        } else if inst.op == Opcode::Unary {
            let op = match UnaryOp(inst.sub) {
                UnaryOp::Neg => Op::Fneg,
                UnaryOp::Sqrt => Op::Fsqrt,
                UnaryOp::Floor => Op::Frintm,
                UnaryOp::Ceil => Op::Frintp,
                UnaryOp::Truncate => Op::Frintz,
                UnaryOp::Nearest => Op::Frintn,
                _ => {
                    return Err(AArch64Error::new(&ByteString::from_bytes(
                        b"unsupported floating unary operation",
                    )?)?
                    .into());
                }
            };
            self.out_.emit(op, dest, a, 0, precision)?;
            return Ok(self.save_fp(dest, inst.result)?);
        } else {
            let op = ConvertOp(inst.sub);
            match op {
                ConvertOp::FPExt | ConvertOp::FPTrunc => {
                    self.out_.emit(
                        if op == ConvertOp::FPExt {
                            Op::FcvtDS
                        } else {
                            Op::FcvtSD
                        },
                        dest,
                        a,
                        0,
                        0,
                    )?;
                }
                ConvertOp::SIToFP | ConvertOp::UIToFP => {
                    let bits = integer_bits(from.kind());
                    let sign = op == ConvertOp::SIToFP;
                    let mut src = self.operand_register(inst.ops[0], from, 9)?;
                    if bits < 32 {
                        self.r#move(9, src)?;
                        self.extend(9, bits, sign)?;
                        src = 9;
                    }
                    let convert = if bits <= 32 {
                        if sign { Op::ScvtfW } else { Op::UcvtfW }
                    } else if sign {
                        Op::Scvtf
                    } else {
                        Op::Ucvtf
                    };
                    self.out_.emit(
                        convert,
                        dest,
                        src,
                        0,
                        if to.kind() == TypeKind::F64 {
                            1 << 22
                        } else {
                            0
                        },
                    )?;
                }
                ConvertOp::FPToSI | ConvertOp::FPToUI => {
                    self.out_.emit(
                        if op == ConvertOp::FPToSI {
                            Op::Fcvtzs
                        } else {
                            Op::Fcvtzu
                        },
                        9,
                        a,
                        0,
                        precision,
                    )?;
                }
                _ => {
                    return Err(AArch64Error::new(&ByteString::from_bytes(
                        b"unsupported AArch64 floating conversion",
                    )?)?
                    .into());
                }
            }
            if to.is_float() {
                return Ok(self.save_fp(dest, inst.result)?);
            }
        }
        self.save(9, inst.result, false)
    }
}
