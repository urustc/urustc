//! Emit blocks, edges, terminators and exception-handling instructions.
use super::allocation_cpp::Error;
use super::backend_error_h::BackendError;
use super::division_width_cpp::narrow_variable_divides;
use super::eh_record_h::*;
use super::function_selector_h::Selecting;
use super::lowir_instruction_h::Instruction;
use super::lowir_model_h::{BranchPrediction, swapped};
use super::lowir_types_h::{ComparePredicate, Opcode, TypeKind, ValueKind};
use super::mir_h::*;
use super::selector_facts_h::*;
use crate::compat::indexed::IndexSpace;
use crate::compat::node::Must as _;

impl<'q> Selecting<'q> {
    pub fn emit_and_test(&mut self, conj: &Instruction, set: bool) -> Result<Cond, Error> {
        {
            let r#type = conj.r#type;
            let kind = if r#type.is_pointer() {
                TypeKind::Ptr
            } else {
                r#type.kind()
            };
            let mut test_type = r#type;
            let mut x = self.resolve(conj.ops[0]);
            let mut y = self.resolve(conj.ops[1]);
            let mut folded_memory = false;
            for v in [x, y] {
                if v.kind == ValueKind::Temp
                    && self.state_.temps_[v.index as usize].flags & TF_FOLDED != 0
                {
                    let body = self.body();
                    test_type = body.instructions[body.temps[v.index as usize].def as usize].r#type;
                    folded_memory = true;
                }
            }
            if self.state_.level_ >= 1
                && conj.result != super::lowir_instruction_h::kNoId
                && self.state_.byte_only_[conj.result as usize] != 0
            {
                test_type = super::lowir_types_h::Type::scalar(TypeKind::U8);
            }
            let tested = |this: &Self, v: super::lowir_instruction_h::Value| {
                v.kind == ValueKind::Temp
                    && this.state_.temps_[v.index as usize].flags & TF_TESTED != 0
            };
            if tested(self, x) {
                std::mem::swap(&mut x, &mut y);
            }
            let mut cond = if set { CC_NE } else { CC_E };
            if tested(self, y) {
                let body = self.body();
                let bit = &body.instructions[body.temps[y.index as usize].def as usize];
                let k = crate::compat::cpp_try!(self.rm_operand(
                    bit.ops[1],
                    body.temps[y.index as usize].r#type,
                    self.state_.emit_scratch_,
                ));
                let mut a = crate::compat::cpp_try!(self.rm_operand(
                    x,
                    r#type,
                    self.state_.select_scratch_
                ));
                if a.kind != OperandKind::Reg {
                    crate::compat::cpp_try!(self.load_into(self.state_.select_scratch_, a, kind));
                    a = Operand::make_reg(self.state_.select_scratch_);
                }
                let mut b = k;
                if b.kind == OperandKind::Mem {
                    crate::compat::cpp_try!(self.load_into(self.state_.emit_scratch_, b, kind));
                    b = Operand::make_reg(self.state_.emit_scratch_);
                }
                crate::compat::cpp_try!(self.emit2(Op::Bt, kind, a, b));
                cond = if set { CC_B } else { CC_AE };
            } else {
                let mut a = crate::compat::cpp_try!(self.rm_operand(
                    x,
                    test_type,
                    self.state_.select_scratch_
                ));
                let mut b = crate::compat::cpp_try!(self.rm_operand(
                    y,
                    test_type,
                    self.state_.emit_scratch_
                ));
                if a.kind == OperandKind::Imm
                    || (a.kind != OperandKind::Reg && b.kind == OperandKind::Reg)
                {
                    std::mem::swap(&mut a, &mut b);
                }
                if a.kind == OperandKind::Imm || a.kind == OperandKind::Symbol {
                    crate::compat::cpp_try!(self.load_into(self.state_.select_scratch_, a, kind));
                    a = Operand::make_reg(self.state_.select_scratch_);
                }
                if b.kind == OperandKind::Mem || b.kind == OperandKind::Symbol {
                    let scratch =
                        if a.kind == OperandKind::Reg && a.reg == self.state_.emit_scratch_ {
                            self.state_.select_scratch_
                        } else {
                            self.state_.emit_scratch_
                        };
                    crate::compat::cpp_try!(self.load_into(scratch, b, kind));
                    b = Operand::make_reg(scratch);
                }
                if self.state_.level_ >= 1
                    && b.kind == OperandKind::Imm
                    && (a.kind == OperandKind::Mem || a.kind == OperandKind::Reg)
                {
                    let original = super::type_kinds_h::register_bytes(test_type.kind());
                    let all = if original == 8 {
                        u64::MAX
                    } else {
                        (1u64 << (8 * original)) - 1
                    };
                    let mask = b.imm as u64 & all;
                    // A one-bit sign mask needs the same flags as a
                    // comparison with zero. Keep that comparison explicit
                    // so a preceding zero branch can supply them too.
                    if self.state_.level_ >= 3
                        && !self.state_.i386_
                        && a.kind == OperandKind::Reg
                        && mask == (all >> 1) + 1
                    {
                        crate::compat::cpp_try!(self.emit2(
                            Op::Cmp,
                            test_type.kind(),
                            a,
                            Operand::make_imm(0, 0)
                        ));
                        return Ok(if set { CC_S } else { CC_NS });
                    }
                    if mask != 0 {
                        let mut offset = if a.kind == OperandKind::Mem && folded_memory {
                            mask.trailing_zeros() / 8
                        } else {
                            0
                        };
                        let mut window = mask >> (8 * offset);
                        let mut bytes = if window <= 0xff {
                            1
                        } else if window <= 0xffff {
                            2
                        } else if window <= 0xffffffff {
                            4
                        } else {
                            8
                        };
                        if bytes == 2 && original >= 4 {
                            offset = offset.min(original - 4);
                            window = mask >> (8 * offset);
                            bytes = 4;
                        }
                        if bytes < original
                            && offset + bytes <= original
                            && (a.kind != OperandKind::Mem
                                || i64::from(a.disp) + i64::from(offset) <= i64::from(i32::MAX))
                        {
                            if a.kind == OperandKind::Mem {
                                a = a.displaced(offset as i32);
                            }
                            b = Operand::make_imm(window as i64, 0);
                            test_type = super::lowir_types_h::Type::scalar(if bytes == 1 {
                                TypeKind::U8
                            } else if bytes == 2 {
                                TypeKind::U16
                            } else {
                                TypeKind::U32
                            });
                        }
                    }
                }
                crate::compat::cpp_try!(self.emit2(Op::Test, test_type.kind(), a, b));
            }
            Ok(cond)
        }
    }
    /// The condition for `x == LEAST` or `x != LEAST` after a comparison of
    /// `x` with 1, where `LEAST` is the least signed 64-bit value: `x - 1`
    /// overflows there only. This spares the constant, which no comparison
    /// can hold and which marks the absent `Option` of many Rust types.
    pub(super) fn least_value_test(&self, compare: &Instruction) -> Option<Cond> {
        let against = self.resolve(compare.ops[1]);
        if self.state_.level_ < 2
            || self.state_.i386_
            || compare.op != Opcode::Compare
            || super::type_kinds_h::register_bytes(compare.r#type.kind()) != 8
            || !compare.r#type.is_integer()
            || against.kind != ValueKind::Integer
            || self.literal(against).low != 1 << 63
        {
            return None;
        }
        match ComparePredicate(compare.sub) {
            ComparePredicate::Eq => Some(CC_O),
            ComparePredicate::Ne => Some(CC_NO),
            _ => None,
        }
    }
    pub fn compare_flags(&mut self, compare: &Instruction) -> Result<Cond, Error> {
        {
            let least = self.least_value_test(compare);
            let r#type = compare.r#type;
            let kind = if r#type.is_pointer() {
                TypeKind::Ptr
            } else {
                r#type.kind()
            };
            let logical_not = compare.op == Opcode::Unary;
            let mut pred = if logical_not {
                ComparePredicate::Eq
            } else {
                ComparePredicate(compare.sub)
            };
            let mut a = crate::compat::cpp_try!(self.rm_operand(
                compare.ops[0],
                r#type,
                self.state_.select_scratch_,
            ));
            if r#type.is_float() {
                let mut right = crate::compat::cpp_try!(self.rm_operand(
                    compare.ops[1],
                    r#type,
                    self.state_.emit_scratch_,
                ));
                let swap = pred == ComparePredicate::Lt
                    || pred == ComparePredicate::Le
                    || pred == ComparePredicate::Ugt
                    || pred == ComparePredicate::Uge;
                if swap {
                    std::mem::swap(&mut a, &mut right);
                }
                crate::compat::cpp_try!(self.emit2(Op::FCmp, kind, a, right));
                return Ok(match pred {
                    ComparePredicate::Gt | ComparePredicate::Lt => CC_A,
                    ComparePredicate::Ge | ComparePredicate::Le => CC_AE,
                    ComparePredicate::Ult | ComparePredicate::Ugt => CC_B,
                    _ => CC_BE,
                });
            }
            let mut b = if logical_not {
                Operand::make_imm(0, 0)
            } else if least.is_some() {
                Operand::make_imm(1, 0)
            } else {
                crate::compat::cpp_try!(self.rm_operand(
                    compare.ops[1],
                    r#type,
                    self.state_.emit_scratch_,
                ))
            };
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
                crate::compat::cpp_try!(self.load_into(self.state_.select_scratch_, a, kind));
                a = Operand::make_reg(self.state_.select_scratch_);
            }
            let width = if logical_not {
                kind
            } else {
                self.compare_width(compare, &a)
            };
            if a.kind == OperandKind::Mem && b.kind == OperandKind::Reg {
                std::mem::swap(&mut a, &mut b);
                pred = swapped(pred);
            }
            crate::compat::cpp_try!(self.emit2(Op::Cmp, width, a, b));
            Ok(least.unwrap_or(int_cond(pred)))
        }
    }
    pub fn emit_eh(&mut self, id: u32) -> Result<(), Error> {
        {
            let inst = &self.body().instructions[id as usize];
            if self.state_.eh_model_ == EhModel::Host {
                if inst.op == Opcode::EhCatchAll && self.state_.eh_.eh_sites_[id as usize] != 0 {
                    crate::compat::cpp_try!(self.emit1(
                        Op::CatchAll,
                        TypeKind::Void,
                        Operand::make_frame(self.output().eh.slot.wrapping_add(8)),
                    ))
                    .aux = inst.immediate as u32;
                }
                return Ok(());
            }
            match inst.op {
                Opcode::EhTry | Opcode::EhCleanup => {
                    if inst.ops[0].kind != ValueKind::Block {
                        crate::compat::cpp_try!(self.emit(Op::EhMark, TypeKind::Void));
                        return Ok(());
                    }
                    crate::compat::cpp_try!(self.emit(Op::EhPush, TypeKind::Void));
                    let at = self.output().insts.len() - 1;
                    let target = self.state_.blocks_
                        [self.state_.layout_of_[inst.ops[0].index as usize] as usize]
                        .mir;
                    let push = &mut self.out().insts[at];
                    push.ops[0] = Operand::make_label(target);
                    push.nops = 1;
                    push.aux = if inst.op == Opcode::EhTry {
                        kEhTry
                    } else {
                        kEhCleanup
                    } as u32;
                    if !self.output().eh_records_pushed {
                        let slot =
                            crate::compat::cpp_try!(self.frame_alloc(kEhRecordBytes as u64, 8));
                        self.out().insts[at].aux2 = slot as u32;
                    }
                }
                Opcode::EhEnd => {
                    crate::compat::cpp_try!(self.emit(Op::EhPop, TypeKind::Void));
                }
                Opcode::EhCatch | Opcode::EhCatchAll => {
                    let clause = crate::compat::cpp_try!(self.emit(Op::EhCatch, TypeKind::Void));
                    clause.aux = inst.immediate as u32;
                    if inst.op == Opcode::EhCatch {
                        clause.ops[0] = Operand::make_symbol(inst.ops[0].index, 0);
                        clause.nops = 1;
                    }
                }
                _ => {
                    return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                        c"exception filters are not supported by the native runtime",
                    ))
                    .into());
                }
            }
            Ok(())
        }
    }
}

use super::call_abi_h::{arg_gpr_slot, value_align, value_bytes};
use super::frame_layout_cpp::{drop_dead_frame_stores, order_frame, share_frame_objects};
use super::internal_error_h::InternalError;
use super::lowir_instruction_h::{Value, convert_source_type, kNoId};
use super::lowir_program_h::own_name_block as own_name;
use super::lowir_types_h::Type;
use super::mir_cleanup_h::*;
use super::switch_plan_h::{
    CaseCluster, cluster_switch_cases, kNativeSearchGaps, kNativeSearchRuns, kNativeSwitchTargets,
    native_table,
};
use super::type_kinds_h::{narrow_integer, signed_integer};
use crate::compat::vector;

fn conditional(term: &Instruction) -> bool {
    term.op == Opcode::Branch || term.op == Opcode::Switch
}
fn returns_twice(program: &super::lowir_program_h::Program, callee: Value) -> bool {
    if callee.kind != ValueKind::Symbol {
        return false;
    }
    let kind = program.nonlocal_function(callee.index);
    kind == super::lowir_program_h::NonlocalFunction::Setjmp
        || kind == super::lowir_program_h::NonlocalFunction::ReturnsTwice
}

fn split_transfers(moves: &[SplitMove], from: u32, to: u32) -> (usize, usize) {
    let less = |a: (u32, u32), b: (u32, u32)| {
        if a.0 != b.0 { a.0 < b.0 } else { a.1 < b.1 }
    };
    let move_key = |mv: &SplitMove| (mv.from, mv.to);
    let key = (from, to);
    let (mut first, mut len) = (0, moves.len());
    while len > 0 {
        let half = len / 2;
        let middle = first + half;
        if less(move_key(&moves[middle]), key) {
            first = middle + 1;
            len -= half + 1;
        } else if less(key, move_key(&moves[middle])) {
            len = half;
        } else {
            let mut left = first;
            let mut count = middle - first;
            while count > 0 {
                let half = count / 2;
                let m = left + half;
                if less(move_key(&moves[m]), key) {
                    left = m + 1;
                    count -= half + 1;
                } else {
                    count = half;
                }
            }
            let mut right = middle + 1;
            let mut count = first + len - right;
            while count > 0 {
                let half = count / 2;
                let m = right + half;
                if less(key, move_key(&moves[m])) {
                    count = half;
                } else {
                    right = m + 1;
                    count -= half + 1;
                }
            }
            return (left, right);
        }
    }
    (first, first)
}
fn split_edge(moves: &[SplitMove], from: u32, to: u32) -> bool {
    if moves.is_empty() {
        return false;
    }
    let range = split_transfers(moves, from, to);
    range.0 != range.1
}

impl<'q> Selecting<'q> {
    pub fn select(&mut self, symbol: u32, extra_preserved_gprs: u32) -> Result<(), Error> {
        crate::compat::cpp_try!(self.reset(symbol));
        self.state_.used_callee_saved_ |= extra_preserved_gprs;
        self.out().word_bytes = self.stack_word() as u8;
        self.out().wide_bulk = !self.state_.i386_ && self.state_.level_ >= 1;
        self.out().cold = self.program().symbols[symbol as usize].metadata.facts.flags
            & super::lowir_types_h::SF_COLD.0
            != 0;
        self.out().align_loops =
            self.state_.level_ >= 2 && !self.output().cold && !self.state_.code16gcc_;
        self.out().o3_layout =
            self.state_.level_ >= 3 && !self.output().cold && !self.state_.code16gcc_;
        let signature = self.signature();
        crate::compat::cpp_try!(self.classify_signature(signature));
        self.state_.excluded_ = 0;
        crate::compat::cpp_try!(self.build_cfg());
        if self.state_.eh_model_ == EhModel::Host {
            crate::compat::cpp_try!(self.analyze_host_eh());
        }
        crate::compat::cpp_try!(self.analyze_slots());
        crate::compat::cpp_try!(self.resolve_aliases());
        crate::compat::cpp_try!(self.find_scaled_offsets());
        crate::compat::cpp_try!(self.find_wide_parts());
        crate::compat::cpp_try!(self.count_uses());
        crate::compat::cpp_try!(self.eliminate_dead());
        crate::compat::cpp_try!(self.place_uses());
        crate::compat::cpp_try!(self.find_addresses());
        crate::compat::cpp_try!(self.find_folds());
        crate::compat::cpp_try!(self.find_rmw());
        crate::compat::cpp_try!(self.find_high_products());
        crate::compat::cpp_try!(self.find_byte_booleans());
        self.extend_lifetimes();
        crate::compat::cpp_try!(self.compute_clobbers());
        let mut b = 0;
        while b < self.state_.blocks_.len() {
            if self.state_.blocks_[b].reachable {
                crate::compat::cpp_try!(self.prepass_block(b as u32));
            }
            b += 1;
        }
        let body = self.body();
        for s in 0..body.slots.len() {
            let ty = body.slots[s].r#type;
            if self.state_.slot_state_[s] == SS_NORMAL
                && ty.is_object()
                && crate::compat::cpp_try!(value_align(ty)) > 16
                && crate::compat::cpp_try!(value_align(ty)) > self.output().aligned_base
            {
                self.out().aligned_base = crate::compat::cpp_try!(value_align(ty));
            }
        }
        self.state_.excluded_ |= reserved_gprs(self.output());
        self.state_.rbp_free_ = !self.state_.i386_
            && self.state_.level_ >= 1
            && self.state_.eh_model_ == EhModel::Host
            && self.signature().boundary.arity != super::ir_symbol_model_h::CAM_VARIADIC
            && self.output().aligned_base == 0
            && !self.state_.frame_addressed_;
        if self.state_.level_ >= 1 {
            crate::compat::cpp_try!(self.for_each_inst(|this, id, _| -> Result<(), Error> {
                let inst = &this.body().instructions[id as usize];
                if this.state_.marks_[id as usize] & IM_DEAD != 0 {
                    return Ok(());
                }
                if inst.op == Opcode::Call
                    && returns_twice(this.program(), this.resolve(inst.ops[0]))
                {
                    this.state_.returns_twice_ = true;
                }
                if !this.state_.rbp_free_ {
                    return Ok(());
                }
                if super::lowir_model_h::is_stack_instruction(inst.op)
                    || inst.op == Opcode::VaStart
                    || inst.op == Opcode::VaArg
                    || inst.op == Opcode::Convert
                        && (inst.r#type.kind() == TypeKind::I128
                            || convert_source_type(inst).kind() == TypeKind::I128)
                        && super::lowir_types_h::ConvertOp(inst.sub)
                            != super::lowir_types_h::ConvertOp::SExt
                        && super::lowir_types_h::ConvertOp(inst.sub)
                            != super::lowir_types_h::ConvertOp::ZExt
                        && super::lowir_types_h::ConvertOp(inst.sub)
                            != super::lowir_types_h::ConvertOp::Trunc
                {
                    this.state_.rbp_free_ = false;
                } else if inst.op == Opcode::Call {
                    let Some(sig) = this.program().call_signature(inst) else {
                        return Ok(());
                    };
                    this.state_.rbp_free_ =
                        crate::compat::cpp_try!(this.emission_stack_align(id, sig)) <= 16;
                }
                Ok(())
            },));
        }
        crate::compat::cpp_try!(self.allocate_globals());
        crate::compat::cpp_try!(self.layout_slots());
        crate::compat::cpp_try!(self.emit_blocks());
        if self.state_.level_ >= 1 && self.state_.precise_globals_ {
            crate::compat::cpp_try!(self.hoist_latch_transfers());
        }
        for label in &self.body().code_labels {
            let mut mapped = *label;
            mapped.block =
                self.state_.blocks_[self.state_.layout_of_[label.block as usize] as usize].mir;
            crate::compat::cpp_try!(vector::push(&mut self.out().code_labels, mapped));
        }
        if self.state_.level_ >= 2 {
            crate::compat::cpp_try!(self.mark_loop_blocks());
        }
        crate::compat::cpp_try!(self.finish_frame());
        crate::compat::cpp_try!(self.simplify_machine_blocks());
        if self.state_.level_ >= 2 && !self.state_.i386_ {
            crate::compat::cpp_try!(narrow_variable_divides(self.out()));
        }
        let mir_instructions = if self.state_.level_ >= 1 {
            crate::compat::cpp_try!(self.layout_branches())
        } else {
            self.output().insts.len() as u32
        };
        if self.state_.level_ >= 1 {
            crate::compat::cpp_try!(super::upper_halves_cpp::narrow_unread_halves(self.out()));
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats().functions = self.stats().functions.wrapping_add(1);
            self.stats().lowir_instructions = self
                .stats()
                .lowir_instructions
                .wrapping_add(self.body().instructions.len() as u64);
            self.stats().mir_instructions = self
                .stats()
                .mir_instructions
                .wrapping_add(mir_instructions as u64);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats().functions.pre_increment();
            let lowir_instructions = self.body().instructions.len() as u64;
            self.stats()
                .lowir_instructions
                .add_value(lowir_instructions);
            self.stats()
                .mir_instructions
                .add_value(mir_instructions as u64);
        }
        Ok(())
    }

    fn record_dead_frame_stores(&mut self, dead: u32) {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats().dead_frame_stores =
                self.stats().dead_frame_stores.wrapping_add(dead as u64);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats().dead_frame_stores.add_value(dead as u64);
        }
    }

    fn simplify_machine_blocks(&mut self) -> Result<(), Error> {
        if self.split_o0_pair_ && !self.state_.frame_pinned_ {
            // Expose the return registers first so reload forwarding can
            // eliminate the remaining stack traffic in the same block.
            forward_return_slots(self.out())?;
            forward_home_reloads(self.out())?;
            let (out, state) = self.out_state();
            let dead = drop_dead_frame_stores(out, &state.frame_objects_)?;
            drop_unused_frame(out);
            self.record_dead_frame_stores(dead);
            return Ok(());
        }
        if self.state_.level_ >= 1 && self.body().code_labels.is_empty() {
            merge_constant_stores(self.out());
            crate::compat::cpp_try!(forward_return_slots(self.out()));
            crate::compat::cpp_try!(forward_home_reloads(self.out()));
            let o2_plus = self.state_.level_ >= 2;
            fuse_copies_into_lea(self.out(), o2_plus);
            let returns = self.state_.level_ >= 3 && !self.state_.i386_;
            fuse_adds_and_extensions(self.out(), returns, o2_plus);
            drop_redundant_tests(self.out(), false);
            crate::compat::cpp_try!(drop_redundant_copies(self.out()));
            fold_call_targets(self.out());
            drop_redundant_constants(self.out());
            hoist_zeroes(self.out());
            crate::compat::cpp_try!(forward_float_homes(self.out()));
            if !self.state_.frame_pinned_ {
                if !self.state_.i386_ {
                    let (out, state) = self.out_state();
                    crate::compat::cpp_try!(forward_frame_copies(out, &state.frame_objects_));
                }
                let (out, state) = self.out_state();
                let mut dead =
                    crate::compat::cpp_try!(drop_dead_frame_stores(out, &state.frame_objects_));
                if state.level_ >= 3 && !state.i386_ && drop_dead_gpr_writes(out) != 0 {
                    crate::compat::cpp_try!(forward_home_reloads(out));
                    dead = dead.wrapping_add(crate::compat::cpp_try!(drop_dead_frame_stores(
                        out,
                        &state.frame_objects_
                    )));
                }
                self.record_dead_frame_stores(dead);
            } else if self.state_.level_ >= 3 && !self.state_.i386_ {
                drop_dead_gpr_writes(self.out());
            }
            if !self.state_.i386_ {
                drop_unused_frame(self.out());
            }
            if !self.state_.frame_pinned_ {
                let shared = if self.state_.returns_twice_ {
                    0
                } else {
                    let o3 = self.state_.level_ >= 3;
                    let (out, state) = self.out_state();
                    share_frame_objects(out, &mut state.frame_objects_, o3)?
                };
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.stats().shared_frame_objects = self
                        .stats()
                        .shared_frame_objects
                        .wrapping_add(shared as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.stats().shared_frame_objects.add_value(shared as u64);
                }
                let (out, state) = self.out_state();
                let ordered =
                    crate::compat::cpp_try!(order_frame(out, &state.frame_objects_, shared != 0,));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.stats().ordered_frames =
                        self.stats().ordered_frames.wrapping_add(ordered as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.stats().ordered_frames.add_value(ordered as u64);
                }
            }
        }
        if self.state_.level_ >= 1 && !self.body().code_labels.is_empty() {
            merge_constant_stores(self.out());
            let o2_plus = self.state_.level_ >= 2;
            fuse_copies_into_lea(self.out(), o2_plus);
            crate::compat::cpp_try!(forward_home_reloads(self.out()));
            drop_redundant_tests(self.out(), false);
            crate::compat::cpp_try!(drop_redundant_copies(self.out()));
            fold_call_targets(self.out());
            drop_redundant_constants(self.out());
            hoist_zeroes(self.out());
            crate::compat::cpp_try!(forward_float_homes(self.out()));
            if !self.state_.frame_pinned_ {
                if !self.state_.i386_ {
                    let (out, state) = self.out_state();
                    crate::compat::cpp_try!(forward_frame_copies(out, &state.frame_objects_));
                }
                let (out, state) = self.out_state();
                let ordered =
                    crate::compat::cpp_try!(order_frame(out, &state.frame_objects_, false));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.stats().ordered_frames =
                        self.stats().ordered_frames.wrapping_add(ordered as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.stats().ordered_frames.add_value(ordered as u64);
                }
            }
        }

        Ok(())
    }

    pub fn emit_blocks(&mut self) -> Result<(), Error> {
        let body = self.body();
        let entry_loops = !self.state_.blocks_.is_empty() && self.state_.blocks_[0].preds != 0;
        let mut next = entry_loops as u32;
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.edge_first_,
            self.state_.blocks_.len() + 1,
            0,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.edge_mir_,
            self.state_.blocks_.len(),
            kNoId,
        ));
        for b in 0..self.state_.blocks_.len() {
            self.state_.edge_first_[b] = self.state_.edges_.len() as u32;
            self.state_.edge_first_[b + 1] = self.state_.edges_.len() as u32;
            if !self.state_.blocks_[b].reachable {
                continue;
            }
            if self.state_.eh_model_ == EhModel::Host
                && self.state_.eh_.eh_landing_index_[b] != kNoId
            {
                let li = self.state_.eh_.eh_landing_index_[b] as usize;
                if self.state_.eh_.live_sites()[b] == 2 {
                    self.state_.pad_mir_[b] = next;
                    self.out().eh.landings[li].pad = next;
                    next += 1;
                }
                if self.eh_selects(b as u32, li as u32) {
                    self.state_.select_mir_[b] = next;
                    self.out().eh.landings[li].select = next;
                    next += 1;
                }
            }
            self.state_.blocks_[b].mir = next;
            next += 1;
            let block = &body.blocks[self.state_.blocks_[b].id as usize];
            if block.last == kNoId || !conditional(&body.instructions[block.last as usize]) {
                continue;
            }
            for k in self.state_.succ_first_[b]..self.state_.succ_first_[b + 1] {
                let s = self.state_.succs_[k as usize] as usize;
                if !self.state_.blocks_[s].has_phi
                    && !self.eh_entry_edge(s as u32)
                    && !split_edge(&self.state_.split_moves_, b as u32, s as u32)
                {
                    continue;
                }
                let edge = EdgeBlock {
                    from: b as u32,
                    to: s as u32,
                    mir: next,
                };
                next += 1;
                crate::compat::cpp_try!(vector::push(&mut self.state_.edges_, edge));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.stats().edge_blocks = self.stats().edge_blocks.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.stats().edge_blocks.pre_increment();
                }
            }
            self.state_.edge_first_[b + 1] = self.state_.edges_.len() as u32;
        }
        self.state_.switches_.extra_mir = next;
        self.state_.switches_.trees.clear();
        self.state_.switches_.nodes.clear();
        if entry_loops {
            crate::compat::cpp_try!(self.enter_block(0));
            self.state_.position_ = -1;
            crate::compat::cpp_try!(self.begin_mir_block(
                0,
                own_name(&body.blocks[self.state_.blocks_[0].id as usize]),
                own_name(&body.blocks[self.state_.blocks_[0].id as usize]),
            ));
            crate::compat::cpp_try!(self.emit_entry());
            crate::compat::cpp_try!(self.emit1(
                Op::Jmp,
                TypeKind::Void,
                Operand::make_label(self.state_.blocks_[0].mir),
            ));
            self.end_mir_block();
        }
        let mut b = 0;
        while b < self.state_.blocks_.len() {
            if self.state_.blocks_[b].reachable {
                crate::compat::cpp_try!(self.emit_block(b as u32));
            }
            b += 1;
        }
        let mut k = 0;
        while k < self.state_.switches_.nodes.len() {
            let node = self.state_.switches_.nodes[k];
            crate::compat::cpp_try!(self.begin_mir_block(0, kNoId, kNoId));
            if self.output().blocks.len() - 1 != node.mir as usize {
                return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                    c"switch subtree block out of order",
                    InternalError::kNoLocation,
                ))
                .into());
            }
            self.state_.location_ = self.state_.switches_.trees[node.tree as usize].location;
            crate::compat::cpp_try!(self.emit_switch_tests(
                node.tree,
                (node.first, node.past),
                (node.lo, node.hi),
                node.outside_window,
                false,
            ));
            self.end_mir_block();
            k += 1;
        }
        for &(temp, reg) in &self.state_.split_homes_.cleared {
            self.state_.temps_[temp as usize].greg = reg;
        }
        self.state_.split_homes_.cleared.clear();
        Ok(())
    }
    pub fn enter_block(&mut self, b: u32) -> Result<(), Error> {
        let b = b as usize;
        self.state_.block_ = b as u32;
        for r in 0..32 {
            if self.state_.owner_[r] != kNoId {
                self.release(r as Reg);
            }
        }
        if !self.state_.split_homes_.cleared.is_empty() {
            let s = &mut *self.state_;
            let temps = &mut s.temps_;
            for &(temp, reg) in &s.split_homes_.cleared {
                temps[temp as usize].greg = reg;
            }
            s.split_homes_.cleared.clear();
        }
        if !self.state_.split_homes_.temps.is_empty() {
            let s = &mut *self.state_;
            let start = s.split_homes_.first[b] as usize;
            let end = s.split_homes_.first[b + 1] as usize;
            let temps = &mut s.temps_;
            let cleared = &mut s.split_homes_.cleared;
            for &temp in &s.split_homes_.temps[start..end] {
                let t = &mut temps[temp as usize];
                crate::compat::cpp_try!(vector::push(cleared, (temp, t.greg)));
                t.greg = kNoReg;
            }
        }
        self.state_.occupied_ = 0;
        self.state_.written_ = 0;
        self.state_.pinned_ = if self.state_.reserved_.is_empty() || self.state_.precise_globals_ {
            0
        } else {
            self.state_.reserved_[b]
        };
        self.state_.exit_block_ = self.state_.succ_first_[b] == self.state_.succ_first_[b + 1];
        self.state_.block_gregs_ = 0;
        if self.state_.precise_globals_ {
            for k in self.state_.block_globals_first_[b]..self.state_.block_globals_first_[b + 1] {
                let entry = self.state_.block_entries_[k as usize];
                let t = &mut self.state_.temps_[entry.temp as usize];
                t.block_last = entry.release;
                if entry.live_in {
                    let reg = t.greg;
                    crate::compat::cpp_try!(self.bind(entry.temp, reg));
                    self.state_.block_gregs_ |= 1u32 << reg;
                }
            }
        } else if self.state_.pinned_ != 0 {
            for k in self.state_.block_globals_first_[b]..self.state_.block_globals_first_[b + 1] {
                let temp = self.state_.block_globals_[k as usize];
                let reg = self.state_.temps_[temp as usize].greg;
                crate::compat::cpp_try!(self.bind(temp, reg));
            }
            if self.state_.exit_block_ {
                self.note_hull_last_uses(b as u32);
            }
        }
        crate::compat::cpp_try!(self.retain_parameters(b as u32));
        self.state_.written_ = 0;
        Ok(())
    }
    pub fn retain_parameters(&mut self, b: u32) -> Result<(), Error> {
        let b = b as usize;
        let params = self.body().parameter_count.min(32);
        if b == 0 {
            self.state_.avail_in_ = 0;
            for p in 0..params as usize {
                let t = self.state_.temps_[p];
                if t.flags & TF_GLOBAL != 0
                    && t.greg == kNoReg
                    && t.cls == VClass::Gpr
                    && self.incoming_reg(p as u32) != kNoReg
                {
                    self.state_.avail_in_ |= 1u32 << p;
                }
            }
            return Ok(());
        }
        self.state_.avail_in_ = 0;
        if self.state_.blocks_[b].handler
            || self.state_.preds_first_.is_empty()
            || self.state_.preds_first_[b] == self.state_.preds_first_[b + 1]
        {
            return Ok(());
        }
        {
            let s = &mut *self.state_;
            let start = s.preds_first_[b] as usize;
            let end = s.preds_first_[b + 1] as usize;
            let mut avail = !0u32;
            let emitted = &s.emitted_;
            let avail_out = &s.avail_out_;
            for &pred in &s.preds_[start..end] {
                let q = pred as usize;
                avail &= if emitted[q] != 0 { avail_out[q] } else { 0 };
            }
            s.avail_in_ = avail;
        }
        for p in 0..params as usize {
            if self.state_.avail_in_ & (1u32 << p) == 0 || self.state_.temps_[p].greg != kNoReg {
                continue;
            }
            let reg = self.incoming_reg(p as u32);
            let at = b * 6 + arg_gpr_slot(reg) as usize;
            let last = self.state_.param_last_[at];
            if last < 0
                || (self.state_.occupied_ | self.state_.pinned_) & (1u32 << reg) != 0
                || (self.state_.precise_globals_
                    && self.state_.block_def_gregs_[b] & (1u32 << reg) != 0)
            {
                continue;
            }
            self.state_.temps_[p].block_last = last;
            crate::compat::cpp_try!(self.bind(p as u32, reg));
        }
        Ok(())
    }
    pub fn emit_block(&mut self, b: u32) -> Result<(), Error> {
        let body = self.body();
        let b = b as usize;
        crate::compat::cpp_try!(self.enter_block(b as u32));
        if self.state_.eh_model_ == EhModel::Host && self.state_.eh_.eh_landing_index_[b] != kNoId {
            crate::compat::cpp_try!(self.emit_landing_pad(b as u32));
        }
        let block_id = self.state_.blocks_[b].id as usize;
        crate::compat::cpp_try!(self.begin_mir_block(
            own_name(&body.blocks[block_id]),
            kNoId,
            kNoId,
        ));
        self.state_.location_ = 0;
        self.state_.position_ = -1;
        if b == 0 && self.state_.blocks_[0].preds == 0 {
            crate::compat::cpp_try!(self.emit_entry());
        }
        let before = self.output().blocks.len();
        crate::compat::cpp_try!(IndexSpace::with2(
            body.instructions.len(),
            self.state_.temps_.len(),
            |insts, temps| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                let clobber_buf = std::mem::take(&mut self.state_.clobber_);
                let early_buf = std::mem::take(&mut self.state_.early_);
                let walk_res: Result<(), Error> = (|| {
                    let clobber_d = insts.slice(&clobber_buf);
                    let early_d = insts.slice(&early_buf);
                    let mut i = body.blocks[block_id].first;
                    loop {
                        let mut live_next = None;
                        {
                            let s = &mut *self.state_;
                            let marks_d = insts.slice(&s.marks_);
                            let pos_d = insts.slice(&s.pos_);
                            let temp_info = temps.slice(&s.temps_);
                            while let Some(id) = insts.next_link(i) {
                                let inst = body_insts.get_ref(id);
                                i = inst.next;
                                s.position_ = pos_d[id];
                                s.location_ = inst.location;
                                if !Self::live_mark(marks_d[id]) {
                                    continue;
                                }
                                if let Some(res) = temps.next_link(inst.result)
                                    && temp_info[res].flags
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
                                    continue;
                                }
                                live_next = Some((id, inst));
                                break;
                            }
                        }
                        let Some((id, inst)) = live_next else {
                            break;
                        };
                        crate::compat::cpp_try!(self.emit_inst_live(
                            id.raw(),
                            inst,
                            clobber_d[id] | early_d[id],
                        ));
                    }
                    Ok(())
                })();
                self.state_.clobber_ = clobber_buf;
                self.state_.early_ = early_buf;
                walk_res
            },
        ));
        if self.output().blocks.len() == before {
            self.end_mir_block();
        }
        let mut intact = self.state_.avail_in_;
        self.state_.written_ |= if self.state_.precise_globals_ {
            self.state_.block_gregs_
        } else {
            self.state_.pinned_
        };
        for p in 0..body.parameter_count.min(32) {
            if intact & (1u32 << p) != 0
                && self.state_.written_ & (1u32 << self.incoming_reg(p)) != 0
            {
                intact &= !(1u32 << p);
            }
        }
        self.state_.avail_out_[b] = intact;
        self.state_.emitted_[b] = 1;
        Ok(())
    }
    pub fn edge_target(&self, to: u32) -> u32 {
        let s = self.state_.layout_of_[to as usize] as usize;
        if self.state_.blocks_[s].has_phi
            || self.eh_entry_edge(s as u32)
            || split_edge(&self.state_.split_moves_, self.state_.block_, s as u32)
        {
            self.state_.edge_mir_[s]
        } else {
            self.state_.blocks_[s].mir
        }
    }
}

impl<'q> Selecting<'q> {
    fn shares_home(&self, a: u32, b: u32) -> bool {
        let roots = &self.state_.home_root_;
        (a as usize) < roots.len()
            && (b as usize) < roots.len()
            && roots[a as usize] != kNoId
            && roots[a as usize] == roots[b as usize]
    }
    pub fn emit_edge_transfers(&mut self, from: u32, to: u32) -> Result<(), Error> {
        let body = self.body();
        let from_id = self.state_.blocks_[from as usize].id;
        self.state_.moves_.clear();
        let mut i = body.blocks[self.state_.blocks_[to as usize].id as usize].first;
        while i != kNoId {
            let phi = &body.instructions[i as usize];
            if phi.op != Opcode::Phi {
                break;
            }
            if !Self::live_mark(self.state_.marks_[i as usize])
                || self.state_.temps_[phi.result as usize].flags & TF_DEAD != 0
            {
                i = phi.next;
                continue;
            }
            let incoming =
                crate::compat::cpp_try!(self.state_.phi_inputs_.incoming(body, i, from_id));
            let value = self.resolve(incoming);
            if value.kind == ValueKind::None {
                i = phi.next;
                continue;
            }
            let mut m = Move::default();
            let greg = self.state_.temps_[phi.result as usize].greg;
            // The input was stored where the phi lives when it was made.
            if greg == kNoReg
                && value.kind == ValueKind::Temp
                && self.shares_home(phi.result, value.index)
            {
                i = phi.next;
                continue;
            }
            m.dst = if greg != kNoReg {
                Operand::make_reg(greg)
            } else {
                let home = crate::compat::cpp_try!(self.home_of(phi.result));
                self.frame_home_operand(home, 0)
            };
            m.r#type = if phi.r#type.is_pointer() {
                TypeKind::Ptr
            } else {
                phi.r#type.kind()
            };
            match value.kind {
                ValueKind::Integer | ValueKind::Float => {
                    m.src = crate::compat::cpp_try!(self.imm_for(value, phi.r#type))
                }
                ValueKind::Temp => {
                    m.src = crate::compat::cpp_try!(
                        self.temp_location(value.index, self.state_.select_scratch_)
                    );
                    if m.src.kind == OperandKind::Mem
                        && self.state_.temps_[value.index as usize].cls == VClass::Gpr
                        && crate::compat::cpp_try!(value_bytes(
                            body.temps[value.index as usize].r#type,
                        )) < crate::compat::cpp_try!(value_bytes(phi.r#type))
                    {
                        m.src_type = body.temps[value.index as usize].r#type.kind();
                    }
                }
                ValueKind::Slot => {
                    m.src =
                        self.frame_home_operand(self.state_.slot_offset_[value.index as usize], 0);
                    m.address = true;
                }
                ValueKind::Symbol => m.src = self.symbol_operand(value.index, 0),
                _ => {
                    i = phi.next;
                    continue;
                }
            }
            if m.dst.kind == OperandKind::Reg {
                self.state_.written_ |= 1u32 << m.dst.reg;
            }
            crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, m));
            i = phi.next;
        }
        if !self.state_.split_moves_.is_empty() {
            let phis = self.state_.moves_.len();
            let range = split_transfers(&self.state_.split_moves_, from, to);
            for it in range.0..range.1 {
                let transfer = self.state_.split_moves_[it];
                let store = transfer.store;
                let mut set = false;
                let mut m = 0;
                while m < phis && !store {
                    set = set
                        || (self.state_.moves_[m].dst.kind == OperandKind::Reg
                            && self.state_.moves_[m].dst.reg == transfer.reg);
                    m += 1;
                }
                if set {
                    continue;
                }
                let temp = transfer.temp;
                let ty = body.temps[temp as usize].r#type;
                let reg = Operand::make_reg(transfer.reg);
                let offset = crate::compat::cpp_try!(self.home_of(temp));
                let home = self.frame_home_operand(offset, 0);
                let m = Move {
                    dst: if store { home } else { reg },
                    src: if store { reg } else { home },
                    r#type: if ty.is_pointer() {
                        TypeKind::Ptr
                    } else {
                        ty.kind()
                    },
                    ..Move::default()
                };
                if !store {
                    self.state_.written_ |= 1u32 << reg.reg;
                }
                crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, m));
            }
        }
        self.parallel_moves(None)
    }
    pub fn emit_edge_blocks(&mut self, from: u32) -> Result<(), Error> {
        {
            let body = self.body();
            for k in
                self.state_.edge_first_[from as usize]..self.state_.edge_first_[from as usize + 1]
            {
                let edge = self.state_.edges_[k as usize];
                crate::compat::cpp_try!(self.begin_mir_block(
                    0,
                    own_name(&body.blocks[self.state_.blocks_[from as usize].id as usize]),
                    own_name(&body.blocks[self.state_.blocks_[edge.to as usize].id as usize]),
                ));
                if self.eh_entry_edge(edge.to) {
                    crate::compat::cpp_try!(self.emit1(
                        Op::CatchAll,
                        TypeKind::Void,
                        Operand::make_frame(self.output().eh.slot.wrapping_add(8)),
                    ));
                    // End the MIR borrow before querying the owner. Keep the
                    // C++ emit-then-query order, including emission failure.
                    let at = self.output().insts.len() - 1;
                    let selector = self.eh_entry_selector(edge.to);
                    self.out().insts[at].aux = selector as u32;
                }
                if self.state_.blocks_[edge.to as usize].has_phi
                    || split_edge(&self.state_.split_moves_, from, edge.to)
                {
                    crate::compat::cpp_try!(self.emit_edge_transfers(from, edge.to));
                }
                crate::compat::cpp_try!(self.emit1(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(self.state_.blocks_[edge.to as usize].mir),
                ));
                self.end_mir_block();
            }
            Ok(())
        }
    }
    pub fn emit_terminator(&mut self, id: u32) -> Result<(), Error> {
        {
            let inst = &self.body().instructions[id as usize];
            match inst.op {
                Opcode::IndirectJump => {
                    let target = self.resolve(inst.ops[0]);
                    let folded = target.kind == ValueKind::Temp
                        && (self.state_.temps_[target.index as usize].flags & TF_FOLDED) != 0;
                    let pointer = Type::scalar(TypeKind::Ptr);
                    let operand = if folded {
                        crate::compat::cpp_try!(self.rm_operand(
                            target,
                            pointer,
                            self.state_.select_scratch_
                        ))
                    } else {
                        crate::compat::cpp_try!(self.reg_operand(
                            target,
                            pointer,
                            self.state_.select_scratch_
                        ))
                    };
                    // emit1 does not change the jump targets.
                    let targets = self.output().jump_targets.len() as u32;
                    let jump = crate::compat::cpp_try!(self.emit1(
                        Op::IndirectJump,
                        TypeKind::Ptr,
                        operand,
                    ));
                    jump.aux = targets;
                    jump.aux2 = inst.extra_count;
                    for k in 0..inst.extra_count {
                        let target = (&self.body().operands)
                            [inst.extra_first.wrapping_add(k) as usize]
                            .index;
                        let block = self.state_.layout_of_[target as usize];
                        let mir = self.state_.blocks_[block as usize].mir;
                        crate::compat::cpp_try!(vector::push(&mut self.out().jump_targets, mir));
                    }
                }
                Opcode::Jump => {
                    if self.state_.eh_model_ == EhModel::Host
                        && self.state_.eh_.eh_sites_[id as usize] != 0
                    {
                        crate::compat::cpp_try!(
                            self.emit_resume(self.state_.eh_.eh_sites_[id as usize])
                        );
                    } else {
                        let s = self.state_.layout_of_[inst.ops[0].index as usize];
                        if self.state_.eh_model_ == EhModel::Host {
                            let entry = self.eh_entry_selector(s);
                            if entry != 0 {
                                crate::compat::cpp_try!(self.emit1(
                                    Op::CatchAll,
                                    TypeKind::Void,
                                    Operand::make_frame(self.output().eh.slot.wrapping_add(8),),
                                ))
                                .aux = entry as u32;
                            }
                        }
                        if self.state_.blocks_[s as usize].has_phi
                            || split_edge(&self.state_.split_moves_, self.state_.block_, s)
                        {
                            crate::compat::cpp_try!(
                                self.emit_edge_transfers(self.state_.block_, s)
                            );
                        }
                        crate::compat::cpp_try!(self.emit1(
                            Op::Jmp,
                            TypeKind::Void,
                            Operand::make_label(self.state_.blocks_[s as usize].mir),
                        ));
                    }
                }
                Opcode::Branch | Opcode::Switch => {
                    for k in self.state_.edge_first_[self.state_.block_ as usize]
                        ..self.state_.edge_first_[self.state_.block_ as usize + 1]
                    {
                        let edge = self.state_.edges_[k as usize];
                        self.state_.edge_mir_[edge.to as usize] = edge.mir;
                    }
                    if inst.op == Opcode::Branch {
                        let first = self.output().insts.len();
                        crate::compat::cpp_try!(self.emit_branch(inst));
                        let prediction = BranchPrediction(inst.sub);
                        if prediction != BranchPrediction::None {
                            let on_true = self.edge_target(inst.ops[1].index);
                            let on_false = self.edge_target(inst.ops[2].index);
                            let probability = if prediction == BranchPrediction::Likely {
                                999
                            } else {
                                1
                            };
                            for branch in &mut self.out().insts[first..] {
                                if branch.opcode() != Op::Jcc {
                                    continue;
                                }
                                if branch.ops[0].symbol == on_true {
                                    branch.aux = probability;
                                } else if branch.ops[0].symbol == on_false {
                                    branch.aux = 1000 - probability;
                                }
                            }
                        }
                    } else {
                        crate::compat::cpp_try!(self.emit_switch(inst));
                    }
                }
                Opcode::Return => crate::compat::cpp_try!(self.emit_return(inst)),
                Opcode::Unreachable => {
                    crate::compat::cpp_try!(self.emit(Op::Trap, TypeKind::Void));
                }
                Opcode::Throw => {
                    if self.state_.eh_model_ == EhModel::Host {
                        return Err(crate::compat::cpp_try!(BackendError::from_cstr(c"host EH: a throw instruction (host objects throw through the eh_throw runtime role)")).into());
                    }
                    let ty = inst.r#type;
                    if !(ty.is_integer() || ty.is_pointer()) || ty.kind() == TypeKind::I128 {
                        return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                            c"throw of a non-integer payload is not supported",
                        ))
                        .into());
                    }
                    let value = crate::compat::cpp_try!(self.rm_operand(
                        inst.ops[0],
                        ty,
                        self.state_.select_scratch_,
                    ));
                    crate::compat::cpp_try!(self.emit1(Op::Throw, ty.kind(), value));
                }
                Opcode::Resume => {
                    crate::compat::cpp_try!(self.emit_resume(
                        if self.state_.eh_model_ == EhModel::Host {
                            self.state_.eh_.eh_sites_[id as usize]
                        } else {
                            0
                        },
                    ))
                }
                _ => {
                    return Err(crate::compat::cpp_try!(InternalError::from_cstr(
                        c"unsupported instruction",
                        InternalError::kNoLocation,
                    ))
                    .into());
                }
            }
            self.end_mir_block();
            self.emit_edge_blocks(self.state_.block_)
        }
    }
    pub fn emit_resume(&mut self, site: u32) -> Result<(), Error> {
        {
            if site == 0 || site == kResumeTerminal {
                crate::compat::cpp_try!(self.emit(Op::Resume, TypeKind::Void));
                return Ok(());
            }
            let target = (site - 1) as usize;
            crate::compat::cpp_try!(self.emit1(
                Op::Jmp,
                TypeKind::Void,
                Operand::make_label(if self.state_.select_mir_[target] != kNoId {
                    self.state_.select_mir_[target]
                } else {
                    self.state_.blocks_[target].mir
                }),
            ));
            Ok(())
        }
    }
    pub fn emit_branch(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let on_true = self.edge_target(inst.ops[1].index);
            let on_false = self.edge_target(inst.ops[2].index);
            let cond = self.resolve(inst.ops[0]);
            if cond.kind == ValueKind::Temp
                && self.state_.temps_[cond.index as usize].flags & (TF_FUSED | TF_TESTED) != 0
            {
                let body = self.body();
                crate::compat::cpp_try!(self.emit_compare_jump(
                    &body.instructions[body.temps[cond.index as usize].def as usize],
                    on_true,
                    on_false,
                ));
                return Ok(());
            }
            if cond.kind == ValueKind::Integer {
                let taken = self.literal(cond).low | self.literal(cond).high != 0;
                crate::compat::cpp_try!(self.emit1(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(if taken { on_true } else { on_false }),
                ));
                return Ok(());
            }
            let ty = self.type_of(if inst.ops[0].kind == ValueKind::Temp {
                inst.ops[0]
            } else {
                cond
            });
            let c = crate::compat::cpp_try!(self.rm_operand(cond, ty, self.state_.select_scratch_));
            if c.kind == OperandKind::Symbol {
                crate::compat::cpp_try!(self.emit1(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(on_true),
                ));
                return Ok(());
            }
            if c.kind == OperandKind::Imm {
                crate::compat::cpp_try!(self.emit1(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(if c.imm | c.imm_high != 0 {
                        on_true
                    } else {
                        on_false
                    }),
                ));
                return Ok(());
            }
            if ty.kind() == TypeKind::I128 {
                let mir = crate::compat::cpp_try!(self.emit3(
                    Op::WideCmpBranch,
                    TypeKind::I128,
                    c,
                    Operand::make_imm(0, 0),
                    Operand::make_label(on_true),
                ));
                mir.sub = ComparePredicate::Ne.0;
                mir.aux = on_false;
                return Ok(());
            }
            let boolean = self.state_.level_ >= 1
                && cond.kind == ValueKind::Temp
                && self.known_boolean(cond.index, 0);
            let body = self.body();
            let joined = boolean
                && self.state_.byte_only_[cond.index as usize] == 0
                && body.temps[cond.index as usize].def != kNoId
                && body.instructions[body.temps[cond.index as usize].def as usize].op
                    == Opcode::Binary
                && body.temps[cond.index as usize].r#type.kind() == TypeKind::I64;
            let step = ty.kind() == TypeKind::I32
                && c.kind == OperandKind::Reg
                && self.canonical_step(cond);
            let tested = if joined {
                TypeKind::I64
            } else if boolean {
                TypeKind::U8
            } else if ty.is_pointer() {
                TypeKind::Ptr
            } else if step {
                TypeKind::I64
            } else {
                ty.kind()
            };
            // A live boolean needs its own register, but SETcc and MOVZX
            // both leave the flags from its comparison intact.
            let mut jump = CC_NE;
            if boolean
                && c.kind == OperandKind::Reg
                && let Some(cc) = self.materialized_condition(c.reg)
            {
                jump = cc;
            } else if ty.kind() == TypeKind::I1 && c.kind == OperandKind::Mem {
                self.emit2(Op::Test, TypeKind::U8, c, Operand::make_imm(1, 0))?;
            } else {
                self.emit2(Op::Cmp, tested, c, Operand::make_imm(0, 0))?;
            }
            crate::compat::cpp_try!(self.emit1(
                Op::Jcc,
                TypeKind::Void,
                Operand::make_label(on_true),
            ))
            .sub = jump.0;
            crate::compat::cpp_try!(self.emit1(
                Op::Jmp,
                TypeKind::Void,
                Operand::make_label(on_false),
            ));
            Ok(())
        }
    }
    pub(super) fn materialized_condition(&self, reg: Reg) -> Option<Cond> {
        let f = self.output();
        let block = f.blocks.last()?;
        let ops = &f.insts[block.first as usize..];
        let (last, prefix) = ops.split_last()?;
        let (set, source) = if last.opcode() == Op::Movzx && last.ops[0].reg == reg {
            (prefix.last()?, last.ops[1].reg)
        } else {
            (last, reg)
        };
        (set.opcode() == Op::Setcc && set.ops[0].reg == source).then_some(Cond(set.sub))
    }

    pub fn emit_compare_jump(
        &mut self,
        compare: &Instruction,
        on_true: u32,
        on_false: u32,
    ) -> Result<(), Error> {
        {
            let emit_test_jump =
                |this: &mut Self, conj: &Instruction, set: bool| -> Result<(), Error> {
                    let cond = crate::compat::cpp_try!(this.emit_and_test(conj, set));
                    crate::compat::cpp_try!(this.emit1(
                        Op::Jcc,
                        TypeKind::Void,
                        Operand::make_label(on_true),
                    ))
                    .sub = cond.0;
                    crate::compat::cpp_try!(this.emit1(
                        Op::Jmp,
                        TypeKind::Void,
                        Operand::make_label(on_false),
                    ));
                    Ok(())
                };
            let atomic = |inst: &Instruction| {
                inst.op == Opcode::AtomicCompareExchange || inst.op == Opcode::AtomicAddFetch
            };
            let emit_flag_jump =
                |this: &mut Self, operation: &Instruction, set: bool| -> Result<(), Error> {
                    let nonzero = if operation.op == Opcode::AtomicCompareExchange {
                        CC_E
                    } else {
                        CC_NE
                    };
                    crate::compat::cpp_try!(this.emit1(
                        Op::Jcc,
                        TypeKind::Void,
                        Operand::make_label(on_true)
                    ))
                    .sub = if set { nonzero.0 } else { invert(nonzero).0 };
                    crate::compat::cpp_try!(this.emit1(
                        Op::Jmp,
                        TypeKind::Void,
                        Operand::make_label(on_false)
                    ));
                    Ok(())
                };
            if atomic(compare) {
                return emit_flag_jump(self, compare, true);
            }
            if compare.op == Opcode::Binary {
                return emit_test_jump(self, compare, true);
            }
            let tested = if compare.op == Opcode::Compare {
                self.resolve(compare.ops[0])
            } else {
                Value::none()
            };
            if tested.kind == ValueKind::Temp
                && self.state_.temps_[tested.index as usize].flags & TF_TESTED != 0
            {
                let body = self.body();
                let operation = &body.instructions[body.temps[tested.index as usize].def as usize];
                if atomic(operation) {
                    return emit_flag_jump(self, operation, compare.sub == ComparePredicate::Ne.0);
                }
            }
            if tested.kind == ValueKind::Temp
                && self.state_.temps_[tested.index as usize].flags & TF_TESTED != 0
            {
                let body = self.body();
                return emit_test_jump(
                    self,
                    &body.instructions[body.temps[tested.index as usize].def as usize],
                    compare.sub == ComparePredicate::Ne.0,
                );
            }
            let ty = compare.r#type;
            let kind = if ty.is_pointer() {
                TypeKind::Ptr
            } else {
                ty.kind()
            };
            let t = Operand::make_label(on_true);
            let f = Operand::make_label(on_false);
            if kind != TypeKind::I128 && !ty.is_float() {
                let cond = crate::compat::cpp_try!(self.compare_flags(compare));
                crate::compat::cpp_try!(self.emit1(Op::Jcc, TypeKind::Void, t)).sub = cond.0;
                crate::compat::cpp_try!(self.emit1(Op::Jmp, TypeKind::Void, f));
                return Ok(());
            }
            let pred = ComparePredicate(compare.sub);
            let mut a = crate::compat::cpp_try!(self.rm_operand(
                compare.ops[0],
                ty,
                self.state_.select_scratch_,
            ));
            let mut b = crate::compat::cpp_try!(self.rm_operand(
                compare.ops[1],
                ty,
                self.state_.emit_scratch_
            ));
            if kind == TypeKind::I128 {
                let mir = crate::compat::cpp_try!(self.emit3(Op::WideCmpBranch, kind, a, b, t));
                mir.sub = pred.0;
                mir.aux = on_false;
                return Ok(());
            }
            if ty.is_float() {
                let swap = pred == ComparePredicate::Lt
                    || pred == ComparePredicate::Le
                    || pred == ComparePredicate::Ugt
                    || pred == ComparePredicate::Uge;
                if swap {
                    std::mem::swap(&mut a, &mut b);
                }
                crate::compat::cpp_try!(self.emit2(Op::FCmp, kind, a, b));
                let jcc = |this: &mut Self, cond: Cond, label: Operand| -> Result<(), Error> {
                    crate::compat::cpp_try!(this.emit1(Op::Jcc, TypeKind::Void, label)).sub =
                        cond.0;
                    Ok(())
                };
                if (pred == ComparePredicate::Eq || pred == ComparePredicate::Ne)
                    && self.resolve(compare.ops[0]) == self.resolve(compare.ops[1])
                {
                    crate::compat::cpp_try!(jcc(
                        self,
                        CC_P,
                        if pred == ComparePredicate::Ne { t } else { f },
                    ));
                    crate::compat::cpp_try!(self.emit1(
                        Op::Jmp,
                        TypeKind::Void,
                        if pred == ComparePredicate::Ne { f } else { t },
                    ));
                    return Ok(());
                }
                match pred {
                    ComparePredicate::Eq => {
                        crate::compat::cpp_try!(jcc(self, CC_P, f));
                        crate::compat::cpp_try!(jcc(self, CC_E, t));
                    }
                    ComparePredicate::Ne => {
                        crate::compat::cpp_try!(jcc(self, CC_P, t));
                        crate::compat::cpp_try!(jcc(self, CC_NE, t));
                    }
                    ComparePredicate::Gt | ComparePredicate::Lt => {
                        crate::compat::cpp_try!(jcc(self, CC_A, t))
                    }
                    ComparePredicate::Ge | ComparePredicate::Le => {
                        crate::compat::cpp_try!(jcc(self, CC_AE, t))
                    }
                    ComparePredicate::Ule | ComparePredicate::Uge => {
                        crate::compat::cpp_try!(jcc(self, CC_A, f));
                        crate::compat::cpp_try!(self.emit1(Op::Jmp, TypeKind::Void, t));
                        return Ok(());
                    }
                    _ => {
                        crate::compat::cpp_try!(jcc(self, CC_AE, f));
                        crate::compat::cpp_try!(self.emit1(Op::Jmp, TypeKind::Void, t));
                        return Ok(());
                    }
                }
                crate::compat::cpp_try!(self.emit1(Op::Jmp, TypeKind::Void, f));
            }
            Ok(())
        }
    }
    pub fn emit_switch(&mut self, inst: &Instruction) -> Result<(), Error> {
        {
            let body = self.body();
            let sel = self.resolve(inst.ops[0]);
            let typed = inst.ops[0].kind == ValueKind::Temp;
            let ty = if typed {
                self.type_of(inst.ops[0])
            } else {
                Type::scalar(TypeKind::I64)
            };
            if sel.kind == ValueKind::Float || ty.is_float() {
                return Err(crate::compat::cpp_try!(BackendError::from_cstr(
                    c"switch requires an integer selector",
                ))
                .into());
            }
            let kind = if ty.is_pointer() {
                TypeKind::Ptr
            } else {
                ty.kind()
            };
            let fallback = self.edge_target(inst.ops[1].index);
            if kind == TypeKind::I128 {
                let wide =
                    crate::compat::cpp_try!(self.rm_operand(sel, ty, self.state_.select_scratch_));
                let mut k = 0;
                while k + 1 < inst.extra_count {
                    let value = self.resolve(body.operands[(inst.extra_first + k) as usize]);
                    let target =
                        self.edge_target(body.operands[(inst.extra_first + k + 1) as usize].index);
                    let right = crate::compat::cpp_try!(self.rm_operand(
                        value,
                        ty,
                        self.state_.emit_scratch_
                    ));
                    crate::compat::cpp_try!(self.emit3(
                        Op::WideSetcc,
                        TypeKind::I128,
                        Operand::make_reg(self.state_.emit_scratch_),
                        wide,
                        right,
                    ))
                    .sub = ComparePredicate::Eq.0;
                    crate::compat::cpp_try!(self.emit2(
                        Op::Cmp,
                        TypeKind::I64,
                        Operand::make_reg(self.state_.emit_scratch_),
                        Operand::make_imm(0, 0),
                    ));
                    crate::compat::cpp_try!(self.emit1(
                        Op::Jcc,
                        TypeKind::Void,
                        Operand::make_label(target),
                    ))
                    .sub = CC_NE.0;
                    k += 2;
                }
                crate::compat::cpp_try!(self.emit1(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(fallback),
                ));
                return Ok(());
            }
            let mut s =
                crate::compat::cpp_try!(self.rm_operand(sel, ty, self.state_.select_scratch_));
            if crate::compat::cpp_try!(self.emit_clustered_switch(inst, s, kind, fallback)) {
                return Ok(());
            }
            if s.kind != OperandKind::Reg {
                crate::compat::cpp_try!(self.load_into(
                    self.state_.select_scratch_,
                    s,
                    if kind == TypeKind::Ptr {
                        TypeKind::Ptr
                    } else {
                        kind
                    },
                ));
                s = Operand::make_reg(self.state_.select_scratch_);
            } else if self.state_.eh_model_ == EhModel::Host
                && sel.kind == ValueKind::Temp
                && sel.index < body.parameter_count
                && (sel.index as usize) < self.state_.narrow_observed_.len()
                && self.state_.narrow_observed_[sel.index as usize] == 0
                && narrow_integer(body.temps[sel.index as usize].r#type.kind())
                && body.temps[sel.index as usize].r#type.kind() != TypeKind::I1
            {
                let from = body.temps[sel.index as usize].r#type.kind();
                crate::compat::cpp_try!(self.emit2(
                    if signed_integer(from) {
                        Op::Sext
                    } else {
                        Op::Zext
                    },
                    from,
                    Operand::make_reg(self.state_.select_scratch_),
                    s,
                ));
                s = Operand::make_reg(self.state_.select_scratch_);
            }
            let mut k = 0;
            while k + 1 < inst.extra_count {
                let value = self.resolve(body.operands[(inst.extra_first + k) as usize]);
                let target =
                    self.edge_target(body.operands[(inst.extra_first + k + 1) as usize].index);
                let mut c = crate::compat::cpp_try!(self.rm_operand(
                    value,
                    Type::scalar(kind),
                    self.state_.emit_scratch_,
                ));
                if c.kind == OperandKind::Symbol {
                    crate::compat::cpp_try!(self.load_into(
                        self.state_.emit_scratch_,
                        c,
                        TypeKind::Ptr,
                    ));
                    c = Operand::make_reg(self.state_.emit_scratch_);
                }
                crate::compat::cpp_try!(self.emit2(Op::Cmp, kind, s, c));
                crate::compat::cpp_try!(self.emit1(
                    Op::Jcc,
                    TypeKind::Void,
                    Operand::make_label(target),
                ))
                .sub = CC_E.0;
                k += 2;
            }
            crate::compat::cpp_try!(self.emit1(
                Op::Jmp,
                TypeKind::Void,
                Operand::make_label(fallback),
            ));
            Ok(())
        }
    }
}

const kBitTestTargets: u32 = kNativeSwitchTargets;
const kBitTestMinClusters: u32 = 3;
fn fits_i32(v: i64) -> bool {
    v >= i32::MIN as i64 && v <= i32::MAX as i64
}
fn type_bounds(kind: TypeKind, lo: &mut i64, hi: &mut i64) {
    match kind {
        TypeKind::I8 => {
            *lo = i8::MIN as i64;
            *hi = i8::MAX as i64;
        }
        TypeKind::U8 => {
            *lo = 0;
            *hi = u8::MAX as i64;
        }
        TypeKind::I16 => {
            *lo = i16::MIN as i64;
            *hi = i16::MAX as i64;
        }
        TypeKind::U16 => {
            *lo = 0;
            *hi = u16::MAX as i64;
        }
        TypeKind::I32 => {
            *lo = i32::MIN as i64;
            *hi = i32::MAX as i64;
        }
        TypeKind::U32 => {
            *lo = 0;
            *hi = u32::MAX as i64;
        }
        _ => {
            *lo = i64::MIN;
            *hi = i64::MAX;
        }
    }
}
fn signed_kind(kind: TypeKind) -> bool {
    matches!(
        kind,
        TypeKind::I8 | TypeKind::I16 | TypeKind::I32 | TypeKind::I64
    )
}

impl<'q> Selecting<'q> {
    pub fn emit_clustered_switch(
        &mut self,
        inst: &Instruction,
        input: Operand,
        kind: TypeKind,
        fallback: u32,
    ) -> Result<bool, Error> {
        if self.state_.level_ < 1 && inst.extra_count < 2 * (kBitTestTargets + 1) {
            return Ok(false);
        }
        let body = self.body();
        let mut selector = input;
        let unextended = |this: &Self| {
            let source = this.resolve(inst.ops[0]);
            this.state_.eh_model_ == EhModel::Host
                && source.kind == ValueKind::Temp
                && source.index < body.parameter_count
                && (source.index as usize) < this.state_.narrow_observed_.len()
                && this.state_.narrow_observed_[source.index as usize] == 0
                && narrow_integer(body.temps[source.index as usize].r#type.kind())
                && body.temps[source.index as usize].r#type.kind() != TypeKind::I1
        };
        let canonicalize =
            |this: &mut Self, selector: &mut Operand, word: bool| -> Result<(), Error> {
                if selector.kind != OperandKind::Reg {
                    crate::compat::cpp_try!(this.load_into(
                        this.state_.select_scratch_,
                        *selector,
                        if word { TypeKind::U32 } else { kind },
                    ));
                    *selector = Operand::make_reg(this.state_.select_scratch_);
                    return Ok(());
                }
                if !word && unextended(this) {
                    let from = body.temps[this.resolve(inst.ops[0]).index as usize]
                        .r#type
                        .kind();
                    crate::compat::cpp_try!(this.emit2(
                        if signed_integer(from) {
                            Op::Sext
                        } else {
                            Op::Zext
                        },
                        from,
                        Operand::make_reg(this.state_.select_scratch_),
                        *selector,
                    ));
                    *selector = Operand::make_reg(this.state_.select_scratch_);
                }
                Ok(())
            };
        let undefined_target = |id: u32| {
            let block = &body.blocks[id as usize];
            block.first != kNoId
                && block.first == block.last
                && body.instructions[block.first as usize].op == Opcode::Unreachable
        };
        let undefined_default = undefined_target(inst.ops[1].index);
        let mut cases = Vec::<(i64, u32)>::new();
        let mut k = 0;
        while k + 1 < inst.extra_count {
            if undefined_target(body.operands[(inst.extra_first + k + 1) as usize].index) {
                k += 2;
                continue;
            }
            let value = self.resolve(body.operands[(inst.extra_first + k) as usize]);
            if value.kind != ValueKind::Integer {
                return Ok(false);
            }
            let immediate = crate::compat::cpp_try!(self.imm_for(value, Type::scalar(kind))).imm;
            let target = self.edge_target(body.operands[(inst.extra_first + k + 1) as usize].index);
            crate::compat::cpp_try!(vector::push(&mut cases, (immediate, target)));
            k += 2;
        }
        if cases.is_empty() {
            crate::compat::cpp_try!(self.emit1(
                Op::Jmp,
                TypeKind::Void,
                Operand::make_label(fallback)
            ));
            return Ok(true);
        }
        let bit_target_limit = if self.state_.level_ >= 3 && !self.state_.i386_ {
            4
        } else {
            kBitTestTargets
        };
        let mut clusters = Vec::<CaseCluster>::new();
        let mut targets = Vec::<u32>::new();
        crate::compat::cpp_try!(cluster_switch_cases(
            &mut cases,
            &mut clusters,
            &mut targets,
            bit_target_limit
        ));
        let rebased = self.rebases_switch(kind, &cases, clusters.len(), targets.len());
        if rebased {
            crate::compat::cpp_try!(canonicalize(self, &mut selector, false));
            let first = cases.first().must().0;
            selector = crate::compat::cpp_try!(self.distance_from(selector, first));
            for case in &mut cases {
                case.0 = case.0.wrapping_sub(first);
            }
            for cluster in &mut clusters {
                cluster.lo = cluster.lo.wrapping_sub(first);
                cluster.hi = cluster.hi.wrapping_sub(first);
            }
        }
        // The distance has all 64 bits, also of a narrower selector.
        let kind = if rebased { TypeKind::I64 } else { kind };
        let low = cases.first().must().0;
        let high = cases.last().must().0;
        let span = (high as u64).wrapping_sub(low as u64);
        let prefer_bit_test = if self.state_.level_ >= 3 && !self.state_.i386_ && span < 64 {
            if targets.len() <= 3 {
                true
            } else if targets.len() == 4 {
                let mut non_singletons = 0u32;
                for &t in &targets {
                    let count = cases.iter().filter(|&&(_, ct)| ct == t).count();
                    if count > 1 {
                        non_singletons += 1;
                    }
                }
                non_singletons <= 2
            } else {
                false
            }
        } else {
            false
        };
        if self.state_.jump_tables_
            && !prefer_bit_test
            && native_table(&cases, clusters.len() as u32, targets.len() as u32)
            && fits_i32(low)
        {
            if !rebased {
                crate::compat::cpp_try!(canonicalize(self, &mut selector, false));
            }
            let entries = (span + 1) as u32;
            let first = self.output().jump_targets.len() as u32;
            crate::compat::cpp_try!(vector::resize(
                &mut self.out().jump_targets,
                first.wrapping_add(entries) as usize,
                fallback,
            ));
            for k in (0..cases.len()).rev() {
                self.out().jump_targets[first
                    .wrapping_add((cases[k].0 as u64).wrapping_sub(low as u64) as u32)
                    as usize] = cases[k].1;
            }
            let mut table_index = selector;
            if low != 0 {
                table_index = Operand::make_reg(self.state_.select_scratch_);
                if selector.reg == self.state_.select_scratch_ {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Sub,
                        TypeKind::I64,
                        table_index,
                        Operand::make_imm(low, if low < 0 { -1 } else { 0 })
                    ));
                } else if low != i32::MIN as i64 {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Lea,
                        TypeKind::I64,
                        table_index,
                        Operand::make_mem(selector.reg, (-low) as i32, kNoReg, 1)
                    ));
                } else {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Mov,
                        TypeKind::I64,
                        table_index,
                        selector
                    ));
                    crate::compat::cpp_try!(self.emit2(
                        Op::Sub,
                        TypeKind::I64,
                        table_index,
                        Operand::make_imm(low, -1)
                    ));
                }
            }
            if !undefined_default {
                crate::compat::cpp_try!(self.emit2(
                    Op::Cmp,
                    TypeKind::I64,
                    table_index,
                    Operand::make_imm(entries.wrapping_sub(1) as i64, 0)
                ));
                crate::compat::cpp_try!(self.emit1(
                    Op::Jcc,
                    TypeKind::Void,
                    Operand::make_label(fallback)
                ))
                .sub = CC_A.0;
            }
            let table =
                crate::compat::cpp_try!(self.emit1(Op::JumpTable, TypeKind::Void, table_index,));
            table.aux = first;
            table.aux2 = entries;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().jump_tables = self.stats().jump_tables.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().jump_tables.pre_increment();
            }
            return Ok(true);
        }
        if self.state_.level_ < 1 {
            return Ok(false);
        }
        let mut prefix = clusters.first().must().lo == 0;
        for k in 0..clusters.len() {
            let c = clusters[k];
            if !fits_i32(c.lo) || !fits_i32(c.hi) || !fits_i32(c.hi.wrapping_sub(c.lo)) {
                return Ok(false);
            }
            prefix = prefix && (k == 0 || clusters[k - 1].hi.wrapping_add(1) == c.lo);
        }
        let word = prefix && (kind == TypeKind::I32 || kind == TypeKind::U32);
        let narrow = !word
            && selector.kind == OperandKind::Reg
            && (kind == TypeKind::I32 || kind == TypeKind::U32)
            && unextended(self)
            && body.temps[self.resolve(inst.ops[0]).index as usize]
                .r#type
                .kind()
                == kind;
        if !narrow && !rebased {
            crate::compat::cpp_try!(canonicalize(self, &mut selector, word));
        }
        let test_kind = if word { TypeKind::U32 } else { kind };
        self.emit_switch_tree(&clusters, fallback, selector, test_kind, prefix, narrow)
    }

    /// Whether a switch over the sorted `cases` takes the selector's distance
    /// from the first one: no comparison has room for the values themselves,
    /// but they lie together. An enum whose tag lies in the unused values of
    /// a length has such cases, which begin at the least `i64`. Without
    /// optimization only a table is made of a switch.
    fn rebases_switch(
        &self,
        kind: TypeKind,
        cases: &[(i64, u32)],
        clusters: usize,
        targets: usize,
    ) -> bool {
        let (first, last) = (cases.first().must().0, cases.last().must().0);
        let table =
            || self.state_.jump_tables_ && native_table(cases, clusters as u32, targets as u32);
        (kind == TypeKind::I64 || kind == TypeKind::U32)
            && !self.state_.i386_
            && cases.len() > 1
            && !(fits_i32(first) && fits_i32(last))
            && (last as u64).wrapping_sub(first as u64) <= i32::MAX as u64
            && (self.state_.level_ >= 1 || table())
    }

    /// `selector - first`, which wraps, in a scratch register.
    fn distance_from(&mut self, selector: Operand, first: i64) -> Result<Operand, Error> {
        let result = Operand::make_reg(self.state_.select_scratch_);
        let (constant, added) = if selector.reg == result.reg {
            (Operand::make_reg(self.state_.emit_scratch_), true)
        } else {
            (result, false)
        };
        let negated = first.wrapping_neg();
        let immediate = Operand::make_imm(negated, if negated < 0 { -1 } else { 0 });
        crate::compat::cpp_try!(self.emit2(Op::Mov, TypeKind::I64, constant, immediate));
        let other = if added { constant } else { selector };
        crate::compat::cpp_try!(self.emit2(Op::Add, TypeKind::I64, result, other));
        Ok(result)
    }

    fn emit_switch_tree(
        &mut self,
        clusters: &[CaseCluster],
        fallback: u32,
        selector: Operand,
        test_kind: TypeKind,
        prefix: bool,
        narrow: bool,
    ) -> Result<bool, Error> {
        let mut tmin = 0;
        let mut tmax = 0;
        type_bounds(test_kind, &mut tmin, &mut tmax);
        let test_cost = |c: CaseCluster| {
            if prefix || c.lo == c.hi || c.lo == tmin || c.hi == tmax {
                2i32
            } else {
                4
            }
        };
        let (mut wfirst, mut wpast) = (clusters.len(), clusters.len());
        let mut best = 0;
        let mut best_cover = 0;
        let bit_target_limit = if self.state_.level_ >= 3 && !self.state_.i386_ {
            4
        } else {
            kBitTestTargets
        };
        for i in 0..clusters.len() {
            let mut seen = Vec::<u32>::new();
            let mut own = 0i32;
            let mut cover = 0i64;
            let mut k = i;
            while k < clusters.len() && clusters[k].hi.wrapping_sub(clusters[i].lo) < 64 {
                if !seen.contains(&clusters[k].target) {
                    if seen.len() == bit_target_limit as usize {
                        break;
                    }
                    crate::compat::cpp_try!(vector::push(&mut seen, clusters[k].target,));
                }
                own += test_cost(clusters[k]);
                cover += clusters[k].hi - clusters[k].lo + 1;
                let saved = own - (4 + 3 * seen.len() as i32);
                if k + 1 - i >= kBitTestMinClusters as usize
                    && (saved > best || (saved == best && saved > 0 && cover > best_cover))
                {
                    best = saved;
                    best_cover = cover;
                    wfirst = i;
                    wpast = k + 1;
                }
                k += 1;
            }
        }
        let mut tree = SwitchTree::default();
        tree.selector = selector.reg;
        tree.kind = test_kind;
        tree.sign = signed_kind(test_kind);
        tree.narrow = narrow;
        tree.fallback = fallback;
        tree.location = self.state_.location_;
        // With one byte window entirely in a word, use the original byte
        // as the bit index. Unset bits below the first case fall through.
        let lo = if wfirst == wpast
            || (self.state_.level_ >= 3
                && !self.state_.i386_
                && test_kind == TypeKind::U8
                && selector.reg != self.state_.emit_scratch_
                && wfirst == 0
                && wpast == clusters.len()
                && clusters[wpast - 1].hi < 64)
        {
            0
        } else {
            clusters[wfirst].lo
        };
        for i in 0..clusters.len() {
            if i >= wfirst && i < wpast {
                if i == wfirst {
                    crate::compat::cpp_try!(vector::push(
                        &mut tree.tests,
                        SwitchTest {
                            lo,
                            hi: clusters[wpast - 1].hi,
                            target: fallback,
                            window: true,
                        },
                    ));
                }
                let c = clusters[i];
                let bits = (if c.hi - c.lo == 63 {
                    !0u64
                } else {
                    (1u64 << (c.hi - c.lo + 1)) - 1
                }) << (c.lo - lo);
                let mut m = 0;
                while m < tree.masks.len() && tree.masks[m].1 != c.target {
                    m += 1;
                }
                if m == tree.masks.len() {
                    crate::compat::cpp_try!(vector::push(&mut tree.masks, (0, c.target),));
                }
                tree.masks[m].0 |= bits;
                continue;
            }
            crate::compat::cpp_try!(vector::push(
                &mut tree.tests,
                SwitchTest {
                    lo: clusters[i].lo,
                    hi: clusters[i].hi,
                    target: clusters[i].target,
                    window: false,
                },
            ));
        }
        let mut gaps = 0u32;
        for i in 1..tree.tests.len() {
            gaps += (tree.tests[i].lo > tree.tests[i - 1].hi.wrapping_add(1)) as u32;
        }
        tree.tree = self.state_.level_ >= 1
            && tree.tests.len() >= kNativeSearchRuns as usize
            && gaps >= kNativeSearchGaps
            && selector.kind == OperandKind::Reg
            && selector.reg < 16
            && selector.reg != self.state_.select_scratch_
            && selector.reg != self.state_.emit_scratch_;
        let mut outside = 0i64;
        for c in &tree.tests {
            outside += if c.window { 0 } else { c.hi - c.lo + 1 };
        }
        tree.window_first = !tree.tree
            && wfirst < wpast
            && outside != 0
            && best_cover > outside
            && selector.kind == OperandKind::Reg
            && selector.reg < 16
            && selector.reg != self.state_.select_scratch_
            && selector.reg != self.state_.emit_scratch_;
        // The original lvalue push_back copies both inner vectors; moving
        // `tree` would change its lifetime and allocation/failure behavior.
        let mut replacement = Vec::<SwitchTree>::new();
        let grow = self.state_.switches_.trees.len() == self.state_.switches_.trees.capacity();
        if grow {
            crate::compat::cpp_try!(
                replacement
                    .try_reserve_exact(
                        crate::compat::cpp_try!(
                            self.state_
                                .switches_
                                .trees
                                .len()
                                .checked_mul(2)
                                .ok_or(crate::compat::BadAlloc)
                        )
                        .max(1),
                    )
                    .map_err(|_| crate::compat::BadAlloc)
            );
        }
        let mut copy = SwitchTree::default();
        crate::compat::cpp_try!(vector::assign_copy(&mut copy.tests, &tree.tests));
        crate::compat::cpp_try!(vector::assign_copy(&mut copy.masks, &tree.masks));
        copy.selector = tree.selector;
        copy.kind = tree.kind;
        copy.sign = tree.sign;
        copy.tree = tree.tree;
        copy.narrow = tree.narrow;
        copy.window_first = tree.window_first;
        copy.fallback = tree.fallback;
        copy.location = tree.location;
        if grow {
            replacement.append(&mut self.state_.switches_.trees);
            replacement.push(copy);
            self.state_.switches_.trees = replacement;
        } else {
            self.state_.switches_.trees.push(copy);
        }
        crate::compat::cpp_try!(self.emit_switch_tests(
            (self.state_.switches_.trees.len() - 1) as u32,
            (0, tree.tests.len() as u32),
            (tmin, tmax),
            false,
            false,
        ));
        Ok(true)
    }

    pub fn emit_switch_tests(
        &mut self,
        index: u32,
        (first, past): (u32, u32),
        (lo, hi): (i64, i64),
        outside_window: bool,
        compared: bool,
    ) -> Result<(), Error> {
        let index = index as usize;
        let selector_reg = self.state_.switches_.trees[index].selector;
        let kind = self.state_.switches_.trees[index].kind;
        let sign = self.state_.switches_.trees[index].sign;
        let tree = self.state_.switches_.trees[index].tree;
        let narrow = self.state_.switches_.trees[index].narrow;
        let fallback = self.state_.switches_.trees[index].fallback;
        let selector = Operand::make_reg(selector_reg);
        let imm = |v: i64| Operand::make_imm(v, if v < 0 { -1 } else { 0 });
        let jump = |this: &mut Self, cond: Cond, target: u32| -> Result<(), Error> {
            crate::compat::cpp_try!(this.emit1(
                Op::Jcc,
                TypeKind::Void,
                Operand::make_label(target),
            ))
            .sub = cond.0;
            Ok(())
        };
        let index_kind = if narrow { TypeKind::U32 } else { TypeKind::I64 };
        let offset = |this: &mut Self, v: i64, last: bool| -> Result<Reg, Error> {
            if v == 0 {
                return Ok(selector_reg);
            }
            let r = if selector_reg != this.state_.select_scratch_ || last {
                this.state_.select_scratch_
            } else {
                this.state_.emit_scratch_
            };
            if selector_reg != r {
                crate::compat::cpp_try!(this.emit2(
                    Op::Mov,
                    index_kind,
                    Operand::make_reg(r),
                    selector,
                ));
            }
            crate::compat::cpp_try!(this.emit2(Op::Sub, index_kind, Operand::make_reg(r), imm(v),));
            Ok(r)
        };
        if tree && past - first >= 4 {
            let middle = (first + past) / 2;
            let pivot = self.state_.switches_.trees[index].tests[middle as usize].lo;
            let node = SwitchNode {
                tree: index as u32,
                first,
                past: middle,
                lo,
                hi: pivot.wrapping_sub(1),
                mir: self.state_.switches_.extra_mir,
                outside_window,
            };
            self.state_.switches_.extra_mir = self.state_.switches_.extra_mir.wrapping_add(1);
            crate::compat::cpp_try!(vector::push(&mut self.state_.switches_.nodes, node,));
            crate::compat::cpp_try!(self.emit2(Op::Cmp, kind, selector, imm(pivot)));
            crate::compat::cpp_try!(jump(self, if sign { CC_L } else { CC_B }, node.mir,));
            crate::compat::cpp_try!(self.emit_switch_tests(
                index as u32,
                (middle, past),
                (pivot, hi),
                false,
                true,
            ));
            return Ok(());
        }
        let flags = compared && lo == self.state_.switches_.trees[index].tests[first as usize].lo;
        let mut window = None;
        if self.state_.switches_.trees[index].window_first && !outside_window {
            let mut w = None;
            let mut i = first;
            while i < past && w.is_none() {
                if self.state_.switches_.trees[index].tests[i as usize].window {
                    w = Some(self.state_.switches_.trees[index].tests[i as usize]);
                }
                i += 1;
            }
            let w = w.must();
            let r = crate::compat::cpp_try!(offset(self, w.lo, false));
            let node = SwitchNode {
                tree: index as u32,
                first,
                past,
                lo,
                hi,
                mir: self.state_.switches_.extra_mir,
                outside_window: true,
            };
            self.state_.switches_.extra_mir = self.state_.switches_.extra_mir.wrapping_add(1);
            crate::compat::cpp_try!(vector::push(&mut self.state_.switches_.nodes, node,));
            crate::compat::cpp_try!(self.emit2(
                Op::Cmp,
                index_kind,
                Operand::make_reg(r),
                imm(w.hi - w.lo),
            ));
            crate::compat::cpp_try!(jump(self, CC_A, node.mir));
            for m in 0..self.state_.switches_.trees[index].masks.len() {
                let m = self.state_.switches_.trees[index].masks[m];
                if self.state_.level_ >= 3 && !self.state_.i386_ && m.0.is_power_of_two() {
                    let bit = m.0.trailing_zeros() as i64;
                    crate::compat::cpp_try!(self.emit2(
                        Op::Cmp,
                        index_kind,
                        Operand::make_reg(r),
                        imm(bit),
                    ));
                    crate::compat::cpp_try!(jump(self, CC_E, m.1));
                } else {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Mov,
                        TypeKind::I64,
                        Operand::make_reg(self.state_.emit_scratch_),
                        imm(m.0 as i64),
                    ));
                    crate::compat::cpp_try!(self.emit2(
                        Op::Bt,
                        TypeKind::I64,
                        Operand::make_reg(self.state_.emit_scratch_),
                        Operand::make_reg(r),
                    ));
                    crate::compat::cpp_try!(jump(self, CC_B, m.1));
                }
            }
            crate::compat::cpp_try!(self.emit1(
                Op::Jmp,
                TypeKind::Void,
                Operand::make_label(fallback),
            ));
            return Ok(());
        }
        let mut excluded_prefix = 0u64;
        for i in first..past {
            let c = self.state_.switches_.trees[index].tests[i as usize];
            if c.window {
                if !outside_window {
                    window = Some(c);
                }
                continue;
            }
            if c.lo <= lo && c.hi >= hi {
                crate::compat::cpp_try!(self.emit1(
                    Op::Jmp,
                    TypeKind::Void,
                    Operand::make_label(c.target),
                ));
                return Ok(());
            }
            if c.lo == c.hi {
                if !(flags && i == first) {
                    crate::compat::cpp_try!(self.emit2(Op::Cmp, kind, selector, imm(c.lo),));
                }
                crate::compat::cpp_try!(jump(self, CC_E, c.target));
            } else if c.lo >= 0 && c.lo as u64 == excluded_prefix && excluded_prefix != 0 {
                crate::compat::cpp_try!(self.emit2(Op::Cmp, kind, selector, imm(c.hi),));
                crate::compat::cpp_try!(jump(self, CC_BE, c.target));
            } else if c.lo <= lo {
                crate::compat::cpp_try!(self.emit2(Op::Cmp, kind, selector, imm(c.hi),));
                crate::compat::cpp_try!(jump(self, if sign { CC_LE } else { CC_BE }, c.target,));
            } else if c.hi >= hi {
                crate::compat::cpp_try!(self.emit2(Op::Cmp, kind, selector, imm(c.lo),));
                crate::compat::cpp_try!(jump(self, if sign { CC_GE } else { CC_AE }, c.target,));
            } else {
                let r = crate::compat::cpp_try!(offset(self, c.lo, false));
                crate::compat::cpp_try!(self.emit2(
                    Op::Cmp,
                    index_kind,
                    Operand::make_reg(r),
                    imm(c.hi - c.lo),
                ));
                crate::compat::cpp_try!(jump(self, CC_BE, c.target));
            }
            if c.lo >= 0 && c.lo as u64 == excluded_prefix {
                excluded_prefix = (c.hi as u64).wrapping_add(1);
            }
        }
        if let Some(window) = window {
            let r = crate::compat::cpp_try!(offset(self, window.lo, true));
            if !(window.lo <= lo && window.hi >= hi) {
                crate::compat::cpp_try!(self.emit2(
                    Op::Cmp,
                    index_kind,
                    Operand::make_reg(r),
                    imm(window.hi - window.lo),
                ));
                crate::compat::cpp_try!(jump(self, CC_A, fallback));
            }
            for m in 0..self.state_.switches_.trees[index].masks.len() {
                let m = self.state_.switches_.trees[index].masks[m];
                if self.state_.level_ >= 3 && !self.state_.i386_ && m.0.is_power_of_two() {
                    let bit = m.0.trailing_zeros() as i64;
                    crate::compat::cpp_try!(self.emit2(
                        Op::Cmp,
                        index_kind,
                        Operand::make_reg(r),
                        imm(bit),
                    ));
                    crate::compat::cpp_try!(jump(self, CC_E, m.1));
                } else {
                    crate::compat::cpp_try!(self.emit2(
                        Op::Mov,
                        TypeKind::I64,
                        Operand::make_reg(self.state_.emit_scratch_),
                        imm(m.0 as i64),
                    ));
                    crate::compat::cpp_try!(self.emit2(
                        Op::Bt,
                        TypeKind::I64,
                        Operand::make_reg(self.state_.emit_scratch_),
                        Operand::make_reg(r),
                    ));
                    crate::compat::cpp_try!(jump(self, CC_B, m.1));
                }
            }
        }
        crate::compat::cpp_try!(
            self.emit1(Op::Jmp, TypeKind::Void, Operand::make_label(fallback),)
        );
        Ok(())
    }
}
const kLatchTransfers: u32 = 4;
fn frame_operand(op: &Operand) -> bool {
    op.kind == OperandKind::Mem && (op.reg == kFrame || op.index == kFrame || op.reg == RSP)
}
fn hoistable_move(inst: &Inst) -> bool {
    match inst.opcode() {
        Op::Mov | Op::Lea | Op::Movzx | Op::Sext => {}
        Op::Load => {
            if !frame_operand(&inst.ops[1]) {
                return false;
            }
        }
        Op::Zext => {
            if inst.r#type == TypeKind::I1 {
                return false;
            }
        }
        _ => return false,
    }
    if inst.nops != 2 || inst.ops[0].kind != OperandKind::Reg || inst.ops[0].reg >= 32 {
        return false;
    }
    inst.ops[1].kind != OperandKind::Mem || {
        let op = inst.opcode();
        op == Op::Load || op == Op::Lea
    }
}
impl<'q> Selecting<'q> {
    pub fn hoist_latch_transfers(&mut self) -> Result<(), Error> {
        {
            if self.state_.edges_.is_empty() {
                return Ok(());
            }
            crate::compat::cpp_try!(self.loop_depths());
            let body = self.body();
            let reads = |inst: &Inst| {
                let mut read = 0u32;
                for k in (if hoistable_move(inst) { 1 } else { 0 })..inst.nops as usize {
                    let op = &inst.ops[k];
                    if op.kind == OperandKind::Reg && op.reg < 32 {
                        read |= 1u32 << op.reg;
                    } else if op.kind == OperandKind::Mem {
                        if op.reg < 32 {
                            read |= 1u32 << op.reg;
                        }
                        if op.index != kNoReg && op.index < 32 {
                            read |= 1u32 << op.index;
                        }
                    }
                }
                read
            };
            for b in 0..self.state_.blocks_.len() as u32 {
                let f = self.output();
                let count = self.state_.edge_first_[b as usize + 1]
                    .wrapping_sub(self.state_.edge_first_[b as usize]);
                let block = &body.blocks[self.state_.blocks_[b as usize].id as usize];
                if !self.state_.blocks_[b as usize].reachable
                    || count == 0
                    || count > 2
                    || block.last == kNoId
                    || body.instructions[block.last as usize].op != Opcode::Branch
                    || self.state_.succ_first_[b as usize + 1]
                        .wrapping_sub(self.state_.succ_first_[b as usize])
                        != 2
                {
                    continue;
                }
                let closes = |e: &EdgeBlock| {
                    e.to <= b
                        && self.state_.ra_depth_[e.to as usize] != 0
                        && self.state_.ra_depth_[b as usize] >= self.state_.ra_depth_[e.to as usize]
                        && !self.eh_entry_edge(e.to)
                        && self.state_.blocks_[e.to as usize].has_phi
                        && !split_edge(&self.state_.split_moves_, b, e.to)
                };
                let edges = &self.state_.edges_[self.state_.edge_first_[b as usize] as usize..];
                let back = if closes(&edges[0]) { 0 } else { 1 };
                if back == count as usize || !closes(&edges[back]) {
                    continue;
                }
                let edge = edges[back];
                let s0 = self.state_.succs_[self.state_.succ_first_[b as usize] as usize];
                let s1 = self.state_.succs_[self.state_.succ_first_[b as usize] as usize + 1];
                let other = if s0 == edge.to { s1 } else { s0 };
                if other == edge.to
                    || edges[0].mir == 0
                    || (count == 2 && (edges[1 - back].to != other || self.eh_entry_edge(other)))
                {
                    continue;
                }
                let from_id = edges[0].mir as usize - 1;
                let into_id = edge.mir as usize;
                let aside_id = if count == 2 {
                    Some(edges[1 - back].mir as usize)
                } else {
                    None
                };
                let from = f.blocks[from_id];
                let into = f.blocks[into_id];
                let second = f.blocks[edges[count as usize - 1].mir as usize];
                if from.first.wrapping_add(from.count) != f.blocks[edges[0].mir as usize].first
                    || (count == 2
                        && f.blocks[edges[0].mir as usize]
                            .first
                            .wrapping_add(f.blocks[edges[0].mir as usize].count)
                            != second.first)
                    || into.count < 2
                    || into.count > kLatchTransfers + 1
                    || f.insts[into.first.wrapping_add(into.count).wrapping_sub(1) as usize]
                        .opcode()
                        != Op::Jmp
                {
                    continue;
                }
                let moves = into.count - 1;
                let mut written = 0u32;
                let (mut ok, mut framed_moves, mut constant) = (true, false, false);
                let mut i = into.first;
                while i < into.first.wrapping_add(moves) && ok {
                    let inst = &f.insts[i as usize];
                    ok = hoistable_move(inst);
                    if ok {
                        written |= 1u32 << inst.ops[0].reg;
                        framed_moves = framed_moves || frame_operand(&inst.ops[1]);
                        constant = constant || inst.ops[1].kind == OperandKind::Imm;
                    }
                    i = i.wrapping_add(1);
                }
                if !ok {
                    continue;
                }
                let (mut live, mut set) = (0u32, 0u32);
                if let Some(aside_id) = aside_id {
                    let aside = f.blocks[aside_id];
                    for i in aside.first..aside.first.wrapping_add(aside.count) {
                        live |= reads(&f.insts[i as usize]);
                        if hoistable_move(&f.insts[i as usize]) {
                            set |= 1u32 << f.insts[i as usize].ops[0].reg;
                        }
                    }
                }
                for k in self.state_.block_globals_first_[other as usize]
                    ..self.state_.block_globals_first_[other as usize + 1]
                {
                    let entry = &self.state_.block_entries_[k as usize];
                    let t = &self.state_.temps_[entry.temp as usize];
                    if entry.live_in
                        && t.greg != kNoReg
                        && !(t.block == other && t.def < 0 && (set & (1u32 << t.greg)) != 0)
                    {
                        live |= 1u32 << t.greg;
                    }
                }
                if !self.state_.split_homes_.temps.is_empty() {
                    for k in self.state_.split_homes_.first[other as usize]
                        ..self.state_.split_homes_.first[other as usize + 1]
                    {
                        if self.state_.temps_[self.state_.split_homes_.temps[k as usize] as usize]
                            .greg
                            != kNoReg
                        {
                            live |= 1u32
                                << self.state_.temps_
                                    [self.state_.split_homes_.temps[k as usize] as usize]
                                    .greg;
                        }
                    }
                }
                for p in 0..body.parameter_count.min(32) {
                    if self.state_.avail_out_[b as usize] & (1u32 << p) != 0
                        && self.incoming_reg(p) != kNoReg
                    {
                        live |= 1u32 << self.incoming_reg(p);
                    }
                }
                if written & live != 0 {
                    continue;
                }
                let mut j = from.first.wrapping_add(from.count);
                while j > from.first
                    && matches!(f.insts[(j - 1) as usize].opcode(), Op::Jcc | Op::Jmp)
                {
                    j -= 1;
                }
                if j == from.first.wrapping_add(from.count) || j == from.first {
                    continue;
                }
                let setter = &f.insts[(j - 1) as usize];
                if !matches!(setter.opcode(), Op::Cmp | Op::Test | Op::Bt | Op::FCmp) {
                    continue;
                }
                let mut read = 0u32;
                for k in 0..setter.nops as usize {
                    let op = &setter.ops[k];
                    if op.kind == OperandKind::Reg && op.reg < 32 {
                        read |= 1u32 << op.reg;
                    } else if op.kind == OperandKind::Mem {
                        if op.reg < 32 {
                            read |= 1u32 << op.reg;
                        }
                        if op.index != kNoReg && op.index < 32 {
                            read |= 1u32 << op.index;
                        }
                    }
                }
                if read & written != 0 && constant {
                    continue;
                }
                if read & written == 0 {
                    j -= 1;
                }
                if framed_moves {
                    let mut framed = false;
                    let mut i = from.first;
                    while i < from.first.wrapping_add(from.count) && !framed {
                        let inst = &f.insts[i as usize];
                        framed = inst.opcode() == Op::Call;
                        let mut k = 0;
                        while k < inst.nops as usize && !framed {
                            framed = frame_operand(&inst.ops[k]);
                            k += 1;
                        }
                        i = i.wrapping_add(1);
                    }
                    if !framed {
                        continue;
                    }
                }
                let f = self.out();
                f.insts[j as usize..into.first.wrapping_add(moves) as usize]
                    .rotate_left(into.first.wrapping_sub(j) as usize);
                if let Some(aside_id) = aside_id
                    && f.blocks[aside_id].first < into.first
                {
                    f.blocks[aside_id].first = f.blocks[aside_id].first.wrapping_add(moves);
                }
                f.blocks[from_id].count = f.blocks[from_id].count.wrapping_add(moves);
                f.blocks[into_id].first = f.blocks[into_id].first.wrapping_add(moves);
                f.blocks[into_id].count = 1;
            }
            Ok(())
        }
    }
}
