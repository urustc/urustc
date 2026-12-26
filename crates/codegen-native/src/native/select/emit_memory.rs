use super::allocation_cpp::Error;
use super::backend_error_h::BackendError;
use super::function_selector_h::Selecting;
use super::internal_error_h::InternalError;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_types_h::{BinaryOp, MemoryOrder, Opcode, TypeKind, UnaryOp, ValueKind};
use super::mir_h::*;
use super::selector_facts_h::{TF_DEAD, TF_FUSED, TF_STORED, TF_TESTED, VClass};
use super::type_kinds_h::register_bytes;

fn operand_regs(op: &Operand) -> u32 {
    let mut mask = 0;
    if op.kind == OperandKind::Reg && op.reg < 32 {
        mask |= 1u32 << op.reg;
    }
    if op.kind == OperandKind::Mem {
        if op.reg < 32 {
            mask |= 1u32 << op.reg;
        }
        if op.index != kNoReg {
            mask |= 1u32 << op.index;
        }
    }
    mask
}

fn bulk_address(mem: &Operand) -> Operand {
    if mem.kind == OperandKind::Mem
        && mem.index == kNoReg
        && mem.disp == 0
        && mem.symbol == kNoId
        && mem.reg < 32
    {
        return Operand::make_reg(mem.reg);
    }
    *mem
}

impl<'q> Selecting<'q> {
    pub fn emit_atomic(&mut self, inst: &Instruction) -> Result<(), Error> {
        let kind = inst.r#type.kind();
        match inst.op {
            Opcode::AtomicThreadFence => {
                if inst.order == MemoryOrder::SeqCst {
                    crate::compat::cpp_try!(self.emit(Op::Mfence, TypeKind::Void));
                }
                Ok(())
            }
            Opcode::AtomicSignalFence => Ok(()),
            Opcode::AtomicLoad => {
                self.state_.needs_scratch_area_ = true;
                let mem = crate::compat::cpp_try!(
                    self.address_operand(inst.ops[0], self.state_.select_scratch_)
                );
                let home = crate::compat::cpp_try!(self.memory_result(inst));
                let mir = crate::compat::cpp_try!(self.emit2(Op::Wide, TypeKind::I128, home, mem,));
                mir.sub = WideOp::Move.0;
                mir.flags |= MF_VOLATILE.0;
                Ok(())
            }
            Opcode::AtomicStore | Opcode::AtomicAddFetch | Opcode::AtomicExchange
                if kind == TypeKind::I128 =>
            {
                self.emit_wide_update(inst)
            }
            Opcode::AtomicStore => {
                let mem = crate::compat::cpp_try!(
                    self.address_operand(inst.ops[1], self.state_.select_scratch_)
                );
                let mut value = crate::compat::cpp_try!(self.rm_operand(
                    inst.ops[0],
                    inst.r#type,
                    self.state_.emit_scratch_,
                ));
                if inst.order == MemoryOrder::SeqCst
                    || value.kind == OperandKind::Mem
                    || value.kind == OperandKind::Symbol
                {
                    crate::compat::cpp_try!(self.load_into(
                        self.state_.emit_scratch_,
                        value,
                        if kind == TypeKind::Ptr {
                            TypeKind::Ptr
                        } else {
                            kind
                        },
                    ));
                    value = Operand::make_reg(self.state_.emit_scratch_);
                }
                crate::compat::cpp_try!(self.emit2(
                    if inst.order == MemoryOrder::SeqCst {
                        Op::Xchg
                    } else {
                        Op::Store
                    },
                    kind,
                    mem,
                    value,
                ))
                .flags |= MF_VOLATILE.0;
                Ok(())
            }
            Opcode::AtomicAddFetch | Opcode::AtomicExchange => {
                let mem = crate::compat::cpp_try!(
                    self.address_operand(inst.ops[0], self.state_.select_scratch_)
                );
                let mut value = crate::compat::cpp_try!(self.rm_operand(
                    inst.ops[1],
                    inst.r#type,
                    self.state_.emit_scratch_,
                ));
                if value.kind == OperandKind::Mem || value.kind == OperandKind::Symbol {
                    crate::compat::cpp_try!(self.load_into(
                        self.state_.emit_scratch_,
                        value,
                        if kind == TypeKind::Ptr {
                            TypeKind::Ptr
                        } else {
                            kind
                        },
                    ));
                    value = Operand::make_reg(self.state_.emit_scratch_);
                }
                if inst.op == Opcode::AtomicAddFetch && self.flag_result(inst) {
                    if value.kind == OperandKind::Imm
                        && register_bytes(kind) == 8
                        && value.imm != i64::from(value.imm as i32)
                    {
                        crate::compat::cpp_try!(self.load_into(
                            self.state_.emit_scratch_,
                            value,
                            kind
                        ));
                        value = Operand::make_reg(self.state_.emit_scratch_);
                    }
                    crate::compat::cpp_try!(self.emit2(Op::LockAdd, kind, mem, value));
                    return Ok(());
                }
                let d = crate::compat::cpp_try!(self.result_reg(
                    inst,
                    kNoReg,
                    kNoReg,
                    operand_regs(&mem) | operand_regs(&value),
                ));
                crate::compat::cpp_try!(self.load_into(d, value, TypeKind::I64));
                let dst = Operand::make_reg(d);
                if inst.op == Opcode::AtomicExchange {
                    crate::compat::cpp_try!(self.emit2(Op::Xchg, kind, mem, dst));
                    crate::compat::cpp_try!(self.normalize(d, kind));
                } else {
                    crate::compat::cpp_try!(self.emit2(Op::LockXadd, kind, mem, dst));
                    crate::compat::cpp_try!(self.normalize(d, kind));
                    let mut delta = value;
                    if value.kind == OperandKind::Reg && value.reg == d {
                        let s = if d == self.state_.emit_scratch_ {
                            self.state_.select_scratch_
                        } else {
                            self.state_.emit_scratch_
                        };
                        delta =
                            crate::compat::cpp_try!(self.rm_operand(inst.ops[1], inst.r#type, s,));
                        if delta.kind == OperandKind::Mem || delta.kind == OperandKind::Symbol {
                            crate::compat::cpp_try!(self.load_into(
                                s,
                                delta,
                                if kind == TypeKind::Ptr {
                                    TypeKind::Ptr
                                } else {
                                    kind
                                },
                            ));
                            delta = Operand::make_reg(s);
                        }
                    }
                    crate::compat::cpp_try!(self.emit2(Op::Add, TypeKind::I64, dst, delta,));
                    crate::compat::cpp_try!(self.normalize(d, kind));
                }
                crate::compat::cpp_try!(self.finish_result(inst, d));
                Ok(())
            }
            Opcode::AtomicCompareExchange => self.emit_compare_exchange(inst, kind),
            _ => Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"unsupported atomic operation",
                InternalError::kNoLocation,
            ))
            .into()),
        }
    }

    /// A 16-byte store, exchange or addition. Only `cmpxchg16b` writes sixteen
    /// bytes at once on the baseline processor, so each is a loop around it.
    fn emit_wide_update(&mut self, inst: &Instruction) -> Result<(), Error> {
        let store = inst.op == Opcode::AtomicStore;
        self.state_.needs_scratch_area_ = true;
        let mem =
            self.address_operand(inst.ops[usize::from(store)], self.state_.select_scratch_)?;
        let value = self.rm_operand(
            inst.ops[usize::from(!store)],
            inst.r#type,
            self.state_.emit_scratch_,
        )?;
        let mir = if store {
            self.emit2(Op::Wide, TypeKind::I128, mem, value)?
        } else {
            let home = self.memory_result(inst)?;
            self.emit3(Op::Wide, TypeKind::I128, home, mem, value)?
        };
        mir.sub = if inst.op == Opcode::AtomicAddFetch {
            WideOp::Add.0
        } else {
            WideOp::Move.0
        };
        mir.aux = u32::from(inst.op.0);
        mir.flags |= MF_VOLATILE.0;
        Ok(())
    }

    fn emit_compare_exchange(&mut self, inst: &Instruction, kind: TypeKind) -> Result<(), Error> {
        let target =
            crate::compat::cpp_try!(self.address_operand(inst.ops[0], self.state_.select_scratch_));
        let expected =
            crate::compat::cpp_try!(self.address_operand(inst.ops[1], self.state_.emit_scratch_));
        if kind == TypeKind::I128 {
            self.state_.needs_scratch_area_ = true;
            let desired = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[2],
                inst.r#type,
                self.state_.select_scratch_,
            ));
            let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
            crate::compat::cpp_try!(self.emit3(
                Op::LockCmpxchg16b,
                kind,
                target,
                expected,
                desired,
            ))
            .aux = u32::from(d);
            crate::compat::cpp_try!(self.finish_result(inst, d));
            return Ok(());
        }
        let desired_value = self.resolve(inst.ops[2]);
        let slot_address = desired_value.kind == ValueKind::Slot;
        let mut borrowed = kNoReg;
        let mut borrowed_home = 0;
        let mut desired = if slot_address {
            self.frame_home_operand(self.state_.slot_offset_[desired_value.index as usize], 0)
        } else {
            crate::compat::cpp_try!(self.rm_operand(inst.ops[2], inst.r#type, kNoReg,))
        };
        if desired.kind != OperandKind::Reg {
            let busy = self.state_.occupied_
                | self.state_.pinned_
                | operand_regs(&target)
                | operand_regs(&expected)
                | (1u32 << RAX)
                | reserved_gprs(self.output());
            let mut free = self.state_.allocatable_gprs_ & !busy;
            if free == 0 {
                free = ((1u32 << self.state_.select_scratch_)
                    | (1u32 << self.state_.emit_scratch_))
                    & !busy;
            }
            if free == 0 {
                let spare = self.state_.allocatable_gprs_
                    & !(operand_regs(&target)
                        | operand_regs(&expected)
                        | (1u32 << RAX)
                        | reserved_gprs(self.output()));
                if spare == 0 {
                    return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                        c"no register for atomic compare-exchange",
                        InternalError::kNoLocation,
                    ))
                    .into());
                }
                borrowed = spare.trailing_zeros() as Reg;
                borrowed_home = crate::compat::cpp_try!(self.frame_alloc(8, 8));
                crate::compat::cpp_try!(self.emit2(
                    Op::Store,
                    TypeKind::I64,
                    Operand::make_frame(borrowed_home),
                    Operand::make_reg(borrowed),
                ));
                free = 1u32 << borrowed;
            }
            let r = free.trailing_zeros() as Reg;
            if self.state_.callee_saved_gprs_ & (1u32 << r) != 0 {
                self.state_.used_callee_saved_ |= 1u32 << r;
            }
            self.state_.written_ |= 1u32 << r;
            if slot_address {
                crate::compat::cpp_try!(self.emit2(
                    Op::Lea,
                    TypeKind::Void,
                    Operand::make_reg(r),
                    desired,
                ));
            } else if desired.kind == OperandKind::Mem && desired_value.kind == ValueKind::Temp {
                crate::compat::cpp_try!(
                    self.load_into(
                        r,
                        desired,
                        (&self.body().temps)[desired_value.index as usize]
                            .r#type
                            .kind(),
                    )
                );
            } else {
                crate::compat::cpp_try!(self.load_into(
                    r,
                    desired,
                    if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                ));
            }
            desired = Operand::make_reg(r);
        }
        let mut known = Operand::make_imm(0, 0);
        if crate::compat::cpp_try!(self.expected_literal(inst, &mut known)) {
            crate::compat::cpp_try!(self.emit2(
                Op::Mov,
                TypeKind::Void,
                Operand::make_reg(RAX),
                known
            ));
        } else {
            crate::compat::cpp_try!(self.emit2(Op::Load, kind, Operand::make_reg(RAX), expected));
        }
        crate::compat::cpp_try!(self.emit2(Op::LockCmpxchg, kind, target, desired,));
        crate::compat::cpp_try!(self.emit2(Op::Store, kind, expected, Operand::make_reg(RAX),));
        if borrowed != kNoReg {
            crate::compat::cpp_try!(self.emit2(
                Op::Load,
                TypeKind::I64,
                Operand::make_reg(borrowed),
                Operand::make_frame(borrowed_home),
            ));
        }
        if self.flag_result(inst) {
            return Ok(());
        }
        let d = crate::compat::cpp_try!(self.result_reg(inst, kNoReg, kNoReg, 0));
        crate::compat::cpp_try!(self.emit1(Op::Setcc, TypeKind::Void, Operand::make_reg(d),)).sub =
            CC_E.0;
        crate::compat::cpp_try!(self.emit2(
            Op::Movzx,
            TypeKind::Void,
            Operand::make_reg(d),
            Operand::make_reg(d),
        ));
        crate::compat::cpp_try!(self.finish_result(inst, d));
        Ok(())
    }

    pub fn emit_bulk(&mut self, inst: &Instruction) -> Result<(), Error> {
        let bytes = inst.immediate as u32;
        let align = 1u32 << inst.sub;
        {
            if inst.op == Opcode::ZeroInit {
                let dst = bulk_address(&crate::compat::cpp_try!(
                    self.address_operand(inst.ops[0], self.state_.select_scratch_)
                ));
                let mir = crate::compat::cpp_try!(self.emit1(Op::ZeroBytes, TypeKind::Void, dst,));
                mir.aux = bytes;
                mir.aux2 = align;
                return Ok(());
            }
            let src_value = self.resolve(inst.ops[0]);
            if src_value.kind == ValueKind::Temp
                && self.state_.temps_[src_value.index as usize].flags & TF_STORED != 0
            {
                return Ok(());
            }
            let src = if src_value.kind == ValueKind::Temp
                && self.state_.temps_[src_value.index as usize].cls == VClass::Memory
            {
                crate::compat::cpp_try!(self.temp_location_default(src_value.index))
            } else {
                bulk_address(&crate::compat::cpp_try!(
                    self.address_operand(inst.ops[0], self.state_.emit_scratch_)
                ))
            };
            let dst = bulk_address(&crate::compat::cpp_try!(
                self.address_operand(inst.ops[1], self.state_.select_scratch_)
            ));
            if src.kind == OperandKind::Mem
                && src.index == kNoReg
                && (src.reg == kFrame || (src.reg == R12 && self.output().aligned_base != 0))
                && src == dst
            {
                return Ok(());
            }
            let mir = crate::compat::cpp_try!(self.emit2(Op::CopyBytes, TypeKind::Void, dst, src,));
            mir.aux = bytes;
            mir.aux2 = align;
        }
        Ok(())
    }

    pub fn emit_wide(&mut self, inst: &Instruction) -> Result<(), Error> {
        let op;
        if inst.op == Opcode::Unary {
            let u = UnaryOp(inst.sub);
            if u == UnaryOp::Neg {
                op = WideOp::Neg;
            } else if u == UnaryOp::BitNot {
                op = WideOp::Not;
            } else {
                return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                    c"unsupported i128 unary operation",
                ))
                .into());
            }
        } else {
            op = match BinaryOp(inst.sub) {
                BinaryOp::Add => WideOp::Add,
                BinaryOp::Sub => WideOp::Sub,
                BinaryOp::Mul => WideOp::Mul,
                BinaryOp::And => WideOp::And,
                BinaryOp::Or => WideOp::Or,
                BinaryOp::Xor => WideOp::Xor,
                BinaryOp::Shl => WideOp::Shl,
                BinaryOp::Shr => WideOp::Sar,
                BinaryOp::UShr => WideOp::Shr,
                BinaryOp::Div => WideOp::Div,
                BinaryOp::UDiv => WideOp::UDiv,
                BinaryOp::Mod => WideOp::Mod,
                BinaryOp::UMod => WideOp::UMod,
                _ => {
                    return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                        c"unsupported i128 binary operation",
                        InternalError::kNoLocation,
                    ))
                    .into());
                }
            };
        }
        {
            let a = crate::compat::cpp_try!(self.rm_operand(
                inst.ops[0],
                inst.r#type,
                self.state_.select_scratch_,
            ));
            let mut b = Operand::default();
            if inst.op == Opcode::Binary {
                if op == WideOp::Shl || op == WideOp::Shr || op == WideOp::Sar {
                    let count = self.resolve(inst.ops[1]);
                    if count.kind == ValueKind::Integer {
                        b = Operand::make_imm((self.literal(count).low & 127) as i64, 0);
                    } else {
                        let ct = self.type_of(inst.ops[1]);
                        let c = crate::compat::cpp_try!(self.rm_operand(
                            inst.ops[1],
                            ct,
                            self.state_.emit_scratch_,
                        ));
                        crate::compat::cpp_try!(self.load_into(
                            RCX,
                            c,
                            if ct.kind() == TypeKind::I128 {
                                TypeKind::I64
                            } else {
                                ct.kind()
                            },
                        ));
                        b = Operand::make_reg(RCX);
                    }
                } else {
                    b = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[1],
                        inst.r#type,
                        self.state_.emit_scratch_,
                    ));
                }
            }
            let home = crate::compat::cpp_try!(self.memory_result(inst));
            let mir = crate::compat::cpp_try!(self.emit3(Op::Wide, TypeKind::I128, home, a, b));
            mir.sub = op.0;
            if inst.op == Opcode::Unary {
                mir.nops = 2;
            }
        }
        Ok(())
    }
}

impl<'q> Selecting<'q> {
    pub fn flag_result(&self, inst: &Instruction) -> bool {
        let t = &self.state_.temps_[inst.result as usize];
        t.flags & (TF_FUSED | TF_TESTED) != 0
            || (self.state_.level_ >= 1
                && inst.op == Opcode::AtomicAddFetch
                && t.uses == 0
                && inst.r#type.kind() != TypeKind::I128)
    }

    pub fn expected_literal(&self, inst: &Instruction, value: &mut Operand) -> Result<bool, Error> {
        {
            let body = self.body();
            if self.state_.level_ < 1 {
                return Ok(false);
            }
            let slot_of = |v: Value| {
                let v = self.resolve(v);
                if v.kind == ValueKind::Slot {
                    return v.index;
                }
                if v.kind != ValueKind::Temp || body.temps[v.index as usize].def == kNoId {
                    return kNoId;
                }
                let address = &body.instructions[body.temps[v.index as usize].def as usize];
                if address.op == Opcode::Addr && address.ops[0].kind == ValueKind::Slot {
                    address.ops[0].index
                } else {
                    kNoId
                }
            };
            let slot = slot_of(inst.ops[1]);
            if slot == kNoId {
                return Ok(false);
            }
            let own = body.temps[inst.result as usize].def;
            let mut prior = None;
            let mut i =
                body.blocks[self.state_.blocks_[self.state_.block_ as usize].id as usize].first;
            while i != kNoId && i != own {
                let step = &body.instructions[i as usize];
                let computed = step.op == Opcode::Addr
                    || step.op == Opcode::Index
                    || step.op == Opcode::Copy
                    || step.op == Opcode::Const
                    || step.op == Opcode::Convert
                    || step.op == Opcode::Binary
                    || step.op == Opcode::Unary
                    || step.op == Opcode::Compare
                    || step.op == Opcode::Select;
                if step.op == Opcode::Store {
                    prior = Some(step);
                } else if !computed || step.r#type.is_object() {
                    prior = None;
                }
                i = step.next;
            }
            let Some(prior) = prior else {
                return Ok(false);
            };
            if prior.flags & super::lowir_model_h::IF_VOLATILE.0 != 0
                || !prior.r#type.is_integer()
                || crate::compat::cpp_try!(super::call_abi_cpp::value_bytes(prior.r#type))
                    != crate::compat::cpp_try!(super::call_abi_cpp::value_bytes(inst.r#type))
                || slot_of(prior.ops[1]) != slot
            {
                return Ok(false);
            }
            let stored = self.resolve(prior.ops[0]);
            if stored.kind != ValueKind::Integer {
                return Ok(false);
            }
            *value = crate::compat::cpp_try!(self.imm_for(stored, prior.r#type));
            Ok(value.kind == OperandKind::Imm)
        }
    }

    pub fn fixed_memcpy_bytes(
        &self,
        inst: &Instruction,
        callee: Value,
        sig: &super::lowir_program_h::Signature,
    ) -> u32 {
        {
            let program = self.program();
            if callee.kind != ValueKind::Symbol
                || inst.extra_count != 3
                || sig.parameter_count != 3
                || !sig.result.is_pointer()
                || sig.boundary.arity == super::ir_symbol_model_h::CAM_VARIADIC
                || !program.memcpy_function(callee.index)
            {
                return kNoId;
            }
            let params = program.parameter_list(sig);
            if !super::machine_builtin_contract_h::valid_builtin_boundary(
                sig,
                params,
                inst.extra_count,
                super::lowir_model_h::storage_bytes(program.pointer_type()) as u32,
                super::machine_builtin_contract_h::BuiltinContract::Copy,
            ) {
                return kNoId;
            }
            if !params[0].r#type.is_pointer()
                || !params[1].r#type.is_pointer()
                || params[2].r#type.kind() != TypeKind::I64
                || params[0].metadata.pass != super::ir_symbol_model_h::PPM_DIRECT
                || params[1].metadata.pass != super::ir_symbol_model_h::PPM_DIRECT
                || params[2].metadata.pass != super::ir_symbol_model_h::PPM_DIRECT
            {
                return kNoId;
            }
            let bytes =
                self.resolve((&self.body().operands)[inst.extra_first.wrapping_add(2) as usize]);
            if bytes.kind != ValueKind::Integer
                || self.literal(bytes).high != 0
                || self.literal(bytes).low > 32
            {
                return kNoId;
            }
            self.literal(bytes).low as u32
        }
    }

    pub fn unused_fixed_memcpy_bytes(&self, inst: &Instruction) -> u32 {
        if inst.result != kNoId
            && self.state_.temps_[inst.result as usize].flags & TF_DEAD == 0
            && self.state_.temps_[inst.result as usize].uses != 0
        {
            return kNoId;
        }
        match self.program().call_signature(inst) {
            None => kNoId,
            Some(sig) => self.fixed_memcpy_bytes(inst, self.resolve(inst.ops[0]), sig),
        }
    }

    pub fn emit_unused_fixed_memcpy(&mut self, inst: &Instruction) -> Result<bool, Error> {
        {
            let bytes = self.unused_fixed_memcpy_bytes(inst);
            if bytes == kNoId {
                return Ok(false);
            }
            if bytes != 0 {
                let src = crate::compat::cpp_try!(self.address_operand(
                    (&self.body().operands)[inst.extra_first.wrapping_add(1) as usize],
                    self.state_.emit_scratch_
                ));
                let dst = crate::compat::cpp_try!(self.address_operand(
                    (&self.body().operands)[inst.extra_first as usize],
                    self.state_.select_scratch_
                ));
                let copy =
                    crate::compat::cpp_try!(self.emit2(Op::CopyBytes, TypeKind::Void, dst, src));
                copy.aux = bytes;
                copy.aux2 = 1;
            }
            Ok(true)
        }
    }

    pub fn emit_fixed_memcpy(
        &mut self,
        inst: &Instruction,
        callee: Value,
        sig: &super::lowir_program_h::Signature,
        layout_index: u32,
    ) -> Result<bool, Error> {
        {
            let (stack_bytes, stack_align) = {
                let layout = self.state_.call_layouts_.at(layout_index);
                (layout.stack_bytes, layout.stack_align)
            };
            let bytes = self.fixed_memcpy_bytes(inst, callee, sig);
            if bytes == kNoId || stack_bytes != 0 || stack_align > 16 {
                return Ok(false);
            }
            let copy = crate::compat::cpp_try!(self.emit2(
                Op::CopyBytes,
                TypeKind::Void,
                Operand::make_reg(RDI),
                Operand::make_reg(RSI)
            ));
            copy.aux = bytes;
            copy.aux2 = 1;
            if inst.result != kNoId
                && self.state_.temps_[inst.result as usize].flags & TF_DEAD == 0
                && self.state_.temps_[inst.result as usize].uses != 0
            {
                let d = crate::compat::cpp_try!(self.result_reg(inst, RDI, kNoReg, 0));
                crate::compat::cpp_try!(self.load_into(d, Operand::make_reg(RDI), TypeKind::Ptr));
                crate::compat::cpp_try!(self.finish_result(inst, d));
            }
            Ok(true)
        }
    }
}
