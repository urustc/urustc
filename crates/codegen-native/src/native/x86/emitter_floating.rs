use crate::assembler_h::{RM, fits_i32};
use crate::emitter_cpp::Error;
use crate::emitter_h::Emitting;
use crate::internal_error_h::InternalError;
use crate::lowir_model_h::ComparePredicate;
use crate::lowir_types_h::TypeKind;
use crate::mir_h::{ConvKind, Inst, Op, Operand, OperandKind};
use crate::registers_h::*;

pub(crate) fn sse_prefix(kind: TypeKind) -> u8 {
    if kind == TypeKind::F32 {
        0xf3
    } else if kind == TypeKind::I128 || kind == TypeKind::V128 {
        0
    } else {
        0xf2
    }
}
const kX14: Reg = XMM0 + 14;
const kX15: Reg = XMM0 + 15;
pub(crate) fn is_xmm_reg(op: &Operand) -> bool {
    op.kind == OperandKind::Reg && is_xmm(op.reg)
}

impl<'q> Emitting<'q> {
    pub(crate) fn x87_load(&mut self, op: &Operand, r#type: TypeKind) -> Result<(), Error> {
        let src = if op.kind == OperandKind::FImm {
            crate::compat::cpp_try!(self.constant_rm(op))
        } else {
            crate::compat::cpp_try!(self.rm(op))
        };
        if r#type == TypeKind::F80 {
            crate::compat::cpp_try!(self.asm_.x87(0xdb, 5, &src));
        } else if r#type == TypeKind::F64 {
            crate::compat::cpp_try!(self.asm_.x87(0xdd, 0, &src));
        } else {
            crate::compat::cpp_try!(self.asm_.x87(0xd9, 0, &src));
        }
        Ok(())
    }
    pub(crate) fn x87_result(&mut self, inst: &Inst) -> Result<(), Error> {
        if inst.nops != 0 {
            let dst = crate::compat::cpp_try!(self.rm(&inst.ops[0]));
            crate::compat::cpp_try!(self.asm_.x87(0xdb, 7, &dst));
            return Ok(());
        }
        crate::compat::cpp_try!(self.asm_.byte(0xdd));
        crate::compat::cpp_try!(self.asm_.byte(0xd8));
        Ok(())
    }
    pub(crate) fn float_move(&mut self, inst: &Inst) -> Result<(), Error> {
        let dst = &inst.ops[0];
        let src = &inst.ops[1];
        let kind = inst.r#type;
        if kind == TypeKind::F80 {
            let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
            let to = crate::compat::cpp_try!(self.rm(dst));
            if src.kind == OperandKind::FImm {
                crate::compat::cpp_try!(self.asm_.mov_ri(s, src.imm));
                crate::compat::cpp_try!(self.asm_.mov_store(&to, s, 8));
                crate::compat::cpp_try!(self.asm_.mov_store_imm(
                    &to.displaced(8),
                    src.imm_high & 0xffff,
                    2,
                ));
                return Ok(());
            }
            let from = crate::compat::cpp_try!(self.rm(src));
            crate::compat::cpp_try!(self.asm_.mov_load(s, &from, 8, false));
            crate::compat::cpp_try!(self.asm_.mov_store(&to, s, 8));
            crate::compat::cpp_try!(self.asm_.mov_load(s, &from.displaced(8), 2, false,));
            crate::compat::cpp_try!(self.asm_.mov_store(&to.displaced(8), s, 2));
            return Ok(());
        }
        let prefix = sse_prefix(kind);
        let int_v128 = kind == TypeKind::V128 && self.v128_int_domain_;
        if is_xmm_reg(dst) {
            if is_xmm_reg(src) {
                if src.reg != dst.reg {
                    let (p, op) = if int_v128 { (0x66, 0x6f) } else { (0, 0x28) };
                    crate::compat::cpp_try!(self.asm_.sse(p, op, dst.reg, &RM::r(src.reg), false));
                }
            } else if src.kind == OperandKind::FImm {
                if src.imm == 0 && (kind != TypeKind::I128 || src.imm_high == 0) {
                    crate::compat::cpp_try!(self.asm_.sse(
                        0,
                        0x57,
                        dst.reg,
                        &RM::r(dst.reg),
                        false,
                    ));
                } else if kind == TypeKind::I128 {
                    return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                        c"a 128-bit floating constant",
                        InternalError::kNoLocation,
                    ))
                    .into());
                } else {
                    let from = crate::compat::cpp_try!(self.constant_rm(src));
                    crate::compat::cpp_try!(self.asm_.sse(prefix, 0x10, dst.reg, &from, false));
                }
            } else if src.kind == OperandKind::Reg {
                crate::compat::cpp_try!(self.asm_.sse(
                    0x66,
                    0x6e,
                    dst.reg,
                    &RM::r(src.reg),
                    kind != TypeKind::F32,
                ));
            } else {
                let from = crate::compat::cpp_try!(self.rm(src));
                let (p, op) = if int_v128 {
                    (0xf3, 0x6f)
                } else {
                    (prefix, 0x10)
                };
                crate::compat::cpp_try!(self.asm_.sse(p, op, dst.reg, &from, false));
            }
            return Ok(());
        }
        if dst.kind == OperandKind::Reg && is_gpr(dst.reg) && is_xmm_reg(src) {
            crate::compat::cpp_try!(self.asm_.sse(
                0x66,
                0x7e,
                src.reg,
                &RM::r(dst.reg),
                kind != TypeKind::F32,
            ));
            return Ok(());
        }
        let to = crate::compat::cpp_try!(self.rm(dst));
        if is_xmm_reg(src) {
            let (p, op) = if int_v128 {
                (0xf3, 0x7f)
            } else {
                (prefix, 0x11)
            };
            crate::compat::cpp_try!(self.asm_.sse_store(p, op, &to, src.reg));
            return Ok(());
        }
        if kind == TypeKind::I128 {
            return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"a 128-bit floating move without an XMM register",
                InternalError::kNoLocation,
            ))
            .into());
        }
        let w = if kind == TypeKind::F32 { 4 } else { 8 };
        if src.kind == OperandKind::FImm {
            if w == 4 || fits_i32(src.imm) {
                crate::compat::cpp_try!(self.asm_.mov_store_imm(&to, src.imm, w));
            } else {
                let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
                crate::compat::cpp_try!(self.asm_.mov_ri(s, src.imm));
                crate::compat::cpp_try!(self.asm_.mov_store(&to, s, 8));
            }
            return Ok(());
        }
        let s = crate::compat::cpp_try!(self.scratch(inst, kNoReg));
        let from = crate::compat::cpp_try!(self.rm(src));
        crate::compat::cpp_try!(self.asm_.mov_load(s, &from, w, false));
        crate::compat::cpp_try!(self.asm_.mov_store(&to, s, w));
        Ok(())
    }
    pub(crate) fn float_arith(&mut self, inst: &Inst) -> Result<(), Error> {
        {
            let kind = inst.r#type;
            let d = &inst.ops[0];
            let a = &inst.ops[1];
            let b = &inst.ops[2];
            if kind == TypeKind::F80 {
                crate::compat::cpp_try!(self.x87_load(a, kind));
                if inst.opcode() == Op::FNeg {
                    crate::compat::cpp_try!(self.asm_.byte(0xd9));
                    crate::compat::cpp_try!(self.asm_.byte(0xe0));
                } else {
                    crate::compat::cpp_try!(self.x87_load(b, kind));
                    let second = if inst.opcode() == Op::FAdd {
                        0xc1
                    } else if inst.opcode() == Op::FSub {
                        0xe9
                    } else if inst.opcode() == Op::FMul {
                        0xc9
                    } else {
                        0xf9
                    };
                    crate::compat::cpp_try!(self.asm_.byte(0xde));
                    crate::compat::cpp_try!(self.asm_.byte(second));
                }
                let to = crate::compat::cpp_try!(self.rm(d));
                crate::compat::cpp_try!(self.asm_.x87(0xdb, 7, &to));
                return Ok(());
            }
            let prefix = sse_prefix(kind);
            let source = |this: &mut Self, op: &Operand| -> Result<RM, Error> {
                if op.kind == OperandKind::FImm {
                    this.constant_rm(op)
                } else {
                    this.rm(op)
                }
            };
            if inst.opcode() == Op::FNeg || inst.opcode() == Op::FAbs {
                let mut mask = [0u8; 16];
                let bytes = if kind == TypeKind::F32 { 4 } else { 8 };
                if inst.opcode() == Op::FAbs {
                    mask[..bytes].fill(0xff);
                }
                mask[bytes - 1] = if inst.opcode() == Op::FAbs {
                    0x7f
                } else {
                    0x80
                };
                if !(is_xmm_reg(a) && a.reg == d.reg) {
                    if is_xmm_reg(a) {
                        crate::compat::cpp_try!(self.asm_.sse(
                            0,
                            0x28,
                            d.reg,
                            &RM::r(a.reg),
                            false,
                        ));
                    } else {
                        let src = crate::compat::cpp_try!(source(self, a));
                        crate::compat::cpp_try!(self.asm_.sse(prefix, 0x10, d.reg, &src, false));
                    }
                }
                let symbol = crate::compat::cpp_try!(self.image().constant(&mask, 16, 16));
                crate::compat::cpp_try!(self.asm_.sse(
                    0,
                    if inst.opcode() == Op::FAbs {
                        0x54
                    } else {
                        0x57
                    },
                    d.reg,
                    &RM::rip(symbol, 0),
                    false,
                ));
                return Ok(());
            }
            let opcode = if inst.opcode() == Op::FAdd {
                0x58
            } else if inst.opcode() == Op::FSub {
                0x5c
            } else if inst.opcode() == Op::FMul {
                0x59
            } else {
                0x5e
            };
            let commutative = inst.opcode() == Op::FAdd || inst.opcode() == Op::FMul;
            if is_xmm_reg(a) && a.reg == d.reg {
                let src = crate::compat::cpp_try!(source(self, b));
                crate::compat::cpp_try!(self.asm_.sse(prefix, opcode, d.reg, &src, false));
                return Ok(());
            }
            if is_xmm_reg(b) && b.reg == d.reg {
                if commutative {
                    let src = crate::compat::cpp_try!(source(self, a));
                    crate::compat::cpp_try!(self.asm_.sse(prefix, opcode, d.reg, &src, false));
                    return Ok(());
                }
                if is_xmm_reg(a) {
                    crate::compat::cpp_try!(self.asm_.sse(0, 0x28, kX15, &RM::r(a.reg), false,));
                } else {
                    let src = crate::compat::cpp_try!(source(self, a));
                    crate::compat::cpp_try!(self.asm_.sse(prefix, 0x10, kX15, &src, false));
                }
                crate::compat::cpp_try!(self.asm_.sse(prefix, opcode, kX15, &RM::r(b.reg), false,));
                crate::compat::cpp_try!(self.asm_.sse(0, 0x28, d.reg, &RM::r(kX15), false,));
                return Ok(());
            }
            if is_xmm_reg(a) {
                crate::compat::cpp_try!(self.asm_.sse(0, 0x28, d.reg, &RM::r(a.reg), false,));
            } else {
                let src = crate::compat::cpp_try!(source(self, a));
                crate::compat::cpp_try!(self.asm_.sse(prefix, 0x10, d.reg, &src, false));
            }
            let src = crate::compat::cpp_try!(source(self, b));
            crate::compat::cpp_try!(self.asm_.sse(prefix, opcode, d.reg, &src, false));
            Ok(())
        }
    }
    pub(crate) fn float_compare(
        &mut self,
        a: &Operand,
        b: &Operand,
        kind: TypeKind,
        signaling: bool,
    ) -> Result<(), Error> {
        {
            if kind == TypeKind::F80 {
                crate::compat::cpp_try!(self.x87_load(b, kind));
                crate::compat::cpp_try!(self.x87_load(a, kind));
                crate::compat::cpp_try!(self.asm_.byte(0xdf));
                crate::compat::cpp_try!(self.asm_.byte(if signaling { 0xf1 } else { 0xe9 }));
                crate::compat::cpp_try!(self.asm_.byte(0xdd));
                crate::compat::cpp_try!(self.asm_.byte(0xd8));
                return Ok(());
            }
            let prefix = sse_prefix(kind);
            let mut left = kX15;
            if is_xmm_reg(a) {
                left = a.reg;
            } else if a.kind == OperandKind::FImm && a.imm == 0 {
                crate::compat::cpp_try!(self.asm_.sse(0, 0x57, kX15, &RM::r(kX15), false));
            } else {
                let src = if a.kind == OperandKind::FImm {
                    crate::compat::cpp_try!(self.constant_rm(a))
                } else {
                    crate::compat::cpp_try!(self.rm(a))
                };
                crate::compat::cpp_try!(self.asm_.sse(prefix, 0x10, kX15, &src, false));
            }
            let right = if b.kind == OperandKind::FImm {
                crate::compat::cpp_try!(self.constant_rm(b))
            } else {
                crate::compat::cpp_try!(self.rm(b))
            };
            crate::compat::cpp_try!(self.asm_.sse(
                if kind == TypeKind::F32 { 0 } else { 0x66 },
                if signaling { 0x2f } else { 0x2e },
                left,
                &right,
                false,
            ));
            Ok(())
        }
    }
    pub(crate) fn float_setcc(&mut self, inst: &Inst) -> Result<(), Error> {
        let pred = ComparePredicate(inst.sub);
        let d = inst.ops[0].reg;
        let swap = pred == ComparePredicate::Lt
            || pred == ComparePredicate::Le
            || pred == ComparePredicate::Ugt
            || pred == ComparePredicate::Uge;
        crate::compat::cpp_try!(self.float_compare(
            if swap { &inst.ops[2] } else { &inst.ops[1] },
            if swap { &inst.ops[1] } else { &inst.ops[2] },
            inst.r#type,
            inst.flags & crate::mir_h::MF_SIGNALING_COMPARE.0 != 0,
        ));
        let s = if d == R11 { R10 } else { R11 };
        match pred {
            ComparePredicate::Eq => {
                crate::compat::cpp_try!(self.asm_.setcc(CC_E, d));
                crate::compat::cpp_try!(self.asm_.setcc(CC_NP, s));
                crate::compat::cpp_try!(self.asm_.alu_rr(4, d, &RM::r(s), 1));
            }
            ComparePredicate::Ne => {
                crate::compat::cpp_try!(self.asm_.setcc(CC_NE, d));
                crate::compat::cpp_try!(self.asm_.setcc(CC_P, s));
                crate::compat::cpp_try!(self.asm_.alu_rr(1, d, &RM::r(s), 1));
            }
            ComparePredicate::Gt | ComparePredicate::Lt => {
                crate::compat::cpp_try!(self.asm_.setcc(CC_A, d))
            }
            ComparePredicate::Ge | ComparePredicate::Le => {
                crate::compat::cpp_try!(self.asm_.setcc(CC_AE, d))
            }
            ComparePredicate::Ult | ComparePredicate::Ugt => {
                crate::compat::cpp_try!(self.asm_.setcc(CC_B, d))
            }
            _ => crate::compat::cpp_try!(self.asm_.setcc(CC_BE, d)),
        }
        crate::compat::cpp_try!(self.asm_.movzx_rr8(d, d));
        Ok(())
    }
    pub(crate) fn wide_float_convert(&mut self, inst: &Inst) -> Result<(), Error> {
        {
            let kind = ConvKind(inst.sub);
            let from = inst.r#type;
            let to = inst.type2;
            let d = &inst.ops[0];
            let s = &inst.ops[1];
            let to_float = from == TypeKind::I128;
            let floating = if to_float { to } else { from };
            let routine = (if to_float { 0 } else { 6 })
                + (if kind == ConvKind::UIToFP || kind == ConvKind::FPToUI {
                    3
                } else {
                    0
                })
                + (if floating == TypeKind::F32 {
                    0
                } else if floating == TypeKind::F64 {
                    1
                } else {
                    2
                });
            if to_float {
                crate::compat::cpp_try!(self.wide_half(RDI, s, 0));
                crate::compat::cpp_try!(self.wide_half(RSI, s, 1));
                self.loop_barrier()?;
                let symbol = self.runtime().float_conversion[routine];
                crate::compat::cpp_try!(self.asm_.call_symbol(symbol));
                if to == TypeKind::F80 {
                    let dst = crate::compat::cpp_try!(self.rm(d));
                    crate::compat::cpp_try!(self.asm_.x87(0xdb, 7, &dst));
                } else if d.reg != XMM0 {
                    crate::compat::cpp_try!(self.asm_.sse(0, 0x28, d.reg, &RM::r(XMM0), false,));
                }
                return Ok(());
            }
            if from == TypeKind::F80 {
                crate::compat::cpp_try!(self.x87_load(s, from));
                crate::compat::cpp_try!(self.asm_.alu_ri(5, &RM::r(RSP), 16, 8));
                crate::compat::cpp_try!(self.asm_.x87(0xdb, 7, &RM::m(RSP, 0, kNoReg, 1)));
                self.loop_barrier()?;
                let symbol = self.runtime().float_conversion[routine];
                crate::compat::cpp_try!(self.asm_.call_symbol(symbol));
                crate::compat::cpp_try!(self.asm_.alu_ri(0, &RM::r(RSP), 16, 8));
            } else {
                if !is_xmm_reg(s) || s.reg != XMM0 {
                    let src = if s.kind == OperandKind::FImm {
                        crate::compat::cpp_try!(self.constant_rm(s))
                    } else {
                        crate::compat::cpp_try!(self.rm(s))
                    };
                    crate::compat::cpp_try!(self.asm_.sse(
                        sse_prefix(from),
                        0x10,
                        XMM0,
                        &src,
                        false,
                    ));
                }
                self.loop_barrier()?;
                let symbol = self.runtime().float_conversion[routine];
                crate::compat::cpp_try!(self.asm_.call_symbol(symbol));
            }
            let dst = crate::compat::cpp_try!(self.rm(d));
            crate::compat::cpp_try!(self.asm_.mov_store(&dst, RAX, 8));
            let dst = crate::compat::cpp_try!(self.rm(d)).displaced(8);
            crate::compat::cpp_try!(self.asm_.mov_store(&dst, RDX, 8));
            Ok(())
        }
    }
    pub(crate) fn convert(&mut self, inst: &Inst) -> Result<(), Error> {
        {
            let kind = ConvKind(inst.sub);
            let from = inst.r#type;
            let to = inst.type2;
            let d = &inst.ops[0];
            let s = &inst.ops[1];
            let source = |this: &mut Self, op: &Operand| -> Result<RM, Error> {
                if op.kind == OperandKind::FImm {
                    this.constant_rm(op)
                } else {
                    this.rm(op)
                }
            };
            if from == TypeKind::I128 || to == TypeKind::I128 {
                crate::compat::cpp_try!(self.wide_float_convert(inst));
                return Ok(());
            }
            match kind {
                ConvKind::SIToFP => {
                    if to == TypeKind::F80 {
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.mov_store(&home, s.reg, 8));
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.x87(0xdf, 5, &home));
                        let dst = crate::compat::cpp_try!(self.rm(d));
                        crate::compat::cpp_try!(self.asm_.x87(0xdb, 7, &dst));
                        return Ok(());
                    }
                    crate::compat::cpp_try!(self.asm_.sse(0, 0x57, d.reg, &RM::r(d.reg), false,));
                    crate::compat::cpp_try!(self.asm_.sse(
                        sse_prefix(to),
                        0x2a,
                        d.reg,
                        &RM::r(s.reg),
                        true,
                    ));
                    return Ok(());
                }
                ConvKind::UIToFP => {
                    return self.convert_unsigned_to_float(s, d, to);
                }
                ConvKind::FPToSI => {
                    if from == TypeKind::F80 {
                        crate::compat::cpp_try!(self.x87_load(s, from));
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.x87(0xdd, 1, &home));
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.mov_load(d.reg, &home, 8, false));
                        return Ok(());
                    }
                    let src = crate::compat::cpp_try!(source(self, s));
                    crate::compat::cpp_try!(self.asm_.sse(
                        sse_prefix(from),
                        0x2c,
                        d.reg,
                        &src,
                        to != TypeKind::I32,
                    ));
                    return Ok(());
                }
                ConvKind::FPToUI => {
                    let small = crate::compat::cpp_try!(self.asm_.new_label());
                    let done = crate::compat::cpp_try!(self.asm_.new_label());
                    if from == TypeKind::F80 {
                        let two63 = 9223372036854775808.0f32;
                        let limit = RM::rip(
                            crate::compat::cpp_try!(self.image().constant(
                                &two63.to_ne_bytes(),
                                4,
                                4,
                            )),
                            0,
                        );
                        crate::compat::cpp_try!(self.x87_load(s, from));
                        crate::compat::cpp_try!(self.asm_.x87(0xd9, 0, &limit));
                        crate::compat::cpp_try!(self.asm_.byte(0xdf));
                        crate::compat::cpp_try!(self.asm_.byte(0xe9));
                        crate::compat::cpp_try!(self.asm_.jcc_short(CC_A, small));
                        crate::compat::cpp_try!(self.asm_.x87(0xd8, 4, &limit));
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.x87(0xdd, 1, &home));
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.mov_load(d.reg, &home, 8, false));
                        crate::compat::cpp_try!(self.asm_.op(
                            0,
                            true,
                            (0x0fba, 2),
                            7,
                            &RM::r(d.reg),
                            (false, 1),
                        ));
                        crate::compat::cpp_try!(self.asm_.imm(63, 1));
                        crate::compat::cpp_try!(self.asm_.jmp_short(done));
                        self.asm_.bind(small);
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.x87(0xdd, 1, &home));
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.mov_load(d.reg, &home, 8, false));
                        self.asm_.bind(done);
                        return Ok(());
                    }
                    let prefix = sse_prefix(from);
                    let mut x = kX15;
                    if is_xmm_reg(s) {
                        x = s.reg;
                    } else {
                        let src = crate::compat::cpp_try!(source(self, s));
                        crate::compat::cpp_try!(self.asm_.sse(prefix, 0x10, kX15, &src, false));
                    }
                    let mut limit_bytes = [0u8; 8];
                    if from == TypeKind::F32 {
                        let two63 = 9223372036854775808.0f32;
                        limit_bytes[..4].copy_from_slice(&two63.to_ne_bytes());
                    } else {
                        let two63 = 9223372036854775808.0f64;
                        limit_bytes.copy_from_slice(&two63.to_ne_bytes());
                    }
                    let size = if from == TypeKind::F32 { 4 } else { 8 };
                    let symbol =
                        crate::compat::cpp_try!(self.image().constant(&limit_bytes, size, size,));
                    crate::compat::cpp_try!(self.asm_.sse(
                        prefix,
                        0x10,
                        kX14,
                        &RM::rip(symbol, 0),
                        false,
                    ));
                    crate::compat::cpp_try!(self.asm_.sse(
                        if from == TypeKind::F32 { 0 } else { 0x66 },
                        0x2e,
                        x,
                        &RM::r(kX14),
                        false,
                    ));
                    crate::compat::cpp_try!(self.asm_.jcc_short(CC_B, small));
                    if x != kX15 {
                        crate::compat::cpp_try!(self.asm_.sse(0, 0x28, kX15, &RM::r(x), false,));
                    }
                    crate::compat::cpp_try!(
                        self.asm_.sse(prefix, 0x5c, kX15, &RM::r(kX14), false,)
                    );
                    crate::compat::cpp_try!(
                        self.asm_.sse(prefix, 0x2c, d.reg, &RM::r(kX15), true,)
                    );
                    crate::compat::cpp_try!(self.asm_.op(
                        0,
                        true,
                        (0x0fba, 2),
                        7,
                        &RM::r(d.reg),
                        (false, 1),
                    ));
                    crate::compat::cpp_try!(self.asm_.imm(63, 1));
                    crate::compat::cpp_try!(self.asm_.jmp_short(done));
                    self.asm_.bind(small);
                    crate::compat::cpp_try!(self.asm_.sse(prefix, 0x2c, d.reg, &RM::r(x), true,));
                    self.asm_.bind(done);
                    return Ok(());
                }
                ConvKind::FPExt => {
                    if to == TypeKind::F80 {
                        if is_xmm_reg(s) {
                            let home = crate::compat::cpp_try!(self.scratch_rm());
                            crate::compat::cpp_try!(self.asm_.sse_store(
                                sse_prefix(from),
                                0x11,
                                &home,
                                s.reg,
                            ));
                            crate::compat::cpp_try!(self.x87_load(
                                &Operand::make_frame(self.function().scratch_offset),
                                from,
                            ));
                        } else {
                            crate::compat::cpp_try!(self.x87_load(s, from));
                        }
                        let dst = crate::compat::cpp_try!(self.rm(d));
                        crate::compat::cpp_try!(self.asm_.x87(0xdb, 7, &dst));
                        return Ok(());
                    }
                    if !(s.kind == OperandKind::Reg && s.reg == d.reg) {
                        crate::compat::cpp_try!(self.asm_.sse(
                            0,
                            0x57,
                            d.reg,
                            &RM::r(d.reg),
                            false,
                        ));
                    }
                    let src = crate::compat::cpp_try!(source(self, s));
                    crate::compat::cpp_try!(self.asm_.sse(0xf3, 0x5a, d.reg, &src, false));
                    return Ok(());
                }
                ConvKind::FPTrunc => {
                    if from == TypeKind::F80 {
                        crate::compat::cpp_try!(self.x87_load(s, from));
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.x87(
                            if to == TypeKind::F64 { 0xdd } else { 0xd9 },
                            3,
                            &home,
                        ));
                        let home = crate::compat::cpp_try!(self.scratch_rm());
                        crate::compat::cpp_try!(self.asm_.sse(
                            sse_prefix(to),
                            0x10,
                            d.reg,
                            &home,
                            false,
                        ));
                        return Ok(());
                    }
                    if !(s.kind == OperandKind::Reg && s.reg == d.reg) {
                        crate::compat::cpp_try!(self.asm_.sse(
                            0,
                            0x57,
                            d.reg,
                            &RM::r(d.reg),
                            false,
                        ));
                    }
                    let src = crate::compat::cpp_try!(source(self, s));
                    crate::compat::cpp_try!(self.asm_.sse(0xf2, 0x5a, d.reg, &src, false));
                    return Ok(());
                }
                _ => {}
            }
            Ok(())
        }
    }

    fn convert_unsigned_to_float(
        &mut self,
        s: &Operand,
        d: &Operand,
        to: TypeKind,
    ) -> Result<(), Error> {
        if to == TypeKind::F80 {
            let home = crate::compat::cpp_try!(self.scratch_rm());
            crate::compat::cpp_try!(self.asm_.mov_store(&home, s.reg, 8));
            let home = crate::compat::cpp_try!(self.scratch_rm());
            crate::compat::cpp_try!(self.asm_.x87(0xdf, 5, &home));
            crate::compat::cpp_try!(self.asm_.op(
                0,
                true,
                (0x85, 1),
                s.reg as u32,
                &RM::r(s.reg),
                (false, 0),
            ));
            let done = crate::compat::cpp_try!(self.asm_.new_label());
            crate::compat::cpp_try!(self.asm_.jcc_short(CC_NS, done));
            let two64 = 18446744073709551616.0f32;
            let symbol =
                crate::compat::cpp_try!(self.image().constant(&two64.to_ne_bytes(), 4, 4,));
            crate::compat::cpp_try!(self.asm_.x87(0xd8, 0, &RM::rip(symbol, 0),));
            self.asm_.bind(done);
            let dst = crate::compat::cpp_try!(self.rm(d));
            crate::compat::cpp_try!(self.asm_.x87(0xdb, 7, &dst));
            return Ok(());
        }
        let prefix = sse_prefix(to);
        let direct = crate::compat::cpp_try!(self.asm_.new_label());
        let done = crate::compat::cpp_try!(self.asm_.new_label());
        crate::compat::cpp_try!(self.asm_.op(
            0,
            true,
            (0x85, 1),
            s.reg as u32,
            &RM::r(s.reg),
            (false, 0),
        ));
        crate::compat::cpp_try!(self.asm_.jcc_short(CC_NS, direct));
        let mut t1 = R11;
        let mut t2 = R10;
        if s.reg == R11 {
            t1 = R10;
            t2 = R11;
        } else if s.reg == R10 {
            t1 = R11;
            t2 = R10;
        }
        crate::compat::cpp_try!(self.asm_.mov_rr(t1, s.reg));
        crate::compat::cpp_try!(self.asm_.shift_ri(5, &RM::r(t1), 1, 8));
        if t2 != s.reg {
            crate::compat::cpp_try!(self.asm_.mov_rr(t2, s.reg));
        }
        crate::compat::cpp_try!(self.asm_.alu_ri(4, &RM::r(t2), 1, 4));
        crate::compat::cpp_try!(self.asm_.alu_rr(1, t1, &RM::r(t2), 8));
        crate::compat::cpp_try!(self.asm_.sse(0, 0x57, d.reg, &RM::r(d.reg), false,));
        crate::compat::cpp_try!(self.asm_.sse(prefix, 0x2a, d.reg, &RM::r(t1), true,));
        crate::compat::cpp_try!(self.asm_.sse(prefix, 0x58, d.reg, &RM::r(d.reg), false,));
        crate::compat::cpp_try!(self.asm_.jmp_short(done));
        self.asm_.bind(direct);
        crate::compat::cpp_try!(self.asm_.sse(0, 0x57, d.reg, &RM::r(d.reg), false,));
        crate::compat::cpp_try!(self.asm_.sse(prefix, 0x2a, d.reg, &RM::r(s.reg), true,));
        self.asm_.bind(done);
        Ok(())
    }
}
