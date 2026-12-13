//! Translation of dev/src/native/select/emit_convert.cpp.
use super::allocation_cpp::Error;
use super::function_selector_h::{FunctionSelector, Selecting};
use super::internal_error_h::InternalError;
use super::lowir_instruction_h::{Instruction, Value, convert_source_type, kNoId};
use super::lowir_types_h::{ConvertOp, Type, TypeKind, ValueKind, integer_bits};
use super::mir_h::*;
use super::selector_facts_h::TF_ROTATED;
use super::type_kinds_h::{signed_narrow, unsigned_narrow};

fn flip_sign(kind: TypeKind) -> TypeKind {
    match kind {
        TypeKind::I8 => TypeKind::U8,
        TypeKind::I16 => TypeKind::U16,
        TypeKind::I32 => TypeKind::U32,
        TypeKind::U8 => TypeKind::I8,
        TypeKind::U16 => TypeKind::I16,
        TypeKind::U32 => TypeKind::I32,
        _ => kind,
    }
}
fn bits_of(kind: TypeKind) -> u32 {
    if kind == TypeKind::Ptr {
        64
    } else {
        integer_bits(kind)
    }
}
impl<'q> Selecting<'q> {
    pub fn emit_int_convert(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op = ConvertOp(inst.sub);
        let st = convert_source_type(inst).kind();
        let dt = inst.r#type.kind();
        {
            let src = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                convert_source_type(inst),
                self.state_.select_scratch_,
            ));
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[0]),
                kNoReg,
                0,
            ));
            if src.kind == OperandKind::Mem && op == ConvertOp::Trunc {
                crate::compat::cpp_try!(self.emit2(Op::Load, dt, Operand::make_reg(d), src,));
                if dt == TypeKind::I1 {
                    crate::compat::cpp_try!(self.normalize(d, dt));
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            if src.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(Op::Load, st, Operand::make_reg(d), src,));
            } else {
                crate::compat::cpp_try!(self.load_into(d, src, TypeKind::I64));
            }
            let v = self.resolve(inst.ops[0]);
            let raw = src.kind == OperandKind::Reg
                && v.kind == ValueKind::Temp
                && (self.low_read(v.index)
                    || (inst.ops[0].kind == ValueKind::Temp && self.low_read(inst.ops[0].index)));
            match op {
                ConvertOp::SExt => {
                    if raw && signed_narrow(st) {
                        crate::compat::cpp_try!(self.normalize(d, st));
                    }
                    if st == TypeKind::I1 {
                        crate::compat::cpp_try!(self.emit1(
                            Op::Neg,
                            TypeKind::Void,
                            Operand::make_reg(d),
                        ));
                    } else if unsigned_narrow(st) {
                        crate::compat::cpp_try!(self.normalize(d, flip_sign(st)));
                    }
                    if unsigned_narrow(dt) || dt == TypeKind::I1 {
                        crate::compat::cpp_try!(self.normalize(d, dt));
                    }
                }
                ConvertOp::ZExt => {
                    if signed_narrow(st) {
                        crate::compat::cpp_try!(self.normalize(d, flip_sign(st)));
                    } else if raw && unsigned_narrow(st) {
                        crate::compat::cpp_try!(self.normalize(d, st));
                    }
                    if bits_of(dt) <= bits_of(st) {
                        crate::compat::cpp_try!(self.normalize(d, dt));
                    }
                }
                _ => crate::compat::cpp_try!(self.normalize(d, dt)),
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_high_product(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let body = self.body();
            let def_of = |s: &Self, v: Value| -> &Instruction {
                &body.instructions[body.temps[s.resolve(v).index as usize].def as usize]
            };
            let product = def_of(self, def_of(self, inst.ops[0]).ops[0]);
            let i64 = Type::scalar(TypeKind::I64);
            let factor = |s: &mut Self, mut v: Value, scratch: Reg| -> Result<Operand, Error> {
                v = s.resolve(v);
                if v.kind == ValueKind::Temp
                    && s.state_.temps_[v.index as usize].flags & TF_ROTATED != 0
                {
                    return s.rm_operand(def_of(s, v).ops[0], i64, scratch);
                }
                if v.kind == ValueKind::Integer {
                    return Ok(Operand::make_imm(s.literal(v).low as i64, 0));
                }
                s.rm_operand(v, i64, scratch)
            };
            let a =
                crate::compat::cpp_try!(factor(self, product.ops[0], self.state_.select_scratch_));
            let mut b =
                crate::compat::cpp_try!(factor(self, product.ops[1], self.state_.emit_scratch_));
            if b.kind != OperandKind::Reg && b.kind != OperandKind::Mem {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.emit_scratch_,
                    b,
                    TypeKind::I64
                ));
                b = Operand::make_reg(self.state_.emit_scratch_);
            }
            if a.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    TypeKind::I64,
                    Operand::make_reg(RAX),
                    a,
                ));
            } else {
                crate::compat::cpp_try!(self.load_into(RAX, a, TypeKind::I64));
            }
            crate::compat::cpp_try!(self.emit1(
                if self.state_.high_product_[inst.result as usize] == 1 {
                    Op::MulWide
                } else {
                    Op::ImulWide
                },
                TypeKind::I64,
                b,
            ));
            let d = crate::compat::cpp_try!(self.result_reg(inst, RDX, kNoReg, 0));
            crate::compat::cpp_try!(self.load_into(d, Operand::make_reg(RDX), TypeKind::I64,));
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_convert(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            if self.state_.level_ >= 1
                && inst.result != kNoId
                && self.state_.high_product_[inst.result as usize] != 0
            {
                crate::compat::cpp_try!(self.emit_high_product(inst));
                return Ok(());
            }
            let op = ConvertOp(inst.sub);
            let source = convert_source_type(inst);
            let st = source.kind();
            let dt = inst.r#type.kind();
            if op == ConvertOp::SExt || op == ConvertOp::ZExt || op == ConvertOp::Trunc {
                if dt == TypeKind::I128 {
                    let mut src = crate::compat::cpp_try!(self.reg_operand(
                        inst.ops[0],
                        source,
                        self.state_.emit_scratch_,
                    ));
                    if (op == ConvertOp::ZExt && signed_narrow(st))
                        || (op == ConvertOp::SExt && unsigned_narrow(st))
                    {
                        crate::compat::cpp_try!(self.load_into(
                            self.state_.emit_scratch_,
                            src,
                            TypeKind::I64,
                        ));
                        crate::compat::cpp_try!(
                            self.normalize(self.state_.emit_scratch_, flip_sign(st))
                        );
                        src = Operand::make_reg(self.state_.emit_scratch_);
                    }
                    let result = crate::compat::cpp_try!(self.memory_result(inst));
                    let mir =
                        crate::compat::cpp_try!(self.emit2(Op::Wide, TypeKind::I128, result, src,));
                    mir.sub = if op == ConvertOp::ZExt || st == TypeKind::I1 {
                        WideOp::ZExt
                    } else {
                        WideOp::SExt
                    }
                    .0;
                    return Ok(());
                }
                if st == TypeKind::I128 {
                    let src = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        source,
                        self.state_.select_scratch_,
                    ));
                    let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                    if src.kind == OperandKind::Mem {
                        crate::compat::cpp_try!(self.emit2(
                            Op::Load,
                            dt,
                            Operand::make_reg(d),
                            src,
                        ));
                        if dt == TypeKind::I1 {
                            crate::compat::cpp_try!(self.normalize(d, dt));
                        }
                    } else {
                        crate::compat::cpp_try!(self.load_into(
                            d,
                            Operand::make_imm(src.imm, 0),
                            TypeKind::I64,
                        ));
                        crate::compat::cpp_try!(self.normalize(d, dt));
                    }
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    return Ok(());
                }
                crate::compat::cpp_try!(self.emit_int_convert(inst));
                return Ok(());
            }
            let kind: ConvKind;
            if st == TypeKind::F80 || dt == TypeKind::F80 {
                self.state_.needs_scratch_area_ = true;
            }
            match op {
                ConvertOp::SIToFP | ConvertOp::UIToFP => {
                    if st == TypeKind::I128 {
                        let wide = crate::compat::cpp_try!(self.rm_operand(
                            inst.ops[0],
                            source,
                            self.state_.select_scratch_,
                        ));
                        kind = if op == ConvertOp::UIToFP {
                            ConvKind::UIToFP
                        } else {
                            ConvKind::SIToFP
                        };
                        if dt == TypeKind::F80 {
                            let result = crate::compat::cpp_try!(self.memory_result(inst));
                            let mir =
                                crate::compat::cpp_try!(self.emit2(Op::Convert, st, result, wide,));
                            mir.type2 = dt;
                            mir.sub = kind.0;
                            return Ok(());
                        }
                        let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                        let mir = crate::compat::cpp_try!(self.emit2(
                            Op::Convert,
                            st,
                            Operand::make_reg(d),
                            wide,
                        ));
                        mir.type2 = dt;
                        mir.sub = kind.0;
                        crate::compat::cpp_try!(self.finish_result(inst, d));
                        return Ok(());
                    }
                    let mut src = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        source,
                        self.state_.emit_scratch_,
                    ));
                    let adjust = (op == ConvertOp::SIToFP && unsigned_narrow(st))
                        || (op == ConvertOp::UIToFP && signed_narrow(st));
                    src = crate::compat::cpp_try!(self.integer_conversion_source(src, st, adjust));
                    kind = if op == ConvertOp::UIToFP && bits_of(st) == 64 {
                        ConvKind::UIToFP
                    } else {
                        ConvKind::SIToFP
                    };
                    if dt == TypeKind::F80 {
                        let result = crate::compat::cpp_try!(self.memory_result(inst));
                        let mir =
                            crate::compat::cpp_try!(self.emit2(Op::Convert, st, result, src,));
                        mir.type2 = dt;
                        mir.sub = kind.0;
                        return Ok(());
                    }
                    let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                    let mir = crate::compat::cpp_try!(self.emit2(
                        Op::Convert,
                        st,
                        Operand::make_reg(d),
                        src,
                    ));
                    mir.type2 = dt;
                    mir.sub = kind.0;
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    Ok(())
                }
                ConvertOp::FPToSI | ConvertOp::FPToUI => {
                    let src = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        source,
                        self.state_.select_scratch_,
                    ));
                    if dt == TypeKind::I128 {
                        let result = crate::compat::cpp_try!(self.memory_result(inst));
                        let mir =
                            crate::compat::cpp_try!(self.emit2(Op::Convert, st, result, src,));
                        mir.type2 = dt;
                        mir.sub = if op == ConvertOp::FPToUI {
                            ConvKind::FPToUI
                        } else {
                            ConvKind::FPToSI
                        }
                        .0;
                        return Ok(());
                    }
                    kind = if op == ConvertOp::FPToUI && bits_of(dt) == 64 {
                        ConvKind::FPToUI
                    } else {
                        ConvKind::FPToSI
                    };
                    let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                    let mir = crate::compat::cpp_try!(self.emit2(
                        Op::Convert,
                        st,
                        Operand::make_reg(d),
                        src,
                    ));
                    mir.type2 = dt;
                    mir.sub = kind.0;
                    crate::compat::cpp_try!(self.normalize(d, dt));
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    Ok(())
                }
                ConvertOp::FPExt | ConvertOp::FPTrunc => {
                    let src = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        source,
                        self.state_.select_scratch_,
                    ));
                    kind = if op == ConvertOp::FPExt {
                        ConvKind::FPExt
                    } else {
                        ConvKind::FPTrunc
                    };
                    if dt == TypeKind::F80 {
                        let result = crate::compat::cpp_try!(self.memory_result(inst));
                        let mir =
                            crate::compat::cpp_try!(self.emit2(Op::Convert, st, result, src,));
                        mir.type2 = dt;
                        mir.sub = kind.0;
                        return Ok(());
                    }
                    let d = crate::compat::cpp_try!(self.result_reg(
                        inst,
                        if st == TypeKind::F80 {
                            kNoReg
                        } else {
                            self.dying_reg(inst.ops[0])
                        },
                        kNoReg,
                        0,
                    ));
                    let mir = crate::compat::cpp_try!(self.emit2(
                        Op::Convert,
                        st,
                        Operand::make_reg(d),
                        src,
                    ));
                    mir.type2 = dt;
                    mir.sub = kind.0;
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    Ok(())
                }
                _ => Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"unsupported conversion",
                    InternalError::kNoLocation,
                ))
                .into()),
            }
        }
    }

    fn integer_conversion_source(
        &mut self,
        mut src: Operand,
        st: TypeKind,
        adjust: bool,
    ) -> Result<Operand, Error> {
        if src.kind != OperandKind::Reg || adjust {
            if src.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    if st == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        st
                    },
                    Operand::make_reg(self.state_.emit_scratch_),
                    src,
                ));
            } else {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.emit_scratch_,
                    src,
                    TypeKind::I64,
                ));
            }
            if adjust {
                crate::compat::cpp_try!(self.normalize(self.state_.emit_scratch_, flip_sign(st)));
            }
            src = Operand::make_reg(self.state_.emit_scratch_);
        }

        Ok(src)
    }
}
