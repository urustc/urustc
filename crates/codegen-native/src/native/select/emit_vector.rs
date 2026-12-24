use super::allocation_cpp::Error;
use super::function_selector_h::Selecting;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_types_h::{
    Opcode, Type, TypeKind, VectorOp, VectorShape, shape_of, vector_commutes, vector_scalar_kind,
};
use super::mir_h::*;

const kX14: Reg = XMM0 + 14;
const kX15: Reg = XMM0 + 15;

fn test_cond(op: VectorOp) -> Cond {
    if op == VectorOp::Ptestz {
        CC_E
    } else if op == VectorOp::Ptestc {
        CC_B
    } else {
        CC_A
    }
}

impl<'q> Selecting<'q> {
    pub fn vector_register(&mut self, value: Value, scratch: Reg) -> Result<Operand, Error> {
        let ty = Type::scalar(TypeKind::V128);
        {
            let op = crate::compat::cpp_try!(self.rm_operand(value, ty, scratch));
            if op.kind == OperandKind::Reg {
                return Ok(op);
            }
            crate::compat::cpp_try!(self.load_into(scratch, op, TypeKind::V128));
            Ok(Operand::make_reg(scratch))
        }
    }
    pub fn emit_vector_two_operand(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let blend = shape_of(op) == VectorShape::Blend;
        {
            if blend {
                let mask = crate::compat::cpp_try!(self.rm_operand(
                    inst.ops[2],
                    Type::scalar(TypeKind::V128),
                    kX15,
                ));
                crate::compat::cpp_try!(self.load_into(XMM0, mask, TypeKind::V128));
            }
            let b = crate::compat::cpp_try!(self.vector_register(inst.ops[1], kX15));
            let mut a = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                Type::scalar(TypeKind::V128),
                kX14,
            ));
            if a.kind != OperandKind::Reg && a.kind != OperandKind::Mem {
                a = crate::compat::cpp_try!(self.vector_register(inst.ops[0], kX14));
            }
            let same_input =
                self.state_.level_ >= 1 && a.kind == OperandKind::Reg && a.reg == b.reg;
            let exclude = (if vector_commutes(op) || same_input {
                0
            } else {
                1u32 << b.reg
            }) | if blend { 1u32 << XMM0 } else { 0 };
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[0]),
                if vector_commutes(op) {
                    self.dying_reg(inst.ops[1])
                } else {
                    kNoReg
                },
                exclude,
            ));
            let work = if blend && d == XMM0 { kX14 } else { d };
            let mir = crate::compat::cpp_try!(self.emit3(
                Op::Vector,
                TypeKind::V128,
                Operand::make_reg(work),
                a,
                b,
            ));
            mir.sub = inst.sub;
            // The C++ Inst reference remains valid during immutable literal
            // demands. End Rust's exclusive borrow, then reacquire that element.
            if shape_of(op) == VectorShape::BinaryImmediate {
                let aux = self.literal(self.resolve(inst.ops[2])).low as u32;
                self.out().insts.last_mut().unwrap().aux = aux;
            }
            if work != d {
                crate::compat::cpp_try!(self.emit2(
                    Op::FMov,
                    TypeKind::V128,
                    Operand::make_reg(d),
                    Operand::make_reg(work),
                ));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    /// The product of the first two operands plus the third, rounded once,
    /// of a vector or a scalar: `vfmadd213` or `vfmadd231`, whichever
    /// overwrites an operand that the result replaces. The last operand of
    /// either may stay in memory.
    pub fn emit_fused_multiply_add(&mut self, inst: &Instruction) -> Result<(), Error> {
        let ty = inst.r#type;
        let place = |this: &mut Self, at: usize| this.rm_operand(inst.ops[at], ty, kX15);
        let mut a = place(self, 0)?;
        let mut b = place(self, 1)?;
        let mut c = place(self, 2)?;
        let dying = |this: &Self, at: usize| this.dying_reg(inst.ops[at]);
        let first = match dying(self, 2) {
            kNoReg => dying(self, 0),
            reg => reg,
        };
        let d = self.result_reg(inst, first, dying(self, 1), 0)?;
        let held = |operand: &Operand| operand.kind == OperandKind::Reg;
        let is_d = |operand: &Operand| held(operand) && operand.reg == d;
        let into = |this: &mut Self, reg: Reg, operand: &mut Operand| -> Result<(), Error> {
            this.load_into(reg, *operand, ty.kind())?;
            *operand = Operand::make_reg(reg);
            Ok(())
        };
        // The zero vector is the only constant that has no address.
        let zero = |operand: &Operand| operand.kind == OperandKind::Imm;
        let accumulates = is_d(&c) || (zero(&c) && !is_d(&a) && !is_d(&b));
        let (second, last) = if accumulates {
            if !is_d(&c) {
                into(self, d, &mut c)?;
            }
            if !held(&a) && (held(&b) || zero(&b)) {
                std::mem::swap(&mut a, &mut b);
            }
            if !held(&a) {
                into(self, kX15, &mut a)?;
            }
            if zero(&b) {
                // `a` is a register from the start, or was zero as well.
                match a.reg == kX15 {
                    true => b = a,
                    false => into(self, kX15, &mut b)?,
                }
            }
            (a, b)
        } else {
            if is_d(&b) {
                std::mem::swap(&mut a, &mut b);
            }
            if !is_d(&a) {
                into(self, d, &mut a)?;
            }
            if !held(&b) {
                into(self, kX15, &mut b)?;
            }
            if zero(&c) {
                into(self, kX14, &mut c)?;
            }
            (b, c)
        };
        let double = VectorOp(inst.sub) == VectorOp::Fmaddpd || ty.kind() == TypeKind::F64;
        let mir = self.emit3(Op::Vector, ty.kind(), Operand::make_reg(d), second, last)?;
        mir.sub = if double {
            VectorOp::Fmaddpd.0
        } else {
            VectorOp::Fmaddps.0
        };
        mir.aux = u32::from(accumulates) * kFusedAccumulates;
        self.finish_result(inst, d)
    }
    pub fn low_lane_only(&self, inst: &Instruction) -> bool {
        {
            let single_user = |def: &Instruction| {
                let t = &self.state_.temps_[def.result as usize];
                if t.uses == 1 && t.user != kNoId {
                    Some(&self.body().instructions[t.user as usize])
                } else {
                    None
                }
            };
            let lanes = single_user(inst);
            if lanes.is_none() || lanes.unwrap().op != Opcode::Vector {
                return false;
            }
            let lanes = lanes.unwrap();
            let op = VectorOp(lanes.sub);
            let from = VectorOp(inst.sub);
            if from != VectorOp::Fromf32 && from != VectorOp::Fromf64 {
                return false;
            }
            if op == VectorOp::Pshufd {
                let lanes_read = self.literal(self.resolve(lanes.ops[2])).low as u32 & 0xff;
                return (from == VectorOp::Fromf32 && lanes_read == 0)
                    || (from == VectorOp::Fromf64 && lanes_read & 0xaa == 0);
            }
            if op == VectorOp::Unpcklpd {
                return from == VectorOp::Fromf64;
            }
            if op == VectorOp::Unpcklps && from == VectorOp::Fromf32 {
                // A pair's low qword holds the low dword of each operand.
                let read = single_user(lanes);
                return read.is_some_and(|read| {
                    read.op == Opcode::Vector && VectorOp(read.sub) == VectorOp::Tof64
                });
            }
            if op != VectorOp::Minps
                && op != VectorOp::Minpd
                && op != VectorOp::Maxps
                && op != VectorOp::Maxpd
            {
                return false;
            }
            let read = single_user(lanes);
            if read.is_none() || read.unwrap().op != Opcode::Vector {
                return false;
            }
            let to = VectorOp(read.unwrap().sub);
            let wide_operation = op == VectorOp::Minpd || op == VectorOp::Maxpd;
            (to == VectorOp::Tof32 || to == VectorOp::Tof64)
                && (from == VectorOp::Fromf64 || (!wide_operation && to == VectorOp::Tof32))
        }
    }
    pub fn emit_vector_from_scalar(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let kind = vector_scalar_kind(op);
        {
            let src = if Type::scalar(kind).is_float() {
                crate::compat::cpp_try!(self.rm_operand(
                    inst.ops[0],
                    Type::scalar(kind),
                    self.state_.select_scratch_,
                ))
            } else {
                crate::compat::cpp_try!(self.reg_operand(
                    inst.ops[0],
                    Type::scalar(kind),
                    self.state_.select_scratch_,
                ))
            };
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[0]),
                kNoReg,
                0,
            ));
            if src.kind == OperandKind::Reg
                && !(self.state_.level_ >= 1 && self.low_lane_only(inst))
            {
                crate::compat::cpp_try!(self.emit2(
                    Op::Vector,
                    TypeKind::V128,
                    Operand::make_reg(d),
                    src,
                ))
                .sub = inst.sub;
            } else {
                crate::compat::cpp_try!(self.load_into(d, src, kind));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_vector_to_scalar(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let kind = vector_scalar_kind(op);
        {
            if Type::scalar(kind).is_float() {
                let src = crate::compat::cpp_try!(self.vector_register(inst.ops[0], kX15));
                let d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    self.dying_reg(inst.ops[0]),
                    kNoReg,
                    0,
                ));
                crate::compat::cpp_try!(self.load_into(d, src, TypeKind::V128));
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            let src = crate::compat::cpp_try!(self.vector_register(inst.ops[0], kX15));
            let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
            crate::compat::cpp_try!(self.emit2(
                Op::Vector,
                TypeKind::V128,
                Operand::make_reg(d),
                src,
            ))
            .sub = inst.sub;
            crate::compat::cpp_try!(self.normalize(d, kind));
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_vector(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = VectorOp(inst.sub);
        let shape = shape_of(op);
        match shape {
            VectorShape::Binary | VectorShape::BinaryImmediate | VectorShape::Blend => {
                crate::compat::cpp_try!(self.emit_vector_two_operand(inst))
            }
            VectorShape::Fused => self.emit_fused_multiply_add(inst)?,
            VectorShape::FromScalar => {
                crate::compat::cpp_try!(self.emit_vector_from_scalar(inst))
            }
            VectorShape::ToScalar => {
                crate::compat::cpp_try!(self.emit_vector_to_scalar(inst))
            }
            VectorShape::Zero => {
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                crate::compat::cpp_try!(self.emit1(
                    Op::Vector,
                    TypeKind::V128,
                    Operand::make_reg(d),
                ))
                .sub = inst.sub;
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            VectorShape::Unary | VectorShape::UnaryImmediate | VectorShape::Mask => {
                let a = crate::compat::cpp_try!(self.vector_register(inst.ops[0], kX15));
                let immediate = shape == VectorShape::UnaryImmediate;
                let d = if shape == VectorShape::Mask {
                    crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0))
                } else {
                    crate::compat::cpp_try!(self.result_reg(
                        inst,
                        self.dying_reg(inst.ops[0]),
                        kNoReg,
                        0,
                    ))
                };
                let mir = crate::compat::cpp_try!(self.emit2(
                    Op::Vector,
                    TypeKind::V128,
                    Operand::make_reg(d),
                    a,
                ));
                mir.sub = inst.sub;
                if immediate {
                    let aux = self.literal(self.resolve(inst.ops[2])).low as u32;
                    self.out().insts.last_mut().unwrap().aux = aux;
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            VectorShape::Test => {
                let a = crate::compat::cpp_try!(self.vector_register(inst.ops[0], kX14));
                let b = crate::compat::cpp_try!(self.vector_register(inst.ops[1], kX15));
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                crate::compat::cpp_try!(self.emit2(Op::Vector, TypeKind::V128, a, b,)).sub =
                    inst.sub;
                let set = crate::compat::cpp_try!(self.emit1(
                    Op::Setcc,
                    TypeKind::Void,
                    Operand::make_reg(d),
                ));
                set.sub = test_cond(op).0;
                crate::compat::cpp_try!(self.emit2(
                    Op::Movzx,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    Operand::make_reg(d),
                ));
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            _ => {}
        }
        Ok(())
    }
}
