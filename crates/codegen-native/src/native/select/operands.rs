use super::allocation_cpp::Error;
use super::backend_error_h::BackendError;
use super::call_abi_cpp::value_bytes;
use super::function_selector_h::Selecting;
use super::internal_error_h::InternalError;
use super::ir_symbol_model_h::{
    GSM_THREAD_LOCAL, SBM_DEFAULT, SBM_INTERNAL, SBM_WEAK, SF_REPLACEABLE,
};
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_literals_h::{float_literal, float_value};
use super::lowir_program_h::{Program, SymbolKind, is_function_kind, is_global_kind};
use super::lowir_types_h::{Type, TypeKind, ValueKind, VectorOp};
use super::machine_parallel_register_moves_h::{
    ScalarTransfer, kSmallTransfers, kTransferSaved, parallel_scalar_transfers,
};
use super::mir_h::*;
use super::selector_facts_h::*;
use super::selector_state_h::SelectorState;
use super::type_kinds_h::{log2_of, register_bytes, signed_integer};
use crate::compat::long_double::LongDouble;
use crate::compat::{BadAlloc, heap, sort, vector};
impl<'q> Selecting<'q> {
    pub fn imm_for(&self, value: Value, ty: Type) -> Result<Operand, BadAlloc> {
        let bits = self.literal(value);
        if ty.is_float() {
            if value.kind == ValueKind::Float && value.float_kind == ty.kind() {
                return Ok(Operand::make_fimm(ty.kind(), &bits));
            }
            let v = if value.kind == ValueKind::Float {
                crate::compat::cpp_try!(float_value(value.float_kind, &bits))
            } else {
                LongDouble::from_signed(bits.low as i64)
            };
            return Ok(Operand::make_fimm(
                ty.kind(),
                &crate::compat::cpp_try!(float_literal(ty.kind(), v)),
            ));
        }
        if value.kind == ValueKind::Float {
            return Ok(Operand::make_imm(bits.low as i64, bits.high as i64));
        }
        let mut low = bits.low as i64;
        let mut high = bits.high as i64;
        match ty.kind() {
            TypeKind::I1 => low &= 1,
            TypeKind::I8 => low = low as i8 as i64,
            TypeKind::U8 => low &= 0xff,
            TypeKind::I16 => low = low as i16 as i64,
            TypeKind::U16 => low &= 0xffff,
            TypeKind::I32 => low = low as i32 as i64,
            TypeKind::U32 => low &= 0xffffffff,
            _ => {}
        }
        if ty.kind() != TypeKind::I128 {
            high = if low < 0 { -1 } else { 0 };
        }
        Ok(Operand::make_imm(low, high))
    }
    pub fn fits_imm32(&self, op: &Operand) -> bool {
        op.kind == OperandKind::Imm && op.imm >= i32::MIN as i64 && op.imm <= i32::MAX as i64
    }
    pub fn symbol_access(&self, symbol: u32) -> SymbolAccess {
        if self.state_.eh_model_ != EhModel::Host {
            return SymbolAccess::Direct;
        }
        let program = self.program();
        let host = host_symbol_access(
            program,
            symbol,
            self.state_.position_independent_,
            self.state_.kernel_model_,
        );
        if self.state_.tls_descriptors_ && host.is_thread_local() {
            return SymbolAccess::TlsDescriptor;
        }
        if !self.state_.i386_ || host.is_thread_local() {
            return host;
        }
        if !self.state_.position_independent_ {
            return SymbolAccess::Direct;
        }
        if host == SymbolAccess::Got {
            return host;
        }
        let target = &program.symbols[symbol as usize];
        if is_function_kind(target.kind)
            && target.metadata.facts.binding != SBM_INTERNAL
            && !program.has_local_elf_visibility(symbol)
        {
            return SymbolAccess::Got;
        }
        SymbolAccess::PcRelative
    }
}
pub fn host_symbol_access(
    program: &Program,
    symbol: u32,
    position_independent: bool,
    kernel_model: bool,
) -> SymbolAccess {
    let s = &program.symbols[symbol as usize];
    let mut binding = s.metadata.facts.binding.0;
    let mut storage = s.metadata.facts.storage.0;
    let mut defined = s.kind == SymbolKind::GlobalDefinition;
    if s.kind == SymbolKind::Unresolved {
        binding = program.forward_binding(symbol);
        storage = program.forward_storage(symbol);
        defined = program.forward_defined(symbol);
        if binding == SBM_DEFAULT.0 {
            return SymbolAccess::Direct;
        }
    } else if !is_global_kind(s.kind) {
        return SymbolAccess::Direct;
    }
    if storage == GSM_THREAD_LOCAL.0 {
        return if defined && !position_independent {
            SymbolAccess::TlsLocal
        } else {
            SymbolAccess::TlsInitial
        };
    }
    if kernel_model
        || (s.metadata.facts.visibility != super::ir_symbol_model_h::SV_DEFAULT
            && program.has_local_elf_visibility(symbol))
    {
        return SymbolAccess::Direct;
    }
    if if defined {
        (position_independent && binding != SBM_INTERNAL.0)
            || (binding == SBM_WEAK.0 && s.metadata.facts.flags & SF_REPLACEABLE.0 != 0)
    } else {
        binding != SBM_INTERNAL.0
    } {
        return SymbolAccess::Got;
    }
    SymbolAccess::Direct
}

pub fn operand_equal(a: &Operand, b: &Operand) -> bool {
    if a.kind != b.kind {
        return false;
    }
    match a.kind {
        OperandKind::None => true,
        OperandKind::Reg => a.reg == b.reg,
        OperandKind::Imm | OperandKind::FImm => {
            a.imm == b.imm && a.imm_high == b.imm_high && a.r#type == b.r#type
        }
        OperandKind::Mem => {
            a.reg == b.reg
                && a.index == b.index
                && a.scale == b.scale
                && a.disp == b.disp
                && a.symbol == b.symbol
        }
        OperandKind::Symbol => a.symbol == b.symbol && a.disp == b.disp,
        OperandKind::Label => a.symbol == b.symbol,
        _ => false,
    }
}

impl<'q> Selecting<'q> {
    pub fn emit(&mut self, op: Op, ty: TypeKind) -> Result<&mut Inst, Error> {
        {
            let location = self.state_.location_;
            let out = self.out();
            // Inst() value-initializes the opcode, as Inst::default() does.
            let inst = Inst::default();
            crate::compat::cpp_try!(vector::push(&mut out.insts, inst));
            let inst = out.insts.last_mut().unwrap();
            inst.op = op;
            inst.r#type = ty;
            inst.location = location;
            Ok(inst)
        }
    }
    pub fn emit1(&mut self, op: Op, ty: TypeKind, a: Operand) -> Result<&mut Inst, Error> {
        let inst = crate::compat::cpp_try!(self.emit(op, ty));
        inst.ops[0] = a;
        inst.nops = 1;
        Ok(inst)
    }
    pub fn emit2(
        &mut self,
        op: Op,
        ty: TypeKind,
        a: Operand,
        b: Operand,
    ) -> Result<&mut Inst, Error> {
        let inst = crate::compat::cpp_try!(self.emit(op, ty));
        inst.ops[0] = a;
        inst.ops[1] = b;
        inst.nops = 2;
        Ok(inst)
    }
    pub fn emit3(
        &mut self,
        op: Op,
        ty: TypeKind,
        a: Operand,
        b: Operand,
        c: Operand,
    ) -> Result<&mut Inst, Error> {
        let inst = crate::compat::cpp_try!(self.emit(op, ty));
        inst.ops[0] = a;
        inst.ops[1] = b;
        inst.ops[2] = c;
        inst.nops = 3;
        Ok(inst)
    }
    pub fn begin_mir_block(
        &mut self,
        name: u32,
        edge_from: u32,
        edge_to: u32,
    ) -> Result<(), Error> {
        {
            let out = self.out();
            let block = Block {
                name,
                edge_from,
                edge_to,
                first: out.insts.len() as u32,
                count: 0,
                landing: false,
                fallen_into: false,
                r#loop: false,
                counted: false,
            };
            crate::compat::cpp_try!(vector::push(&mut out.blocks, block));
        }
        Ok(())
    }
    pub fn end_mir_block(&mut self) {
        {
            let out = self.out();
            let block = out.blocks.last_mut().unwrap();
            block.count = (out.insts.len() as u32).wrapping_sub(block.first);
        }
    }
    pub fn memory_value_operand(&mut self, value: Value, ty: Type) -> Result<Operand, Error> {
        match value.kind {
            ValueKind::Slot => {
                Ok(self.frame_home_operand(self.state_.slot_offset_[value.index as usize], 0))
            }
            ValueKind::Temp => self.temp_location_default(value.index),
            ValueKind::Integer | ValueKind::Float => {
                Ok(crate::compat::cpp_try!(self.imm_for(value, ty)))
            }
            // A pointer's symbol is its address (an assembly register that
            // holds a global's).
            ValueKind::Symbol if ty.is_pointer() => Ok(self.symbol_operand(value.index, 0)),
            _ => Err(crate::compat::cpp_try!(BackendError::from_cstr(
                c"operand requires a numeric literal, not a storage location or symbol",
            ))
            .into()),
        }
    }
    pub fn temp_location(&mut self, temp: u32, scratch: Reg) -> Result<Operand, Error> {
        {
            let t = self.state_.temps_[temp as usize];
            if t.reg != kNoReg {
                return Ok(Operand::make_reg(t.reg));
            }
            if self.state_.precise_globals_ && t.greg != kNoReg {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"function-level value read where it is not bound",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            if t.flags & TF_FOLDED != 0 {
                let body = self.body();
                let load = &body.instructions[body.temps[temp as usize].def as usize];
                return self.address_operand(
                    load.ops[0],
                    if scratch == kNoReg {
                        self.state_.select_scratch_
                    } else {
                        scratch
                    },
                );
            }
            if t.home != 0 {
                return Ok(self.frame_home_operand(t.home, 0));
            }
            if t.flags & TF_PINNED != 0 {
                return Ok(Operand::make_reg(t.reg));
            }
            if t.flags & (TF_DEFINED | TF_LAZY) == TF_DEFINED {
                let home = crate::compat::cpp_try!(self.home_of(temp));
                return Ok(self.frame_home_operand(home, 0));
            }
            Ok(Operand::make_imm(0, 0))
        }
    }
    pub fn temp_reg_or_load(&mut self, temp: u32, scratch: Reg) -> Result<Reg, Error> {
        {
            let loc = crate::compat::cpp_try!(self.temp_location(temp, scratch));
            if loc.kind == OperandKind::Reg {
                return Ok(loc.reg);
            }
            crate::compat::cpp_try!(self.load_into(
                scratch,
                loc,
                (&self.body().temps)[temp as usize].r#type.kind(),
            ));
            Ok(scratch)
        }
    }
    pub fn load_into(&mut self, dst: Reg, src: Operand, ty: TypeKind) -> Result<(), Error> {
        let xmm = is_xmm(dst);
        match src.kind {
            OperandKind::Reg => {
                if src.reg != dst {
                    let floating = xmm || is_xmm(src.reg);
                    crate::compat::cpp_try!(self.emit2(
                        if floating { Op::FMov } else { Op::Mov },
                        if floating { ty } else { TypeKind::Void },
                        Operand::make_reg(dst),
                        src,
                    ));
                }
            }
            OperandKind::Imm => {
                if ty == TypeKind::V128 {
                    crate::compat::cpp_try!(self.emit1(Op::Vector, ty, Operand::make_reg(dst),))
                        .sub = VectorOp::Pzero.0;
                } else {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Mov,
                        TypeKind::Void,
                        Operand::make_reg(dst),
                        src,
                    ));
                }
            }
            OperandKind::FImm => {
                crate::compat::cpp_try!(self.emit2(
                    Op::FMov,
                    src.r#type,
                    Operand::make_reg(dst),
                    src,
                ));
            }
            OperandKind::Mem => {
                crate::compat::cpp_try!(self.emit2(
                    if xmm { Op::FMov } else { Op::Load },
                    ty,
                    Operand::make_reg(dst),
                    src,
                ));
            }
            OperandKind::Symbol => {
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    Operand::make_reg(dst),
                    src,
                ));
            }
            _ => {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"unsupported operand transfer",
                    InternalError::kNoLocation,
                ))
                .into());
            }
        }
        Ok(())
    }
    pub fn symbol_operand(&self, symbol: u32, addend: i32) -> Operand {
        {
            let mut op = Operand::make_symbol(symbol, addend);
            op.access = self.symbol_access(symbol);
            if !self.state_.i386_
                && addend != 0
                && self.state_.eh_model_ == EhModel::Host
                && op.access == SymbolAccess::Direct
                && !self.state_.kernel_model_
                && !self.program().has_local_elf_visibility(symbol)
            {
                let program = self.program();
                let target = &program.symbols[symbol as usize];
                let pending = target.kind == SymbolKind::Unresolved
                    && program.forward_binding(symbol) == SBM_DEFAULT.0;
                if pending
                    || (is_function_kind(target.kind)
                        && target.metadata.facts.binding.0 != SBM_INTERNAL.0
                        && target.metadata.tls_for == kNoId)
                {
                    op.access = SymbolAccess::Got;
                }
            }
            op
        }
    }
    pub fn symbol_memory(
        &mut self,
        symbol: u32,
        addend: i32,
        scratch: Reg,
    ) -> Result<Operand, Error> {
        {
            if self.symbol_access(symbol) == SymbolAccess::Direct {
                return Ok(Operand::make_symbol_mem(symbol, addend));
            }
            if scratch == kNoReg {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"a GOT-addressed object without a scratch register",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            let symbol = self.symbol_operand(symbol, 0);
            crate::compat::cpp_try!(self.emit2(
                Op::Mov,
                TypeKind::Void,
                Operand::make_reg(scratch),
                symbol,
            ));
            Ok(Operand::make_mem(scratch, addend, kNoReg, 1))
        }
    }
    pub fn rm_operand(&mut self, value: Value, ty: Type, scratch: Reg) -> Result<Operand, Error> {
        let value = self.resolve(value);
        match value.kind {
            ValueKind::Integer | ValueKind::Float => {
                Ok(crate::compat::cpp_try!(self.imm_for(value, ty)))
            }
            ValueKind::Temp => {
                let t = self.state_.temps_[value.index as usize];
                if t.flags & TF_LAZY != 0 && t.reg == kNoReg {
                    let expr = self.state_.addrs_[t.addr as usize];
                    crate::compat::cpp_try!(self.materialize_address(scratch, expr, false));
                    return Ok(Operand::make_reg(scratch));
                }
                let loc = crate::compat::cpp_try!(self.temp_location(value.index, scratch));
                let own = (&self.body().temps)[value.index as usize].r#type;
                if loc.kind == OperandKind::Mem
                    && t.cls == VClass::Gpr
                    && crate::compat::cpp_try!(value_bytes(own))
                        != crate::compat::cpp_try!(value_bytes(ty))
                    && scratch != kNoReg
                {
                    crate::compat::cpp_try!(self.load_into(
                        scratch,
                        loc,
                        if own.is_pointer() {
                            TypeKind::Ptr
                        } else {
                            own.kind()
                        },
                    ));
                    return Ok(Operand::make_reg(scratch));
                }
                Ok(loc)
            }
            ValueKind::Symbol => {
                if ty.is_float() {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"floating value requires a numeric value or storage operand",
                    ))
                    .into());
                }
                if ty.kind() == TypeKind::I128 {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(c"i128 value requires numeric bits or stored contents, not a symbol address")).into());
                }
                Ok(self.symbol_operand(value.index, 0))
            }
            ValueKind::Slot => {
                Ok(self.frame_home_operand(self.state_.slot_offset_[value.index as usize], 0))
            }
            _ => Err(crate::compat::cpp_try!(InternalError::from_cstr(
                c"unsupported operand",
                InternalError::kNoLocation,
            ))
            .into()),
        }
    }
    pub fn reg_operand(&mut self, value: Value, ty: Type, scratch: Reg) -> Result<Operand, Error> {
        {
            let op = crate::compat::cpp_try!(self.rm_operand(value, ty, scratch));
            if op.kind == OperandKind::Reg {
                return Ok(op);
            }
            crate::compat::cpp_try!(self.load_into(
                scratch,
                op,
                if ty.is_pointer() {
                    TypeKind::Ptr
                } else {
                    ty.kind()
                },
            ));
            Ok(Operand::make_reg(scratch))
        }
    }
    pub fn frame_home_operand(&self, home: i32, displacement: i64) -> Operand {
        let out = self.output();
        // Select the base from the allocation's home before a folded offset
        // can place the effective address in the other region.
        if super::mir_h::in_aligned_region(out, home) {
            return Operand::make_mem(
                R12,
                (i64::from(home - out.aligned_disp) + displacement) as i32,
                kNoReg,
                1,
            );
        }
        Operand::make_frame((i64::from(home) + displacement) as i32)
    }

    pub fn lazy_operand(
        &mut self,
        expr: AddrExpr,
        scratch: Reg,
        spare: Reg,
    ) -> Result<Operand, Error> {
        {
            let mut op = Operand::default();
            match expr.kind {
                AddrKind::Frame => {
                    op = self.frame_home_operand(
                        self.state_.slot_offset_[expr.base as usize],
                        expr.disp,
                    );
                    self.state_.frame_pinned_ = self.state_.frame_pinned_
                        || leaves_frame_object(
                            expr.disp,
                            crate::compat::cpp_try!(value_bytes(
                                (&self.body().slots)[expr.base as usize].r#type,
                            )) as u64,
                            self.state_.slot_room_[expr.base as usize],
                        );
                }
                AddrKind::Symbol => {
                    op = crate::compat::cpp_try!(self.symbol_memory(
                        expr.base,
                        expr.disp as i32,
                        scratch,
                    ))
                }
                AddrKind::Temp => {
                    let base = crate::compat::cpp_try!(self.temp_location(expr.base, scratch));
                    if base.kind != OperandKind::Reg
                        && expr.index != kNoId
                        && spare == kNoReg
                        && crate::compat::cpp_try!(self.temp_location(expr.index, scratch)).kind
                            != OperandKind::Reg
                    {
                        crate::compat::cpp_try!(self.temp_reg_or_load(expr.index, scratch));
                        if expr.scale > 1 {
                            crate::compat::cpp_try!(self.emit2(
                                Op::Shl,
                                TypeKind::I64,
                                Operand::make_reg(scratch),
                                Operand::make_imm(log2_of(expr.scale as u64) as i64, 0),
                            ));
                        }
                        crate::compat::cpp_try!(self.emit2(
                            Op::Add,
                            TypeKind::I64,
                            Operand::make_reg(scratch),
                            base,
                        ));
                        return Ok(Operand::make_mem(scratch, expr.disp as i32, kNoReg, 1));
                    }
                    op = Operand::make_mem(
                        crate::compat::cpp_try!(self.temp_reg_or_load(expr.base, scratch)),
                        expr.disp as i32,
                        kNoReg,
                        1,
                    );
                }
                AddrKind::Absolute => op = Operand::make_mem(kNoReg, expr.disp as i32, kNoReg, 1),
                AddrKind::Home => {
                    let home = crate::compat::cpp_try!(self.home_of(expr.base));
                    op = self.frame_home_operand(home, expr.disp);
                    self.state_.frame_pinned_ = self.state_.frame_pinned_
                        || leaves_frame_object(
                            expr.disp,
                            crate::compat::cpp_try!(value_bytes(
                                (&self.body().temps)[expr.base as usize].r#type,
                            )) as u64,
                            0,
                        );
                }
                _ => {}
            }
            if expr.index != kNoId {
                op.index = crate::compat::cpp_try!(self.temp_reg_or_load(
                    expr.index,
                    if op.reg == scratch && spare != kNoReg {
                        spare
                    } else {
                        scratch
                    },
                ));
                op.scale = expr.scale;
            }
            Ok(op)
        }
    }
    pub fn address_operand(&mut self, storage: Value, scratch: Reg) -> Result<Operand, Error> {
        let storage = self.resolve(storage);
        match storage.kind {
            ValueKind::Slot => {
                Ok(self.frame_home_operand(self.state_.slot_offset_[storage.index as usize], 0))
            }
            ValueKind::Symbol => self.symbol_memory(storage.index, 0, scratch),
            ValueKind::Integer => Ok(Operand::make_mem(
                kNoReg,
                self.literal(storage).low as i32,
                kNoReg,
                1,
            )),
            ValueKind::Temp => {
                let t = self.state_.temps_[storage.index as usize];
                if t.flags & TF_LAZY != 0 && t.addr != kNoId {
                    return self.lazy_operand(self.state_.addrs_[t.addr as usize], scratch, kNoReg);
                }
                if t.cls == VClass::Memory {
                    return self.temp_location_default(storage.index);
                }
                Ok(Operand::make_mem(
                    crate::compat::cpp_try!(self.temp_reg_or_load(storage.index, scratch)),
                    0,
                    kNoReg,
                    1,
                ))
            }
            _ => Err(crate::compat::cpp_try!(BackendError::from_cstr(
                c"unsupported address operand",
            ))
            .into()),
        }
    }
    pub fn materialize_address(
        &mut self,
        dst: Reg,
        expr: AddrExpr,
        exclusive: bool,
    ) -> Result<(), Error> {
        {
            if expr.kind == AddrKind::Symbol && expr.index == kNoId {
                let symbol = self.symbol_operand(expr.base, expr.disp as i32);
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    Operand::make_reg(dst),
                    symbol,
                ));
                return Ok(());
            }
            if expr.kind == AddrKind::Absolute && expr.index == kNoId {
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    Operand::make_reg(dst),
                    Operand::make_imm(expr.disp, 0),
                ));
                return Ok(());
            }
            let scratch_dst =
                dst == self.state_.select_scratch_ || dst == self.state_.emit_scratch_;
            let work = if scratch_dst {
                dst
            } else {
                self.state_.select_scratch_
            };
            let mem = crate::compat::cpp_try!(self.lazy_operand(
                expr,
                work,
                if !exclusive {
                    kNoReg
                } else if work == self.state_.select_scratch_ {
                    self.state_.emit_scratch_
                } else {
                    self.state_.select_scratch_
                },
            ));
            if mem.reg == dst && mem.index == kNoReg && mem.disp == 0 {
                return Ok(());
            }
            if mem.index == kNoReg && mem.disp == 0 && mem.reg < 32 && mem.symbol == kNoId {
                crate::compat::cpp_try!(self.emit2(
                    Op::Mov,
                    TypeKind::Void,
                    Operand::make_reg(dst),
                    Operand::make_reg(mem.reg),
                ));
                return Ok(());
            }
            crate::compat::cpp_try!(self.emit2(
                Op::Lea,
                TypeKind::Void,
                Operand::make_reg(dst),
                mem,
            ));
            Ok(())
        }
    }
}

fn reads(m: &Move, dst: &Operand, ty: TypeKind) -> bool {
    if dst.kind == OperandKind::Reg {
        return m.src.uses_reg(dst.reg);
    }
    if dst.kind == OperandKind::Mem && m.src.kind == OperandKind::Mem && !m.address {
        return m.src.reg == dst.reg
            && m.src.index == dst.index
            && m.src.symbol == dst.symbol
            && m.src.disp < dst.disp + register_bytes(ty) as i32
            && dst.disp < m.src.disp + register_bytes(m.read_type()) as i32;
    }
    false
}
fn redirect(m: &mut Move, from: &Operand, ty: TypeKind, to: Reg) {
    if from.kind == OperandKind::Reg {
        if m.src.kind == OperandKind::Reg && m.src.reg == from.reg {
            m.src.reg = to;
        } else if m.src.kind == OperandKind::Mem {
            if m.src.reg == from.reg {
                m.src.reg = to;
            }
            if m.src.index == from.reg {
                m.src.index = to;
            }
        }
        return;
    }
    if reads(m, from, ty) {
        m.src = Operand::make_reg(to);
    }
}
impl<'q> Selecting<'q> {
    pub fn emit_move(&mut self, m: Move) -> Result<(), Error> {
        let dst = m.dst;
        let src = m.src;
        if m.vector_load_bytes != 0 {
            return self.assembly_transfer(dst.reg, src, false, u32::from(m.vector_load_bytes));
        }
        {
            if m.extend_register && src.kind == OperandKind::Reg {
                let reg = if dst.kind == OperandKind::Reg {
                    dst.reg
                } else {
                    self.state_.emit_scratch_
                };
                if m.src_type == TypeKind::I1 {
                    crate::compat::cpp_try!(self.load_into(reg, src, TypeKind::I64));
                    crate::compat::cpp_try!(self.emit2(
                        Op::And,
                        TypeKind::I64,
                        Operand::make_reg(reg),
                        Operand::make_imm(1, 0)
                    ));
                } else {
                    crate::compat::cpp_try!(self.emit2(
                        if signed_integer(m.src_type) {
                            Op::Sext
                        } else {
                            Op::Zext
                        },
                        m.src_type,
                        Operand::make_reg(reg),
                        src
                    ));
                }
                if dst.kind != OperandKind::Reg {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Store,
                        m.r#type,
                        dst,
                        Operand::make_reg(reg)
                    ));
                }
                return Ok(());
            }
            let float_type = m.r#type == TypeKind::F32 || m.r#type == TypeKind::F64;
            if dst.kind == OperandKind::Reg {
                if m.address {
                    crate::compat::cpp_try!(self.emit2(Op::Lea, TypeKind::Void, dst, src));
                } else {
                    crate::compat::cpp_try!(self.load_into(
                        dst.reg,
                        src,
                        if src.kind == OperandKind::Mem {
                            m.read_type()
                        } else {
                            m.r#type
                        },
                    ));
                }
                return Ok(());
            }
            let int_type = if float_type {
                if m.r#type == TypeKind::F32 {
                    TypeKind::I32
                } else {
                    TypeKind::I64
                }
            } else {
                m.r#type
            };
            if m.address {
                crate::compat::cpp_try!(self.emit2(
                    Op::Lea,
                    TypeKind::Void,
                    Operand::make_reg(self.state_.emit_scratch_),
                    src,
                ));
                crate::compat::cpp_try!(self.emit2(
                    Op::Store,
                    TypeKind::Ptr,
                    dst,
                    Operand::make_reg(self.state_.emit_scratch_),
                ));
                return Ok(());
            }
            match src.kind {
                OperandKind::Reg => {
                    if is_xmm(src.reg) {
                        crate::compat::cpp_try!(self.emit2(Op::FMov, m.r#type, dst, src));
                    } else {
                        crate::compat::cpp_try!(self.emit2(Op::Store, int_type, dst, src));
                    }
                }
                OperandKind::Imm => {
                    if m.r#type == TypeKind::V128 {
                        let x15 = Operand::make_reg(XMM0 + 15);
                        crate::compat::cpp_try!(self.load_into(x15.reg, src, m.r#type));
                        crate::compat::cpp_try!(self.emit2(Op::FMov, m.r#type, dst, x15));
                    } else {
                        crate::compat::cpp_try!(self.emit2(Op::Store, int_type, dst, src));
                    }
                }
                OperandKind::FImm => {
                    crate::compat::cpp_try!(self.emit2(Op::FMov, src.r#type, dst, src));
                }
                OperandKind::Mem => {
                    if m.r#type == TypeKind::V128 {
                        let x15 = Operand::make_reg(XMM0 + 15);
                        crate::compat::cpp_try!(self.emit2(Op::FMov, m.r#type, x15, src));
                        crate::compat::cpp_try!(self.emit2(Op::FMov, m.r#type, dst, x15));
                    } else {
                        crate::compat::cpp_try!(self.emit2(
                            Op::Load,
                            if m.src_type == TypeKind::Void {
                                int_type
                            } else {
                                m.src_type
                            },
                            Operand::make_reg(self.state_.emit_scratch_),
                            src,
                        ));
                        crate::compat::cpp_try!(self.emit2(
                            Op::Store,
                            int_type,
                            dst,
                            Operand::make_reg(self.state_.emit_scratch_),
                        ));
                    }
                }
                OperandKind::Symbol => {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Mov,
                        TypeKind::Void,
                        Operand::make_reg(self.state_.emit_scratch_),
                        src,
                    ));
                    crate::compat::cpp_try!(self.emit2(
                        Op::Store,
                        TypeKind::Ptr,
                        dst,
                        Operand::make_reg(self.state_.emit_scratch_),
                    ));
                }
                _ => {
                    return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                        c"unsupported move",
                        InternalError::kNoLocation,
                    ))
                    .into());
                }
            }
            Ok(())
        }
    }
    pub fn small_register_moves(
        &mut self,
        external: &mut Option<&mut Vec<Move>>,
    ) -> Result<bool, Error> {
        let moves = external.as_deref().unwrap_or(&self.state_.moves_);
        if moves.len() > kSmallTransfers {
            return Ok(false);
        }
        let mut transfers = [ScalarTransfer {
            destination: 0,
            source: 0,
        }; kSmallTransfers];
        let scratch = self.state_.select_scratch_;
        for i in 0..moves.len() {
            let m = &moves[i];
            if m.address
                || m.extend_register
                || m.dst.kind != OperandKind::Reg
                || m.src.kind != OperandKind::Reg
                || !is_gpr(m.dst.reg)
                || !is_gpr(m.src.reg)
                || m.dst.reg == scratch
                || m.src.reg == scratch
                || matches!(m.r#type, TypeKind::F32 | TypeKind::F64 | TypeKind::V128)
            {
                return Ok(false);
            }
            transfers[i] = ScalarTransfer {
                destination: m.dst.reg.into(),
                source: m.src.reg.into(),
            };
        }
        let count = moves.len();
        parallel_scalar_transfers::<kSmallTransfers, _, _>(
            &mut transfers[..count],
            &mut (self, external),
            |(this, external), i| {
                let m = external.as_deref().unwrap_or(&this.state_.moves_)[i];
                let defaults = Move::default();
                let saving = Move {
                    dst: Operand::make_reg(scratch),
                    src: m.dst,
                    r#type: m.r#type,
                    ..defaults
                };
                this.emit_move(saving)
            },
            |(this, external), i, source| {
                let m = &mut external.as_deref_mut().unwrap_or(&mut this.state_.moves_)[i];
                if source == kTransferSaved {
                    m.src.reg = scratch;
                }
                let m = *m;
                this.emit_move(m)
            },
        )
    }
    pub fn parallel_moves(&mut self, mut external: Option<&mut Vec<Move>>) -> Result<(), Error> {
        // C++ passes both external and owned moves_ vectors. Select that same
        // storage on each short borrow, avoiding a Rust &mut field overlapping
        // &mut self during emission. No vector is taken/reset or copied out.
        macro_rules! moves {
            () => {
                external.as_deref_mut().unwrap_or(&mut self.state_.moves_)
            };
        }
        let mut n = 0;
        for i in 0..moves!().len() {
            let m = moves!()[i];
            if m.address || m.extend_register || m.dst != m.src {
                moves!()[n] = m;
                n += 1;
            }
        }
        moves!().truncate(n);
        if n == 0 {
            return Ok(());
        }
        if n == 1 {
            let m = moves!()[0];
            crate::compat::cpp_try!(self.emit_move(m));
            moves!().clear();
            return Ok(());
        }
        if crate::compat::cpp_try!(self.small_register_moves(&mut external)) {
            moves!().clear();
            return Ok(());
        }
        let mut writer = [-1i32; 32];
        self.state_.pm_mem_dsts_.clear();
        self.state_.pm_mem_srcs_.clear();
        for i in 0..n as u32 {
            let m = moves!()[i as usize];
            if m.dst.kind == OperandKind::Reg {
                writer[m.dst.reg as usize] = i as i32;
            } else if m.dst.kind == OperandKind::Mem {
                crate::compat::cpp_try!(vector::push(&mut self.state_.pm_mem_dsts_, i));
            }
            if m.src.kind == OperandKind::Mem && !m.address {
                crate::compat::cpp_try!(vector::push(&mut self.state_.pm_mem_srcs_, i));
            }
        }
        let location_less = |a: Operand, a_disp: i32, b: Operand, b_disp: i32| {
            if a.reg != b.reg {
                return a.reg < b.reg;
            }
            if a.index != b.index {
                return a.index < b.index;
            }
            if a.symbol != b.symbol {
                return a.symbol < b.symbol;
            }
            a_disp < b_disp
        };
        {
            let moves = external.as_deref().unwrap_or(&self.state_.moves_);
            sort::sort(&mut self.state_.pm_mem_dsts_, |a, b| {
                location_less(
                    moves[a as usize].dst,
                    moves[a as usize].dst.disp,
                    moves[b as usize].dst,
                    moves[b as usize].dst.disp,
                ) || (!location_less(
                    moves[b as usize].dst,
                    moves[b as usize].dst.disp,
                    moves[a as usize].dst,
                    moves[a as usize].dst.disp,
                ) && a < b)
            });
        }
        crate::compat::cpp_try!(vector::resize(
            &mut self.state_.pm_src_at_,
            n,
            Operand::default(),
        ));
        for i in 0..n {
            self.state_.pm_src_at_[i] = moves!()[i].src;
        }
        {
            let src = &self.state_.pm_src_at_;
            sort::sort(&mut self.state_.pm_mem_srcs_, |a, b| {
                location_less(
                    src[a as usize],
                    src[a as usize].disp,
                    src[b as usize],
                    src[b as usize].disp,
                ) || (!location_less(
                    src[b as usize],
                    src[b as usize].disp,
                    src[a as usize],
                    src[a as usize].disp,
                ) && a < b)
            });
        }
        let near =
            |sorted: &[u32], by_dst: bool, op: Operand, moves: &[Move], src_at: &[Operand]| {
                let operand = |k: u32| {
                    if by_dst {
                        moves[k as usize].dst
                    } else {
                        src_at[k as usize]
                    }
                };
                let mut first = 0;
                let mut count = sorted.len();
                while count > 0 {
                    let step = count / 2;
                    let it = first + step;
                    let x = operand(sorted[it]);
                    if location_less(x, x.disp, op, op.disp - 7) {
                        first = it + 1;
                        count -= step + 1;
                    } else {
                        count = step;
                    }
                }
                let lo = first;
                let mut hi = lo;
                while hi < sorted.len()
                    && !location_less(
                        op,
                        op.disp + 8,
                        operand(sorted[hi]),
                        operand(sorted[hi]).disp,
                    )
                {
                    hi += 1;
                }
                (lo, hi)
            };
        self.schedule_parallel_moves(external, n, &writer, near)
    }

    fn schedule_parallel_moves(
        &mut self,
        mut external: Option<&mut Vec<Move>>,
        n: usize,
        writer: &[i32; 32],
        near: impl Fn(&[u32], bool, Operand, &[Move], &[Operand]) -> (usize, usize),
    ) -> Result<(), Error> {
        let mut reg_first = [0u32; 33];
        let src_regs = |m: Move, regs: &mut [Reg; 2]| {
            let mut count = 0;
            if m.src.kind == OperandKind::Reg {
                regs[count] = m.src.reg;
                count += 1;
            } else if m.src.kind == OperandKind::Mem {
                if m.src.reg < 32 {
                    regs[count] = m.src.reg;
                    count += 1;
                }
                if m.src.index != kNoReg && m.src.index != m.src.reg {
                    regs[count] = m.src.index;
                    count += 1;
                }
            }
            count
        };
        let mut regs = [kNoReg; 2];
        for j in 0..n {
            for k in (0..src_regs(
                external.as_deref().unwrap_or(&self.state_.moves_)[j],
                &mut regs,
            ))
                .rev()
            {
                reg_first[regs[k] as usize + 1] = reg_first[regs[k] as usize + 1].wrapping_add(1);
            }
        }
        for r in 0..32 {
            reg_first[r + 1] = reg_first[r + 1].wrapping_add(reg_first[r]);
        }
        crate::compat::cpp_try!(vector::resize(
            &mut self.state_.pm_reg_readers_,
            reg_first[32] as usize,
            0,
        ));
        {
            let mut fill = [0u32; 32];
            fill.copy_from_slice(&reg_first[..32]);
            for j in 0..n as u32 {
                for k in (0..src_regs(
                    external.as_deref().unwrap_or(&self.state_.moves_)[j as usize],
                    &mut regs,
                ))
                    .rev()
                {
                    self.state_.pm_reg_readers_[fill[regs[k] as usize] as usize] = j;
                    fill[regs[k] as usize] = fill[regs[k] as usize].wrapping_add(1);
                }
            }
        }
        let written_by = |s: &mut SelectorState,
                          external: &Option<&mut Vec<Move>>,
                          m: Move|
         -> Result<(), Error> {
            s.pm_written_.clear();
            if m.src.kind == OperandKind::Reg {
                if writer[m.src.reg as usize] >= 0 {
                    crate::compat::cpp_try!(vector::push(
                        &mut s.pm_written_,
                        writer[m.src.reg as usize] as u32,
                    ));
                }
                return Ok(());
            }
            if m.src.kind != OperandKind::Mem {
                return Ok(());
            }
            if m.src.reg < 32 && writer[m.src.reg as usize] >= 0 {
                crate::compat::cpp_try!(vector::push(
                    &mut s.pm_written_,
                    writer[m.src.reg as usize] as u32,
                ));
            }
            if m.src.index != kNoReg && writer[m.src.index as usize] >= 0 {
                crate::compat::cpp_try!(vector::push(
                    &mut s.pm_written_,
                    writer[m.src.index as usize] as u32,
                ));
            }
            if m.address {
                return Ok(());
            }
            let moves = external.as_deref().unwrap_or(&s.moves_);
            let (mut lo, hi) = near(&s.pm_mem_dsts_, true, m.src, moves, &s.pm_src_at_);
            while lo != hi {
                let k = s.pm_mem_dsts_[lo] as usize;
                if reads(&m, &moves[k].dst, moves[k].r#type) {
                    crate::compat::cpp_try!(vector::push(&mut s.pm_written_, k as u32));
                }
                lo += 1;
            }
            Ok(())
        };
        crate::compat::cpp_try!(vector::assign(&mut self.state_.pm_readers_, n, 0));
        crate::compat::cpp_try!(vector::assign(&mut self.state_.pm_done_, n, 0));
        for j in 0..n as u32 {
            let m = external.as_deref().unwrap_or(&self.state_.moves_)[j as usize];
            crate::compat::cpp_try!(written_by(self.state_, &external, m));
            for k in 0..self.state_.pm_written_.len() {
                let w = self.state_.pm_written_[k];
                if w != j {
                    self.state_.pm_readers_[w as usize] =
                        self.state_.pm_readers_[w as usize].wrapping_add(1);
                }
            }
        }
        self.state_.pm_ready_.clear();
        let ready = |s: &mut SelectorState, i: u32| -> Result<(), Error> {
            crate::compat::cpp_try!(vector::push(&mut s.pm_ready_, i));
            heap::push_heap(&mut s.pm_ready_, |a, b| a > b);
            Ok(())
        };
        for i in 0..n as u32 {
            if self.state_.pm_readers_[i as usize] == 0 {
                crate::compat::cpp_try!(ready(self.state_, i));
            }
        }
        let mut pending = n;
        let mut first_pending = 0usize;
        while pending != 0 {
            if !self.state_.pm_ready_.is_empty() {
                heap::pop_heap(&mut self.state_.pm_ready_, |a, b| a > b);
                let i = self.state_.pm_ready_.pop().unwrap();
                let m = external.as_deref().unwrap_or(&self.state_.moves_)[i as usize];
                crate::compat::cpp_try!(self.emit_move(m));
                self.state_.pm_done_[i as usize] = 1;
                pending -= 1;
                crate::compat::cpp_try!(written_by(self.state_, &external, m));
                for w in 0..self.state_.pm_written_.len() {
                    let k = self.state_.pm_written_[w];
                    if k != i && self.state_.pm_done_[k as usize] == 0 {
                        self.state_.pm_readers_[k as usize] =
                            self.state_.pm_readers_[k as usize].wrapping_sub(1);
                        if self.state_.pm_readers_[k as usize] == 0 {
                            crate::compat::cpp_try!(ready(self.state_, k));
                        }
                    }
                }
                continue;
            }
            while self.state_.pm_done_[first_pending] != 0 {
                first_pending += 1;
            }
            let m0 = first_pending;
            let m = external.as_deref().unwrap_or(&self.state_.moves_)[m0];
            let dst = m.dst;
            let xmm = (dst.kind == OperandKind::Reg && is_xmm(dst.reg))
                || m.r#type == TypeKind::F32
                || m.r#type == TypeKind::F64
                || m.r#type == TypeKind::V128;
            let save = if xmm {
                XMM0 + 14
            } else {
                self.state_.select_scratch_
            };
            let defaults = Move::default();
            let saving = Move {
                dst: Operand::make_reg(save),
                src: dst,
                r#type: m.r#type,
                ..defaults
            };
            crate::compat::cpp_try!(self.emit_move(saving));
            let saved_type = m.r#type;
            let redirect_reader = |s: &mut SelectorState,
                                   external: &mut Option<&mut Vec<Move>>,
                                   j: u32|
             -> Result<(), Error> {
                let j = j as usize;
                let m = external.as_deref().unwrap_or(&s.moves_)[j];
                if s.pm_done_[j] != 0 || !reads(&m, &dst, saved_type) {
                    return Ok(());
                }
                crate::compat::cpp_try!(written_by(s, external, m));
                for w in 0..s.pm_written_.len() {
                    let k = s.pm_written_[w] as usize;
                    if k != j && s.pm_done_[k] == 0 {
                        s.pm_readers_[k] = s.pm_readers_[k].wrapping_sub(1);
                    }
                }
                redirect(
                    &mut external.as_deref_mut().unwrap_or(&mut s.moves_)[j],
                    &dst,
                    saved_type,
                    save,
                );
                let m = external.as_deref().unwrap_or(&s.moves_)[j];
                crate::compat::cpp_try!(written_by(s, external, m));
                for w in 0..s.pm_written_.len() {
                    let k = s.pm_written_[w] as usize;
                    if k != j && s.pm_done_[k] == 0 {
                        s.pm_readers_[k] = s.pm_readers_[k].wrapping_add(1);
                    }
                }
                Ok(())
            };
            if dst.kind == OperandKind::Reg {
                for k in reg_first[dst.reg as usize]..reg_first[dst.reg as usize + 1] {
                    let j = self.state_.pm_reg_readers_[k as usize];
                    crate::compat::cpp_try!(redirect_reader(self.state_, &mut external, j,));
                }
            } else {
                let (mut lo, hi) = near(
                    &self.state_.pm_mem_srcs_,
                    false,
                    dst,
                    external.as_deref().unwrap_or(&self.state_.moves_),
                    &self.state_.pm_src_at_,
                );
                while lo != hi {
                    let j = self.state_.pm_mem_srcs_[lo];
                    crate::compat::cpp_try!(redirect_reader(self.state_, &mut external, j,));
                    lo += 1;
                }
            }
            if self.state_.pm_readers_[m0] != 0 {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"unresolved parallel move",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            crate::compat::cpp_try!(ready(self.state_, m0 as u32));
        }
        external.unwrap_or(&mut self.state_.moves_).clear();
        Ok(())
    }
}

/// Bytes a frame object takes when a spare word follows its `bytes` of
/// contents.  The address one past the end of the contents (the end of a walk
/// over them) then still lies inside the object's own space.
pub(super) fn spare_word_room(bytes: u64) -> u64 {
    (bytes.wrapping_add(7) & !7u64).wrapping_add(8)
}

/// Whether the address `disp` bytes into a frame object of `bytes` bytes lies
/// outside the object.  The frame passes find an object by the offset an
/// operand names, so they would take such an address for a neighbouring
/// object, and a frame that holds one has to stay as it was laid out.
/// `room` is what `spare_word_room` gave the object, or zero without a spare
/// word.
pub(super) fn leaves_frame_object(disp: i64, bytes: u64, room: u64) -> bool {
    disp < 0 || disp as u64 >= 8u64.max(bytes.wrapping_add(7) & !7u64).max(room)
}

#[cfg(test)]
mod frame_address_tests {
    use super::{leaves_frame_object, spare_word_room};

    #[test]
    fn the_end_address_of_an_object_stays_inside_only_with_a_spare_word() {
        // `[u64; 4]`: the end of a walk over it is 32 bytes in.
        assert!(leaves_frame_object(32, 32, 0));
        assert!(!leaves_frame_object(32, 32, spare_word_room(32)));
        // The spare word is one word: anything further still leaves.
        assert!(leaves_frame_object(40, 32, spare_word_room(32)));
        assert!(leaves_frame_object(-8, 32, spare_word_room(32)));
        // Interior addresses never did.
        assert!(!leaves_frame_object(0, 32, 0));
        assert!(!leaves_frame_object(24, 32, 0));
    }

    #[test]
    fn the_spare_word_follows_the_rounded_contents() {
        assert_eq!(spare_word_room(32), 40);
        assert_eq!(spare_word_room(12), 24);
        assert_eq!(spare_word_room(1), 16);
        // Contents that do not fill their last word end inside it, so only
        // the end of the rounded contents needs the spare word.
        assert!(!leaves_frame_object(4, 4, 0));
        assert!(leaves_frame_object(8, 4, 0));
        assert!(!leaves_frame_object(12, 12, 0));
        assert!(leaves_frame_object(16, 12, 0));
        assert!(!leaves_frame_object(16, 12, spare_word_room(12)));
    }
}
