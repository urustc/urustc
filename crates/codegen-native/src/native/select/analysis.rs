use super::allocation_cpp::Error as SelectionError;
use super::bulk_policy_h::{always_direct_zero, direct_copy};
use super::call_abi_cpp::{Error, value_align, value_bytes};
use super::call_abi_h::ArgClass;
use super::function_selector_h::{FunctionSelector, Selecting};
use super::ir_symbol_model_h::{PPM_BY_ADDRESS, SBM_WEAK};
use super::lowir_instruction_h::convert_source_type;
use super::lowir_instruction_h::{Instruction, Literal, Value, kNoId};
use super::lowir_program_h::{FunctionBody, Program, Signature, SymbolKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type, TypeKind, UnaryOp, ValueKind, VectorOp,
    VectorShape, integer_bits, shape_of,
};
use super::mir_h::*;
use super::operand_roles_h::OperandRole;
use super::selector_facts_h::*;
use super::selector_h::SelectStats;
use super::selector_state_h::SelectorState;
use super::type_kinds_h::{
    canonical_bits, narrow_integer, register_bytes, signed_narrow, unsigned_narrow,
};
use crate::compat::indexed::{
    BoundedVec, DenseSlice, DenseSliceMut, IndexSpace, ValidIdx, VerifiedCsr, build_counted_csr,
};
use crate::compat::node::Must as _;
use crate::compat::{BadAlloc, vector};
use std::marker::PhantomPinned;
const IF_VOLATILE: u8 = super::lowir_model_h::IF_VOLATILE.0;
const IF_NO_WRAP: u8 = super::lowir_model_h::IF_NO_WRAP.0;
const IF_EXACT: u8 = super::lowir_model_h::IF_EXACT.0;
use super::ir_symbol_model_h::SF_REPLACEABLE;

impl FunctionSelector {
    // The source binds the program and the statistics here; they are
    // selection inputs that Selecting::begin borrows for each demand.
    pub(super) fn new() -> Self {
        Self {
            state_: SelectorState::default(),
            assembly_plans_: crate::compat::ordered_map::OrderedMap::new(),
            assembly_environment_: Default::default(),
            assembly_target_: super::target_h::Target::Linux,
            pin_: PhantomPinned,
        }
    }
}

impl<'q> Selecting<'q> {
    #[inline(always)]
    pub(super) fn select_from(
        selector: &'q mut FunctionSelector,
        program: &'q Program,
        stats: &'q mut SelectStats,
        symbol: u32,
        out: &'q mut Function,
        extra_preserved_gprs: u32,
    ) -> Result<(), SelectionError> {
        let mut view = Self::begin(selector, program, stats, symbol, out);
        view.select(symbol, extra_preserved_gprs)
    }

    /// The selection view of selector for one demand on program, with the
    /// statistics stats and the output out.
    #[inline(always)]
    fn begin(
        selector: &'q mut FunctionSelector,
        program: &'q Program,
        stats: &'q mut SelectStats,
        symbol: u32,
        out: &'q mut Function,
    ) -> Self {
        let function = &program.functions[program.symbols[symbol as usize].detail as usize];
        let body = function.body.get().must();
        let signature = &program.signatures[function.signature as usize];
        Self {
            state_: &mut selector.state_,
            assembly_plans_: &mut selector.assembly_plans_,
            assembly_environment_: &mut selector.assembly_environment_,
            assembly_target_: selector.assembly_target_,
            split_o0_pair_: false,
            program_: program,
            body_: body,
            signature_: signature,
            stats_: stats,
            out_: out,
        }
    }

    /// The program being compiled.
    #[inline(always)]
    pub(super) fn program(&self) -> &'q Program {
        self.program_
    }

    /// The body of the selected function.
    #[inline(always)]
    pub(super) fn body(&self) -> &'q FunctionBody {
        self.body_
    }

    /// The signature of the selected function.
    #[inline(always)]
    pub(super) fn signature(&self) -> &'q Signature {
        self.signature_
    }

    /// The output Function.
    #[inline(always)]
    pub(super) fn out(&mut self) -> &mut Function {
        self.out_
    }

    /// The selector statistics.
    #[inline(always)]
    pub(super) fn stats(&mut self) -> &mut SelectStats {
        self.stats_
    }

    /// The output Function, for reading.
    #[inline(always)]
    pub(super) fn output(&self) -> &Function {
        self.out_
    }

    /// The output Function with the selector state, for code that uses both.
    #[inline(always)]
    pub(super) fn out_state(&mut self) -> (&mut Function, &mut SelectorState) {
        (self.out_, self.state_)
    }

    /// The statistics with the selector state, for code that uses both.
    #[inline(always)]
    pub(super) fn stats_state(&mut self) -> (&mut SelectStats, &mut SelectorState) {
        (self.stats_, self.state_)
    }

    /// The output Function, the statistics and the selector state.
    #[inline(always)]
    pub(super) fn out_stats_state(
        &mut self,
    ) -> (&mut Function, &mut SelectStats, &mut SelectorState) {
        (self.out_, self.stats_, self.state_)
    }

    /// Whether instruction inst is reachable and not dead.
    #[inline(always)]
    pub fn live(&self, inst: u32) -> bool {
        Self::live_mark(self.state_.marks_[inst as usize])
    }
}

impl FunctionSelector {
    /// Whether instruction inst is reachable and not dead.
    #[inline(always)]
    pub fn live(&self, inst: u32) -> bool {
        Self::live_mark(self.state_.marks_[inst as usize])
    }
}

#[inline(always)]
pub fn for_each_operand<E>(
    body: &FunctionBody,
    inst: &super::lowir_instruction_h::Instruction,
    mut f: impl FnMut(
        super::lowir_instruction_h::Value,
        super::operand_roles_h::OperandRole,
    ) -> Result<(), E>,
) -> Result<(), E> {
    match inst.op {
        Opcode::Const
        | Opcode::Phi
        | Opcode::Exception
        | Opcode::ExceptionSelector
        | Opcode::AtomicThreadFence
        | Opcode::AtomicSignalFence
        | Opcode::EhTry
        | Opcode::EhCleanup
        | Opcode::EhCatch
        | Opcode::EhFilter
        | Opcode::EhCatchAll
        | Opcode::EhEnd
        | Opcode::Resume
        | Opcode::Jump
        | Opcode::Unreachable => return Ok(()),
        Opcode::Addr => {
            f(inst.ops[0], OperandRole::Value)?;
            return Ok(());
        }
        Opcode::Load => {
            f(inst.ops[0], OperandRole::Storage)?;
            return Ok(());
        }
        Opcode::Store => {
            f(inst.ops[0], OperandRole::Value)?;
            f(inst.ops[1], OperandRole::Storage)?;
            return Ok(());
        }
        Opcode::AtomicLoad | Opcode::VaStart | Opcode::VaArg | Opcode::ZeroInit => {
            f(inst.ops[0], OperandRole::Address)?;
            return Ok(());
        }
        Opcode::Index | Opcode::AtomicAddFetch | Opcode::AtomicExchange => {
            f(inst.ops[0], OperandRole::Address)?;
            f(inst.ops[1], OperandRole::Value)?;
            return Ok(());
        }
        Opcode::AtomicCompareExchange => {
            f(inst.ops[0], OperandRole::Address)?;
            f(inst.ops[1], OperandRole::Address)?;
            f(inst.ops[2], OperandRole::Value)?;
            return Ok(());
        }
        Opcode::AtomicStore => {
            f(inst.ops[0], OperandRole::Value)?;
            f(inst.ops[1], OperandRole::Address)?;
            return Ok(());
        }
        Opcode::CopyObject => {
            f(inst.ops[0], OperandRole::Address)?;
            f(inst.ops[1], OperandRole::Address)?;
            return Ok(());
        }
        Opcode::Asm => {
            if inst.extra_count != 0 {
                let start = inst.extra_first as usize;
                for &v in &body.operands[start..start + inst.extra_count as usize] {
                    f(v, OperandRole::Value)?;
                }
            }
            return Ok(());
        }
        Opcode::Call => {
            if inst.ops[0].kind != ValueKind::Symbol {
                f(inst.ops[0], OperandRole::Value)?;
            }
            if inst.extra_count != 0 {
                let start = inst.extra_first as usize;
                for &v in &body.operands[start..start + inst.extra_count as usize] {
                    f(v, OperandRole::Value)?;
                }
            }
            return Ok(());
        }
        Opcode::Branch => {
            f(inst.ops[0], OperandRole::Value)?;
            return Ok(());
        }
        Opcode::Switch => {
            f(inst.ops[0], OperandRole::Value)?;
            if inst.extra_count != 0 {
                let start = inst.extra_first as usize;
                for &v in body.operands[start..start + inst.extra_count as usize]
                    .iter()
                    .step_by(2)
                {
                    f(v, OperandRole::Value)?;
                }
            }
            return Ok(());
        }
        Opcode::Return => {
            if inst.ops[0].kind != ValueKind::None {
                f(inst.ops[0], OperandRole::Value)?;
            }
            return Ok(());
        }
        _ => {
            for &v in &inst.ops {
                if v.kind != ValueKind::None && v.kind != ValueKind::Block {
                    f(v, OperandRole::Value)?;
                }
            }
        }
    }
    Ok(())
}

#[inline(always)]
pub(super) fn resolve_dense<'t>(
    temps: IndexSpace<'t>,
    alias: DenseSlice<'t, '_, Value>,
    mut value: Value,
) -> Value {
    while value.kind == ValueKind::Temp {
        let Some(ti) = temps.get(value.index) else {
            break;
        };
        let next = alias[ti];
        if next.kind == ValueKind::None {
            break;
        }
        value = next;
    }
    value
}

#[inline(always)]
pub(super) fn resolve_temp<'t>(
    temps: IndexSpace<'t>,
    alias: DenseSlice<'t, '_, Value>,
    mut value: Value,
) -> Option<ValidIdx<'t>> {
    let mut resolved = None;
    while value.kind == ValueKind::Temp {
        let ti = temps.get(value.index)?;
        let next = alias[ti];
        if next.kind == ValueKind::None {
            resolved = Some(ti);
            break;
        }
        value = next;
    }
    resolved
}

#[inline(always)]
fn wide_parts_from(alias: &[Value], wide_parts: &[WordPair], v: Value) -> Option<WordPair> {
    if wide_parts.is_empty() {
        return None;
    }
    let v = Selecting::resolve_alias(alias, v);
    if v.kind != ValueKind::Temp {
        return None;
    }
    let pair = *wide_parts.get(v.index as usize)?;
    if pair.lo.kind == ValueKind::None {
        return None;
    }
    Some(pair)
}

#[inline(always)]
pub(super) fn visit_resolved_operands<E, F>(
    program: &Program,
    body: &FunctionBody,
    alias: &[Value],
    wide_parts: &[WordPair],
    inst: &Instruction,
    mut f: F,
) -> Result<(), E>
where
    F: FnMut(Value, OperandRole) -> Result<(), E>,
{
    if wide_parts.is_empty() {
        return for_each_operand(body, inst, f);
    }
    let consume = |v: Value, split: bool, f: &mut F| -> Result<(), E> {
        let pair = if split {
            wide_parts_from(alias, wide_parts, v)
        } else {
            None
        };
        if let Some(pair) = pair {
            f(pair.lo, OperandRole::Value)?;
            f(pair.hi, OperandRole::Value)?;
        } else {
            f(v, OperandRole::Value)?;
        }
        Ok(())
    };
    if inst.op == Opcode::Return && inst.r#type.kind() == TypeKind::I128 {
        consume(inst.ops[0], true, &mut f)?;
    } else if inst.op == Opcode::Store
        && inst.r#type.kind() == TypeKind::I128
        && inst.flags & super::lowir_model_h::IF_VOLATILE.0 == 0
    {
        consume(inst.ops[0], true, &mut f)?;
        f(inst.ops[1], OperandRole::Storage)?;
    } else if inst.op == Opcode::Call {
        if inst.ops[0].kind != ValueKind::Symbol {
            consume(inst.ops[0], false, &mut f)?;
        }
        if inst.extra_count != 0 {
            let sig = program.call_signature(inst);
            let params = sig.map(|sig| {
                if sig.parameter_count == 0 {
                    &[][..]
                } else {
                    program.parameter_list(sig)
                }
            });
            let start = inst.extra_first as usize;
            let extra = &body.operands[start..start + inst.extra_count as usize];
            for (k, &v) in extra.iter().enumerate() {
                let split = params.is_some_and(|params| {
                    if let Some(param) = params.get(k) {
                        param.metadata.pass == super::ir_symbol_model_h::PPM_DIRECT
                            && param.r#type.kind() == TypeKind::I128
                    } else {
                        v.kind == ValueKind::Temp
                            && body.temps[v.index as usize].r#type.kind() == TypeKind::I128
                    }
                });
                consume(v, split, &mut f)?;
            }
        }
    } else {
        for_each_operand(body, inst, f)?;
    }
    Ok(())
}

impl<'q> Selecting<'q> {
    pub(super) fn emit_with_cached_layout(
        &mut self,
        call: super::emit_calls_cpp::PreparedCall<'_>,
    ) -> Result<(), SelectionError> {
        let (id, sig) = call.key();
        let layout_index = crate::compat::cpp_try!(self.emission_layout_index(id, Some(sig), true));
        self.emit_prepared_call(call, layout_index)
    }

    #[inline(always)]
    pub(super) fn record_hull_operand_uses(
        &mut self,
        body: &FunctionBody,
        inst: &super::lowir_instruction_h::Instruction,
        pos: i32,
    ) {
        let note = |this: &mut Self, mut v: Value, pos: i32| {
            v = this.resolve(v);
            let mut parts = [
                if v.kind == ValueKind::Temp {
                    v.index
                } else {
                    kNoId
                },
                kNoId,
            ];
            if parts[0] != kNoId {
                let t0 = this.state_.temps_[parts[0] as usize];
                if t0.flags & TF_LAZY != 0 && t0.addr != kNoId {
                    let expr = &this.state_.addrs_[t0.addr as usize];
                    parts[0] = if expr.kind == AddrKind::Temp {
                        expr.base
                    } else {
                        kNoId
                    };
                    parts[1] = expr.index;
                }
            }
            for p in parts {
                if p != kNoId {
                    let tp = &mut this.state_.temps_[p as usize];
                    if tp.greg != kNoReg && tp.block_last < pos {
                        tp.block_last = pos;
                    }
                }
            }
        };
        let Ok(()) = self.for_each_operand_mut(body, inst, |this, v, _| {
            note(this, v, pos);
            Ok::<_, std::convert::Infallible>(())
        });
    }

    pub(super) fn read_operands<E>(
        &self,
        inst: &super::lowir_instruction_h::Instruction,
        f: impl FnMut(
            super::lowir_instruction_h::Value,
            super::operand_roles_h::OperandRole,
        ) -> Result<(), E>,
    ) -> Result<(), E> {
        visit_resolved_operands(
            self.program(),
            self.body(),
            &self.state_.alias_,
            &self.state_.wide_parts_,
            inst,
            f,
        )
    }

    #[inline(always)]
    pub(super) fn for_each_operand_mut<E, F>(
        &mut self,
        body: &FunctionBody,
        inst: &super::lowir_instruction_h::Instruction,
        mut f: F,
    ) -> Result<(), E>
    where
        F: FnMut(
            &mut Self,
            super::lowir_instruction_h::Value,
            super::operand_roles_h::OperandRole,
        ) -> Result<(), E>,
    {
        if self.state_.wide_parts_.is_empty() {
            return super::operand_roles_h::for_each_operand(body, inst, |v, role| {
                f(self, v, role)
            });
        }
        let consume = |this: &mut Self, v: Value, split: bool, f: &mut F| -> Result<(), E> {
            let pair = if split { this.wide_parts(v) } else { None };
            if let Some(pair) = pair {
                f(this, pair.lo, OperandRole::Value)?;
                f(this, pair.hi, OperandRole::Value)?;
            } else {
                f(this, v, OperandRole::Value)?;
            }
            Ok(())
        };
        if inst.op == Opcode::Return && inst.r#type.kind() == TypeKind::I128 {
            consume(self, inst.ops[0], true, &mut f)?;
        } else if inst.op == Opcode::Store
            && inst.r#type.kind() == TypeKind::I128
            && inst.flags & super::lowir_model_h::IF_VOLATILE.0 == 0
        {
            consume(self, inst.ops[0], true, &mut f)?;
            f(self, inst.ops[1], OperandRole::Storage)?;
        } else if inst.op == Opcode::Call {
            if inst.ops[0].kind != ValueKind::Symbol {
                consume(self, inst.ops[0], false, &mut f)?;
            }
            if inst.extra_count != 0 {
                let program = self.program();
                let sig = program.call_signature(inst);
                let params = sig.map(|sig| {
                    if sig.parameter_count == 0 {
                        &[][..]
                    } else {
                        program.parameter_list(sig)
                    }
                });
                let start = inst.extra_first as usize;
                let extra = &body.operands[start..start + inst.extra_count as usize];
                for (k, &v) in extra.iter().enumerate() {
                    let split = params.is_some_and(|params| {
                        if let Some(param) = params.get(k) {
                            param.metadata.pass == super::ir_symbol_model_h::PPM_DIRECT
                                && param.r#type.kind() == TypeKind::I128
                        } else {
                            v.kind == ValueKind::Temp
                                && body.temps[v.index as usize].r#type.kind() == TypeKind::I128
                        }
                    });
                    consume(self, v, split, &mut f)?;
                }
            }
        } else {
            for_each_operand(body, inst, |v, role| f(self, v, role))?;
        }
        Ok(())
    }
}

impl<'q> Selecting<'q> {
    pub fn reset(&mut self, symbol: u32) -> Result<(), BadAlloc> {
        {
            self.state_.loop_facts_ready_ = false;
            self.state_.wide_parts_.clear();
            self.state_.incoming_words_.clear();
            self.state_.incoming_origin_.clear();
            *self.assembly_plans_ = crate::compat::ordered_map::OrderedMap::new();
            // Selecting::begin borrowed body_, signature_ and out_.
            self.state_.symbol_ = symbol;
            let out = self.out();
            out.clear();
            out.symbol = symbol;
            let body = self.body();
            let s = &mut *self.state_;
            crate::compat::cpp_try!(vector::assign(
                &mut s.blocks_,
                body.layout.len(),
                BlockInfo::default(),
            ));
            crate::compat::cpp_try!(vector::assign(&mut s.layout_of_, body.blocks.len(), kNoId,));
            crate::compat::cpp_try!(vector::assign(&mut s.succ_first_, body.layout.len() + 1, 0,));
            s.succs_.clear();
            s.edges_.clear();
            crate::compat::cpp_try!(s.phi_inputs_.reset(body.instructions.len()));
            crate::compat::cpp_try!(vector::assign(
                &mut s.temps_,
                body.temps.len(),
                TempInfo::default(),
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut s.alias_,
                body.temps.len(),
                Value::none(),
            ));
            s.addrs_.clear();
            crate::compat::cpp_try!(vector::assign(&mut s.pos_, body.instructions.len(), -1,));
            crate::compat::cpp_try!(vector::assign(
                &mut s.inst_block_,
                body.instructions.len(),
                kNoId,
            ));
            crate::compat::cpp_try!(vector::assign(&mut s.marks_, body.instructions.len(), 0,));
            crate::compat::cpp_try!(s.call_layouts_.reset(body.instructions.len()));
            crate::compat::cpp_try!(vector::assign(
                &mut s.slot_state_,
                body.slots.len(),
                SS_UNUSED,
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut s.slot_value_,
                body.slots.len(),
                Value::none(),
            ));
            crate::compat::cpp_try!(vector::assign(&mut s.slot_store_, body.slots.len(), kNoId,));
            s.slot_blocks_.clear();
            s.landing_sites_.clear();
            crate::compat::cpp_try!(vector::assign(&mut s.slot_offset_, body.slots.len(), 0,));
            s.extra_literals_.clear();
            for i in 0..32 {
                s.owner_[i] = kNoId;
            }
            s.occupied_ = 0;
            s.pinned_ = 0;
            s.used_callee_saved_ = 0;
            s.frame_size_ = 0;
            s.frame_objects_.clear();
            s.frame_pinned_ = false;
            s.returns_twice_ = false;
            s.frame_addressed_ = false;
            s.block_ = 0;
            s.position_ = 0;
            s.location_ = 0;
            s.sret_home_ = 0;
            s.va_save_area_ = 0;
            s.named_gprs_ = 0;
            s.named_xmms_ = 0;
            s.named_stack_ = 0;
            s.needs_scratch_area_ = false;
            crate::compat::cpp_try!(vector::assign_copy(
                &mut self.out().locations,
                &body.locations,
            ));
        }
        Ok(())
    }
    #[inline(always)]
    pub fn resolve(&self, value: Value) -> Value {
        Self::resolve_alias(&self.state_.alias_, value)
    }

    // The assembly plan cache holds its map slot while the alias table is read.
    /// value through the alias chain of alias.
    #[inline(always)]
    pub(super) fn resolve_alias(alias: &[Value], mut value: Value) -> Value {
        while value.kind == ValueKind::Temp {
            let Some(&next) = alias.get(value.index as usize) else {
                break;
            };
            if next.kind == ValueKind::None {
                break;
            }
            value = next;
        }
        value
    }
    pub fn type_of(&self, value: Value) -> Type {
        if value.kind == ValueKind::Temp {
            (&self.body().temps)[value.index as usize].r#type
        } else {
            Type::scalar(TypeKind::Ptr)
        }
    }
    pub fn literal(&self, value: Value) -> Literal {
        {
            let body = self.body();
            Self::literal_from(body, &self.state_.extra_literals_, value)
        }
    }

    #[inline(always)]
    pub(super) fn literal_from(
        body: &super::lowir_program_h::FunctionBody,
        extra_literals: &[Literal],
        value: Value,
    ) -> Literal {
        if let Some(&lit) = body.literals.get(value.index as usize) {
            lit
        } else {
            extra_literals[value.index.wrapping_sub(body.literals.len() as u32) as usize]
        }
    }
    pub fn add_literal(&mut self, bits: Literal) -> Result<Value, BadAlloc> {
        crate::compat::cpp_try!(vector::push(&mut self.state_.extra_literals_, bits));
        let pool = self.body().literals.len();
        Ok(Value::make(
            ValueKind::Integer,
            (pool + self.state_.extra_literals_.len() - 1) as u32,
        ))
    }

    pub fn build_cfg(&mut self) -> Result<(), BadAlloc> {
        let body = self.body();
        let n = body.layout.len();
        IndexSpace::with3(
            body.instructions.len(),
            n,
            body.blocks.len(),
            |insts, blks, body_blks| -> Result<(), BadAlloc> {
                let body_insts = insts.slice(&body.instructions);
                let body_blocks = body_blks.slice(&body.blocks);
                let layout_ids = blks.slice(body_blks.validate_slice(&body.layout));
                {
                    let s = &mut *self.state_;
                    let mut blocks_slice = blks.slice_mut(&mut s.blocks_);
                    {
                        let mut layout_of = body_blks.slice_mut(&mut s.layout_of_);
                        for b in blks.iter() {
                            let bid = layout_ids[b];
                            blocks_slice[b].id = bid.raw();
                            layout_of[bid] = b.raw();
                        }
                    }
                    s.handlers_.clear();
                    crate::compat::cpp_try!(vector::assign(&mut s.handler_first_, n + 1, 0,));
                    let mut added = Vec::new();
                    let mut single = [kNoId];
                    let mut added_slice = if n == 1 {
                        blks.slice_mut(&mut single)
                    } else {
                        vector::assign(&mut added, n, kNoId)?;
                        blks.slice_mut(&mut added)
                    };
                    let mut pos_arr = insts.slice_mut(&mut s.pos_);
                    let mut inst_block_arr = insts.slice_mut(&mut s.inst_block_);
                    let layout_of = body_blks.slice(&s.layout_of_);
                    let handlers = &mut s.handlers_;
                    let succs = &mut s.succs_;
                    {
                        let mut handler_first_d = blks.slice_mut(&mut s.handler_first_);
                        let mut succ_first_d = blks.slice_mut(&mut s.succ_first_);
                        for b in blks.iter() {
                            handler_first_d[b] = handlers.len() as u32;
                            succ_first_d[b] = succs.len() as u32;
                            let block = &body_blocks[layout_ids[b]];
                            let mut pos = 0i32;
                            let mut i = block.first;
                            while let Some(id) = insts.next_link(i) {
                                let inst = &body_insts[id];
                                pos_arr[id] = pos;
                                pos = pos.wrapping_add(1);
                                inst_block_arr[id] = b.raw();
                                if pos == 1 && inst.op == Opcode::Phi {
                                    blocks_slice[b].has_phi = true;
                                }
                                if (inst.op == Opcode::EhTry || inst.op == Opcode::EhCleanup)
                                    && inst.ops[0].kind == ValueKind::Block
                                {
                                    crate::compat::cpp_try!(vector::push(
                                        handlers,
                                        layout_of[body_blks.expect(inst.ops[0].index)],
                                    ));
                                }
                                i = inst.next;
                            }
                            blocks_slice[b].count = pos as u32;
                            let Some(last_id) = insts.next_link(block.last) else {
                                continue;
                            };
                            let term = &body_insts[last_id];
                            let mut add = |target: u32| -> Result<(), BadAlloc> {
                                let succ = blks.expect(layout_of[body_blks.expect(target)]);
                                if added_slice[succ] != b.raw() {
                                    added_slice[succ] = b.raw();
                                    crate::compat::cpp_try!(vector::push(succs, succ.raw()));
                                }
                                Ok(())
                            };
                            if term.op == Opcode::Jump {
                                crate::compat::cpp_try!(add(term.ops[0].index));
                            } else if term.op == Opcode::Branch {
                                crate::compat::cpp_try!(add(term.ops[1].index));
                                crate::compat::cpp_try!(add(term.ops[2].index));
                            } else if term.op == Opcode::Switch {
                                crate::compat::cpp_try!(add(term.ops[1].index));
                                if term.extra_count > 1 {
                                    let start = term.extra_first as usize;
                                    let extra =
                                        &body.operands[start..start + term.extra_count as usize];
                                    for op in extra[1..].iter().step_by(2) {
                                        crate::compat::cpp_try!(add(op.index));
                                    }
                                }
                            } else if term.op == Opcode::IndirectJump && term.extra_count != 0 {
                                let start = term.extra_first as usize;
                                for op in &body.operands[start..start + term.extra_count as usize] {
                                    crate::compat::cpp_try!(add(op.index));
                                }
                            }
                        }
                    }
                    s.handler_first_[n] = s.handlers_.len() as u32;
                    s.succ_first_[n] = s.succs_.len() as u32;
                }
                if n == 0 {
                    return Ok(());
                }
                // The entry is already reachable. Without outgoing edges
                // there is no work list or predecessor graph to build.
                let s = &mut *self.state_;
                if n == 1
                    && s.succs_.is_empty()
                    && s.handlers_.is_empty()
                    && body.code_labels.is_empty()
                {
                    s.blocks_[0].reachable = true;
                    s.blocks_[0].preds = 0;
                    s.preds_.clear();
                    vector::assign(&mut s.preds_first_, 2, 0)?;
                    let mut marks = insts.slice_mut(&mut s.marks_);
                    let mut i = body_blocks[layout_ids[blks.expect(0)]].first;
                    while let Some(id) = insts.next_link(i) {
                        marks[id] |= IM_REACHABLE;
                        i = body_insts[id].next;
                    }
                    return Ok(());
                }
                let mut work = Vec::new();
                let entry = blks.expect(0);
                crate::compat::cpp_try!(vector::assign(&mut work, 1, entry));
                let layout_of = body_blks.slice(&s.layout_of_);
                let succ_first = &s.succ_first_;
                let succs = &s.succs_;
                let handler_first = &s.handler_first_;
                let handlers = &s.handlers_;
                let blocks = &mut s.blocks_;
                let marks = &mut s.marks_;
                let preds_first = &mut s.preds_first_;
                let preds = &mut s.preds_;
                VerifiedCsr::validate(blks, blks, succ_first, succs, |_, succs_csr| {
                    {
                        let mut blocks_slice = blks.slice_mut(blocks);
                        blocks_slice[entry].reachable = true;
                        for label in &body.code_labels {
                            let b = blks.expect(layout_of[body_blks.expect(label.block)]);
                            if !blocks_slice[b].reachable {
                                blocks_slice[b].reachable = true;
                                crate::compat::cpp_try!(vector::push(&mut work, b));
                            }
                        }
                        if handlers.is_empty() {
                            while let Some(b) = work.pop() {
                                for &succ in succs_csr.row(b) {
                                    if !blocks_slice[succ].reachable {
                                        blocks_slice[succ].reachable = true;
                                        crate::compat::cpp_try!(vector::push(&mut work, succ));
                                    }
                                }
                            }
                        } else {
                            VerifiedCsr::validate(
                                blks,
                                blks,
                                handler_first,
                                handlers,
                                |_, handlers_csr| -> Result<(), BadAlloc> {
                                    while let Some(b) = work.pop() {
                                        for &succ in succs_csr.row(b) {
                                            if !blocks_slice[succ].reachable {
                                                blocks_slice[succ].reachable = true;
                                                crate::compat::cpp_try!(vector::push(
                                                    &mut work, succ,
                                                ));
                                            }
                                        }
                                        for &h in handlers_csr.row(b) {
                                            blocks_slice[h].handler = true;
                                            if !blocks_slice[h].reachable {
                                                blocks_slice[h].reachable = true;
                                                crate::compat::cpp_try!(vector::push(&mut work, h));
                                            }
                                        }
                                    }
                                    Ok(())
                                },
                            )?;
                        }
                        let mut marks_d = insts.slice_mut(marks);
                        for b in blks.iter() {
                            if !blocks_slice[b].reachable {
                                continue;
                            }
                            let mut i = body_blocks[layout_ids[b]].first;
                            while let Some(id) = insts.next_link(i) {
                                marks_d[id] |= IM_REACHABLE;
                                i = body_insts[id].next;
                            }
                        }
                    }
                    reachable_preds_with_csr(blks, succs_csr, blocks, preds_first, preds)
                })
            },
        )
    }
    pub fn reachable_preds(&mut self) -> Result<(), BadAlloc> {
        let s = &mut *self.state_;
        let blocks = &mut s.blocks_;
        let succ_first = &s.succ_first_;
        let succs = &s.succs_;
        let preds_first = &mut s.preds_first_;
        let preds = &mut s.preds_;
        let n = blocks.len();
        IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
            VerifiedCsr::validate(blks, blks, succ_first, succs, |_, succs_csr| {
                reachable_preds_with_csr(blks, succs_csr, blocks, preds_first, preds)
            })
        })
    }
}

fn reachable_preds_with_csr<'b, 'e>(
    blks: IndexSpace<'b>,
    succs_csr: VerifiedCsr<'b, 'e, 'b, '_>,
    blocks: &mut [BlockInfo],
    preds_first: &mut Vec<u32>,
    preds: &mut Vec<u32>,
) -> Result<(), BadAlloc> {
    let n = blks.len();
    {
        let mut blocks_slice = blks.slice_mut(blocks);
        for b in blks.iter() {
            blocks_slice[b].preds = 0;
        }
        for b in blks.iter() {
            if blocks_slice[b].reachable {
                for &succ in succs_csr.row(b) {
                    let p = &mut blocks_slice[succ].preds;
                    *p = p.wrapping_add(1);
                }
            }
        }
    }
    crate::compat::cpp_try!(vector::assign(preds_first, n + 1, 0u32));
    let blocks_slice = blks.slice(blocks);
    {
        let mut preds_counts = blks.slice_mut(&mut preds_first[1..]);
        for b in blks.iter() {
            preds_counts[b] = blocks_slice[b].preds;
        }
    }
    let _fill = crate::compat::cpp_try!(build_counted_csr(
        blks,
        blks,
        preds_first,
        preds,
        |_, mut writer| {
            for b in blks.iter() {
                if blocks_slice[b].reachable {
                    for &x in succs_csr.row(b) {
                        writer.put(x, b);
                    }
                }
            }
            Ok(writer.finish_into_fill())
        },
    ));
    Ok(())
}

#[inline(always)]
fn alias_compatible_types(to: Type, from: Type) -> bool {
    if to == from {
        return true;
    }
    let t = to.kind();
    let f = from.kind();
    let t_int = to.is_integer() || to.is_pointer();
    let f_int = from.is_integer() || from.is_pointer();
    if !t_int || !f_int || t == TypeKind::I128 || f == TypeKind::I128 {
        return false;
    }
    let tb = if to.is_pointer() { 64 } else { integer_bits(t) };
    let fb = if from.is_pointer() {
        64
    } else {
        integer_bits(f)
    };
    if f == TypeKind::I1 {
        return true;
    }
    if tb == 64 {
        return true;
    }
    if tb <= fb {
        return false;
    }
    if !signed_narrow(f) {
        return true;
    }
    signed_narrow(t)
}

const kExtendedWalk: usize = 16;
impl<'q> Selecting<'q> {
    pub fn count_uses(&mut self) -> Result<(), Error> {
        let program = self.program();
        let body = self.body();
        let s = &mut *self.state_;
        IndexSpace::with2(
            body.instructions.len(),
            s.temps_.len(),
            |insts, temps| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                let marks = insts.slice(&s.marks_);
                let alias = temps.slice(&s.alias_);
                let wide_parts = &s.wide_parts_;
                let blocks = &s.blocks_;
                let mut temp_info = temps.slice_mut(&mut s.temps_);
                for block in blocks {
                    if !block.reachable {
                        continue;
                    }
                    let mut i = body.blocks[block.id as usize].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &body_insts[id];
                        if marks[id] & IM_DEAD != 0
                            || temps
                                .next_link(inst.result)
                                .is_some_and(|res| temp_info[res].flags & TF_ALIAS != 0)
                        {
                            i = inst.next;
                            continue;
                        }
                        let mut count = |v: Value| {
                            if let Some(ti) = resolve_temp(temps, alias, v) {
                                let u = &mut temp_info[ti].uses;
                                *u = u.wrapping_add(1);
                            }
                        };
                        if inst.op == Opcode::Phi {
                            if inst.extra_count > 1 {
                                let start = inst.extra_first as usize;
                                let extra =
                                    &body.operands[start..start + inst.extra_count as usize];
                                for &v in extra[1..].iter().step_by(2) {
                                    count(v);
                                }
                            }
                            i = inst.next;
                            continue;
                        }
                        visit_resolved_operands(
                            program,
                            body,
                            alias.as_slice(),
                            wide_parts,
                            inst,
                            |v, _| {
                                count(v);
                                Ok::<_, Error>(())
                            },
                        )?;
                        i = inst.next;
                    }
                }
                Ok(())
            },
        )
    }
    pub fn eliminate_dead(&mut self) -> Result<(), Error> {
        let body = self.body();
        let s = &mut *self.state_;
        IndexSpace::with2(
            body.instructions.len(),
            s.temps_.len(),
            |insts, temps| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                let blocks = &s.blocks_;
                let alias = temps.slice(&s.alias_);
                let mut marks = insts.slice_mut(&mut s.marks_);
                let mut temp_info = temps.slice_mut(&mut s.temps_);
                for b in (0..blocks.len()).rev() {
                    if !blocks[b].reachable {
                        continue;
                    }
                    let mut block_insts = insts.bounded_vec(&mut s.block_insts_);
                    let mut i = body.blocks[blocks[b].id as usize].first;
                    while let Some(id) = insts.next_link(i) {
                        crate::compat::cpp_try!(block_insts.push(id));
                        i = body_insts[id].next;
                    }
                    for &id in block_insts.as_slice().iter().rev() {
                        let inst = &body_insts[id];
                        if marks[id] & IM_DEAD == 0
                            && let Some(res) = temps.next_link(inst.result)
                            && temp_info[res].flags & TF_ALIAS == 0
                            && temp_info[res].uses == 0
                            && is_pure(inst)
                        {
                            marks[id] |= IM_DEAD;
                            temp_info[res].flags |= TF_DEAD;
                            let mut drop_use = |v: Value| {
                                if let Some(ti) = resolve_temp(temps, alias, v)
                                    && temp_info[ti].uses > 0
                                {
                                    temp_info[ti].uses -= 1;
                                }
                            };
                            if inst.op == Opcode::Phi {
                                if inst.extra_count > 1 {
                                    let start = inst.extra_first as usize;
                                    let extra =
                                        &body.operands[start..start + inst.extra_count as usize];
                                    for &v in extra[1..].iter().step_by(2) {
                                        drop_use(v);
                                    }
                                }
                            } else {
                                crate::compat::cpp_try!(for_each_operand(body, inst, |v, _| {
                                    drop_use(v);
                                    Ok::<_, Error>(())
                                }));
                            }
                        }
                    }
                }
                Ok(())
            },
        )
    }
    pub fn note_use(&mut self, value: Value, inst: u32, block: u32, pos: i32, value_use: bool) {
        let value = self.resolve(value);
        if value.kind != ValueKind::Temp {
            return;
        }
        let t = &mut self.state_.temps_[value.index as usize];
        t.uses = t.uses.wrapping_add(1);
        t.user = inst;
        if value_use {
            t.flags |= TF_VALUE_USE;
        }
        if t.block == block && pos >= t.def && t.flags & TF_GLOBAL == 0 {
            if pos > t.last {
                t.last = pos;
            }
        } else {
            t.flags |= TF_GLOBAL;
        }
    }
}

const kShiftLimit: i64 = 1i64 << 20;

#[allow(clippy::too_many_arguments)]
fn visit_byte_boolean<'inst, 'tmp>(
    this: &Selecting<'_>,
    body: &FunctionBody,
    temps: IndexSpace<'tmp>,
    body_insts: DenseSlice<'inst, '_, Instruction>,
    marks: DenseSlice<'inst, '_, u8>,
    temp_info: DenseSlice<'tmp, '_, TempInfo>,
    alias: DenseSlice<'tmp, '_, Value>,
    id: ValidIdx<'inst>,
    wide: &mut DenseSliceMut<'tmp, '_, u8>,
    grown: &mut bool,
    again: Option<&mut BoundedVec<'inst, '_>>,
) -> Result<(), Error> {
    let inst = &body_insts[id];
    if marks[id] & IM_DEAD != 0
        || temps
            .next_link(inst.result)
            .is_some_and(|res| temp_info[res].flags & TF_ALIAS != 0)
    {
        return Ok(());
    }
    let wide_parts = &this.state_.wide_parts_;
    let byte_literal = |v: Value| {
        let v = this.resolve(v);
        v.kind == ValueKind::Integer && this.literal(v).high == 0 && this.literal(v).low <= 1
    };
    let boolean = |v: Value| {
        let r = this.resolve(v);
        r.kind == ValueKind::Temp && this.known_boolean(r.index, 0)
    };
    match inst.op {
        Opcode::Phi => {
            if let Some(again) = again {
                crate::compat::cpp_try!(again.push(id));
            }
            let res = temps.expect(inst.result);
            let mut k = 1u32;
            while k < inst.extra_count {
                let safe = wide[res] == 0;
                mark_wide_use(
                    temps,
                    alias,
                    wide_parts,
                    wide,
                    grown,
                    body.operands[inst.extra_first.wrapping_add(k) as usize],
                    safe,
                );
                k = k.wrapping_add(2);
            }
            return Ok(());
        }
        Opcode::Binary => {
            let op = BinaryOp(inst.sub);
            if (op == BinaryOp::And || op == BinaryOp::Or || op == BinaryOp::Xor)
                && inst.r#type.is_integer()
                && inst.r#type.kind() != TypeKind::I128
            {
                if let Some(again) = again {
                    crate::compat::cpp_try!(again.push(id));
                }
                let res = temps.expect(inst.result);
                let safe0 = wide[res] == 0;
                mark_wide_use(temps, alias, wide_parts, wide, grown, inst.ops[0], safe0);
                let safe1 = wide[res] == 0;
                mark_wide_use(temps, alias, wide_parts, wide, grown, inst.ops[1], safe1);
                return Ok(());
            }
        }
        Opcode::Branch | Opcode::Select => {
            let r = this.resolve(inst.ops[0]);
            let cond_safe = boolean(inst.ops[0])
                || (r.kind == ValueKind::Temp
                    && body.temps[r.index as usize].r#type.is_integer()
                    && register_bytes(body.temps[r.index as usize].r#type.kind()) == 1);
            mark_wide_use(
                temps,
                alias,
                wide_parts,
                wide,
                grown,
                inst.ops[0],
                cond_safe,
            );
            if inst.op == Opcode::Select {
                if let Some(again) = again {
                    crate::compat::cpp_try!(again.push(id));
                }
                let res = temps.expect(inst.result);
                let safe1 = wide[res] == 0;
                mark_wide_use(temps, alias, wide_parts, wide, grown, inst.ops[1], safe1);
                let safe2 = wide[res] == 0;
                mark_wide_use(temps, alias, wide_parts, wide, grown, inst.ops[2], safe2);
            }
            return Ok(());
        }
        Opcode::Store => {
            mark_wide_use(
                temps,
                alias,
                wide_parts,
                wide,
                grown,
                inst.ops[0],
                register_bytes(inst.r#type.kind()) == 1,
            );
            mark_wide_use(temps, alias, wide_parts, wide, grown, inst.ops[1], false);
            return Ok(());
        }
        Opcode::Return => {
            mark_wide_use(
                temps,
                alias,
                wide_parts,
                wide,
                grown,
                inst.ops[0],
                inst.r#type.is_integer() && register_bytes(inst.r#type.kind()) == 1,
            );
            return Ok(());
        }
        Opcode::Compare => {
            let byte = inst.r#type.is_integer() && register_bytes(inst.r#type.kind()) == 1;
            let pred = ComparePredicate(inst.sub);
            let test = pred == ComparePredicate::Eq || pred == ComparePredicate::Ne;
            mark_wide_use(
                temps,
                alias,
                wide_parts,
                wide,
                grown,
                inst.ops[0],
                byte || (test && boolean(inst.ops[0]) && byte_literal(inst.ops[1])),
            );
            mark_wide_use(
                temps,
                alias,
                wide_parts,
                wide,
                grown,
                inst.ops[1],
                byte || (test && boolean(inst.ops[1]) && byte_literal(inst.ops[0])),
            );
            return Ok(());
        }
        Opcode::Call => {
            let target = this.resolve(inst.ops[0]);
            let mut own = false;
            if this.state_.eh_model_ == EhModel::Host && target.kind == ValueKind::Symbol {
                let s = &(&this.program().symbols)[target.index as usize];
                own = s.kind == SymbolKind::FunctionDefinition
                    && s.metadata.facts.binding != SBM_WEAK
                    && s.metadata.facts.flags & SF_REPLACEABLE.0 == 0;
            }
            let sig = if own {
                this.program().call_signature(inst)
            } else {
                None
            };
            let params = sig.map(|sig| this.program().parameter_list(sig));
            mark_wide_use(temps, alias, wide_parts, wide, grown, inst.ops[0], false);
            for k in 0..inst.extra_count {
                mark_wide_use(
                    temps,
                    alias,
                    wide_parts,
                    wide,
                    grown,
                    body.operands[inst.extra_first.wrapping_add(k) as usize],
                    params.is_some_and(|params| {
                        (k as usize) < params.len()
                            && params[k as usize].r#type.is_integer()
                            && register_bytes(params[k as usize].r#type.kind()) == 1
                    }),
                );
            }
            return Ok(());
        }
        _ => {}
    }
    visit_resolved_operands(
        this.program(),
        body,
        alias.as_slice(),
        wide_parts,
        inst,
        |v, _| {
            mark_wide_use(temps, alias, wide_parts, wide, grown, v, false);
            Ok::<_, Error>(())
        },
    )
}
const kFoldDistance: i32 = 8;

impl<'q> Selecting<'q> {
    pub fn fuse_atomic(&mut self, id: u32) {
        {
            let body = self.body();
            let inst = &body.instructions[id as usize];
            let t = self.state_.temps_[inst.result as usize];
            if self.state_.level_ < 1 || inst.r#type.kind() == TypeKind::I128 {
                return;
            }
            let next_work = |mut next: u32| {
                while next != kNoId {
                    let step = &body.instructions[next as usize];
                    if self.state_.marks_[next as usize] & IM_DEAD == 0
                        && (step.result == kNoId
                            || self.state_.temps_[step.result as usize].flags & TF_ALIAS == 0)
                    {
                        break;
                    }
                    next = step.next;
                }
                next
            };
            let reader = next_work(inst.next);
            if reader == kNoId || reader != t.user {
                return;
            }
            let user = &body.instructions[reader as usize];
            let own = Value::temp(inst.result);
            if user.op == Opcode::Branch {
                if self.resolve(user.ops[0]) == own {
                    self.state_.temps_[inst.result as usize].flags |= TF_FUSED;
                }
                return;
            }
            let pred = ComparePredicate(user.sub);
            if user.op != Opcode::Compare
                || user.result == kNoId
                || (pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
                || self.resolve(user.ops[0]) != own
                || (inst.op == Opcode::AtomicAddFetch && user.r#type != inst.r#type)
            {
                return;
            }
            let zero = self.resolve(user.ops[1]);
            let c = self.state_.temps_[user.result as usize];
            if zero.kind != ValueKind::Integer
                || (self.literal(zero).low | self.literal(zero).high) != 0
                || c.flags & (TF_ALIAS | TF_GLOBAL) != 0
                || c.uses != 1
                || c.user == kNoId
                || next_work(user.next) != c.user
            {
                return;
            }
            let branch = &body.instructions[c.user as usize];
            if branch.op != Opcode::Branch
                || self.resolve(branch.ops[0]) != Value::temp(user.result)
            {
                return;
            }
            self.state_.temps_[inst.result as usize].flags |= TF_TESTED;
            self.state_.temps_[user.result as usize].flags |= TF_FUSED;
        }
    }
}

impl<'q> Selecting<'q> {
    pub fn literal_operation(&mut self, inst: &Instruction) -> Result<Value, BadAlloc> {
        if !inst.r#type.is_integer() || inst.r#type.kind() == TypeKind::I128 {
            return Ok(Value::none());
        }
        let a = self.resolve(inst.ops[0]);
        if a.kind != ValueKind::Integer {
            return Ok(Value::none());
        }
        {
            let mut value = self.literal(a).low;
            if inst.op == Opcode::Unary {
                match UnaryOp(inst.sub) {
                    UnaryOp::Neg => value = 0u64.wrapping_sub(value),
                    UnaryOp::BitNot => value = !value,
                    _ => return Ok(Value::none()),
                }
            } else if inst.op == Opcode::Binary {
                let b = self.resolve(inst.ops[1]);
                if b.kind != ValueKind::Integer {
                    return Ok(Value::none());
                }
                let right = self.literal(b).low;
                let width = integer_bits(inst.r#type.kind());
                let mask = if width == 64 {
                    u64::MAX
                } else {
                    (1u64 << width) - 1
                };
                match BinaryOp(inst.sub) {
                    BinaryOp::Add => value = value.wrapping_add(right),
                    BinaryOp::Sub => value = value.wrapping_sub(right),
                    BinaryOp::Mul => value = value.wrapping_mul(right),
                    BinaryOp::And => value &= right,
                    BinaryOp::Or => value |= right,
                    BinaryOp::Xor => value ^= right,
                    BinaryOp::Shl => {
                        if right >= u64::from(width) {
                            return Ok(Value::none());
                        }
                        value <<= right;
                    }
                    BinaryOp::UShr => {
                        if right >= u64::from(width) {
                            return Ok(Value::none());
                        }
                        value = (value & mask) >> right;
                    }
                    BinaryOp::Shr => {
                        if right >= u64::from(width) {
                            return Ok(Value::none());
                        }
                        value = (((value << (64 - width)) as i64 >> (64 - width)) >> right) as u64;
                    }
                    _ => return Ok(Value::none()),
                }
            } else if inst.op == Opcode::Convert {
                let source = convert_source_type(inst);
                if !source.is_integer() || source.kind() == TypeKind::I128 {
                    return Ok(Value::none());
                }
                let width = integer_bits(source.kind());
                match ConvertOp(inst.sub) {
                    ConvertOp::SExt => {
                        value = ((value << (64 - width)) as i64 >> (64 - width)) as u64
                    }
                    ConvertOp::ZExt => {
                        if width != 64 {
                            value &= (1u64 << width) - 1;
                        }
                    }
                    ConvertOp::Trunc => {}
                    _ => return Ok(Value::none()),
                }
            } else {
                return Ok(Value::none());
            }
            let bits = Literal {
                low: value,
                high: if (value as i64) < 0 { u64::MAX } else { 0 },
            };
            self.add_literal(normalize_literal(inst.r#type.kind(), bits))
        }
    }
}

// The selector owns dense instruction rows. Keep the measured native
// clobber and prepass walks with that invariant rather than making
// allocation consumers reconstruct it.

enum PrepassSlow<'inst> {
    Done,
    ReturnHintChain(Value),
    BinaryDiv(ValidIdx<'inst>, i32, Value),
}

struct CallHints<'s> {
    arg_types: &'s mut Vec<Type>,
    arg_classes: &'s mut Vec<u8>,
    call_layouts: &'s mut super::call_abi_h::CallLayoutCache,
    i386: bool,
    regparm: u8,
    level: i32,
}
struct BlockPrepass<'i, 't, 'a> {
    program: &'a Program,
    body: &'a FunctionBody,
    insts: IndexSpace<'i>,
    temps: IndexSpace<'t>,
    body_insts: DenseSlice<'i, 'a, Instruction>,
    body_temps: DenseSlice<'t, 'a, super::lowir_program_h::Temp>,
    b: u32,
    next_clobber: [i32; 32],
    next_early: [i32; 32],
    touched: u32,
}

impl<'i, 't> BlockPrepass<'i, 't, '_> {
    #[inline]
    fn mask_for(&self, t: &TempInfo) -> u32 {
        let last = if t.last < t.def { t.def } else { t.last };
        let mut forbid = if last == i32::MAX { !self.touched } else { 0 };
        let mut m = self.touched;
        while m != 0 {
            let r = m.trailing_zeros() as usize;
            if self.next_clobber[r] < last || self.next_early[r] <= last {
                forbid |= 1u32 << r;
            }
            m &= m - 1;
        }
        forbid
    }
    fn scan<'b>(
        &mut self,
        s: &mut SelectorState,
        rev_ids: &mut impl Iterator<Item = &'b ValidIdx<'i>>,
        counts: &mut Vec<(u32, i32)>,
        dividends: &[(u32, i32)],
    ) -> Result<PrepassSlow<'i>, SelectionError>
    where
        'i: 'b,
    {
        let Self {
            body,
            insts,
            temps,
            body_insts,
            body_temps,
            b,
            ..
        } = *self;
        let marks_d = insts.slice(&s.marks_);
        let pos_d = insts.slice(&s.pos_);
        let clobber_d = insts.slice(&s.clobber_);
        let early_d = insts.slice(&s.early_);
        let mut temp_info = temps.slice_mut(&mut s.temps_);
        let alias_d = temps.slice(&s.alias_);
        let incoming_words = &s.incoming_words_;
        let arg_types = &mut s.arg_types_;
        let arg_classes = &mut s.arg_classes_;
        let call_layouts = &mut s.call_layouts_;
        let i386 = s.i386_;
        let regparm = s.regparm_;
        let level = s.level_;
        for &id in rev_ids.by_ref() {
            if !Selecting::live_mark(marks_d[id]) {
                continue;
            }
            let pos = pos_d[id];
            let clobber = clobber_d[id];
            let early = early_d[id];
            let inst = &body_insts[id];
            if let Some(res) = temps.next_link(inst.result) {
                let t = &mut temp_info[res];
                if t.flags
                    & (TF_ALIAS
                        | TF_DEAD
                        | TF_LAZY
                        | TF_FOLDED
                        | TF_FUSED
                        | TF_TESTED
                        | TF_ROTATED
                        | TF_RMW)
                    == 0
                {
                    t.forbid = self.mask_for(t);
                    for &(temp, last) in counts.iter() {
                        if temp == res.raw()
                            && last == t.last
                            && self.next_clobber[RCX as usize] == t.last
                            && self.next_early[RCX as usize] == t.last
                        {
                            t.forbid &= !(1 << RCX);
                        }
                    }
                    for &(temp, last) in dividends {
                        if temp == res.raw()
                            && last == t.last
                            && self.next_clobber[RAX as usize] == t.last
                            && self.next_early[RAX as usize] == t.last
                        {
                            t.forbid &= !(1 << RAX);
                        }
                    }
                }
            }
            if inst.op == Opcode::Call && (inst.result as usize) < incoming_words.len() {
                let pair = incoming_words[inst.result as usize];
                for v in [pair.lo, pair.hi] {
                    if v.kind == ValueKind::Temp {
                        let t = &mut temp_info[temps.expect(v.index)];
                        t.forbid = self.mask_for(t);
                    }
                }
            }
            let mut m = clobber;
            while m != 0 {
                self.next_clobber[m.trailing_zeros() as usize] = pos;
                m &= m - 1;
            }
            let mut m = early;
            while m != 0 {
                self.next_early[m.trailing_zeros() as usize] = pos;
                m &= m - 1;
            }
            self.touched |= clobber | early;
            if inst.op == Opcode::Return && inst.ops[0].kind != ValueKind::None {
                if let Some(vi) = resolve_temp(temps, alias_d, inst.ops[0]) {
                    let two_address = vi.raw() >= body.parameter_count
                        && matches!(
                            body_insts[insts.expect(body_temps[vi].def)].op,
                            Opcode::Binary | Opcode::Select
                        )
                        && !inst.r#type.is_float()
                        && !inst.r#type.is_vector();
                    if two_address && level >= 1 {
                        return Ok(PrepassSlow::ReturnHintChain(Value::temp(vi.raw())));
                    } else if !two_address {
                        let reg = if inst.r#type.is_float() || inst.r#type.is_vector() {
                            XMM0
                        } else {
                            RAX
                        };
                        let t = &mut temp_info[vi];
                        if t.hint == kNoReg && t.last == pos && t.block == b {
                            t.hint = reg;
                        }
                    }
                }
            } else if inst.op == Opcode::Binary && !inst.r#type.is_float() {
                let op = BinaryOp(inst.sub);
                if clobber & (1 << RAX) != 0 {
                    if let Some(vi) = resolve_temp(temps, alias_d, inst.ops[0]) {
                        let t = &mut temp_info[vi];
                        if t.hint == kNoReg && t.last == pos && t.block == b {
                            t.hint = RAX;
                        }
                        if level >= 1 && early & (1 << RAX) != 0 {
                            return Ok(PrepassSlow::BinaryDiv(id, pos, Value::temp(vi.raw())));
                        }
                    }
                } else if clobber & (1 << RCX) != 0
                    && (op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr)
                    && let Some(ci) = resolve_temp(temps, alias_d, inst.ops[1])
                {
                    let ct = &mut temp_info[ci];
                    if ct.hint == kNoReg && ct.last == pos && ct.block == b {
                        ct.hint = RCX;
                    }
                    if level >= 1
                        && ct.last == pos
                        && ct.block == b
                        && resolve_dense(temps, alias_d, inst.ops[0]) != Value::temp(ci.raw())
                    {
                        crate::compat::cpp_try!(vector::push(counts, (ci.raw(), pos),));
                    }
                }
            } else if inst.op == Opcode::Call {
                crate::compat::cpp_try!(self.hint_call(
                    id,
                    inst,
                    pos,
                    &mut temp_info,
                    alias_d,
                    CallHints {
                        arg_types,
                        arg_classes,
                        call_layouts,
                        i386,
                        regparm,
                        level
                    }
                ));
            }
        }
        Ok(PrepassSlow::Done)
    }
    fn hint_call(
        &self,
        id: ValidIdx<'i>,
        inst: &Instruction,
        pos: i32,
        temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
        alias_d: DenseSlice<'t, '_, Value>,
        CallHints {
            arg_types,
            arg_classes,
            call_layouts,
            i386,
            regparm,
            level,
        }: CallHints<'_>,
    ) -> Result<(), SelectionError> {
        let Self {
            program,
            body,
            insts,
            temps,
            body_insts,
            body_temps,
            b,
            ..
        } = *self;
        let sig = program.call_signature(inst);
        arg_types.clear();
        let mut emission = sig.is_some();
        let extra = if inst.extra_count != 0 {
            let start = inst.extra_first as usize;
            &body.operands[start..start + inst.extra_count as usize]
        } else {
            &[]
        };
        let params = sig.map_or(&[][..], |sig| {
            if sig.parameter_count == 0 {
                &[]
            } else {
                program.parameter_list(sig)
            }
        });
        for (a, &v) in extra.iter().enumerate() {
            let declared = if let Some(param) = params.get(a) {
                param.r#type
            } else {
                if v.kind == ValueKind::Integer || v.kind == ValueKind::Float {
                    emission = false;
                }
                if v.kind == ValueKind::Slot {
                    body.slots[v.index as usize].r#type
                } else if v.kind == ValueKind::Temp {
                    body_temps[temps.expect(v.index)].r#type
                } else {
                    Type::scalar(TypeKind::Ptr)
                }
            };
            crate::compat::cpp_try!(vector::push(arg_types, declared,));
        }
        if !body.argument_facts.is_empty() {
            super::machine_call_arguments_cpp::apply_argument_types(body, inst, arg_types);
        }
        let cached = if emission {
            Some(crate::compat::cpp_try!(
                super::emit_calls_cpp::emission_layout_index_parts(
                    program,
                    body,
                    id.raw(),
                    sig,
                    true,
                    arg_types,
                    arg_classes,
                    i386,
                    regparm,
                    call_layouts,
                )
            ))
        } else {
            crate::compat::cpp_try!(super::emit_calls_cpp::classify_scratch_arguments_parts(
                program,
                body,
                id.raw(),
                sig,
                arg_types.as_slice(),
                arg_classes,
                i386,
                regparm,
                call_layouts,
            ));
            None
        };
        let layout = match cached {
            Some(index) => call_layouts.at(index),
            None => &call_layouts.scratch,
        };
        for (&v_raw, &arg) in extra.iter().zip(layout.args.iter()) {
            if arg.part_count != 1 {
                continue;
            }
            let reg = layout.parts[arg.first_part as usize].reg;
            if reg == kNoReg {
                continue;
            }
            let Some(vi) = resolve_temp(temps, alias_d, v_raw) else {
                continue;
            };
            let t = &mut temp_info[vi];
            if t.hint != kNoReg || t.last != pos || t.block != b {
                continue;
            }
            let ok = if arg.cls == ArgClass::Xmm {
                true
            } else if arg.cls == ArgClass::Gpr {
                vi.raw() >= body.parameter_count
                    && (t.uses == 1
                        || level >= 1
                        || body_insts[insts.expect(body_temps[vi].def)].op == Opcode::Addr)
            } else {
                false
            };
            if ok {
                t.hint = reg;
            }
        }

        Ok(())
    }
}

impl<'q> Selecting<'q> {
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn inst_clobbers_pure<'t>(
        &self,
        temps: IndexSpace<'t>,
        body_temps: DenseSlice<'t, '_, super::lowir_program_h::Temp>,
        temps_d: DenseSlice<'t, '_, TempInfo>,
        alias_d: DenseSlice<'t, '_, Value>,
        rotate_d: Option<DenseSlice<'t, '_, u8>>,
        high_product_d: Option<DenseSlice<'t, '_, u8>>,
        inst: &Instruction,
        frame_addressed: &mut bool,
    ) -> Result<(u32, u32), SelectionError> {
        let body = self.body();
        let mut early = 0u32;
        let mut clobber = 0u32;
        match inst.op {
            Opcode::FrameAddress => {
                *frame_addressed = true;
            }
            Opcode::Call => {
                let program = self.program();
                let sig = program.call_signature(inst);
                let unused = temps
                    .next_link(inst.result)
                    .is_none_or(|res| temps_d[res].flags & TF_DEAD != 0 || temps_d[res].uses == 0);
                if unused
                    && let Some(sig) = sig
                    && self.fixed_memcpy_bytes(
                        inst,
                        resolve_dense(temps, alias_d, inst.ops[0]),
                        sig,
                    ) != kNoId
                {
                    return Ok((clobber, early));
                }
                clobber = self.state_.caller_saved_gprs_ | kAllXmms;
                if let Some(sig) = sig {
                    let n = inst.extra_count.min(sig.parameter_count) as usize;
                    if n != 0 {
                        let p_start = sig.first_parameter as usize;
                        let a_start = inst.extra_first as usize;
                        let params = &program.parameters[p_start..p_start + n];
                        let args = &body.operands[a_start..a_start + n];
                        for (param, &arg) in params.iter().zip(args.iter()) {
                            let t = param.r#type;
                            if t.is_object()
                                || t.kind() == TypeKind::F80
                                || t.kind() == TypeKind::I128
                            {
                                early = (1 << RDI) | (1 << RSI) | (1 << RCX);
                            }
                            if param.metadata.pass == PPM_BY_ADDRESS
                                && arg.kind == ValueKind::Temp
                                && body_temps[temps.expect(arg.index)].r#type.is_object()
                            {
                                early = (1 << RDI) | (1 << RSI) | (1 << RCX);
                            }
                        }
                    }
                }
                if inst.extra_count > sig.map_or(0, |sig| sig.parameter_count)
                    || inst.r#type.is_object()
                {
                    early = (1 << RDI) | (1 << RSI) | (1 << RCX);
                }
            }
            Opcode::Binary => {
                let op = BinaryOp(inst.sub);
                if let Some(rotate_d) = rotate_d
                    && let Some(res) = temps.next_link(inst.result)
                    && rotate_d[res] >= 254
                {
                    early = 1 << RCX;
                    clobber = early;
                    return Ok((clobber, early));
                }
                if inst.r#type.is_float() {
                    return Ok((clobber, early));
                }
                if inst.r#type.kind() == TypeKind::I128 {
                    if op == BinaryOp::Mul {
                        clobber = (1 << RAX) | (1 << RDX);
                    } else if op == BinaryOp::Div
                        || op == BinaryOp::Mod
                        || op == BinaryOp::UDiv
                        || op == BinaryOp::UMod
                    {
                        clobber = self.state_.caller_saved_gprs_ | kAllXmms;
                    } else if (op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr)
                        && resolve_dense(temps, alias_d, inst.ops[1]).kind != ValueKind::Integer
                    {
                        early = 1 << RCX;
                        clobber = early;
                    }
                    return Ok((clobber, early));
                }
                if op == BinaryOp::Div
                    || op == BinaryOp::Mod
                    || op == BinaryOp::UDiv
                    || op == BinaryOp::UMod
                {
                    let mut divisor = 0;
                    let form = self.divide_form(inst, &mut divisor);
                    if form == DivideForm::Hardware
                        || form == DivideForm::UnsignedMagic
                        || form == DivideForm::SignedMagic
                    {
                        early = (1 << RAX) | (1 << RDX);
                        clobber = early;
                    }
                } else if (op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr)
                    && resolve_dense(temps, alias_d, inst.ops[1]).kind != ValueKind::Integer
                {
                    early = 1 << RCX;
                    clobber = early;
                }
            }
            Opcode::Vector => {
                if shape_of(VectorOp(inst.sub)) == VectorShape::Blend {
                    early = 1 << XMM0;
                    clobber = early;
                }
            }

            Opcode::Convert => {
                if let Some(high_product_d) = high_product_d
                    && let Some(res) = temps.next_link(inst.result)
                    && high_product_d[res] != 0
                {
                    early = (1 << RAX) | (1 << RDX);
                    clobber = early;
                }
                if (inst.r#type.kind() == TypeKind::I128 && convert_source_type(inst).is_float())
                    || (inst.r#type.is_float()
                        && convert_source_type(inst).kind() == TypeKind::I128)
                {
                    clobber = self.state_.caller_saved_gprs_ | kAllXmms;
                }
            }
            Opcode::CopyObject => {
                if !direct_copy(
                    inst.immediate as u64,
                    (1u32 << inst.sub) as u64,
                    !self.state_.i386_ && self.state_.level_ >= 1,
                ) {
                    early = (1 << RDI) | (1 << RSI) | (1 << RCX);
                    clobber = early;
                }
            }
            Opcode::Load | Opcode::Store | Opcode::Copy => {
                if inst.r#type.is_object()
                    && !(inst.op == Opcode::Copy
                        && temps_d[temps.expect(inst.result)].flags & TF_ALIAS != 0)
                    && !direct_copy(
                        crate::compat::cpp_try!(value_bytes(inst.r#type)) as u64,
                        crate::compat::cpp_try!(value_align(inst.r#type)) as u64,
                        !self.state_.i386_ && self.state_.level_ >= 1,
                    )
                {
                    early = (1 << RDI) | (1 << RSI) | (1 << RCX);
                    clobber = early;
                }
            }
            Opcode::ZeroInit => {
                if !always_direct_zero(
                    inst.immediate as u64,
                    !self.state_.i386_ && self.state_.level_ >= 1,
                ) {
                    early = (1 << RDI) | (1 << RCX) | (1 << RAX);
                    clobber = early;
                }
            }
            Opcode::AtomicCompareExchange => {
                early = 1 << RAX;
                clobber = early;
                if inst.r#type.kind() == TypeKind::I128 {
                    early = (1 << RAX) | (1 << RDX) | (1 << RCX);
                    clobber = early;
                }
            }
            Opcode::AtomicLoad
            | Opcode::AtomicStore
            | Opcode::AtomicExchange
            | Opcode::AtomicAddFetch => {
                if inst.r#type.kind() == TypeKind::I128 {
                    early = (1 << RAX) | (1 << RDX) | (1 << RCX);
                    clobber = early;
                }
            }
            Opcode::Throw | Opcode::Resume => {
                clobber = self.state_.caller_saved_gprs_ | kAllXmms;
            }
            Opcode::EhCatch | Opcode::EhCatchAll if self.state_.eh_model_ == EhModel::Course => {
                clobber = self.state_.caller_saved_gprs_ | kAllXmms;
            }
            _ => {}
        }
        Ok((clobber, early))
    }

    pub fn prepass_block(&mut self, b: u32) -> Result<(), SelectionError> {
        let program = self.program();
        let body = self.body();
        IndexSpace::with2(
            body.instructions.len(),
            self.state_.temps_.len(),
            |insts, temps| -> Result<(), SelectionError> {
                let body_insts = insts.slice(&body.instructions);
                let body_temps = temps.slice(&body.temps);

                let mut prepass = BlockPrepass {
                    program,
                    body,
                    insts,
                    temps,
                    body_insts,
                    body_temps,
                    b,
                    next_clobber: [i32::MAX; 32],
                    next_early: [i32::MAX; 32],
                    touched: 0,
                };
                let mut block_insts_buf = std::mem::take(&mut self.state_.block_insts_);
                let loop_res: Result<(), SelectionError> = (|| {
                    let mut block_insts = insts.bounded_vec(&mut block_insts_buf);
                    let mut i = body.blocks[self.state_.blocks_[b as usize].id as usize].first;
                    while let Some(id) = insts.next_link(i) {
                        crate::compat::cpp_try!(block_insts.push(id));
                        i = body_insts[id].next;
                    }
                    let mut counts = Vec::new();
                    let mut dividends = Vec::new();
                    let mut rev_ids = block_insts.as_slice().iter().rev();
                    loop {
                        let slow = crate::compat::cpp_try!(prepass.scan(
                            self.state_,
                            &mut rev_ids,
                            &mut counts,
                            &dividends
                        ));
                        match slow {
                            PrepassSlow::Done => break,
                            PrepassSlow::ReturnHintChain(v) => {
                                self.hint_chain(v, b, RAX, false);
                            }
                            PrepassSlow::BinaryDiv(id, pos, dividend) => {
                                let inst = &body_insts[id];
                                let mut divisor = 0;
                                if self.divide_form(inst, &mut divisor) == DivideForm::Hardware
                                    && self.resolve(inst.ops[1]) != dividend
                                {
                                    let dt = self.state_.temps_[dividend.index as usize];
                                    if dt.last == pos && dt.block == b {
                                        crate::compat::cpp_try!(vector::push(
                                            &mut dividends,
                                            (dividend.index, pos),
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    if b != 0 {
                        self.retained_uses_dense(
                            insts,
                            temps,
                            block_insts.as_slice(),
                            b,
                            &prepass.next_clobber,
                            &prepass.next_early,
                        );
                    }
                    Ok(())
                })();
                self.state_.block_insts_ = block_insts_buf;
                crate::compat::cpp_try!(loop_res);
                if b == 0 {
                    let s = &mut *self.state_;
                    for t in &mut s.temps_[..body.parameter_count as usize] {
                        t.forbid = prepass.mask_for(t);
                    }
                    let iw_count = (body.parameter_count as usize).min(s.incoming_words_.len());
                    if iw_count != 0 {
                        let mut temp_info = temps.slice_mut(&mut s.temps_);
                        for pair in &s.incoming_words_[..iw_count] {
                            for v in [pair.lo, pair.hi] {
                                if v.kind == ValueKind::Temp {
                                    let t = &mut temp_info[temps.expect(v.index)];
                                    t.forbid = prepass.mask_for(t);
                                }
                            }
                        }
                    }
                }
                Ok(())
            },
        )
    }
    pub fn compute_clobbers(&mut self) -> Result<(), SelectionError> {
        let body = self.body();
        IndexSpace::with3(
            body.blocks.len(),
            body.instructions.len(),
            self.state_.temps_.len(),
            |blks, insts, temps| -> Result<(), SelectionError> {
                let body_blocks = blks.slice(&body.blocks);
                let body_insts = insts.slice(&body.instructions);
                let body_temps = temps.slice(&body.temps);
                crate::compat::cpp_try!(vector::assign(&mut self.state_.clobber_, insts.len(), 0,));
                crate::compat::cpp_try!(vector::assign(&mut self.state_.early_, insts.len(), 0,));
                crate::compat::cpp_try!(vector::assign(
                    &mut self.state_.param_last_,
                    self.state_.blocks_.len() * 6,
                    -1,
                ));
                crate::compat::cpp_try!(vector::assign(
                    &mut self.state_.avail_out_,
                    self.state_.blocks_.len(),
                    0,
                ));
                crate::compat::cpp_try!(vector::assign(
                    &mut self.state_.emitted_,
                    self.state_.blocks_.len(),
                    0,
                ));
                let mut clobber_buf = std::mem::take(&mut self.state_.clobber_);
                let mut early_buf = std::mem::take(&mut self.state_.early_);
                let mut frame_addressed = self.state_.frame_addressed_;
                let mut has_eh = false;
                let mut has_stack_alloc = false;
                let walk_res: Result<(), SelectionError> = (|| {
                    let mut clobber_d = insts.slice_mut(&mut clobber_buf);
                    let mut early_d = insts.slice_mut(&mut early_buf);
                    let mut block_idx = 0usize;
                    let mut cur_inst = kNoId;
                    loop {
                        let mut asm_id = None;
                        {
                            let marks_d = insts.slice(&self.state_.marks_);
                            let temps_d = temps.slice(&self.state_.temps_);
                            let alias_d = temps.slice(&self.state_.alias_);
                            let rotate_d = (self.state_.level_ >= 1)
                                .then(|| temps.slice(&self.state_.rotate_));
                            let high_product_d = (self.state_.level_ >= 1)
                                .then(|| temps.slice(&self.state_.high_product_));
                            let blocks = &self.state_.blocks_[block_idx..];
                            let mut blocks_iter = blocks.iter();
                            'scan: loop {
                                while let Some(id) = insts.next_link(cur_inst) {
                                    let inst = &body_insts[id];
                                    cur_inst = inst.next;
                                    if !Self::live_mark(marks_d[id]) {
                                        continue;
                                    }
                                    if inst.op == Opcode::Asm {
                                        asm_id = Some(id);
                                        break 'scan;
                                    }
                                    let (clobber, early) =
                                        crate::compat::cpp_try!(self.inst_clobbers_pure(
                                            temps,
                                            body_temps,
                                            temps_d,
                                            alias_d,
                                            rotate_d,
                                            high_product_d,
                                            inst,
                                            &mut frame_addressed
                                        ));
                                    clobber_d[id] = clobber;
                                    early_d[id] = early;
                                    let op = inst.op;
                                    if op == Opcode::EhTry || op == Opcode::EhCleanup {
                                        has_eh = true;
                                    } else if super::lowir_model_h::is_stack_instruction(op) {
                                        has_stack_alloc = true;
                                    }
                                }
                                for block in blocks_iter.by_ref() {
                                    block_idx += 1;
                                    if block.reachable {
                                        cur_inst = body_blocks[blks.expect(block.id)].first;
                                        continue 'scan;
                                    }
                                }
                                break 'scan;
                            }
                        }
                        let Some(id) = asm_id else {
                            break;
                        };
                        self.state_.frame_addressed_ = frame_addressed;
                        let (writes, has_unwind) = {
                            let plan = crate::compat::cpp_try!(self.assembly_plan(id.raw()))
                                .get()
                                .must();
                            (plan.writes, !plan.unwind_calls.is_empty())
                        };
                        frame_addressed |= has_unwind;
                        clobber_d[id] = writes;
                        early_d[id] = 0;
                    }
                    Ok(())
                })();
                self.state_.clobber_ = clobber_buf;
                self.state_.early_ = early_buf;
                self.state_.frame_addressed_ = frame_addressed;
                self.state_.has_eh_ = has_eh;
                self.state_.has_stack_alloc_ = has_stack_alloc;
                crate::compat::cpp_try!(walk_res);
                self.out().eh_records_pushed = self.state_.level_ >= 1
                    && self.state_.has_eh_
                    && !self.state_.has_stack_alloc_
                    && self.state_.eh_model_ == EhModel::Course;
                Ok(())
            },
        )
    }
}

/// Immutable allocation columns sharing the selected CFG's layout positions.
/// An admitted position lends its original cells without resizing or
/// reordering the columns.
pub(super) struct AllocationBlockColumns<'a> {
    base: &'a [i32],
    blocks: &'a [BlockInfo],
    successors: &'a [u32],
    count: usize,
}

pub(super) struct AllocationBlockRow<'a, 'owner> {
    owner: &'owner AllocationBlockColumns<'a>,
    index: usize,
}

impl<'a> AllocationBlockColumns<'a> {
    #[inline(always)]
    pub(super) fn new(base: &'a [i32], blocks: &'a [BlockInfo], successors: &'a [u32]) -> Self {
        let count = base
            .len()
            .min(blocks.len())
            .min(successors.len().saturating_sub(1));
        Self {
            base,
            blocks,
            successors,
            count,
        }
    }

    #[inline(always)]
    pub(super) fn row(&self, b: u32) -> AllocationBlockRow<'a, '_> {
        let index = b as usize;
        assert!(
            index < self.count,
            "allocation block row outside its columns"
        );
        AllocationBlockRow { owner: self, index }
    }
}

impl AllocationBlockRow<'_, '_> {
    #[inline(always)]
    pub(super) fn base(&self) -> i32 {
        self.owner.base[self.index]
    }

    #[inline(always)]
    pub(super) fn instruction_count(&self) -> u32 {
        self.owner.blocks[self.index].count
    }

    #[inline(always)]
    pub(super) fn successor_count(&self) -> u32 {
        self.owner.successors[self.index + 1] - self.owner.successors[self.index]
    }
}

impl<'q> Selecting<'q> {
    /// Allocation callbacks need a borrowed instruction already attached to
    /// the visited identity. The body is a retained immutable selection input.
    /// Demand the next link only after the callback succeeds.
    #[inline(always)]
    pub(super) fn for_each_allocation_inst<E>(
        &mut self,
        mut f: impl FnMut(&mut Self, u32, u32, &'q Instruction) -> Result<(), E>,
    ) -> Result<(), E> {
        let body = self.body();
        let mut b = 0u32;
        while (b as usize) < self.state_.blocks_.len() {
            let block = &self.state_.blocks_[b as usize];
            if !block.reachable {
                b = b.wrapping_add(1);
                continue;
            }
            let mut i = body.blocks[block.id as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                f(self, i, b, inst)?;
                i = inst.next;
            }
            b = b.wrapping_add(1);
        }
        Ok(())
    }

    /// A frequency guard receives operands and an immutable table by
    /// separate loans. Admit each demanded alias row, not the whole alias
    /// table, and keep the original early exit on a non-temp or empty row.
    #[inline(always)]
    pub(super) fn resolve_allocation_alias(aliases: &[Value], mut value: Value) -> Value {
        while value.kind == ValueKind::Temp {
            let next = aliases[value.index as usize];
            if next.kind == ValueKind::None {
                break;
            }
            value = next;
        }
        value
    }
}

#[cfg(test)]
#[path = "analysis/allocation_columns_tests.rs"]
mod allocation_columns_tests;

#[path = "analysis/slots.rs"]
mod slots;
use slots::{normalize_literal, width_bits};
#[path = "analysis/addressing.rs"]
mod addressing;
use addressing::is_pure;
#[path = "analysis/instruction_folding.rs"]
mod instruction_folding;
use instruction_folding::mark_wide_use;
