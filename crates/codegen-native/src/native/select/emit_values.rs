//! MIR emission and instruction dispatch.
use super::allocation_cpp::Error;
use super::backend_error_h::BackendError;
use super::call_abi_h::{value_align, value_bytes};
use super::function_selector_h::Selecting;
use super::internal_error_h::InternalError;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_model_h::swapped;
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, Opcode, Type, TypeKind, UnaryOp, ValueKind, VectorOp, float_rank,
};
use super::lowir_types_h::{IF_NO_WRAP, IF_VOLATILE};
use super::mir_h::*;
use super::selector_facts_h::*;
use super::type_kinds_h::{
    canonical_bits, log2_of, narrow_integer, register_bytes, signed_integer, signed_of,
    unsigned_narrow, unsigned_of,
};
use crate::compat::byte_string::ByteString;
use crate::compat::host_metrics::decimal_long;
use crate::compat::node::Must as _;

const kMaskLanes: Reg = XMM0 + 15;
const kOtherLanes: Reg = XMM0 + 14;

fn constant_v128_splat(program: &super::lowir_program_h::Program, symbol: u32) -> Option<u8> {
    use super::ir_symbol_model_h::{GSM_READONLY, SBM_INTERNAL};
    use super::lowir_program_h::SymbolKind;
    use super::lowir_types_h::{DataItemKind, GlobalInit, SF_REPLACEABLE};
    let s = program.symbols.get(symbol as usize)?;
    if s.kind != SymbolKind::GlobalDefinition
        || s.metadata.facts.storage != GSM_READONLY
        || s.metadata.facts.binding != SBM_INTERNAL
        || s.metadata.facts.flags & SF_REPLACEABLE.0 != 0
        || s.detail == kNoId
    {
        return None;
    }
    let g = program.globals.get(s.detail as usize)?;
    match g.init {
        GlobalInit::Zero if !g.typed || g.r#type.bytes() >= 16 => Some(0x00),
        GlobalInit::Data if g.item_count == 2 => {
            let i0 = program.data_items.get(g.first_item as usize)?;
            let i1 = program
                .data_items
                .get(g.first_item.wrapping_add(1) as usize)?;
            if i0.kind == DataItemKind::Scalar
                && i1.kind == DataItemKind::Scalar
                && i0.r#type.kind() == TypeKind::I64
                && i1.r#type.kind() == TypeKind::I64
                && i0.constant.kind == ValueKind::Integer
                && i1.constant.kind == ValueKind::Integer
            {
                if i0.constant.bits.low == u64::MAX && i1.constant.bits.low == u64::MAX {
                    return Some(0xff);
                }
                if i0.constant.bits.low == 0 && i1.constant.bits.low == 0 {
                    return Some(0x00);
                }
            }
            None
        }
        _ => None,
    }
}

impl<'q> Selecting<'q> {
    pub fn emit_compare(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let r#type = inst.r#type;
            let kind = r#type.kind();
            let mut pred = ComparePredicate(inst.sub);
            let conj = self.resolve(inst.ops[0]);
            let tested = conj.kind == ValueKind::Temp
                && self.state_.temps_[conj.index as usize].flags & TF_TESTED != 0;
            let mut a = if tested {
                Operand::make_reg(self.state_.select_scratch_)
            } else {
                crate::compat::cpp_try!(self.rm_operand(
                    inst.ops[0],
                    r#type,
                    self.state_.select_scratch_
                ))
            };
            let least = self.least_value_test(inst);
            let mut b = if tested {
                Operand::make_imm(0, 0)
            } else if least.is_some() {
                Operand::make_imm(1, 0)
            } else {
                crate::compat::cpp_try!(self.rm_operand(
                    inst.ops[1],
                    r#type,
                    self.state_.emit_scratch_
                ))
            };
            if kind == TypeKind::I128 {
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                crate::compat::cpp_try!(self.emit3(
                    Op::WideSetcc,
                    kind,
                    Operand::make_reg(d),
                    a,
                    b,
                ))
                .sub = pred.0;
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            if r#type.is_float() {
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                let mir = crate::compat::cpp_try!(self.emit3(
                    Op::FSetcc,
                    kind,
                    Operand::make_reg(d),
                    a,
                    b,
                ));
                mir.sub = pred.0;
                if inst.op == Opcode::FenvCompareSignal {
                    mir.flags |= MF_SIGNALING_COMPARE.0;
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            if b.kind == OperandKind::Symbol {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.emit_scratch_,
                    b,
                    TypeKind::Ptr
                ));
                b = Operand::make_reg(self.state_.emit_scratch_);
            }
            if a.kind == OperandKind::Symbol {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.select_scratch_,
                    a,
                    TypeKind::Ptr
                ));
                a = Operand::make_reg(self.state_.select_scratch_);
            }
            if a.kind == OperandKind::Imm && b.kind != OperandKind::Imm {
                std::mem::swap(&mut a, &mut b);
                pred = swapped(pred);
            }
            if a.kind == OperandKind::Imm
                || (a.kind == OperandKind::Mem && b.kind == OperandKind::Mem)
            {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.select_scratch_,
                    a,
                    if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                ));
                a = Operand::make_reg(self.state_.select_scratch_);
            }
            let t = self.state_.temps_[inst.result as usize];
            let body = self.body();
            let user = if t.uses == 1 && t.user != kNoId {
                Some(&body.instructions[t.user as usize])
            } else {
                None
            };
            let byte_return = self.state_.level_ == 0
                && user.is_some_and(|user| {
                    user.op == Opcode::Return
                        && register_bytes(user.r#type.kind()) == 1
                        && self.resolve(user.ops[0]) == Value::temp(inst.result)
                        && self.state_.inst_block_[t.user as usize] == self.state_.block_
                        && self.state_.pos_[t.user as usize] == self.state_.position_ + 1
                });
            let d = if tested {
                crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0))
            } else {
                crate::compat::cpp_try!(self.result_reg(
                    inst,
                    if byte_return {
                        RAX
                    } else {
                        self.dying_reg(inst.ops[0])
                    },
                    if byte_return {
                        self.dying_reg(inst.ops[0])
                    } else {
                        self.dying_reg(inst.ops[1])
                    },
                    0
                ))
            };
            let t = self.state_.temps_[inst.result as usize];
            let byte_stored = self.state_.level_ >= 1
                && user.is_some_and(|user| {
                    user.op == Opcode::Store
                        && register_bytes(user.r#type.kind()) == 1
                        && self.resolve(user.ops[0]) == Value::temp(inst.result)
                        && self.resolve(user.ops[1]) != Value::temp(inst.result)
                        && t.flags & (TF_GLOBAL | TF_HOMED) == 0
                        && d != self.state_.select_scratch_
                        && d != self.state_.emit_scratch_
                });
            let returned = byte_return
                && t.flags & (TF_GLOBAL | TF_HOMED) == 0
                && d != self.state_.select_scratch_
                && d != self.state_.emit_scratch_;
            let wide = !returned
                && !byte_stored
                && !(self.state_.level_ >= 1 && self.state_.byte_only_[inst.result as usize] != 0);
            // SETcc writes only a byte. Clear the result before the compare
            // when it cannot overwrite an operand or its address.
            let clear = wide
                && !tested
                && self.state_.level_ >= 2
                && !self.state_.i386_
                && kAllocatableGprs & (1 << d) != 0
                && !a.uses_reg(d)
                && !b.uses_reg(d);
            if clear {
                self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    Operand::make_imm(0, 0),
                )?;
            }
            let mut cond = least.unwrap_or(int_cond(pred));
            if tested {
                cond = crate::compat::cpp_try!(self.emit_and_test(
                    &body.instructions[body.temps[conj.index as usize].def as usize],
                    pred == ComparePredicate::Ne
                ));
            } else {
                crate::compat::cpp_try!(self.emit2(Op::Cmp, self.compare_width(inst, &a), a, b));
            }
            crate::compat::cpp_try!(self.emit1(Op::Setcc, TypeKind::Void, Operand::make_reg(d)))
                .sub = cond.0;
            if wide && !clear {
                crate::compat::cpp_try!(self.emit2(
                    Op::Movzx,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    Operand::make_reg(d)
                ));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
            Ok(())
        }
    }
    pub fn emit_count(&mut self, inst: &Instruction, cc: Cond) -> Result<(), Error> {
        {
            let at = if self.state_.temps_[self.resolve(inst.ops[1]).index as usize].flags
                & TF_FUSED
                != 0
            {
                1
            } else {
                2
            };
            let base = self.resolve(inst.ops[3 - at]);
            let body = self.body();
            let step = self.count_step(
                &body.instructions
                    [body.temps[self.resolve(inst.ops[at]).index as usize].def as usize],
                base,
            );
            let when = if at == 1 { cc } else { invert(cc) };
            let kind = inst.r#type.kind();
            let d =
                crate::compat::cpp_try!(self.result_reg(inst, self.dying_reg(base), kNoReg, 0,));
            let from = crate::compat::cpp_try!(self.rm_operand(base, inst.r#type, d));
            if from.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(Op::Load, kind, Operand::make_reg(d), from,));
            } else {
                crate::compat::cpp_try!(self.load_into(d, from, TypeKind::I64));
            }
            if when == CC_B {
                crate::compat::cpp_try!(self.emit2(
                    if step > 0 { Op::Adc } else { Op::Sbb },
                    kind,
                    Operand::make_reg(d),
                    Operand::make_imm(0, 0),
                ));
            } else if when == CC_AE {
                crate::compat::cpp_try!(self.emit2(
                    if step > 0 { Op::Sbb } else { Op::Adc },
                    kind,
                    Operand::make_reg(d),
                    Operand::make_imm(-1, -1),
                ));
            } else {
                crate::compat::cpp_try!(self.emit2(
                    Op::Lea,
                    kind,
                    Operand::make_reg(self.state_.emit_scratch_),
                    Operand::make_mem(d, step, kNoReg, 1),
                ));
                crate::compat::cpp_try!(self.emit2(
                    Op::Cmov,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    Operand::make_reg(self.state_.emit_scratch_),
                ))
                .sub = when.0;
            }
            crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            crate::compat::cpp_try!(self.finish_result(inst, d));
            Ok(())
        }
    }
    pub fn select_condition(&mut self, cond: Value) -> Result<(Cond, bool, bool), Error> {
        {
            let mut cc = CC_NE;
            let mut known = cond.kind == ValueKind::Integer;
            let mut taken = known && (self.literal(cond).low | self.literal(cond).high) != 0;
            if cond.kind == ValueKind::Temp
                && self.state_.temps_[cond.index as usize].flags & TF_FUSED != 0
            {
                let body = self.body();
                let cmp = &body.instructions[body.temps[cond.index as usize].def as usize];
                cc = if self.state_.temps_[cond.index as usize].flags & TF_TESTED != 0 {
                    let x = self.resolve(cmp.ops[0]);
                    self.emit_and_test(
                        &body.instructions[body.temps[x.index as usize].def as usize],
                        cmp.sub == ComparePredicate::Ne.0,
                    )?
                } else {
                    self.compare_flags(cmp)?
                };
            } else if cond.kind == ValueKind::Temp
                && self.state_.temps_[cond.index as usize].flags & TF_TESTED != 0
            {
                let body = self.body();
                cc = crate::compat::cpp_try!(self.emit_and_test(
                    &body.instructions[body.temps[cond.index as usize].def as usize],
                    true,
                ));
            } else if !known {
                let r#type = self.type_of(cond);
                if !(r#type.is_integer() || r#type.is_pointer()) || r#type.kind() == TypeKind::I128
                {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"unsupported select condition",
                    ))
                    .into());
                }
                let c = crate::compat::cpp_try!(self.rm_operand(
                    cond,
                    r#type,
                    self.state_.select_scratch_
                ));
                known = c.kind != OperandKind::Reg && c.kind != OperandKind::Mem;
                taken = c.kind == OperandKind::Symbol
                    || (c.kind == OperandKind::Imm && (c.imm | c.imm_high) != 0);
                let width = if cond.kind == ValueKind::Temp && self.known_boolean(cond.index, 0) {
                    TypeKind::U8
                } else if r#type.is_pointer() {
                    TypeKind::Ptr
                } else {
                    r#type.kind()
                };
                if c.kind == OperandKind::Reg {
                    crate::compat::cpp_try!(self.emit2(Op::Test, width, c, c));
                } else if c.kind == OperandKind::Mem {
                    crate::compat::cpp_try!(
                        self.emit2(Op::Cmp, width, c, Operand::make_imm(0, 0),)
                    );
                }
            }
            Ok((cc, known, taken))
        }
    }

    pub fn emit_float_select(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let cond = self.resolve(inst.ops[0]);
            let mut t = self.resolve(inst.ops[1]);
            let mut f = self.resolve(inst.ops[2]);
            let kind = inst.r#type.kind();
            let wide = kind == TypeKind::F64;
            let select_scratch = self.state_.select_scratch_;
            let emit_scratch = self.state_.emit_scratch_;
            let word = if wide { TypeKind::I64 } else { TypeKind::U32 };
            let bits =
                |this: &mut Self, mut from: Operand, into: Reg, lanes: Reg| -> Result<(), Error> {
                    if from.kind == OperandKind::Mem {
                        crate::compat::cpp_try!(this.emit2(
                            Op::Load,
                            word,
                            Operand::make_reg(into),
                            from
                        ));
                        return Ok(());
                    }
                    if from.kind != OperandKind::Reg {
                        crate::compat::cpp_try!(this.load_into(lanes, from, kind));
                        from = Operand::make_reg(lanes);
                    }
                    crate::compat::cpp_try!(this.emit2(
                        Op::Vector,
                        TypeKind::V128,
                        Operand::make_reg(into),
                        from,
                    ))
                    .sub = if wide {
                        VectorOp::Toi64
                    } else {
                        VectorOp::Toi32
                    }
                    .0;
                    Ok(())
                };
            let choose = |this: &mut Self, cc: Cond| -> Result<(), Error> {
                crate::compat::cpp_try!(this.emit2(
                    Op::Cmov,
                    TypeKind::Void,
                    Operand::make_reg(emit_scratch),
                    Operand::make_reg(select_scratch),
                ))
                .sub = cc.0;
                Ok(())
            };
            let finish_bits = |this: &mut Self, d: Reg| -> Result<(), Error> {
                crate::compat::cpp_try!(this.emit2(
                    Op::Vector,
                    TypeKind::V128,
                    Operand::make_reg(d),
                    Operand::make_reg(emit_scratch),
                ))
                .sub = if wide {
                    VectorOp::Fromi64
                } else {
                    VectorOp::Fromi32
                }
                .0;
                this.finish_result(inst, d)
            };
            let test = if cond.kind == ValueKind::Temp
                && self.state_.temps_[cond.index as usize].flags & TF_FUSED != 0
            {
                let body = self.body();
                Some(&body.instructions[body.temps[cond.index as usize].def as usize])
            } else {
                None
            };
            if let Some(test) = test
                && test.op == Opcode::Compare
                && test.r#type == inst.r#type
                && t != f
            {
                let (code, swap) = match ComparePredicate(test.sub) {
                    ComparePredicate::Lt => (1, false),
                    ComparePredicate::Gt => (1, true),
                    ComparePredicate::Le => (2, false),
                    ComparePredicate::Ge => (2, true),
                    ComparePredicate::Uge => (5, false),
                    ComparePredicate::Ule => (5, true),
                    ComparePredicate::Ugt => (6, false),
                    ComparePredicate::Ult => (6, true),
                    _ => (0, false),
                };
                if code != 0 {
                    let x = crate::compat::cpp_try!(self.rm_operand(
                        test.ops[usize::from(swap)],
                        inst.r#type,
                        self.state_.select_scratch_,
                    ));
                    crate::compat::cpp_try!(self.load_into(kMaskLanes, x, kind));
                    let mut y = crate::compat::cpp_try!(self.rm_operand(
                        test.ops[usize::from(!swap)],
                        inst.r#type,
                        self.state_.select_scratch_,
                    ));
                    if y.kind != OperandKind::Reg {
                        crate::compat::cpp_try!(self.load_into(kOtherLanes, y, kind));
                        y = Operand::make_reg(kOtherLanes);
                    }
                    let mask = crate::compat::cpp_try!(self.emit3(
                        Op::Vector,
                        TypeKind::V128,
                        Operand::make_reg(kMaskLanes),
                        Operand::make_reg(kMaskLanes),
                        y,
                    ));
                    mask.sub = if wide {
                        VectorOp::Cmppd
                    } else {
                        VectorOp::Cmpps
                    }
                    .0;
                    mask.aux = code;
                    let mut other = crate::compat::cpp_try!(self.rm_operand(
                        f,
                        inst.r#type,
                        self.state_.select_scratch_
                    ));
                    if other.kind != OperandKind::Reg {
                        crate::compat::cpp_try!(self.load_into(kOtherLanes, other, kind));
                        other = Operand::make_reg(kOtherLanes);
                    }
                    let d = crate::compat::cpp_try!(self.result_reg(
                        inst,
                        self.dying_reg(t),
                        kNoReg,
                        1u32 << other.reg,
                    ));
                    if d == other.reg {
                        let scratch = Operand::make_reg(select_scratch);
                        crate::compat::cpp_try!(self.emit2(
                            Op::Vector,
                            TypeKind::V128,
                            scratch,
                            Operand::make_reg(kMaskLanes),
                        ))
                        .sub = VectorOp::Toi32.0;
                        crate::compat::cpp_try!(self.emit2(
                            Op::Test,
                            TypeKind::U32,
                            scratch,
                            scratch
                        ));
                        crate::compat::cpp_try!(bits(self, other, emit_scratch, kMaskLanes));
                        let from = crate::compat::cpp_try!(self.rm_operand(
                            t,
                            inst.r#type,
                            select_scratch
                        ));
                        crate::compat::cpp_try!(bits(self, from, select_scratch, kOtherLanes));
                        crate::compat::cpp_try!(choose(self, CC_NE));
                        return finish_bits(self, d);
                    }
                    let first = crate::compat::cpp_try!(self.rm_operand(
                        t,
                        inst.r#type,
                        self.state_.select_scratch_
                    ));
                    crate::compat::cpp_try!(self.load_into(d, first, kind));
                    let lanes =
                        |this: &mut Self, op: VectorOp, with: Operand| -> Result<(), Error> {
                            crate::compat::cpp_try!(this.emit3(
                                Op::Vector,
                                TypeKind::V128,
                                Operand::make_reg(d),
                                Operand::make_reg(d),
                                with,
                            ))
                            .sub = op.0;
                            Ok(())
                        };
                    crate::compat::cpp_try!(lanes(self, VectorOp::Pxor, other));
                    crate::compat::cpp_try!(lanes(
                        self,
                        VectorOp::Pand,
                        Operand::make_reg(kMaskLanes)
                    ));
                    crate::compat::cpp_try!(lanes(self, VectorOp::Pxor, other));
                    return self.finish_result(inst, d);
                }
            }
            let (cc, known, taken) = crate::compat::cpp_try!(self.select_condition(cond));
            if known {
                f = if taken { t } else { f };
                t = f;
            }
            if t == f {
                let d =
                    crate::compat::cpp_try!(self.result_reg(inst, self.dying_reg(t), kNoReg, 0));
                let from = crate::compat::cpp_try!(self.rm_operand(
                    t,
                    inst.r#type,
                    self.state_.select_scratch_
                ));
                crate::compat::cpp_try!(self.load_into(d, from, kind));
                return self.finish_result(inst, d);
            }
            let from = crate::compat::cpp_try!(self.rm_operand(f, inst.r#type, emit_scratch));
            crate::compat::cpp_try!(bits(self, from, emit_scratch, kMaskLanes));
            let from = crate::compat::cpp_try!(self.rm_operand(t, inst.r#type, select_scratch));
            crate::compat::cpp_try!(bits(self, from, select_scratch, kOtherLanes));
            crate::compat::cpp_try!(choose(self, cc));
            let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
            finish_bits(self, d)
        }
    }

    // A live comparison has already produced a byte. Scale that byte
    // directly when the two constants fit one x86 address expression.
    fn scaled_boolean(
        &mut self,
        inst: &Instruction,
        cond: Value,
        yes: Value,
        no: Value,
    ) -> Result<bool, Error> {
        if cond.kind != ValueKind::Temp
            || self.state_.level_ < 2
            || self.state_.i386_
            || !matches!(
                inst.r#type.kind(),
                TypeKind::I32 | TypeKind::U32 | TypeKind::I64
            )
            || self.state_.temps_[cond.index as usize].flags & (TF_FUSED | TF_TESTED) != 0
        {
            return Ok(false);
        }
        let src = self.state_.temps_[cond.index as usize].reg;
        if src == kNoReg
            || self.materialized_condition(src).is_none()
            || !self.known_boolean(cond.index, 0)
        {
            return Ok(false);
        }
        let base = self.imm_for(no, inst.r#type)?.imm;
        let value = self.imm_for(yes, inst.r#type)?.imm;
        if base < 0 || value <= base || value > i32::MAX as i64 {
            return Ok(false);
        }
        let step = value - base;
        if !matches!(step, 1 | 2 | 3 | 5 | 9) {
            return Ok(false);
        }
        let extended = self
            .output()
            .insts
            .last()
            .is_some_and(|i| i.opcode() == Op::Movzx);
        let d = self.result_reg(inst, self.dying_reg(cond), kNoReg, 0)?;
        let input = if extended && (step != 1 || base != 0) {
            src
        } else {
            self.emit2(
                Op::Movzx,
                TypeKind::Void,
                Operand::make_reg(d),
                Operand::make_reg(src),
            )?;
            d
        };
        if step != 1 || base != 0 {
            let address = if step == 1 {
                Operand::make_mem(input, base as i32, kNoReg, 1)
            } else {
                Operand::make_mem(input, base as i32, input, (step - 1) as u8)
            };
            self.emit2(Op::Lea, TypeKind::U32, Operand::make_reg(d), address)?;
        }
        self.finish_result(inst, d)?;
        Ok(true)
    }
    pub fn emit_select(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            if inst.r#type.is_float() {
                return self.emit_float_select(inst);
            }
            let cond = self.resolve(inst.ops[0]);
            let mut t = self.resolve(inst.ops[1]);
            let mut f = self.resolve(inst.ops[2]);
            let kind = if inst.r#type.is_pointer() {
                TypeKind::Ptr
            } else {
                inst.r#type.kind()
            };
            if t.kind == ValueKind::Integer
                && f.kind == ValueKind::Integer
                && self.scaled_boolean(inst, cond, t, f)?
            {
                return Ok(());
            }
            let (cc, known, taken) = crate::compat::cpp_try!(self.select_condition(cond));
            if cond.kind == ValueKind::Temp
                && self.state_.temps_[cond.index as usize].flags & TF_FUSED != 0
                && ((t.kind == ValueKind::Temp
                    && self.state_.temps_[t.index as usize].flags & TF_FUSED != 0)
                    || (f.kind == ValueKind::Temp
                        && self.state_.temps_[f.index as usize].flags & TF_FUSED != 0))
            {
                return self.emit_count(inst, cc);
            }
            if known {
                f = if taken { t } else { f };
                t = f;
            }
            if !known
                && inst.r#type.is_integer()
                && kind != TypeKind::I128
                && t.kind == ValueKind::Integer
                && f.kind == ValueKind::Integer
                && (self.literal(t).high | self.literal(f).high) == 0
                && (self.literal(t).low | self.literal(f).low) == 1
                && self.literal(t).low != self.literal(f).low
            {
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                let sub = if self.literal(t).low == 1 {
                    cc
                } else {
                    invert(cc)
                };
                crate::compat::cpp_try!(self.emit1(
                    Op::Setcc,
                    TypeKind::Void,
                    Operand::make_reg(d)
                ))
                .sub = sub.0;
                crate::compat::cpp_try!(self.emit2(
                    Op::Movzx,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    Operand::make_reg(d),
                ));
                return self.finish_result(inst, d);
            }
            let source = |this: &mut Self, v: Value| -> Result<Operand, Error> {
                let from = crate::compat::cpp_try!(this.rm_operand(
                    v,
                    inst.r#type,
                    this.state_.emit_scratch_
                ));
                if from.kind == OperandKind::Reg {
                    return Ok(from);
                }
                if from.kind == OperandKind::Mem {
                    crate::compat::cpp_try!(this.emit2(
                        Op::Load,
                        kind,
                        Operand::make_reg(this.state_.emit_scratch_),
                        from,
                    ));
                } else {
                    crate::compat::cpp_try!(this.load_into(
                        this.state_.emit_scratch_,
                        from,
                        TypeKind::I64,
                    ));
                }
                Ok(Operand::make_reg(this.state_.emit_scratch_))
            };
            let ts = if t == f {
                Operand::make_imm(0, 0)
            } else {
                crate::compat::cpp_try!(source(self, t))
            };
            let own_t = if ts.kind == OperandKind::Reg && ts.reg != self.state_.emit_scratch_ {
                ts.reg
            } else {
                kNoReg
            };
            let exclude = if ts.kind == OperandKind::Reg && ts.reg == self.state_.emit_scratch_ {
                1u32 << self.state_.emit_scratch_
            } else {
                0
            };

            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(f),
                self.dying_reg(t),
                exclude,
            ));
            if t != f && d == own_t {
                let src = crate::compat::cpp_try!(source(self, f));
                crate::compat::cpp_try!(self.emit2(
                    Op::Cmov,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    src,
                ))
                .sub = invert(cc).0;
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            let from = crate::compat::cpp_try!(self.rm_operand(f, inst.r#type, d));
            if from.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(Op::Load, kind, Operand::make_reg(d), from,));
            } else {
                crate::compat::cpp_try!(self.load_into(d, from, TypeKind::I64));
            }
            if t != f {
                crate::compat::cpp_try!(self.emit2(
                    Op::Cmov,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    ts,
                ))
                .sub = cc.0;
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
            Ok(())
        }
    }
    pub fn dying_reg(&self, value: Value) -> Reg {
        let value = self.resolve(value);
        if value.kind != ValueKind::Temp {
            return kNoReg;
        }
        let t = &self.state_.temps_[value.index as usize];
        if t.reg == kNoReg || !self.dies_here(value.index) {
            return kNoReg;
        }
        t.reg
    }
    pub fn read_registers(&self, inst: &Instruction, depth: u32) -> u32 {
        let mut regs = 0;
        let body = self.body();
        let Ok(()) = self.read_operands(inst, |operand, _| {
            let v = self.resolve(operand);
            if v.kind != ValueKind::Temp {
                return Ok::<_, std::convert::Infallible>(());
            }
            let t = &self.state_.temps_[v.index as usize];
            if t.reg != kNoReg {
                regs |= 1u32 << t.reg;
            } else if depth != 0 && v.index >= body.parameter_count && t.flags & TF_HOMED == 0 {
                let def = body.temps[v.index as usize].def;
                if def != kNoId {
                    regs |= self.read_registers(&body.instructions[def as usize], depth - 1);
                }
            }
            Ok(())
        });
        regs
    }
    pub fn evict_for(&mut self, inst: &Instruction, exclude: u32) -> Result<Reg, Error> {
        let t = self.state_.temps_[inst.result as usize];
        if self.state_.level_ < 1
            || t.flags & TF_GLOBAL != 0
            || t.block != self.state_.block_
            || t.last <= t.def
        {
            return Ok(kNoReg);
        }
        let pool = if t.cls == VClass::Xmm {
            kAllocatableXmms
        } else if t.cls == VClass::Gpr {
            self.state_.allocatable_gprs_
                | if self.state_.rbp_free_ {
                    1u32 << RBP
                } else {
                    0
                }
        } else {
            0
        };
        {
            let mut open = pool
                & self.state_.occupied_
                & !t.forbid
                & !self.state_.pinned_
                & !exclude
                & !self.state_.excluded_
                & !self.read_registers(inst, 3);
            let mut victim = kNoReg;
            let mut latest = t.last;
            while open != 0 {
                let r = open.trailing_zeros() as Reg;
                let held = self.state_.owner_[r as usize];
                if held != kNoId && held >= self.body().parameter_count {
                    let h = &self.state_.temps_[held as usize];
                    if h.reg == r
                        && h.greg == kNoReg
                        && h.flags & TF_GLOBAL == 0
                        && h.block == self.state_.block_
                        && h.last > latest
                    {
                        victim = r;
                        latest = h.last;
                    }
                }
                open &= open - 1;
            }
            if victim == kNoReg {
                return Ok(kNoReg);
            }
            let held = self.state_.owner_[victim as usize];
            let offset = crate::compat::cpp_try!(self.home_of(held));
            let home = self.frame_home_operand(offset, 0);
            let kind = (&self.body().temps)[held as usize].r#type.kind();
            if is_xmm(victim) {
                crate::compat::cpp_try!(self.emit2(
                    Op::FMov,
                    kind,
                    home,
                    Operand::make_reg(victim),
                ));
            } else {
                crate::compat::cpp_try!(self.emit2(
                    Op::Store,
                    kind,
                    home,
                    Operand::make_reg(victim),
                ));
            }
            self.state_.temps_[held as usize].flags |= TF_HOMED;
            self.release(victim);
            Ok(victim)
        }
    }
    pub fn result_reg(
        &mut self,
        inst: &Instruction,
        prefer0: Reg,
        prefer1: Reg,
        exclude: u32,
    ) -> Result<Reg, Error> {
        let temp = inst.result;
        crate::compat::cpp_try!(self.release_dying(self.state_.position_));
        let greg = self.state_.temps_[temp as usize].greg;
        if greg != kNoReg {
            if self.state_.precise_globals_ {
                let held = self.state_.owner_[greg as usize];
                if held != kNoId && held != temp {
                    let mut digits = [0; 20];
                    let mut message = crate::compat::cpp_try!(ByteString::from_bytes(
                        decimal_long(temp as i64, &mut digits),
                    ));
                    crate::compat::cpp_try!(message.insert_prefix(b"function-level register of t"));
                    crate::compat::cpp_try!(message.append(b" held by t"));
                    let other = crate::compat::cpp_try!(ByteString::from_bytes(decimal_long(
                        held as i64,
                        &mut digits
                    ),));
                    crate::compat::cpp_try!(message.append(other.as_bytes()));
                    crate::compat::cpp_try!(message.append(b" at its definition in "));
                    let program = self.program();
                    crate::compat::cpp_try!(
                        message.append(
                            program
                                .spelling_cstr(program.symbols[self.state_.symbol_ as usize].name,)
                                .to_bytes(),
                        )
                    );
                    return Err(crate::compat::cpp_try!(InternalError::from_string(
                        message.as_bytes(),
                        InternalError::kNoLocation,
                    ))
                    .into());
                }
                crate::compat::cpp_try!(self.bind(temp, greg));
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().defined_in_plan = self.stats().defined_in_plan.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().defined_in_plan.pre_increment();
            }
            return Ok(greg);
        }
        let mut reg = self.allocate(temp, exclude, prefer0, prefer1);
        if reg == kNoReg {
            reg = crate::compat::cpp_try!(self.evict_for(inst, exclude));
        }
        if reg == kNoReg {
            let (stats, state) = self.stats_state();
            let t = &mut state.temps_[temp as usize];
            if t.flags & TF_GLOBAL == 0 && t.last > t.def {
                #[cfg(not(feature = "telemetry-off"))]
                {
                    stats.spills = stats.spills.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    stats.spills.pre_increment();
                }
            } else if t.flags & TF_GLOBAL != 0 {
                #[cfg(not(feature = "telemetry-off"))]
                {
                    stats.defined_frame = stats.defined_frame.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    stats.defined_frame.pre_increment();
                }
            }
            t.flags |= TF_HOMED;
            let want_xmm = t.cls == VClass::Xmm;
            if self.state_.level_ >= 3 && !self.state_.i386_ {
                let blocked =
                    self.state_.occupied_ | self.state_.pinned_ | self.state_.excluded_ | exclude;
                let allowed = if want_xmm {
                    kAllocatableXmms
                } else {
                    (self.state_.allocatable_gprs_
                        | if self.state_.rbp_free_ { 1 << RBP } else { 0 })
                        & (!self.state_.callee_saved_gprs_ | self.state_.used_callee_saved_)
                };
                for p in [prefer0, prefer1] {
                    if p != kNoReg
                        && is_xmm(p) == want_xmm
                        && (allowed & (1u32 << p)) != 0
                        && (blocked & (1u32 << p)) == 0
                        && self.state_.owner_[p as usize] == kNoId
                    {
                        return Ok(p);
                    }
                }
            }
            if want_xmm {
                return Ok(XMM0 + 14);
            }
            return Ok(if exclude & (1u32 << self.state_.select_scratch_) != 0 {
                self.state_.emit_scratch_
            } else {
                self.state_.select_scratch_
            });
        }
        if self.state_.temps_[temp as usize].flags & TF_GLOBAL != 0 {
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().defined_other_register =
                    self.stats().defined_other_register.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().defined_other_register.pre_increment();
            }
        }
        crate::compat::cpp_try!(self.bind(temp, reg));
        Ok(reg)
    }
    pub fn finish_result(&mut self, inst: &Instruction, reg: Reg) -> Result<(), Error> {
        let temp = inst.result;
        let t = self.state_.temps_[temp as usize];
        if t.greg != kNoReg {
            return Ok(());
        }
        if t.flags & (TF_GLOBAL | TF_HOMED) != 0 {
            let offset = crate::compat::cpp_try!(self.home_of(temp));
            let home = self.frame_home_operand(offset, 0);
            let kind = (&self.body().temps)[temp as usize].r#type.kind();
            if is_xmm(reg) {
                crate::compat::cpp_try!(self.emit2(Op::FMov, kind, home, Operand::make_reg(reg)));
            } else {
                crate::compat::cpp_try!(self.emit2(Op::Store, kind, home, Operand::make_reg(reg)));
            }
            let t = self.state_.temps_[temp as usize];
            if t.flags & TF_HOMED != 0 || t.last <= t.def {
                if t.reg == reg && self.state_.owner_[reg as usize] == temp {
                    self.release(reg);
                }
                self.state_.temps_[temp as usize].reg = kNoReg;
            }
        } else if t.last <= t.def {
            if t.reg == reg && self.state_.owner_[reg as usize] == temp {
                self.release(reg);
            }
            self.state_.temps_[temp as usize].reg = kNoReg;
        }
        Ok(())
    }
    pub fn normalize_result(
        &mut self,
        inst: &Instruction,
        reg: Reg,
        ty: TypeKind,
    ) -> Result<(), Error> {
        if self.low_read(inst.result) {
            return Ok(());
        }
        let t = self.state_.temps_[inst.result as usize];
        if ty != TypeKind::I1
            && narrow_integer(ty)
            && t.uses == 1
            && t.user != kNoId
            && self.state_.inst_block_[t.user as usize] == self.state_.block_
            && self.state_.pos_[t.user as usize] == self.state_.position_ + 1
        {
            let user = (&self.body().instructions)[t.user as usize];
            let this = Value::temp(inst.result);
            let destination = self.resolve(user.ops[1]);
            let stored = user.op == Opcode::Store
                && destination != this
                && (destination.kind != ValueKind::Slot
                    || self.state_.slot_state_[destination.index as usize] != SS_PROMOTED);
            if (stored || user.op == Opcode::Return)
                && user.r#type.kind() == ty
                && self.resolve(user.ops[0]) == this
            {
                return Ok(());
            }
        }
        crate::compat::cpp_try!(self.normalize(reg, ty));
        Ok(())
    }
    pub fn normalize(&mut self, reg: Reg, ty: TypeKind) -> Result<(), Error> {
        if self.state_.level_ >= 1
            && ty != TypeKind::I1
            && narrow_integer(ty)
            && let Some(last_block) = self.output().blocks.last()
            && self.output().insts.len() > last_block.first as usize
            && let Some(last) = self.out().insts.last_mut()
            && last.opcode() == Op::Mov
            && last.nops == 2
            && last.ops[0].kind == OperandKind::Reg
            && last.ops[0].reg == reg
            && last.ops[1].kind == OperandKind::Reg
            && !is_xmm(last.ops[1].reg)
        {
            last.op = if signed_integer(ty) {
                Op::Sext
            } else {
                Op::Zext
            };
            last.r#type = ty;
            return Ok(());
        }
        match ty {
            TypeKind::I8 | TypeKind::I16 | TypeKind::I32 => {
                crate::compat::cpp_try!(self.emit1(Op::Sext, ty, Operand::make_reg(reg),));
            }
            TypeKind::U8 | TypeKind::U16 | TypeKind::U32 => {
                crate::compat::cpp_try!(self.emit1(Op::Zext, ty, Operand::make_reg(reg),));
            }
            TypeKind::I1 => {
                crate::compat::cpp_try!(self.emit2(
                    Op::And,
                    TypeKind::I64,
                    Operand::make_reg(reg),
                    Operand::make_imm(1, 0),
                ));
            }
            _ => {}
        }
        Ok(())
    }
    pub fn count_step(&self, add: &Instruction, base: Value) -> i32 {
        let op = BinaryOp(add.sub);
        if (op != BinaryOp::Add && op != BinaryOp::Sub) || self.resolve(add.ops[0]) != base {
            return 0;
        }
        let by = self.resolve(add.ops[1]);
        if by.kind != ValueKind::Integer || self.literal(by).high != 0 || self.literal(by).low != 1
        {
            return 0;
        }
        if op == BinaryOp::Add { 1 } else { -1 }
    }
}

impl<'q> Selecting<'q> {
    pub fn memory_result(&mut self, inst: &Instruction) -> Result<Operand, Error> {
        {
            let home = crate::compat::cpp_try!(self.home_of(inst.result));
            Ok(self.frame_home_operand(home, 0))
        }
    }
    pub fn copy_i386_pair(&mut self, to: Operand, from: Operand) -> Result<(), Error> {
        if from.is_imm() || from.is_reg() {
            let low = if from.is_reg() {
                from
            } else {
                Operand::make_imm(i64::from(from.imm as i32), 0)
            };
            let high = if from.is_reg() {
                0
            } else {
                (from.imm as u64) >> 32
            };
            crate::compat::cpp_try!(self.emit2(Op::Store, TypeKind::I32, to, low));
            crate::compat::cpp_try!(self.emit2(
                Op::Store,
                TypeKind::I32,
                to.displaced(4),
                Operand::make_imm(i64::from(high as i32), 0)
            ));
        } else if to != from {
            let copy = crate::compat::cpp_try!(self.emit2(Op::CopyBytes, TypeKind::Void, to, from));
            copy.aux = 8;
            copy.aux2 = 4;
        }
        Ok(())
    }
    pub(super) fn small_pair_body(&self) -> bool {
        self.body().blocks.len() == 1 && self.body().instructions.len() <= 16
    }

    // The x86 emitter already uses R11 for two eight-byte loads and
    // stores here. Make that sequence visible to frame forwarding when a
    // small leaf joins or splits the two words of a register pair.
    fn direct_pair_move(
        &mut self,
        inst: &Instruction,
        to: Operand,
        from: Operand,
    ) -> Result<bool, Error> {
        let direct = |op: &Operand| {
            op.kind == OperandKind::Mem
                && op.reg == kFrame
                && op.index == kNoReg
                && op.symbol == kNoId
                && op.disp & 7 == 0
                && op.disp.checked_add(15).is_some()
        };
        if self.state_.i386_
            || self.state_.eh_model_ != EhModel::Host
            || self.program().target != super::target_h::Target::Linux
            || !self.program().debug.is_null()
            || inst.flags & IF_VOLATILE.0 != 0
            || !matches!(inst.op, Opcode::Load | Opcode::Store)
            || !self.small_pair_body()
            || !self.body().code_labels.is_empty()
            || !direct(&to)
            || !direct(&from)
            || to.disp.abs_diff(from.disp) < 16
        {
            return Ok(false);
        }
        if self.state_.level_ == 0 && !self.split_o0_pair_ {
            // Only straight-line data transfers qualify. In particular, a
            // call can return twice and level zero skips that call analysis.
            if self.state_.frame_pinned_
                || self.output().variadic
                || !self.body().instructions.iter().all(|other| {
                    other.flags & IF_VOLATILE.0 == 0
                        && matches!(
                            other.op,
                            Opcode::Const
                                | Opcode::Copy
                                | Opcode::Addr
                                | Opcode::Index
                                | Opcode::Load
                                | Opcode::Store
                                | Opcode::Return
                        )
                })
            {
                return Ok(false);
            }
            self.split_o0_pair_ = true;
        }
        let scratch = Operand::make_reg(R11);
        for shift in [0, 8] {
            crate::compat::cpp_try!(self.emit2(
                Op::Load,
                TypeKind::I64,
                scratch,
                from.displaced(shift)
            ));
            crate::compat::cpp_try!(self.emit2(
                Op::Store,
                TypeKind::I64,
                to.displaced(shift),
                scratch
            ));
        }
        Ok(true)
    }
    pub fn store_result_memory(
        &mut self,
        inst: &Instruction,
        src: &Operand,
        ty: TypeKind,
    ) -> Result<(), Error> {
        {
            let home = crate::compat::cpp_try!(self.memory_result(inst));
            if self.state_.i386_ && ty == TypeKind::I64 {
                crate::compat::cpp_try!(self.copy_i386_pair(home, *src));
            } else if ty == TypeKind::F80 {
                crate::compat::cpp_try!(self.emit2(Op::FMov, TypeKind::F80, home, *src));
            } else if ty == TypeKind::I128 {
                if crate::compat::cpp_try!(self.direct_pair_move(inst, home, *src)) {
                    return Ok(());
                }
                let mir = crate::compat::cpp_try!(self.emit3(
                    Op::Wide,
                    TypeKind::I128,
                    home,
                    *src,
                    Operand::default(),
                ));
                mir.sub = WideOp::Move.0;
                mir.nops = 2;
            } else {
                crate::compat::cpp_try!(self.emit2(Op::CopyBytes, TypeKind::Void, home, *src,));
                let t = (&self.body().temps)[inst.result as usize].r#type;
                let bytes = crate::compat::cpp_try!(value_bytes(t));
                self.out().insts.last_mut().must().aux = bytes;
                let align = crate::compat::cpp_try!(value_align(t));
                self.out().insts.last_mut().must().aux2 = align;
            }
        }
        Ok(())
    }
}

fn fits_unnormalized_bits(fits: u32, kind: TypeKind) -> bool {
    fits <= canonical_bits(kind) - if unsigned_narrow(kind) { 1 } else { 0 }
}
fn mem_regs(op: &Operand) -> u32 {
    let mut mask = 0;
    if op.kind == OperandKind::Mem || op.kind == OperandKind::Reg {
        if op.reg != kNoReg && op.reg < 32 {
            mask |= 1u32 << op.reg;
        }
        if op.kind == OperandKind::Mem && op.index != kNoReg {
            mask |= 1u32 << op.index;
        }
    }
    mask
}
impl<'q> Selecting<'q> {
    pub fn emit_copy(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let rt = self.state_.temps_[inst.result as usize];
            let cls = rt.cls;
            let kind = inst.r#type.kind();
            if cls == VClass::Memory {
                let src = self.resolve(inst.ops[0]);
                let from = crate::compat::cpp_try!(self.memory_value_operand(src, inst.r#type));
                if inst.r#type.is_object()
                    && from.kind != OperandKind::Mem
                    && from.kind != OperandKind::Reg
                {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"object copy requires a storage operand",
                    ))
                    .into());
                }
                crate::compat::cpp_try!(self.store_result_memory(inst, &from, kind));
                return Ok(());
            }
            let src = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                self.type_of(inst.ops[0]),
                self.state_.select_scratch_,
            ));
            if cls == VClass::Xmm {
                if src.kind == OperandKind::Symbol {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"floating copy requires a numeric value or storage operand",
                    ))
                    .into());
                }
                let d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    self.dying_reg(inst.ops[0]),
                    kNoReg,
                    0,
                ));
                if src.kind == OperandKind::Imm && !inst.r#type.is_vector() {
                    crate::compat::cpp_try!(self.load_into(
                        self.state_.select_scratch_,
                        src,
                        TypeKind::I64,
                    ));
                    crate::compat::cpp_try!(self.emit2(
                        Op::FMov,
                        kind,
                        Operand::make_reg(d),
                        Operand::make_reg(self.state_.select_scratch_),
                    ));
                } else if rt.flags & TF_MAGNITUDE != 0 {
                    crate::compat::cpp_try!(self.emit2(Op::FAbs, kind, Operand::make_reg(d), src,));
                } else {
                    crate::compat::cpp_try!(self.load_into(d, src, kind));
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[0]),
                kNoReg,
                0,
            ));
            if src.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                    Operand::make_reg(d),
                    src,
                ));
            } else {
                let source_kind = if src.kind == OperandKind::Reg && is_xmm(src.reg) {
                    self.type_of(inst.ops[0]).kind()
                } else {
                    TypeKind::I64
                };
                crate::compat::cpp_try!(self.load_into(d, src, source_kind));
                crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_addr(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let addr = self.state_.temps_[inst.result as usize].addr;
            let mut expr = AddrExpr::default();
            if addr != kNoId {
                expr = self.state_.addrs_[addr as usize];
            } else if !crate::compat::cpp_try!(
                self.address_expr((&self.body().temps)[inst.result as usize].def, &mut expr,)
            ) {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"unsupported address",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
            crate::compat::cpp_try!(self.materialize_address(d, expr, true));
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_index(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let rt = self.state_.temps_[inst.result as usize];
            let addr = rt.addr;
            if addr != kNoId {
                let expr = self.state_.addrs_[addr as usize];
                let wanted = if self.state_.level_ >= 1 {
                    rt.hint
                } else {
                    kNoReg
                };
                let base = self.dying_reg(inst.ops[0]);
                let d = if wanted != kNoReg {
                    crate::compat::cpp_try!(self.result_reg(inst, wanted, base, 0))
                } else {
                    crate::compat::cpp_try!(self.result_reg(
                        inst,
                        base,
                        self.dying_reg(inst.ops[1]),
                        0
                    ))
                };
                crate::compat::cpp_try!(self.materialize_address(d, expr, true));
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            let size = crate::compat::cpp_try!(value_bytes(inst.r#type));
            let base = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                Type::scalar(TypeKind::Ptr),
                self.state_.select_scratch_,
            ));
            let off = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[1],
                self.type_of(inst.ops[1]),
                self.state_.emit_scratch_,
            ));
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[1]),
                kNoReg,
                mem_regs(&base),
            ));
            let offset = self.resolve(inst.ops[1]);
            let ty = if off.kind == OperandKind::Mem && offset.kind == ValueKind::Temp {
                (&self.body().temps)[offset.index as usize].r#type.kind()
            } else {
                TypeKind::I64
            };
            crate::compat::cpp_try!(self.load_into(d, off, ty));
            if size != 1 {
                crate::compat::cpp_try!(self.emit2(
                    Op::Imul,
                    TypeKind::I64,
                    Operand::make_reg(d),
                    Operand::make_imm(size as i64, 0),
                ));
            }
            let shift = self.index_shift(inst);
            if shift != 0 {
                crate::compat::cpp_try!(self.emit2(
                    Op::Add,
                    TypeKind::I64,
                    Operand::make_reg(d),
                    Operand::make_imm(shift as i64 * size as i64, 0),
                ));
            }
            if base.kind == OperandKind::Symbol {
                let s = if d == self.state_.select_scratch_ {
                    self.state_.emit_scratch_
                } else {
                    self.state_.select_scratch_
                };
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    Operand::make_reg(s),
                    base,
                ));
                crate::compat::cpp_try!(self.emit2(
                    Op::Add,
                    TypeKind::I64,
                    Operand::make_reg(d),
                    Operand::make_reg(s),
                ));
            } else {
                crate::compat::cpp_try!(self.emit2(
                    Op::Add,
                    TypeKind::I64,
                    Operand::make_reg(d),
                    base,
                ));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_load(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let kind = inst.r#type.kind();
            if kind == TypeKind::V128
                && inst.flags & IF_VOLATILE.0 == 0
                && self.state_.level_ >= 3
                && !self.state_.i386_
                && self.state_.temps_[inst.result as usize].cls == VClass::Xmm
            {
                let addr = self.resolve(inst.ops[0]);
                let sym = if addr.kind == ValueKind::Symbol {
                    addr.index
                } else if addr.kind == ValueKind::Temp {
                    let aid = self.state_.temps_[addr.index as usize].addr;
                    if aid != kNoId {
                        let expr = self.state_.addrs_[aid as usize];
                        if expr.kind == AddrKind::Symbol && expr.disp == 0 {
                            expr.base
                        } else {
                            kNoId
                        }
                    } else {
                        kNoId
                    }
                } else {
                    kNoId
                };
                if sym != kNoId
                    && let Some(byte) = constant_v128_splat(self.program(), sym)
                {
                    let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                    if byte == 0 {
                        crate::compat::cpp_try!(self.emit1(
                            Op::Vector,
                            TypeKind::V128,
                            Operand::make_reg(d),
                        ))
                        .sub = VectorOp::Pzero.0;
                    } else {
                        crate::compat::cpp_try!(self.emit3(
                            Op::Vector,
                            TypeKind::V128,
                            Operand::make_reg(d),
                            Operand::make_reg(d),
                            Operand::make_reg(d),
                        ))
                        .sub = VectorOp::Pcmpeqd.0;
                    }
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    return Ok(());
                }
            }
            let mem = crate::compat::cpp_try!(
                self.address_operand(inst.ops[0], self.state_.select_scratch_)
            );
            let rt = self.state_.temps_[inst.result as usize];
            if rt.cls == VClass::Memory {
                if self.i386_pair(inst.r#type) && mem.reg == kFrame && mem.index == kNoReg {
                    let address = self.resolve(inst.ops[0]);
                    let id = if address.kind == ValueKind::Temp {
                        self.state_.temps_[address.index as usize].addr
                    } else {
                        kNoId
                    };
                    if id != kNoId {
                        let expr = self.state_.addrs_[id as usize];
                        if expr.kind == AddrKind::Frame
                            && (&self.body().slots)[expr.base as usize].kind
                                == super::lowir_local_kinds_h::SlotKind::Wide
                        {
                            self.state_.temps_[inst.result as usize].home = mem.disp;
                            return Ok(());
                        }
                    }
                }
                crate::compat::cpp_try!(self.store_result_memory(inst, &mem, kind));
                return Ok(());
            }
            let mut prefer = kNoReg;
            if rt.hint == kNoReg && mem.reg != kNoReg && mem.reg < 16 {
                let owner = self.state_.owner_[mem.reg as usize];
                if owner != kNoId && self.dies_here(owner) {
                    prefer = mem.reg;
                }
            }
            let d = crate::compat::cpp_try!(self.result_reg(inst, prefer, kNoReg, 0));
            let op = if rt.cls == VClass::Xmm {
                Op::FMov
            } else {
                Op::Load
            };
            let mir = crate::compat::cpp_try!(self.emit2(op, kind, Operand::make_reg(d), mem));
            if inst.flags & IF_VOLATILE.0 != 0 {
                mir.flags |= MF_VOLATILE.0;
            }
            // The byte may have been written through a different view.
            if kind == TypeKind::I1 {
                self.normalize(d, kind)?;
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_store(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let ty = inst.r#type;
            let kind = ty.kind();
            let value = self.resolve(inst.ops[0]);
            if value.kind == ValueKind::Temp && ty.is_float() {
                let src_ty = (&self.body().temps)[value.index as usize].r#type;
                if src_ty.is_float() && src_ty.kind() != kind {
                    let from = src_ty.kind();
                    let src = crate::compat::cpp_try!(self.temp_location_default(value.index));
                    let mem = crate::compat::cpp_try!(
                        self.address_operand(inst.ops[1], self.state_.select_scratch_)
                    );
                    let conv = if float_rank(kind) > float_rank(from) {
                        ConvKind::FPExt
                    } else {
                        ConvKind::FPTrunc
                    };
                    self.state_.needs_scratch_area_ = true;
                    if kind == TypeKind::F80 {
                        let mir = crate::compat::cpp_try!(self.emit2(Op::Convert, from, mem, src));
                        mir.type2 = kind;
                        mir.sub = conv.0;
                        return Ok(());
                    }
                    let x = XMM0 + 14;
                    let mir = crate::compat::cpp_try!(self.emit2(
                        Op::Convert,
                        from,
                        Operand::make_reg(x),
                        src,
                    ));
                    mir.type2 = kind;
                    mir.sub = conv.0;
                    crate::compat::cpp_try!(self.emit2(Op::FMov, kind, mem, Operand::make_reg(x)));
                    return Ok(());
                }
            }
            if self.i386_pair(ty) {
                let src = crate::compat::cpp_try!(self.memory_value_operand(value, ty));
                let mem = crate::compat::cpp_try!(
                    self.address_operand(inst.ops[1], self.state_.select_scratch_)
                );
                return self.copy_i386_pair(mem, src);
            }
            if kind == TypeKind::I128 && crate::compat::cpp_try!(self.store_wide_parts(inst)) {
                return Ok(());
            }
            if kind == TypeKind::F80 || kind == TypeKind::I128 || ty.is_object() {
                let src = crate::compat::cpp_try!(self.memory_value_operand(value, ty));
                if ty.is_object() && src.kind != OperandKind::Mem && src.kind != OperandKind::Reg {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"object store requires a storage operand",
                    ))
                    .into());
                }
                let mem = crate::compat::cpp_try!(
                    self.address_operand(inst.ops[1], self.state_.select_scratch_)
                );
                if kind == TypeKind::F80 {
                    crate::compat::cpp_try!(self.emit2(Op::FMov, kind, mem, src));
                } else if kind == TypeKind::I128 {
                    if crate::compat::cpp_try!(self.direct_pair_move(inst, mem, src)) {
                        return Ok(());
                    }
                    crate::compat::cpp_try!(self.emit2(Op::Wide, kind, mem, src)).sub =
                        WideOp::Move.0;
                } else {
                    crate::compat::cpp_try!(self.emit2(Op::CopyBytes, TypeKind::Void, mem, src,));
                    let bytes = crate::compat::cpp_try!(value_bytes(ty));
                    self.out().insts.last_mut().must().aux = bytes;
                    let align = crate::compat::cpp_try!(value_align(ty));
                    self.out().insts.last_mut().must().aux2 = align;
                }
                return Ok(());
            }
            if value.kind == ValueKind::Temp
                && self.state_.temps_[value.index as usize].flags & TF_RMW != 0
            {
                let body = self.body();
                let mut def = &body.instructions[body.temps[value.index as usize].def as usize];
                if def.op == Opcode::Convert {
                    def = &body.instructions
                        [body.temps[self.resolve(def.ops[0]).index as usize].def as usize];
                }
                let op = def;
                let mem = crate::compat::cpp_try!(
                    self.address_operand(inst.ops[1], self.state_.select_scratch_)
                );
                let mut mop = Op::Add;
                let mut x;
                if op.op == Opcode::Index {
                    x = Operand::make_imm(
                        self.literal(self.resolve(op.ops[1]))
                            .low
                            .wrapping_mul(crate::compat::cpp_try!(value_bytes(op.r#type)) as u64)
                            as i64,
                        0,
                    );
                } else {
                    const OPS: [Op; 10] = [
                        Op::Add,
                        Op::Sub,
                        Op::Imul,
                        Op::Imul,
                        Op::Imul,
                        Op::Imul,
                        Op::Imul,
                        Op::And,
                        Op::Or,
                        Op::Xor,
                    ];
                    mop = OPS[op.sub as usize];
                    let a = self.resolve(op.ops[0]);
                    let other = if a.kind == ValueKind::Temp
                        && self.state_.temps_[a.index as usize].flags & (TF_FOLDED | TF_RMW) != 0
                    {
                        self.resolve(op.ops[1])
                    } else {
                        a
                    };
                    x = crate::compat::cpp_try!(self.rm_operand(
                        other,
                        ty,
                        self.state_.emit_scratch_
                    ));
                    if x.kind == OperandKind::Mem || x.kind == OperandKind::Symbol {
                        crate::compat::cpp_try!(self.load_into(
                            self.state_.emit_scratch_,
                            x,
                            if kind == TypeKind::Ptr {
                                TypeKind::Ptr
                            } else {
                                kind
                            },
                        ));
                        x = Operand::make_reg(self.state_.emit_scratch_);
                    }
                }
                crate::compat::cpp_try!(self.emit2(mop, kind, mem, x));
                return Ok(());
            }
            let mut src = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                ty,
                self.state_.emit_scratch_
            ));
            let mem = crate::compat::cpp_try!(
                self.address_operand(inst.ops[1], self.state_.select_scratch_)
            );
            // Comparisons can have a wider result type while their low
            // byte is already a canonical boolean.
            if kind == TypeKind::I1
                && value.kind == ValueKind::Temp
                && self.body().temps[value.index as usize].r#type.kind() != TypeKind::I1
                && !(self.state_.level_ >= 1 && self.known_boolean(value.index, 0))
            {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.emit_scratch_,
                    src,
                    TypeKind::I64
                ));
                crate::compat::cpp_try!(self.normalize(self.state_.emit_scratch_, TypeKind::I1));
                src = Operand::make_reg(self.state_.emit_scratch_);
            }
            if ty.is_vector() {
                src = crate::compat::cpp_try!(self.vector_register(inst.ops[0], XMM0 + 15));
            }
            if ty.is_float() || ty.is_vector() {
                let mir = crate::compat::cpp_try!(self.emit2(Op::FMov, kind, mem, src));
                if inst.flags & IF_VOLATILE.0 != 0 {
                    mir.flags |= MF_VOLATILE.0;
                }
                return Ok(());
            }
            if src.kind == OperandKind::Mem || src.kind == OperandKind::Symbol {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.emit_scratch_,
                    src,
                    if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                ));
                src = Operand::make_reg(self.state_.emit_scratch_);
            }
            let mir = crate::compat::cpp_try!(self.emit2(Op::Store, kind, mem, src));
            if inst.flags & IF_VOLATILE.0 != 0 {
                mir.flags |= MF_VOLATILE.0;
            }
        }
        Ok(())
    }
    pub fn emit_unary(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let kind = inst.r#type.kind();
            let op = UnaryOp(inst.sub);
            if op == UnaryOp::IsConstant {
                let d = self.result_reg(inst, kNoReg, kNoReg, 0)?;
                self.load_into(
                    d,
                    Operand::make_imm(i64::from(inst.ops[0].is(ValueKind::Integer)), 0),
                    kind,
                )?;
                self.finish_result(inst, d)?;
                return Ok(());
            }
            if kind == TypeKind::I128 {
                crate::compat::cpp_try!(self.emit_wide(inst));
                return Ok(());
            }
            let a = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                inst.r#type,
                self.state_.select_scratch_,
            ));
            if inst.r#type.is_float() {
                if op == UnaryOp::Sqrt {
                    let d = crate::compat::cpp_try!(self.result_reg(
                        inst,
                        self.dying_reg(inst.ops[0]),
                        kNoReg,
                        0,
                    ));
                    if !(a.kind == OperandKind::Reg && a.reg == d) {
                        crate::compat::cpp_try!(self.load_into(d, a, kind));
                    }
                    let mir = crate::compat::cpp_try!(self.emit3(
                        Op::Vector,
                        TypeKind::V128,
                        Operand::make_reg(d),
                        Operand::make_reg(d),
                        Operand::make_reg(d),
                    ));
                    mir.sub = if kind == TypeKind::F64 {
                        VectorOp::Sqrtsd.0
                    } else {
                        VectorOp::Sqrtss.0
                    };
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    return Ok(());
                }
                if op != UnaryOp::Neg {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"unsupported floating unary operation",
                    ))
                    .into());
                }
                if kind == TypeKind::F80 {
                    let home = crate::compat::cpp_try!(self.memory_result(inst));
                    crate::compat::cpp_try!(self.emit2(Op::FNeg, kind, home, a));
                    return Ok(());
                }
                let d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    self.dying_reg(inst.ops[0]),
                    kNoReg,
                    0,
                ));
                crate::compat::cpp_try!(self.emit2(Op::FNeg, kind, Operand::make_reg(d), a,));
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            if op == UnaryOp::Not {
                let mut lhs = a;
                if lhs.kind == OperandKind::Imm {
                    crate::compat::cpp_try!(self.load_into(
                        self.state_.select_scratch_,
                        lhs,
                        TypeKind::I64,
                    ));
                    lhs = Operand::make_reg(self.state_.select_scratch_);
                }
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                crate::compat::cpp_try!(self.emit2(Op::Cmp, kind, lhs, Operand::make_imm(0, 0),));
                crate::compat::cpp_try!(self.emit1(
                    Op::Setcc,
                    TypeKind::Void,
                    Operand::make_reg(d),
                ))
                .sub = CC_E.0;
                crate::compat::cpp_try!(self.emit2(
                    Op::Movzx,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    Operand::make_reg(d),
                ));
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            if op == UnaryOp::CountOnes {
                let d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    self.dying_reg(inst.ops[0]),
                    kNoReg,
                    0
                ));
                let mut src = a;
                if src.kind == OperandKind::Imm {
                    crate::compat::cpp_try!(self.load_into(self.state_.select_scratch_, src, kind));
                    src = Operand::make_reg(self.state_.select_scratch_);
                }
                crate::compat::cpp_try!(self.emit2(Op::Popcnt, kind, Operand::make_reg(d), src));
                return self.finish_result(inst, d);
            }
            if op == UnaryOp::CountTrailingZeros || op == UnaryOp::CountLeadingZeros {
                let d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    self.dying_reg(inst.ops[0]),
                    kNoReg,
                    0,
                ));
                let mut src = a;
                if src.kind == OperandKind::Imm {
                    crate::compat::cpp_try!(self.load_into(self.state_.select_scratch_, src, kind));
                    src = Operand::make_reg(self.state_.select_scratch_);
                }
                crate::compat::cpp_try!(self.emit2(
                    if op == UnaryOp::CountTrailingZeros {
                        Op::Bsf
                    } else {
                        Op::Bsr
                    },
                    kind,
                    Operand::make_reg(d),
                    src,
                ));
                if op == UnaryOp::CountLeadingZeros {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Xor,
                        TypeKind::I64,
                        Operand::make_reg(d),
                        Operand::make_imm(if register_bytes(kind) == 8 { 63 } else { 31 }, 0),
                    ));
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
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
            if op == UnaryOp::Neg {
                crate::compat::cpp_try!(self.emit1(Op::Neg, TypeKind::Void, Operand::make_reg(d),));
                crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            } else if op == UnaryOp::BitNot {
                crate::compat::cpp_try!(self.emit1(Op::Not, TypeKind::Void, Operand::make_reg(d),));
                if !signed_integer(kind) {
                    crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
                }
            } else {
                crate::compat::cpp_try!(self.emit1(Op::Bswap, kind, Operand::make_reg(d)));
                crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn emit_binary(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let kind = inst.r#type.kind();
            let op = BinaryOp(inst.sub);
            if inst.r#type.is_float() {
                crate::compat::cpp_try!(self.emit_float_binary(inst));
                return Ok(());
            }
            if kind == TypeKind::I128 {
                crate::compat::cpp_try!(self.emit_wide(inst));
                return Ok(());
            }
            if op == BinaryOp::Div
                || op == BinaryOp::Mod
                || op == BinaryOp::UDiv
                || op == BinaryOp::UMod
            {
                crate::compat::cpp_try!(self.emit_divide(inst));
                return Ok(());
            }
            if op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr {
                crate::compat::cpp_try!(self.emit_shift(inst));
                return Ok(());
            }
            if self.state_.level_ >= 1 {
                let left = self.state_.rotate_[inst.result as usize] as u32;
                if left != 0 {
                    let body = self.body();
                    if left >= 254 {
                        let rol = left == 255;
                        let first = &body.instructions
                            [body.temps[self.resolve(inst.ops[0]).index as usize].def as usize];
                        let second = &body.instructions
                            [body.temps[self.resolve(inst.ops[1]).index as usize].def as usize];
                        let shift = if (BinaryOp(first.sub) == BinaryOp::Shl) == rol {
                            first
                        } else {
                            second
                        };
                        let x = self.resolve(shift.ops[0]);
                        let a = crate::compat::cpp_try!(self.rm_operand(
                            x,
                            inst.r#type,
                            self.state_.select_scratch_
                        ));
                        let c = crate::compat::cpp_try!(self.rm_operand(
                            shift.ops[1],
                            self.type_of(shift.ops[1]),
                            self.state_.emit_scratch_
                        ));
                        crate::compat::cpp_try!(self.load_into(RCX, c, TypeKind::I64));
                        let d = crate::compat::cpp_try!(self.result_reg(
                            inst,
                            self.dying_reg(x),
                            kNoReg,
                            1u32 << RCX
                        ));
                        if a.kind == OperandKind::Mem {
                            crate::compat::cpp_try!(self.emit2(
                                Op::Load,
                                kind,
                                Operand::make_reg(d),
                                a
                            ));
                        } else {
                            crate::compat::cpp_try!(self.load_into(d, a, TypeKind::I64));
                        }
                        crate::compat::cpp_try!(self.emit2(
                            if rol { Op::Rol } else { Op::Ror },
                            TypeKind::I64,
                            Operand::make_reg(d),
                            Operand::make_reg(RCX),
                        ));
                        return self.finish_result(inst, d);
                    }
                    let width = crate::compat::cpp_try!(value_bytes(inst.r#type)) * 8;
                    let x = self.resolve(
                        body.instructions
                            [body.temps[self.resolve(inst.ops[0]).index as usize].def as usize]
                            .ops[0],
                    );
                    let a = crate::compat::cpp_try!(self.rm_operand(
                        x,
                        inst.r#type,
                        self.state_.select_scratch_,
                    ));
                    let d = crate::compat::cpp_try!(self.result_reg(
                        inst,
                        self.dying_reg(x),
                        kNoReg,
                        0,
                    ));
                    if a.kind == OperandKind::Mem {
                        crate::compat::cpp_try!(self.emit2(
                            Op::Load,
                            kind,
                            Operand::make_reg(d),
                            a,
                        ));
                    } else {
                        crate::compat::cpp_try!(self.load_into(d, a, TypeKind::I64));
                    }
                    let rol = left * 2 <= width;
                    crate::compat::cpp_try!(self.emit2(
                        if rol { Op::Rol } else { Op::Ror },
                        if kind == TypeKind::U32 {
                            TypeKind::U32
                        } else {
                            TypeKind::I64
                        },
                        Operand::make_reg(d),
                        Operand::make_imm(if rol { left } else { width - left } as i64, 0),
                    ));
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                    return Ok(());
                }
            }
            if self.state_.level_ >= 1 && op == BinaryOp::And {
                let mut source = self.resolve(inst.ops[0]);
                let mut mask = self.resolve(inst.ops[1]);
                if source.kind == ValueKind::Integer {
                    std::mem::swap(&mut source, &mut mask);
                }
                let body = self.body();
                if mask.kind == ValueKind::Integer
                    && source.kind == ValueKind::Temp
                    && source.index >= body.parameter_count
                    && body.temps[source.index as usize].def != kNoId
                {
                    let bits = self.literal(mask);
                    let bytes = match (bits.high, bits.low) {
                        (0, 0xff) => 1,
                        (0, 0xffff) => 2,
                        (0, 0xffff_ffff) => 4,
                        _ => 0,
                    };
                    let normalized = kind == TypeKind::I64
                        || kind == TypeKind::U32
                        || (kind == TypeKind::I32 && bytes < 4);
                    let producer =
                        &body.instructions[body.temps[source.index as usize].def as usize];
                    if producer.op == Opcode::Convert
                        && self.state_.temps_[source.index as usize].flags & TF_FOLDED != 0
                    {
                        source = self.resolve(producer.ops[0]);
                    }
                    if source.kind != ValueKind::Temp
                        || source.index < body.parameter_count
                        || body.temps[source.index as usize].def == kNoId
                    {
                        return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                            c"folded mask source is not an integer load",
                            InternalError::kNoLocation,
                        ))
                        .into());
                    }
                    let load = &body.instructions[body.temps[source.index as usize].def as usize];
                    if bytes != 0
                        && normalized
                        && load.op == Opcode::Load
                        && load.r#type.is_integer()
                        && load.r#type.kind() != TypeKind::I1
                        && load.flags & IF_VOLATILE.0 == 0
                        && register_bytes(load.r#type.kind()) >= bytes
                        && self.state_.temps_[source.index as usize].uses == 1
                        && self.state_.temps_[source.index as usize].flags & TF_FOLDED != 0
                    {
                        let address = crate::compat::cpp_try!(
                            self.address_operand(load.ops[0], self.state_.select_scratch_)
                        );
                        let d = crate::compat::cpp_try!(self.result_reg(
                            inst,
                            kNoReg,
                            kNoReg,
                            mem_regs(&address)
                        ));
                        let width = if bytes == 1 {
                            TypeKind::U8
                        } else if bytes == 2 {
                            TypeKind::U16
                        } else {
                            TypeKind::U32
                        };
                        crate::compat::cpp_try!(self.emit2(
                            Op::Load,
                            width,
                            Operand::make_reg(d),
                            address
                        ));
                        return self.finish_result(inst, d);
                    }
                }
            }
            crate::compat::cpp_try!(self.emit_integer_binary(inst, kind, op));
        }
        Ok(())
    }

    // A carried value can arrive through a phi or through a previous
    // multiply-add after unrolling. Leave independent products alone.
    fn chained_product(&self, inst: &Instruction) -> bool {
        let body = self.body();
        let producer = |v| {
            let v = self.resolve(v);
            if v.kind != ValueKind::Temp || v.index < body.parameter_count {
                return None;
            }
            let id = body.temps[v.index as usize].def;
            (id != kNoId).then(|| &body.instructions[id as usize])
        };
        let Some(input) = producer(inst.ops[0]).or_else(|| producer(inst.ops[1])) else {
            return false;
        };
        input.op == Opcode::Phi
            || (input.op == Opcode::Binary
                && input.ops[..2].iter().any(|&v| {
                    producer(v)
                        .is_some_and(|p| p.op == Opcode::Binary && BinaryOp(p.sub) == BinaryOp::Mul)
                }))
    }

    fn emit_integer_binary(
        &mut self,
        inst: &Instruction,
        kind: TypeKind,
        op: BinaryOp,
    ) -> Result<(), Error> {
        let commutative = op != BinaryOp::Sub;
        let wide_mem = kind == TypeKind::I64
            || kind == TypeKind::Ptr
            || kind == TypeKind::I32
            || kind == TypeKind::U32;
        let a = crate::compat::cpp_try!(self.rm_operand(
            inst.ops[0],
            inst.r#type,
            self.state_.select_scratch_,
        ));
        let b = crate::compat::cpp_try!(self.rm_operand(
            inst.ops[1],
            inst.r#type,
            self.state_.emit_scratch_,
        ));
        let Some((mut a, mut b)) = self.prepare_binary_operands(inst, kind, op, a, b)? else {
            return Ok(());
        };
        let right_to_register =
            |this: &mut Self, a: &Operand, b: &mut Operand| -> Result<(), Error> {
                if this.state_.level_ >= 1
                    && op == BinaryOp::Mul
                    && b.kind == OperandKind::Imm
                    && !this.fits_imm32(b)
                    && (kind == TypeKind::U32 || kind == TypeKind::I32)
                {
                    *b = Operand::make_imm(b.imm as u32 as i32 as i64, 0);
                }
                let load = (b.kind == OperandKind::Mem && !wide_mem)
                    || (op == BinaryOp::Mul && b.kind == OperandKind::Imm && !this.fits_imm32(b));
                if !load {
                    return Ok(());
                }
                let s = if a.uses_reg(this.state_.emit_scratch_) {
                    this.state_.select_scratch_
                } else {
                    this.state_.emit_scratch_
                };
                crate::compat::cpp_try!(this.load_into(
                    s,
                    *b,
                    if b.kind == OperandKind::Mem {
                        kind
                    } else {
                        TypeKind::I64
                    },
                ));
                *b = Operand::make_reg(s);
                Ok(())
            };
        crate::compat::cpp_try!(right_to_register(self, &a, &mut b));
        if commutative && a.kind != OperandKind::Reg && b.kind == OperandKind::Reg {
            std::mem::swap(&mut a, &mut b);
            crate::compat::cpp_try!(right_to_register(self, &a, &mut b));
        }
        let reusable = |this: &Self, op: &Operand| {
            if op.kind == OperandKind::Reg && op.reg < 16 {
                let held = this.state_.owner_[op.reg as usize];
                held != kNoId && this.dies_here(held)
            } else {
                false
            }
        };
        let dying_a = if reusable(self, &a) { a.reg } else { kNoReg };
        let dying_b = if commutative && reusable(self, &b) {
            b.reg
        } else {
            kNoReg
        };
        let mut exclude = mem_regs(&b);
        if dying_b != kNoReg {
            exclude &= !(1u32 << dying_b);
        }

        let scaled = self.state_.level_ >= 2
            && !self.state_.i386_
            && op == BinaryOp::Mul
            && a.kind == OperandKind::Reg
            && a.reg != RSP
            && b.kind == OperandKind::Imm
            && matches!(kind, TypeKind::I32 | TypeKind::U32 | TypeKind::I64);
        // Multiplication by 2^k - 1 can shorten the dependency chain
        // of a loop accumulator. Use a spare caller-saved register to
        // preserve x for the subtraction, without forcing a spill.
        let minus_one = scaled
            && (b.imm == 7
                || (self.state_.level_ >= 3 && b.imm > 7 && (b.imm as u64 + 1).is_power_of_two()))
            && self
                .state_
                .ra_depth_
                .get(self.state_.block_ as usize)
                .is_some_and(|&n| n != 0)
            && (b.imm == 7 || self.chained_product(inst));
        if minus_one && dying_a != kNoReg {
            let free = self.state_.allocatable_gprs_
                & self.state_.caller_saved_gprs_
                & !(self.state_.temps_[inst.result as usize].forbid
                    | self.state_.occupied_
                    | self.state_.pinned_
                    | self.state_.excluded_
                    | exclude);
            if free != 0 {
                exclude |= 1 << dying_a;
            }
        }
        let d = crate::compat::cpp_try!(self.result_reg(inst, dying_a, dying_b, exclude));
        const OPS: [Op; 10] = [
            Op::Add,
            Op::Sub,
            Op::Imul,
            Op::Imul,
            Op::Imul,
            Op::Imul,
            Op::Imul,
            Op::And,
            Op::Or,
            Op::Xor,
        ];
        let mop = OPS[op.0 as usize];
        let dst = Operand::make_reg(d);
        let bitwise = op == BinaryOp::And || op == BinaryOp::Or || op == BinaryOp::Xor;
        let word = (!bitwise
            || (self.state_.level_ >= 1
                && (kind == TypeKind::U32
                    || (kind == TypeKind::I32 && self.low_read(inst.result)))))
            && (kind == TypeKind::U32
                || (kind == TypeKind::I32
                    && (self.state_.level_ < 1 || self.low_read(inst.result))));
        let bytes =
            self.state_.level_ >= 1 && bitwise && self.state_.byte_only_[inst.result as usize] != 0;
        let width = if bytes {
            TypeKind::U8
        } else if b.kind == OperandKind::Mem || word {
            kind
        } else {
            TypeKind::I64
        };
        // A register mask that extracts a byte or word is a single
        // zero extension even when the original value stays live.
        if self.state_.level_ >= 3
            && !self.state_.i386_
            && op == BinaryOp::And
            && a.kind == OperandKind::Reg
            && b.kind == OperandKind::Imm
            && matches!(b.imm, 255 | 65535)
            && matches!(kind, TypeKind::I64 | TypeKind::I32 | TypeKind::U32)
        {
            let from = if b.imm == 255 {
                TypeKind::U8
            } else {
                TypeKind::U16
            };
            self.emit2(Op::Zext, from, dst, a)?;
        } else if minus_one && b.imm > 7 && a.reg != d {
            let bits = (b.imm as u64 + 1).trailing_zeros();
            self.load_into(d, a, TypeKind::I64)?;
            self.emit2(Op::Shl, width, dst, Operand::make_imm(bits as i64, 0))?;
            self.emit2(Op::Sub, width, dst, a)?;
        } else if scaled && (matches!(b.imm, 3 | 5 | 9) || (minus_one && a.reg != d)) {
            let seven = b.imm == 7;
            let base = if seven { kNoReg } else { a.reg };
            let scale = if seven { 8 } else { (b.imm - 1) as u8 };
            let lea = if width == TypeKind::I64 {
                width
            } else {
                TypeKind::I32
            };
            crate::compat::cpp_try!(self.emit2(
                Op::Lea,
                lea,
                dst,
                Operand::make_mem(base, 0, a.reg, scale),
            ));
            if seven {
                crate::compat::cpp_try!(self.emit2(Op::Sub, width, dst, a));
            }
        } else if a.kind == OperandKind::Reg && a.reg == d {
            crate::compat::cpp_try!(self.emit2(mop, width, dst, b));
        } else if commutative && b.kind == OperandKind::Reg && b.reg == d {
            crate::compat::cpp_try!(self.emit2(mop, width, dst, a));
        } else {
            let mut independent = self.state_.level_ >= 1
                && mop == Op::Imul
                && b.kind == OperandKind::Imm
                && self.fits_imm32(&b)
                && (a.kind == OperandKind::Reg || (a.kind == OperandKind::Mem && width == kind));
            if independent {
                let mut odd = if b.imm > 0 { b.imm } else { 0 };
                while odd != 0 && odd & 1 == 0 {
                    odd >>= 1;
                }
                independent = !((width == TypeKind::I64
                    && (odd == 1 || odd == 3 || odd == 5 || odd == 9))
                    || ((width == TypeKind::U32 || width == TypeKind::I32) && odd == 1));
            }
            if independent {
                crate::compat::cpp_try!(self.emit3(Op::Imul, width, dst, a, b));
            } else {
                if a.kind == OperandKind::Mem {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Load,
                        if kind == TypeKind::Ptr {
                            TypeKind::Ptr
                        } else {
                            kind
                        },
                        dst,
                        a,
                    ));
                } else {
                    crate::compat::cpp_try!(self.load_into(d, a, TypeKind::I64));
                }
                crate::compat::cpp_try!(self.emit2(mop, width, dst, b));
            }
        }
        let no_wrap =
            self.state_.level_ >= 1 && inst.flags & IF_NO_WRAP.0 != 0 && width == TypeKind::I64;
        if narrow_integer(kind)
            && !fits_unnormalized_bits(self.state_.fits_[inst.result as usize] as u32, kind)
            && !no_wrap
        {
            if width != TypeKind::I64 {
                if kind == TypeKind::I32 {
                    crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
                }
            } else if !bitwise {
                crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            }
        }
        crate::compat::cpp_try!(self.finish_result(inst, d));

        Ok(())
    }
    fn prepare_binary_operands(
        &mut self,
        inst: &Instruction,
        kind: TypeKind,
        op: BinaryOp,
        mut a: Operand,
        mut b: Operand,
    ) -> Result<Option<(Operand, Operand)>, Error> {
        if self.state_.level_ >= 3
            && !self.state_.i386_
            && op == BinaryOp::Sub
            && a.kind == OperandKind::Imm
            && a.imm == 0
            && (kind == TypeKind::I64 || kind == TypeKind::I32 || kind == TypeKind::U32)
            && b.kind == OperandKind::Reg
            && self.dying_reg(inst.ops[1]) == b.reg
            && (self.state_.temps_[inst.result as usize].greg == kNoReg
                || self.state_.temps_[inst.result as usize].greg == b.reg)
        {
            let d = crate::compat::cpp_try!(self.result_reg(inst, b.reg, kNoReg, 0));
            if d != b.reg {
                crate::compat::cpp_try!(self.load_into(d, b, kind));
            }
            crate::compat::cpp_try!(self.emit1(
                Op::Neg,
                if kind == TypeKind::I64 {
                    TypeKind::Void
                } else {
                    kind
                },
                Operand::make_reg(d),
            ));
            crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
            self.finish_result(inst, d)?;
            return Ok(None);
        }
        if op == BinaryOp::Mul && self.state_.level_ >= 1 {
            let scale = self.state_.scale_of_[inst.result as usize];
            if scale != 0 {
                if a.kind == OperandKind::Imm {
                    std::mem::swap(&mut a, &mut b);
                }
                b = Operand::make_imm(b.imm / scale as i64, 0);
            }
        }
        if b.kind == OperandKind::Symbol {
            crate::compat::cpp_try!(self.load_into(self.state_.emit_scratch_, b, TypeKind::Ptr));
            b = Operand::make_reg(self.state_.emit_scratch_);
        }
        if a.kind == OperandKind::Symbol {
            crate::compat::cpp_try!(self.load_into(self.state_.select_scratch_, a, TypeKind::Ptr));
            a = Operand::make_reg(self.state_.select_scratch_);
        }
        if self.state_.level_ >= 1
            && op == BinaryOp::Mul
            && kind == TypeKind::I64
            && ((a.kind == OperandKind::Mem && b.kind == OperandKind::Imm && !self.fits_imm32(&b))
                || (b.kind == OperandKind::Mem
                    && a.kind == OperandKind::Imm
                    && !self.fits_imm32(&a)))
        {
            let memory = if a.kind == OperandKind::Mem { a } else { b };
            let factor = if a.kind == OperandKind::Imm { a } else { b };
            let planned = self.state_.temps_[inst.result as usize].greg;
            if planned == kNoReg || !memory.uses_reg(planned) {
                let d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    kNoReg,
                    kNoReg,
                    mem_regs(&memory)
                ));
                crate::compat::cpp_try!(self.load_into(d, factor, TypeKind::I64));
                crate::compat::cpp_try!(self.emit2(
                    Op::Imul,
                    TypeKind::I64,
                    Operand::make_reg(d),
                    memory
                ));
                self.finish_result(inst, d)?;
                return Ok(None);
            }
        }

        Ok(Some((a, b)))
    }

    pub fn emit_float_binary(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let kind = inst.r#type.kind();
            const OPS: [Op; 4] = [Op::FAdd, Op::FSub, Op::FMul, Op::FDiv];
            let sub = inst.sub as usize;
            if sub > BinaryOp::Div.0 as usize {
                return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                    c"unsupported floating binary operation",
                ))
                .into());
            }
            let a = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                inst.r#type,
                self.state_.select_scratch_,
            ));
            let b = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[1],
                inst.r#type,
                self.state_.emit_scratch_,
            ));
            if kind == TypeKind::F80 {
                let home = crate::compat::cpp_try!(self.memory_result(inst));
                crate::compat::cpp_try!(self.emit3(OPS[sub], kind, home, a, b));
                return Ok(());
            }
            let commutes = sub == 0 || sub == 2;
            let second = if !commutes && b.kind == OperandKind::Reg {
                1u32 << b.reg
            } else {
                0
            };
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[0]),
                if commutes {
                    self.dying_reg(inst.ops[1])
                } else {
                    kNoReg
                },
                second,
            ));
            crate::compat::cpp_try!(self.emit3(OPS[sub], kind, Operand::make_reg(d), a, b,));
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
    pub fn word_shift(&self, inst: &Instruction) -> bool {
        if self.state_.level_ < 1 || inst.op != Opcode::Binary {
            return false;
        }
        let kind = inst.r#type.kind();
        let op = BinaryOp(inst.sub);
        if (kind != TypeKind::U32 && kind != TypeKind::I32)
            || (op != BinaryOp::Shr
                && op != BinaryOp::UShr
                && !(op == BinaryOp::Shl && kind == TypeKind::U32))
        {
            return false;
        }
        let count = self.resolve(inst.ops[1]);
        count.kind == ValueKind::Integer
            && self.literal(count).high == 0
            && self.literal(count).low > 0
            && self.literal(count).low < 32
    }

    pub fn emit_shift(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let kind = inst.r#type.kind();
            let op = BinaryOp(inst.sub);
            let a = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                inst.r#type,
                self.state_.select_scratch_,
            ));
            let cv = self.resolve(inst.ops[1]);
            let mut count;
            if cv.kind == ValueKind::Integer {
                count = Operand::make_imm((self.literal(cv).low & 63) as i64, 0);
                if op == BinaryOp::Shl && self.state_.level_ >= 1 {
                    let scale = self.state_.scale_of_[inst.result as usize];
                    if scale != 0 {
                        count.imm -= log2_of(scale as u64) as i64;
                    }
                }
            } else {
                let c = crate::compat::cpp_try!(self.rm_operand(
                    inst.ops[1],
                    self.type_of(inst.ops[1]),
                    self.state_.emit_scratch_,
                ));
                crate::compat::cpp_try!(self.load_into(RCX, c, TypeKind::I64));
                count = Operand::make_reg(RCX);
            }
            let d = crate::compat::cpp_try!(self.result_reg(
                inst,
                self.dying_reg(inst.ops[0]),
                kNoReg,
                if count.kind == OperandKind::Imm {
                    0
                } else {
                    1u32 << RCX
                },
            ));
            let word = self.word_shift(inst);
            if a.kind == OperandKind::Mem {
                crate::compat::cpp_try!(self.emit2(
                    Op::Load,
                    if word {
                        TypeKind::U32
                    } else if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                    Operand::make_reg(d),
                    a,
                ));
            } else if word && a.kind == OperandKind::Reg && a.reg != d {
                crate::compat::cpp_try!(self.emit2(
                    Op::Zext,
                    TypeKind::U32,
                    Operand::make_reg(d),
                    a
                ));
            } else {
                crate::compat::cpp_try!(self.load_into(d, a, TypeKind::I64));
            }
            let dst = Operand::make_reg(d);
            if word {
                crate::compat::cpp_try!(self.emit2(
                    if op == BinaryOp::Shl {
                        Op::Shl
                    } else if op == BinaryOp::UShr {
                        Op::Shr
                    } else {
                        Op::Sar
                    },
                    TypeKind::U32,
                    dst,
                    count
                ));
                if kind == TypeKind::I32 && op == BinaryOp::Shr {
                    crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
                return Ok(());
            }
            let bounded_u32_count = if self.state_.level_ >= 1
                && kind == TypeKind::U32
                && op == BinaryOp::Shl
                && count.kind != OperandKind::Imm
                && cv.kind == ValueKind::Temp
                && cv.index >= self.body().parameter_count
            {
                let cdef = self.body().temps[cv.index as usize].def;
                if cdef != kNoId {
                    let ci = &self.body().instructions[cdef as usize];
                    if ci.op == Opcode::Binary && ci.ops[1].kind == ValueKind::Integer {
                        let lit = self.literal(ci.ops[1]);
                        lit.high == 0
                            && ((BinaryOp(ci.sub) == BinaryOp::And && lit.low <= 31)
                                || (BinaryOp(ci.sub) == BinaryOp::UMod
                                    && lit.low > 0
                                    && lit.low <= 32))
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else {
                false
            };
            let short_u32 = self.state_.level_ >= 1
                && kind == TypeKind::U32
                && ((count.kind == OperandKind::Imm && count.imm < 32) || bounded_u32_count);
            if short_u32 && op != BinaryOp::UShr {
                crate::compat::cpp_try!(self.emit2(
                    if op == BinaryOp::Shl {
                        Op::Shl
                    } else {
                        Op::Sar
                    },
                    TypeKind::U32,
                    dst,
                    count,
                ));
            } else if op == BinaryOp::Shl {
                crate::compat::cpp_try!(self.emit2(Op::Shl, TypeKind::I64, dst, count));
                if !fits_unnormalized_bits(self.state_.fits_[inst.result as usize] as u32, kind) {
                    crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
                }
            } else if op == BinaryOp::UShr {
                if signed_integer(kind) && kind != TypeKind::I64 {
                    crate::compat::cpp_try!(self.normalize(d, unsigned_of(kind)));
                }
                crate::compat::cpp_try!(self.emit2(Op::Shr, TypeKind::I64, dst, count));
                if signed_integer(kind) && kind != TypeKind::I64 {
                    crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
                }
            } else {
                let unsigned_kind = narrow_integer(kind) && !signed_integer(kind);
                if unsigned_kind {
                    crate::compat::cpp_try!(self.normalize(d, signed_of(kind)));
                }
                crate::compat::cpp_try!(self.emit2(Op::Sar, TypeKind::I64, dst, count));
                if unsigned_kind {
                    crate::compat::cpp_try!(self.normalize_result(inst, d, kind));
                }
            }
            crate::compat::cpp_try!(self.finish_result(inst, d));
        }
        Ok(())
    }
}

impl<'q> Selecting<'q> {
    pub fn emit_inst(&mut self, id: u32) -> Result<(), Error> {
        let inst = &self.body().instructions[id as usize];
        self.state_.position_ = self.state_.pos_[id as usize];
        self.state_.location_ = inst.location;
        if !Self::live_mark(self.state_.marks_[id as usize]) {
            return Ok(());
        }
        if inst.result != kNoId
            && self.state_.temps_[inst.result as usize].flags
                & (TF_ALIAS
                    | TF_DEAD
                    | TF_LAZY
                    | TF_FOLDED
                    | TF_FUSED
                    | TF_TESTED
                    | TF_ROTATED
                    | TF_RMW)
                != 0
            && inst.op != Opcode::AtomicCompareExchange
            && inst.op != Opcode::AtomicAddFetch
        {
            return Ok(());
        }
        let written_mask = self.state_.clobber_[id as usize] | self.state_.early_[id as usize];
        self.emit_inst_live(id, inst, written_mask)
    }

    pub(super) fn emit_inst_live(
        &mut self,
        id: u32,
        inst: &Instruction,
        written_mask: u32,
    ) -> Result<(), Error> {
        match inst.op {
            Opcode::Const | Opcode::Phi => {}
            Opcode::Copy => crate::compat::cpp_try!(self.emit_copy(inst)),
            Opcode::Addr => crate::compat::cpp_try!(self.emit_addr(inst)),
            Opcode::Load | Opcode::AtomicLoad => {
                if inst.op == Opcode::AtomicLoad && inst.r#type.kind() == TypeKind::I128 {
                    crate::compat::cpp_try!(self.emit_atomic(inst));
                } else {
                    crate::compat::cpp_try!(self.emit_load(inst));
                }
            }
            Opcode::Store => crate::compat::cpp_try!(self.emit_store(inst)),
            Opcode::Index => crate::compat::cpp_try!(self.emit_index(inst)),
            Opcode::Unary => crate::compat::cpp_try!(self.emit_unary(inst)),
            Opcode::Binary | Opcode::FenvBinary => {
                crate::compat::cpp_try!(self.emit_binary(inst))
            }
            Opcode::Compare | Opcode::FenvCompare | Opcode::FenvCompareSignal => {
                crate::compat::cpp_try!(self.emit_compare(inst))
            }
            Opcode::Select => crate::compat::cpp_try!(self.emit_select(inst)),
            Opcode::Convert | Opcode::FenvConvert => {
                crate::compat::cpp_try!(self.emit_convert(inst))
            }
            Opcode::Vector => crate::compat::cpp_try!(self.emit_vector(inst)),
            Opcode::FusedMultiplyAdd => self.emit_fused_multiply_add(inst)?,
            Opcode::Asm => crate::compat::cpp_try!(self.emit_assembly(id)),
            Opcode::Call => crate::compat::cpp_try!(self.emit_call(id)),
            Opcode::FrameAddress => {
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Ptr,
                    Operand::make_reg(d),
                    Operand::make_reg(RBP)
                ));
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            Opcode::CopyObject | Opcode::ZeroInit => {
                crate::compat::cpp_try!(self.emit_bulk(inst))
            }
            Opcode::AtomicStore
            | Opcode::AtomicAddFetch
            | Opcode::AtomicExchange
            | Opcode::AtomicCompareExchange
            | Opcode::AtomicThreadFence
            | Opcode::AtomicSignalFence => {
                crate::compat::cpp_try!(self.emit_atomic(inst))
            }
            Opcode::VaStart => crate::compat::cpp_try!(self.emit_va_start(inst)),
            Opcode::ReadMxcsr | Opcode::WriteMxcsr => {
                let home = Operand::make_frame(crate::compat::cpp_try!(self.frame_alloc(4, 4)));
                if inst.op == Opcode::WriteMxcsr {
                    let value = crate::compat::cpp_try!(self.reg_operand(
                        inst.ops[0],
                        Type::scalar(TypeKind::U32),
                        self.state_.select_scratch_,
                    ));
                    crate::compat::cpp_try!(self.emit2(Op::Store, TypeKind::U32, home, value));
                    crate::compat::cpp_try!(self.emit1(Op::WriteMxcsr, TypeKind::U32, home));
                } else {
                    crate::compat::cpp_try!(self.emit1(Op::ReadMxcsr, TypeKind::U32, home));
                    let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                    crate::compat::cpp_try!(self.load_into(d, home, TypeKind::U32));
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                }
            }
            Opcode::StackSave => {
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                crate::compat::cpp_try!(self.emit1(
                    Op::StackSave,
                    TypeKind::Ptr,
                    Operand::make_reg(d)
                ));
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            Opcode::StackRestore => {
                let mark = crate::compat::cpp_try!(self.reg_operand(
                    inst.ops[0],
                    Type::scalar(TypeKind::Ptr),
                    self.state_.select_scratch_,
                ));
                crate::compat::cpp_try!(self.emit1(Op::StackRestore, TypeKind::Void, mark));
            }
            Opcode::VaArg => {
                let list = crate::compat::cpp_try!(
                    self.address_operand(inst.ops[0], self.state_.select_scratch_)
                );
                if self.i386_pair(inst.r#type) {
                    let result = crate::compat::cpp_try!(self.memory_result(inst));
                    crate::compat::cpp_try!(self.emit2(
                        Op::VaArg,
                        inst.r#type.kind(),
                        result,
                        list
                    ));
                } else if self.state_.temps_[inst.result as usize].cls == VClass::Memory {
                    let classes = self.argument_facts(id, 0, None);
                    let bytes = crate::compat::cpp_try!(value_bytes(inst.r#type));
                    let part = if classes
                        == (super::lowir_types_h::OC_STATED.0 | super::lowir_types_h::EB_SSE.0)
                        && bytes <= 8
                    {
                        if bytes <= 4 {
                            TypeKind::F32
                        } else {
                            TypeKind::F64
                        }
                    } else if classes
                        == (super::lowir_types_h::OC_STATED.0
                            | super::lowir_types_h::EB_SSE.0
                            | (super::lowir_types_h::EB_SSEUP.0 << 2))
                        && bytes == 16
                    {
                        TypeKind::I128
                    } else {
                        TypeKind::Void
                    };
                    if part != TypeKind::Void {
                        let result = crate::compat::cpp_try!(self.memory_result(inst));
                        crate::compat::cpp_try!(self.emit2(Op::VaArg, part, result, list,));
                    } else {
                        crate::compat::cpp_try!(self.emit_va_arg_object(inst, classes, list));
                    }
                } else {
                    let d = crate::compat::cpp_try!(self.result_reg(
                        inst,
                        kNoReg,
                        kNoReg,
                        mem_regs(&list),
                    ));
                    crate::compat::cpp_try!(self.emit2(
                        Op::VaArg,
                        inst.r#type.kind(),
                        Operand::make_reg(d),
                        list,
                    ));
                    crate::compat::cpp_try!(self.finish_result(inst, d));
                }
            }
            Opcode::StackAlloc => {
                let mut size = crate::compat::cpp_try!(self.rm_operand(
                    inst.ops[0],
                    Type::scalar(TypeKind::I64),
                    self.state_.select_scratch_,
                ));
                if size.kind == OperandKind::Imm && (size.imm < 0 || size.imm > 0x7ffffff0) {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"constant stack_alloc size exceeds the native stack adjustment range",
                    ))
                    .into());
                }
                if size.kind != OperandKind::Imm && size.kind != OperandKind::Reg {
                    crate::compat::cpp_try!(self.load_into(
                        self.state_.select_scratch_,
                        size,
                        TypeKind::I64,
                    ));
                    size = Operand::make_reg(self.state_.select_scratch_);
                }
                let d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    kNoReg,
                    kNoReg,
                    mem_regs(&size) & self.state_.allocatable_gprs_,
                ));
                crate::compat::cpp_try!(self.emit2(
                    Op::StackAlloc,
                    TypeKind::Void,
                    Operand::make_reg(d),
                    size,
                ));
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            Opcode::Exception => {
                if self.state_.temps_[inst.result as usize].cls != VClass::Gpr {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"exception payload of a non-integer type is not supported",
                    ))
                    .into());
                }
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                if self.state_.eh_model_ == EhModel::Host {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Load,
                        inst.r#type.kind(),
                        Operand::make_reg(d),
                        Operand::make_frame(self.output().eh.slot),
                    ));
                } else {
                    crate::compat::cpp_try!(self.emit1(
                        Op::LoadException,
                        inst.r#type.kind(),
                        Operand::make_reg(d),
                    ));
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            Opcode::ExceptionSelector => {
                let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
                if self.state_.eh_model_ == EhModel::Host {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Load,
                        inst.r#type.kind(),
                        Operand::make_reg(d),
                        Operand::make_frame(self.output().eh.slot.wrapping_add(8)),
                    ));
                } else {
                    crate::compat::cpp_try!(self.emit1(
                        Op::LoadSelector,
                        inst.r#type.kind(),
                        Operand::make_reg(d),
                    ));
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            Opcode::EhTry
            | Opcode::EhCleanup
            | Opcode::EhEnd
            | Opcode::EhCatch
            | Opcode::EhFilter
            | Opcode::EhCatchAll => crate::compat::cpp_try!(self.emit_eh(id)),
            _ => crate::compat::cpp_try!(self.emit_terminator(id)),
        }
        self.state_.written_ |= written_mask;
        crate::compat::cpp_try!(self.release_dying(self.state_.position_));
        self.retire_dying();
        Ok(())
    }
}
