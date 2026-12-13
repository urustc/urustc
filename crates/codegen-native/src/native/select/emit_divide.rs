//! Translation of dev/src/native/select/emit_divide.cpp.
use super::allocation_cpp::Error;
use super::constant_division_h::{narrow_unsigned_magic, signed_magic, unsigned_magic, word_magic};
use super::exact_division_h::odd_inverse;
use super::function_selector_h::{FunctionSelector, Selecting};
use super::lowir_instruction_h::Instruction;
use super::lowir_types_h::{BinaryOp, TypeKind, ValueKind};
use super::mir_h::*;
use super::selector_facts_h::DivideForm;
use super::type_kinds_h::{
    log2_of, narrow_integer, power_of_two, signed_integer, signed_of, unsigned_of,
};

fn integer_width(kind: TypeKind) -> u32 {
    match kind {
        TypeKind::I8 | TypeKind::U8 => 8,
        TypeKind::I16 | TypeKind::U16 => 16,
        TypeKind::I32 | TypeKind::U32 => 32,
        _ => 64,
    }
}
fn is_unsigned_op(op: BinaryOp) -> bool {
    op == BinaryOp::UDiv || op == BinaryOp::UMod
}
fn trailing_zeros(v: u64) -> u32 {
    v.trailing_zeros()
}
fn is_remainder(op: BinaryOp) -> bool {
    op == BinaryOp::Mod || op == BinaryOp::UMod
}
fn reg(r: Reg) -> Operand {
    Operand::make_reg(r)
}
fn imm(v: i64) -> Operand {
    Operand::make_imm(v, if v < 0 { -1 } else { 0 })
}
impl<'q> Selecting<'q> {
    pub fn divide_form(&self, inst: &Instruction, divisor: &mut i64) -> DivideForm {
        let kind = inst.r#type.kind();
        let op = BinaryOp(inst.sub);
        let unsigned_op = is_unsigned_op(op);
        let bv = self.resolve(inst.ops[1]);
        *divisor = 0;
        if bv.kind != ValueKind::Integer {
            return DivideForm::Hardware;
        }
        let low = self.literal(bv).low;
        if unsigned_op && power_of_two(low) && low as i64 > 0 {
            *divisor = low as i64;
            return DivideForm::UnsignedShift;
        }
        if kind == TypeKind::I1 {
            return DivideForm::Hardware;
        }
        let width = integer_width(kind);
        let mut bits = low;
        if width < 64 {
            let mask = (1u64 << width) - 1;
            bits &= mask;
            if !unsigned_op && (bits >> (width - 1)) & 1 != 0 {
                bits |= !mask;
            }
        }
        *divisor = bits as i64;
        if unsigned_op {
            if bits <= 1 {
                return DivideForm::Hardware;
            }
            return if power_of_two(bits) {
                DivideForm::UnsignedShift
            } else {
                DivideForm::UnsignedMagic
            };
        }
        if *divisor == 0 || *divisor == 1 || *divisor == -1 || *divisor == i64::MIN {
            return DivideForm::Hardware;
        }
        if inst.flags & super::lowir_model_h::IF_EXACT.0 != 0 && op == BinaryOp::Div {
            return DivideForm::Exact;
        }
        let magnitude = if *divisor < 0 {
            0u64.wrapping_sub(bits)
        } else {
            bits
        };
        if power_of_two(magnitude) {
            DivideForm::SignedShift
        } else {
            DivideForm::SignedMagic
        }
    }
}

impl<'q> Selecting<'q> {
    pub fn emit_divide(&mut self, inst: &Instruction) -> Result<(), Error> {
        let mut divisor = 0;
        {
            let form = self.divide_form(inst, &mut divisor);
            match form {
                DivideForm::Hardware => self.emit_divide_hardware(inst),
                DivideForm::UnsignedShift => self.emit_divide_unsigned_shift(inst, divisor as u64),
                _ => self.emit_divide_constant(inst, form, divisor),
            }
        }
    }
    pub fn emit_divide_unsigned_shift(
        &mut self,
        inst: &Instruction,
        divisor: u64,
    ) -> Result<(), Error> {
        let kind = inst.r#type.kind();
        let remainder = is_remainder(BinaryOp(inst.sub));
        {
            let a = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                inst.r#type,
                self.state_.select_scratch_,
            ));
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[0]),
                kNoReg,
                0,
            ));
            crate::compat::cpp_try!(self.load_into(
                d,
                a,
                if kind == TypeKind::Ptr {
                    TypeKind::Ptr
                } else {
                    kind
                },
            ));
            if signed_integer(kind) && kind != TypeKind::I64 {
                crate::compat::cpp_try!(self.normalize(d, unsigned_of(kind)));
            }
            if remainder {
                crate::compat::cpp_try!(self.emit2(
                    Op::And,
                    TypeKind::I64,
                    reg(d),
                    imm(divisor.wrapping_sub(1) as i64),
                ));
            } else if divisor != 1 {
                crate::compat::cpp_try!(self.emit2(
                    Op::Shr,
                    TypeKind::I64,
                    reg(d),
                    imm(i64::from(log2_of(divisor))),
                ));
            }
            if signed_integer(kind) && kind != TypeKind::I64 {
                crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn word_divide_hardware(&self, inst: &Instruction) -> bool {
        let kind = inst.r#type.kind();
        if kind != TypeKind::I32 && kind != TypeKind::U32 {
            return false;
        }
        let divisor = self.resolve(inst.ops[1]);
        let safe_constant = divisor.kind == ValueKind::Integer
            && (is_unsigned_op(BinaryOp(inst.sub)) || self.literal(divisor).low as u32 != u32::MAX);
        safe_constant || (self.state_.level_ >= 1 && divisor.kind != ValueKind::Integer)
    }

    pub fn emit_divide_hardware(&mut self, inst: &Instruction) -> Result<(), Error> {
        let kind = inst.r#type.kind();
        let op = BinaryOp(inst.sub);
        let unsigned_op = is_unsigned_op(op);
        let remainder = is_remainder(op);
        let word = self.word_divide_hardware(inst);
        {
            let a = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                inst.r#type,
                self.state_.select_scratch_,
            ));
            let mut b = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[1],
                inst.r#type,
                self.state_.emit_scratch_,
            ));
            let convert_a = !word && narrow_integer(kind) && (unsigned_op == signed_integer(kind));
            if b.kind == OperandKind::Imm
                || b.kind == OperandKind::Symbol
                || (b.kind == OperandKind::Mem && !word && (narrow_integer(kind) || convert_a))
                || (convert_a && b.kind == OperandKind::Reg)
            {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.emit_scratch_,
                    b,
                    if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                ));
                b = reg(self.state_.emit_scratch_);
                if convert_a {
                    crate::compat::cpp_try!(self.normalize(
                        self.state_.emit_scratch_,
                        if unsigned_op {
                            unsigned_of(kind)
                        } else {
                            signed_of(kind)
                        },
                    ));
                }
            }
            let rax = reg(RAX);
            if a.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                    rax,
                    a,
                ));
            } else {
                crate::compat::cpp_try!(self.load_into(RAX, a, TypeKind::I64));
            }
            if convert_a {
                crate::compat::cpp_try!(self.normalize(
                    RAX,
                    if unsigned_op {
                        unsigned_of(kind)
                    } else {
                        signed_of(kind)
                    },
                ));
            }
            let width = if word { TypeKind::I32 } else { TypeKind::I64 };
            if unsigned_op {
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    reg(RDX),
                    Operand::make_imm(0, 0),
                ));
                crate::compat::cpp_try!(self.emit1(Op::Div, width, b));
            } else {
                crate::compat::cpp_try!(self.emit(Op::Cqo, width));
                crate::compat::cpp_try!(self.emit1(Op::Idiv, width, b));
            }
            let from = if remainder { RDX } else { RAX };
            let d = crate::compat::cpp_try!(self.result_reg(inst, from, kNoReg, 0));
            crate::compat::cpp_try!(self.load_into(d, reg(from), TypeKind::I64));
            if if word {
                kind == TypeKind::I32
            } else {
                narrow_integer(kind) && (convert_a || !remainder)
            } {
                crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn divide_dividend(&mut self, inst: &Instruction) -> Result<Reg, Error> {
        let kind = inst.r#type.kind();
        let unsigned_op = is_unsigned_op(BinaryOp(inst.sub));
        let convert = narrow_integer(kind) && (unsigned_op == signed_integer(kind));
        {
            let a = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                inst.r#type,
                self.state_.select_scratch_,
            ));
            if a.kind == OperandKind::Reg && !convert {
                return Ok(a.reg);
            }
            crate::compat::cpp_try!(self.load_into(
                self.state_.select_scratch_,
                a,
                if kind == TypeKind::Ptr {
                    TypeKind::Ptr
                } else {
                    kind
                },
            ));
            if convert {
                crate::compat::cpp_try!(self.normalize(
                    self.state_.select_scratch_,
                    if unsigned_op {
                        unsigned_of(kind)
                    } else {
                        signed_of(kind)
                    },
                ));
            }
        }
        Ok(self.state_.select_scratch_)
    }
    pub fn emit_divide_constant(
        &mut self,
        inst: &Instruction,
        form: DivideForm,
        divisor: i64,
    ) -> Result<(), Error> {
        let kind = inst.r#type.kind();
        let op = BinaryOp(inst.sub);
        let convert = narrow_integer(kind) && (is_unsigned_op(op) == signed_integer(kind));
        {
            let x = crate::compat::cpp_try!(self.divide_dividend(inst));
            let d;
            if form == DivideForm::SignedShift || form == DivideForm::Exact {
                d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    self.dying_reg(inst.ops[0]),
                    kNoReg,
                    if x == self.state_.select_scratch_ {
                        1u32 << self.state_.select_scratch_
                    } else {
                        0
                    },
                ));
                if form == DivideForm::SignedShift {
                    crate::compat::cpp_try!(self.emit_signed_shift_divide(
                        x,
                        d,
                        divisor,
                        is_remainder(op),
                    ));
                } else {
                    crate::compat::cpp_try!(self.emit_exact_divide(x, d, divisor));
                }
            } else {
                let word = !self.state_.i386_
                    && narrow_integer(kind)
                    && divisor > -(1i64 << 31)
                    && divisor < (1i64 << 31);
                let mut from = kNoReg;
                if word {
                    from = crate::compat::cpp_try!(self.emit_word_magic_divide(
                        x,
                        divisor,
                        is_remainder(op),
                        form == DivideForm::UnsignedMagic,
                    ));
                }
                if from == kNoReg {
                    from = if form == DivideForm::UnsignedMagic {
                        crate::compat::cpp_try!(self.emit_unsigned_magic_divide(
                            x,
                            divisor,
                            is_remainder(op),
                        ))
                    } else {
                        crate::compat::cpp_try!(self.emit_signed_magic_divide(
                            x,
                            divisor,
                            is_remainder(op),
                        ))
                    };
                }
                d = crate::compat::cpp_try!(self.result_reg(inst, from, kNoReg, 0));
                crate::compat::cpp_try!(self.load_into(d, reg(from), TypeKind::I64));
            }
            if convert {
                crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_signed_shift_divide(
        &mut self,
        x: Reg,
        d: Reg,
        divisor: i64,
        remainder: bool,
    ) -> Result<(), Error> {
        let magnitude = if divisor < 0 {
            0u64.wrapping_sub(divisor as u64)
        } else {
            divisor as u64
        };
        let k = log2_of(magnitude);
        let bits = self.stack_word() * 8;
        let t = if d != x {
            d
        } else if x == self.state_.emit_scratch_ {
            self.state_.select_scratch_
        } else {
            self.state_.emit_scratch_
        };
        crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(t), reg(x)));
        if k == 1 {
            crate::compat::cpp_try!(self.emit2(
                Op::Shr,
                TypeKind::I64,
                reg(t),
                imm(i64::from(bits - 1)),
            ));
        } else {
            crate::compat::cpp_try!(self.emit2(
                Op::Sar,
                TypeKind::I64,
                reg(t),
                imm(i64::from(bits - 1)),
            ));
            crate::compat::cpp_try!(self.emit2(
                Op::Shr,
                TypeKind::I64,
                reg(t),
                imm(i64::from(bits - k)),
            ));
        }
        if !remainder {
            crate::compat::cpp_try!(self.emit2(
                Op::Add,
                TypeKind::I64,
                reg(d),
                reg(if t == d { x } else { t }),
            ));
            crate::compat::cpp_try!(self.emit2(Op::Sar, TypeKind::I64, reg(d), imm(i64::from(k)),));
            if divisor < 0 {
                crate::compat::cpp_try!(self.emit1(Op::Neg, TypeKind::I64, reg(d)));
            }
            return Ok(());
        }
        crate::compat::cpp_try!(self.emit2(Op::Add, TypeKind::I64, reg(t), reg(x)));
        if k <= 31 {
            crate::compat::cpp_try!(self.emit2(
                Op::And,
                TypeKind::I64,
                reg(t),
                imm(-(magnitude as i64)),
            ));
        } else {
            crate::compat::cpp_try!(self.emit2(Op::Sar, TypeKind::I64, reg(t), imm(i64::from(k)),));
            crate::compat::cpp_try!(self.emit2(Op::Shl, TypeKind::I64, reg(t), imm(i64::from(k)),));
        }
        if t == d {
            crate::compat::cpp_try!(self.emit1(Op::Neg, TypeKind::I64, reg(d)));
            crate::compat::cpp_try!(self.emit2(Op::Add, TypeKind::I64, reg(d), reg(x),));
        } else {
            crate::compat::cpp_try!(self.emit2(Op::Sub, TypeKind::I64, reg(d), reg(t),));
        }
        Ok(())
    }
    pub fn emit_exact_divide(&mut self, x: Reg, d: Reg, divisor: i64) -> Result<(), Error> {
        let magnitude = if divisor < 0 {
            0u64.wrapping_sub(divisor as u64)
        } else {
            divisor as u64
        };
        let k = trailing_zeros(magnitude);
        let odd = magnitude >> k;
        if d != x {
            crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(d), reg(x),));
        }
        if k != 0 {
            crate::compat::cpp_try!(self.emit2(Op::Sar, TypeKind::I64, reg(d), imm(i64::from(k)),));
        }
        if odd != 1 {
            let inverse = odd_inverse(odd) as i64;
            if inverse >= i64::from(i32::MIN) && inverse <= i64::from(i32::MAX) {
                crate::compat::cpp_try!(self.emit2(Op::Imul, TypeKind::I64, reg(d), imm(inverse),));
            } else {
                let t = if d == self.state_.emit_scratch_ {
                    self.state_.select_scratch_
                } else {
                    self.state_.emit_scratch_
                };
                crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(t), imm(inverse),));
                crate::compat::cpp_try!(self.emit2(Op::Imul, TypeKind::I64, reg(d), reg(t),));
            }
        }
        if divisor < 0 {
            crate::compat::cpp_try!(self.emit1(Op::Neg, TypeKind::I64, reg(d)));
        }
        Ok(())
    }
    pub fn emit_magic_remainder(&mut self, x: Reg, q: Reg, divisor: i64) -> Result<Reg, Error> {
        {
            if divisor >= i64::from(i32::MIN) && divisor <= i64::from(i32::MAX) {
                crate::compat::cpp_try!(self.emit2(Op::Imul, TypeKind::I64, reg(q), imm(divisor),));
            } else {
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    reg(self.state_.emit_scratch_),
                    imm(divisor),
                ));
                crate::compat::cpp_try!(self.emit2(
                    Op::Imul,
                    TypeKind::I64,
                    reg(q),
                    reg(self.state_.emit_scratch_),
                ));
            }
            let r = if q == RDX { RAX } else { RDX };
            crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(r), reg(x)));
            crate::compat::cpp_try!(self.emit2(Op::Sub, TypeKind::I64, reg(r), reg(q)));
            Ok(r)
        }
    }
    pub fn emit_unsigned_magic_divide(
        &mut self,
        x: Reg,
        divisor: i64,
        remainder: bool,
    ) -> Result<Reg, Error> {
        let d = divisor as u64;
        let mut magic = if self.state_.i386_ {
            unsigned_magic::<32>(d)
        } else {
            unsigned_magic::<64>(d)
        };
        {
            crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(RAX), reg(x)));
            let zeros = trailing_zeros(d);
            if !self.state_.i386_ && magic.add && zeros != 0 {
                magic = narrow_unsigned_magic(d >> zeros, 64 - zeros);
                crate::compat::cpp_try!(self.emit2(
                    Op::Shr,
                    TypeKind::I64,
                    reg(RAX),
                    imm(i64::from(zeros)),
                ));
            }
            crate::compat::cpp_try!(self.emit2(
                Op::Mov,
                TypeKind::Void,
                reg(self.state_.emit_scratch_),
                imm(magic.multiplier as i64),
            ));
            crate::compat::cpp_try!(self.emit1(
                Op::MulWide,
                TypeKind::I64,
                reg(self.state_.emit_scratch_),
            ));
            let mut q = RDX;
            if !magic.add {
                if magic.shift != 0 {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Shr,
                        TypeKind::I64,
                        reg(RDX),
                        imm(i64::from(magic.shift)),
                    ));
                }
            } else {
                crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(RAX), reg(x),));
                crate::compat::cpp_try!(self.emit2(Op::Sub, TypeKind::I64, reg(RAX), reg(RDX),));
                crate::compat::cpp_try!(self.emit2(Op::Shr, TypeKind::I64, reg(RAX), imm(1),));
                crate::compat::cpp_try!(self.emit2(Op::Add, TypeKind::I64, reg(RAX), reg(RDX),));
                if magic.shift > 1 {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Shr,
                        TypeKind::I64,
                        reg(RAX),
                        imm(i64::from(magic.shift - 1)),
                    ));
                }
                q = RAX;
            }
            if remainder {
                self.emit_magic_remainder(x, q, divisor)
            } else {
                Ok(q)
            }
        }
    }
    pub fn emit_word_magic_divide(
        &mut self,
        x: Reg,
        divisor: i64,
        remainder: bool,
        unsigned_op: bool,
    ) -> Result<Reg, Error> {
        let size = if divisor < 0 { -divisor } else { divisor } as u64;
        let magic = word_magic(size, if unsigned_op { 32 } else { 31 });
        if magic.multiplier >> 32 != 0 {
            return Ok(kNoReg);
        }
        {
            if magic.multiplier <= i32::MAX as u64 {
                crate::compat::cpp_try!(self.emit3(
                    Op::Imul,
                    TypeKind::I64,
                    reg(RAX),
                    reg(x),
                    imm(magic.multiplier as i64),
                ));
            } else {
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    reg(self.state_.emit_scratch_),
                    imm(magic.multiplier as i64),
                ));
                crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(RAX), reg(x),));
                crate::compat::cpp_try!(self.emit2(
                    Op::Imul,
                    TypeKind::I64,
                    reg(RAX),
                    reg(self.state_.emit_scratch_),
                ));
            }
            let mut q = RAX;
            if unsigned_op {
                crate::compat::cpp_try!(self.emit2(
                    Op::Shr,
                    TypeKind::I64,
                    reg(RAX),
                    imm(i64::from(magic.shift)),
                ));
            } else {
                crate::compat::cpp_try!(self.emit2(
                    Op::Sar,
                    TypeKind::I64,
                    reg(RAX),
                    imm(i64::from(magic.shift)),
                ));
                crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(RDX), reg(x),));
                crate::compat::cpp_try!(self.emit2(Op::Sar, TypeKind::I64, reg(RDX), imm(63),));
                let other = if divisor < 0 { RAX } else { RDX };
                q = if divisor < 0 { RDX } else { RAX };
                crate::compat::cpp_try!(self.emit2(Op::Sub, TypeKind::I64, reg(q), reg(other),));
            }
            if remainder {
                self.emit_magic_remainder(x, q, divisor)
            } else {
                Ok(q)
            }
        }
    }
    pub fn emit_signed_magic_divide(
        &mut self,
        x: Reg,
        divisor: i64,
        remainder: bool,
    ) -> Result<Reg, Error> {
        let magic = if self.state_.i386_ {
            signed_magic::<32>(divisor)
        } else {
            signed_magic::<64>(divisor)
        };
        crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(RAX), reg(x)));
        crate::compat::cpp_try!(self.emit2(
            Op::Mov,
            TypeKind::Void,
            reg(self.state_.emit_scratch_),
            imm(magic.multiplier),
        ));
        crate::compat::cpp_try!(self.emit1(
            Op::ImulWide,
            TypeKind::I64,
            reg(self.state_.emit_scratch_),
        ));
        if divisor > 0 && magic.multiplier < 0 {
            crate::compat::cpp_try!(self.emit2(Op::Add, TypeKind::I64, reg(RDX), reg(x),));
        } else if divisor < 0 && magic.multiplier > 0 {
            crate::compat::cpp_try!(self.emit2(Op::Sub, TypeKind::I64, reg(RDX), reg(x),));
        }
        if magic.shift != 0 {
            crate::compat::cpp_try!(self.emit2(
                Op::Sar,
                TypeKind::I64,
                reg(RDX),
                imm(i64::from(magic.shift)),
            ));
        }
        crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::Void, reg(RAX), reg(RDX),));
        crate::compat::cpp_try!(self.emit2(
            Op::Shr,
            TypeKind::I64,
            reg(RAX),
            imm(i64::from(self.stack_word() * 8 - 1))
        ));
        crate::compat::cpp_try!(self.emit2(Op::Add, TypeKind::I64, reg(RDX), reg(RAX),));
        if remainder {
            self.emit_magic_remainder(x, RDX, divisor)
        } else {
            Ok(RDX)
        }
    }
}
