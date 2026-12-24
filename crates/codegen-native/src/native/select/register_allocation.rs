use super::machine_block_frequency_h::block_frequencies;
use super::machine_exception_predecessors_h::exception_predecessors;
use super::machine_ssa_liveness_h::SsaLiveness;
use super::machine_ssa_segments_h::{BlockSlots, SsaSegments};
use super::phi_inputs_h::PhiWebs;
use crate::compat::{BadAlloc, vector};

use super::function_selector_h::Selecting;
use super::lowir_instruction_h::{Instruction, Value, kNoId};
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::{Opcode, TypeKind, ValueKind, VectorOp, vector_commutes};
use super::mir_h::{Reg, is_xmm, kNoReg};
use super::selector_facts_h::*;
use super::selector_state_h::AllocationRange;
fn ties_first_operand(inst: &Instruction) -> bool {
    if inst.op == Opcode::Vector {
        use super::lowir_types_h::{VectorShape, shape_of};
        let shape = shape_of(VectorOp(inst.sub));
        return shape == VectorShape::Binary
            || shape == VectorShape::Unary
            || shape == VectorShape::BinaryImmediate
            || shape == VectorShape::UnaryImmediate;
    }
    (inst.op == Opcode::Binary || inst.op == Opcode::Unary)
        && inst.r#type.kind() != TypeKind::F80
        && inst.r#type.kind() != TypeKind::I128
}
/// A fused multiply-add's result can take the register of any operand.
fn ties_any_operand(inst: &Instruction) -> bool {
    inst.op == Opcode::FusedMultiplyAdd
        || inst.op == Opcode::Vector
            && super::lowir_types_h::shape_of(VectorOp(inst.sub))
                == super::lowir_types_h::VectorShape::Fused
}
/// Whether the result can take the register of the second operand as well.
fn either_operand_ties(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Binary => commutes(inst),
        Opcode::Vector => vector_commutes(VectorOp(inst.sub)),
        _ => false,
    }
}
fn commutes(inst: &Instruction) -> bool {
    let op = BinaryOp(inst.sub);
    if op == BinaryOp::Add || op == BinaryOp::Mul {
        return inst.r#type.is_float() || inst.r#type.is_integer() || inst.r#type.is_pointer();
    }
    (op == BinaryOp::And || op == BinaryOp::Or || op == BinaryOp::Xor) && inst.r#type.is_integer()
}

impl<'q> Selecting<'q> {
    fn unwrap_folded_int_convert(&self, mut v: Value) -> Value {
        let body = self.body();
        for _ in 0..4 {
            if v.kind != ValueKind::Temp
                || v.index < body.parameter_count
                || (self.state_.temps_[v.index as usize].flags & TF_FOLDED) == 0
            {
                break;
            }
            let def = body.temps[v.index as usize].def;
            if def == kNoId {
                break;
            }
            let inst = &body.instructions[def as usize];
            if inst.op != Opcode::Convert
                || !matches!(
                    ConvertOp(inst.sub),
                    ConvertOp::ZExt | ConvertOp::SExt | ConvertOp::Trunc
                )
                || !inst.r#type.is_integer()
                || inst.r#type.kind() == TypeKind::I128
                || !convert_source_type(inst).is_integer()
                || convert_source_type(inst).kind() == TypeKind::I128
            {
                break;
            }
            v = self.resolve(inst.ops[0]);
        }
        v
    }

    pub fn hint_chain(&mut self, mut v: Value, b: u32, reg: Reg, firm: bool) {
        {
            let body = self.body();
            let mut step = 0;
            while step < 8 && v.kind == ValueKind::Temp {
                let t = self.state_.temps_[v.index as usize];
                if t.flags
                    & (TF_GLOBAL
                        | TF_ALIAS
                        | TF_DEAD
                        | TF_LAZY
                        | TF_FOLDED
                        | TF_FUSED
                        | TF_TESTED
                        | TF_ROTATED
                        | TF_RMW)
                    != 0
                    || t.block != b
                    || t.hint != kNoReg
                    || v.index < body.parameter_count
                    || (t.cls == VClass::Xmm) != is_xmm(reg)
                {
                    return;
                }
                self.state_.temps_[v.index as usize].hint = reg;
                self.state_.temps_[v.index as usize].firm_hint = firm;
                let def = body.temps[v.index as usize].def;
                if def == kNoId {
                    return;
                }
                let computed = &body.instructions[def as usize];
                let mut u;
                if computed.op == Opcode::Select {
                    u = self.resolve(computed.ops[2]);
                    if u.kind != ValueKind::Temp
                        || self.state_.temps_[u.index as usize].last
                            != self.state_.pos_[def as usize]
                    {
                        u = self.resolve(computed.ops[1]);
                    }
                } else if self.state_.level_ >= 3
                    && computed.op == Opcode::Binary
                    && matches!(self.state_.rotate_[v.index as usize], 1..=63)
                {
                    let first = self.resolve(computed.ops[0]);
                    if first.kind != ValueKind::Temp
                        || body.temps[first.index as usize].def == kNoId
                    {
                        return;
                    }
                    let shift = &body.instructions[body.temps[first.index as usize].def as usize];
                    u = self.resolve(shift.ops[0]);
                } else {
                    if !ties_first_operand(computed) {
                        return;
                    }
                    u = self.resolve(computed.ops[0]);
                }
                if self.state_.level_ >= 3 {
                    u = self.unwrap_folded_int_convert(u);
                }
                if u.kind == ValueKind::Temp
                    && self.state_.temps_[u.index as usize].flags & TF_FOLDED != 0
                    && computed.op == Opcode::Binary
                    || computed.op == Opcode::Binary
                        && commutes(computed)
                        && (u.kind != ValueKind::Temp
                            || self.state_.temps_[u.index as usize].last
                                != self.state_.pos_[def as usize]
                            || self.state_.temps_[u.index as usize].flags & TF_GLOBAL != 0)
                {
                    u = self.resolve(computed.ops[1]);
                    if self.state_.level_ >= 3 {
                        u = self.unwrap_folded_int_convert(u);
                    }
                }
                if u.kind != ValueKind::Temp
                    || self.state_.temps_[u.index as usize].last != self.state_.pos_[def as usize]
                {
                    return;
                }
                v = u;
                step += 1;
            }
        }
    }
}

use super::allocation_cpp::Error;
use super::call_abi_h::ArgClass;
use super::loop_split_h::LoopSplitter;
use super::lowir_instruction_h::convert_source_type;
use super::lowir_types_h::{BinaryOp, ConvertOp};
use super::mir_h::*;
use super::selector_state_h::{GlobalEntry, SelectorState};
use crate::compat::{sort, stable_sort};
const kGprCapacity: i32 = 12;
const kXmmCapacity: i32 = 14;
const kOpenWeight: u64 = 2 * kWeightScale;
const kOpenWeightStraight: u64 = 2 * kWeightScale;
const kLoopStepsPerBlock: u64 = 16;
const kLoopSlack: u64 = 4096;
const kWebTrials: usize = 32;
const kHomeGroup: u32 = 32;
const kGlobalCallerOrder: [Reg; 7] = [RAX, RCX, RDX, RSI, RDI, R8, R9];
const kGlobalCalleeOrder: [Reg; 6] = [RBX, R14, R15, R13, R12, RBP];
fn read_slot(base: i32, pos: i32) -> i32 {
    base + 2 + 2 * pos
}
fn write_slot(base: i32, pos: i32) -> i32 {
    base + 3 + 2 * pos
}
fn local_pressure(state: &mut SelectorState, body: &FunctionBody) -> Result<(), BadAlloc> {
    let slots = *state.ra_base_.last().unwrap() as usize + 1;
    let mut gpr = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut gpr, slots + 1, 0i32));
    let mut xmm = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut xmm, slots + 1, 0i32));
    // Each temp index comes from the same cursor as its pressure facts.
    for (temp, &t) in state.temps_.iter().enumerate() {
        if t.flags
            & (TF_GLOBAL
                | TF_ALIAS
                | TF_DEAD
                | TF_LAZY
                | TF_FOLDED
                | TF_FUSED
                | TF_TESTED
                | TF_ROTATED
                | TF_RMW)
            != 0
            || t.block == kNoId
            || t.uses == 0
            || (t.cls != VClass::Gpr && t.cls != VClass::Xmm)
            || !state.blocks_[t.block as usize].reachable
        {
            continue;
        }
        let base = state.ra_base_[t.block as usize];
        let first = if t.def < 0 {
            base
        } else {
            write_slot(base, t.def)
        };
        let mut tied_last = false;
        if t.user != kNoId
            && t.last >= t.def
            && state.pos_[t.user as usize] == t.last
            && state.inst_block_[t.user as usize] == t.block
        {
            let user = &body.instructions[t.user as usize];
            let deferred = user.result != kNoId
                && state.temps_[user.result as usize].flags
                    & (TF_FOLDED | TF_FUSED | TF_TESTED | TF_ROTATED | TF_RMW)
                    != 0;
            if !deferred && ties_any_operand(user) {
                tied_last = true;
            } else if !deferred && ties_first_operand(user) {
                let resolved = |mut v: Value| {
                    while v.kind == ValueKind::Temp
                        && state.alias_[v.index as usize].kind != ValueKind::None
                    {
                        v = state.alias_[v.index as usize];
                    }
                    v
                };
                let first_operand = resolved(user.ops[0]);
                let second_operand = if user.op == Opcode::Binary || user.op == Opcode::Vector {
                    resolved(user.ops[1])
                } else {
                    Value::none()
                };
                tied_last = first_operand == Value::temp(temp as u32)
                    && second_operand != Value::temp(temp as u32);
            }
        }
        let last = t.last.max(t.def);
        let past = if tied_last {
            read_slot(base, last)
        } else {
            write_slot(base, last)
        } + 1;
        let diff = if t.cls == VClass::Gpr {
            &mut gpr
        } else {
            &mut xmm
        };
        diff[first as usize] += 1;
        diff[past as usize] -= 1;
    }
    {
        // Both arrays hold slots + 1 counts: bound the running sums once.
        let gpr = &mut gpr[..slots + 1];
        let xmm = &mut xmm[..slots + 1];
        for s in 1..=slots {
            gpr[s] += gpr[s - 1];
            xmm[s] += xmm[s - 1];
        }
    }
    gpr.truncate(slots);
    xmm.truncate(slots);
    crate::compat::cpp_try!(state.ra_gpr_pressure_.build(&gpr));
    crate::compat::cpp_try!(state.ra_xmm_pressure_.build(&xmm));
    Ok(())
}
fn split_choice(
    s: &mut SelectorState,
    body: &FunctionBody,
    c: u32,
    allowed: u32,
    capacity: i32,
    homes: bool,
    best: &mut Vec<u32>,
) -> Result<bool, BadAlloc> {
    let mut best_cost = u64::MAX;
    let mut conflicts = Vec::new();
    let gpr = s.temps_[s.ra_candidates_[c as usize] as usize].cls == VClass::Gpr;
    let first = s.ra_range_first_[c as usize];
    let past = s.ra_range_first_[c as usize + 1];
    let mut clobbers = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut clobbers, (past - first) as usize, 0u32,));
    let mut taken_regs = Vec::new();
    crate::compat::cpp_try!(vector::resize(
        &mut taken_regs,
        (past - first) as usize,
        0u32,
    ));
    let mut known = Vec::new();
    crate::compat::cpp_try!(vector::resize(&mut known, (past - first) as usize, 0u8));
    let mut bits = allowed;
    while bits != 0 {
        let reg = bits.trailing_zeros();
        conflicts.clear();
        let mut feasible = true;
        let pressure = if gpr {
            &s.ra_gpr_pressure_
        } else {
            &s.ra_xmm_pressure_
        };
        let entries = s.ra_ranges_[first as usize..past as usize]
            .iter()
            .zip(&mut clobbers)
            .zip(&mut taken_regs)
            .zip(&mut known);
        for (offset, (((range, clobbers), taken_regs), known)) in entries.enumerate() {
            let (lo, hi) = range.bounds();
            if *known == 0 {
                *clobbers = s.register_clobbers(lo + 1, hi - 1) | s.register_early(lo + 1, hi);
                *taken_regs = pressure.regs_call(lo as u32, hi as u32);
                *known = if pressure.max_call(lo as u32, hi as u32) + 1 > capacity {
                    2
                } else {
                    1
                };
            }
            let taken = (*taken_regs >> reg) & 1 != 0;
            let clobbered = (*clobbers >> reg) & 1 != 0;
            let full = *known == 2;
            if !taken && !clobbered && !full {
                continue;
            }
            let b = s.ra_range_block_[first as usize + offset];
            feasible = homes || s.loop_splitter_.inside(b);
            crate::compat::cpp_try!(vector::push(&mut conflicts, b));
            if !feasible {
                break;
            }
        }
        if !feasible
            || conflicts.is_empty()
            || !if homes {
                crate::compat::cpp_try!(
                    LoopSplitter::plan_homes(s, body, c, &conflicts, best_cost,)
                )
            } else {
                crate::compat::cpp_try!(LoopSplitter::plan(s, c, Some(&conflicts),))
            }
        {
            bits &= bits - 1;
            continue;
        }
        if s.loop_splitter_.cost < best_cost {
            best_cost = s.loop_splitter_.cost;
            crate::compat::cpp_try!(vector::assign_copy(best, &conflicts));
        }
        bits &= bits - 1;
    }
    Ok(best_cost != u64::MAX)
}
fn disjoint_ranges(ranges: &mut [AllocationRange], first: u32, past: u32) -> bool {
    // The run is bounded once, for the sort and for the neighbour scan.
    let run = &mut ranges[first as usize..past as usize];
    sort::sort(run, AllocationRange::precedes);
    for pair in run.windows(2) {
        if pair[1].first() <= pair[0].last() {
            return false;
        }
    }
    true
}

impl<'q> Selecting<'q> {
    pub fn exceptional_edges(&mut self) -> Result<bool, BadAlloc> {
        {
            let body = self.body();
            let n = self.state_.blocks_.len() as u32;
            crate::compat::cpp_try!(vector::assign(
                &mut self.state_.ra_exc_first_,
                n as usize + 1,
                0,
            ));
            self.state_.ra_exc_preds_.clear();
            if self.state_.eh_model_ != EhModel::Host || !self.state_.has_eh_ {
                return Ok(true);
            }
            let marks = &self.state_.marks_;
            let blocks = &self.state_.blocks_;
            exception_predecessors(
                body,
                &self.state_.eh_,
                |b| b,
                |i| Self::live_mark(marks[i as usize]),
                |b| blocks[b as usize].has_phi,
                &mut self.state_.ra_exc_first_,
                &mut self.state_.ra_exc_preds_,
            )
        }
    }
    pub fn loop_depths(&mut self) -> Result<(), BadAlloc> {
        if self.state_.loop_facts_ready_ {
            return Ok(());
        }
        self.state_.loop_facts_ready_ = true;
        let n = self.state_.blocks_.len();
        crate::compat::cpp_try!(vector::assign(&mut self.state_.ra_depth_, n, 0));
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.loop_splitter_.loop_first,
            1,
            0
        ));
        self.state_.loop_splitter_.loop_blocks.clear();
        if n == 0 {
            return Ok(());
        }
        let mut state = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut state, n, 0u8));
        let mut next = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut next, n, 0u32));
        let mut back = Vec::new();
        let mut stack = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut stack, 1, 0u32));
        {
            // Distinct owners named once, so the walk's stores do not force
            // their extents to be reloaded. All accesses stay checked.
            let succ_first = self.state_.succ_first_.as_slice();
            let succs = self.state_.succs_.as_slice();
            let blocks = self.state_.blocks_.as_slice();
            let state = state.as_mut_slice();
            let next = next.as_mut_slice();
            state[0] = 1;
            next[0] = succ_first[0];
            while let Some(&b) = stack.last() {
                let b = b as usize;
                if next[b] == succ_first[b + 1] {
                    state[b] = 2;
                    stack.pop();
                    continue;
                }
                let s = succs[next[b] as usize];
                next[b] += 1;
                if state[s as usize] == 1 {
                    crate::compat::cpp_try!(vector::push(&mut back, (s, b as u32)));
                } else if state[s as usize] == 0 && blocks[s as usize].reachable {
                    state[s as usize] = 1;
                    next[s as usize] = succ_first[s as usize];
                    crate::compat::cpp_try!(vector::push(&mut stack, s));
                }
            }
        }
        sort::sort(&mut back, |a, b| a < b);
        let mut mark = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut mark, n, 0u32));
        let mut work = Vec::new();
        let loop_first = &mut self.state_.loop_splitter_.loop_first;
        let loop_blocks = &mut self.state_.loop_splitter_.loop_blocks;
        // Distinct owners named once; see the walk above.
        let ra_depth = self.state_.ra_depth_.as_mut_slice();
        let preds_first = self.state_.preds_first_.as_slice();
        let preds = self.state_.preds_.as_slice();
        let back = back.as_slice();
        let mark = mark.as_mut_slice();
        let budget = kLoopStepsPerBlock * n as u64 + kLoopSlack;
        let mut steps = 0u64;
        let mut epoch = 0u32;
        let mut k = 0;
        while k < back.len() && steps <= budget {
            let header = back[k].0;
            epoch = epoch.wrapping_add(1);
            mark[header as usize] = epoch;
            ra_depth[header as usize] += 1;
            crate::compat::cpp_try!(vector::push(loop_blocks, header));
            while k < back.len() && back[k].0 == header {
                let latch = back[k].1;
                if mark[latch as usize] != epoch {
                    mark[latch as usize] = epoch;
                    ra_depth[latch as usize] += 1;
                    crate::compat::cpp_try!(vector::push(&mut work, latch));
                    crate::compat::cpp_try!(vector::push(loop_blocks, latch));
                }
                k += 1;
            }
            while !work.is_empty() && steps <= budget {
                let x = work.pop().unwrap() as usize;
                for p in preds_first[x]..preds_first[x + 1] {
                    steps += 1;
                    let q = preds[p as usize] as usize;
                    if mark[q] == epoch {
                        continue;
                    }
                    mark[q] = epoch;
                    ra_depth[q] += 1;
                    crate::compat::cpp_try!(vector::push(&mut work, q as u32));
                    crate::compat::cpp_try!(vector::push(loop_blocks, q as u32));
                }
            }
            work.clear();
            if steps > budget {
                loop_blocks.truncate(*loop_first.last().unwrap() as usize);
            } else {
                crate::compat::cpp_try!(vector::push(loop_first, loop_blocks.len() as u32,));
            }
        }
        {
            let body = self.body();
            crate::compat::cpp_try!(vector::assign(&mut self.state_.ra_cold_, n, 0));
            let program = self.program();
            let blocks = self.state_.blocks_.as_slice();
            let instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
            let ra_cold = self.state_.ra_cold_.as_mut_slice();
            for (block, flag) in blocks.iter().zip(ra_cold) {
                let mut i = body.blocks[block.id as usize].first;
                // All flags start at zero. Keep the late write and stop
                // before probing the successor of a recognized cold case.
                let mut cold = *flag;
                while cold == 0 {
                    let Some(inst) = instructions.get(i as usize) else {
                        assert_eq!(i, kNoId);
                        break;
                    };
                    cold = u8::from(
                        inst.op == Opcode::Throw
                            || inst.op == Opcode::Resume
                            || inst.op == Opcode::Unreachable
                            || program.rare_call(inst),
                    );
                    i = inst.next;
                }
                *flag = cold;
            }
        }
        {
            let succ_first = self.state_.succ_first_.as_slice();
            let succs = self.state_.succs_.as_slice();
            let ra_cold = self.state_.ra_cold_.as_mut_slice();
            let offsets = &succ_first[..=n];
            let mut changed = true;
            while changed {
                changed = false;
                for (b, pair) in offsets.windows(2).enumerate().rev() {
                    let (first, past) = (pair[0], pair[1]);
                    if ra_cold[b] != 0 || first == past {
                        continue;
                    }
                    let mut all = true;
                    let mut k = first;
                    while k < past && all {
                        all = ra_cold[succs[k as usize] as usize] != 0;
                        k += 1;
                    }
                    if all {
                        ra_cold[b] = 1;
                        changed = true;
                    }
                }
            }
        }
        self.block_weights()
    }
}

impl<'q> Selecting<'q> {
    // Internal demand: block_weights supplies a selected live body and analyzed
    // producer/loop facts. Keep the C++ private-query boundary within siblings.
    pub(super) fn iteration_guard(
        body: &super::lowir_program_h::FunctionBody,
        aliases: &[Value],
        temps: &[TempInfo],
        extra_literals: &[super::lowir_instruction_h::Literal],
        (loop_id, header, inner, parent): (u32, u32, &[u32], &[u32]),
        branch: &Instruction,
        continue_true: bool,
    ) -> bool {
        use super::lowir_types_h::ComparePredicate;
        let producer = |value: Value| {
            let value = Self::resolve_allocation_alias(aliases, value);
            if value.kind == ValueKind::Temp
                && value.index >= body.parameter_count
                && body.temps[value.index as usize].def != kNoId
            {
                Some(&body.instructions[body.temps[value.index as usize].def as usize])
            } else {
                None
            }
        };
        let Some(cmp) = producer(branch.ops[0]) else {
            return false;
        };
        if cmp.op != Opcode::Compare {
            return false;
        }
        let pred = ComparePredicate(cmp.sub);
        if cmp.r#type.kind() == TypeKind::Ptr
            && cmp.ops[1].kind == ValueKind::Integer
            && Self::literal_from(body, extra_literals, cmp.ops[1]).low == 0
        {
            return if continue_true {
                pred == ComparePredicate::Ne
            } else {
                pred == ComparePredicate::Eq
            };
        }
        if !cmp.r#type.is_integer() {
            return false;
        }
        let below = pred == ComparePredicate::Lt
            || pred == ComparePredicate::Le
            || pred == ComparePredicate::Ult
            || pred == ComparePredicate::Ule;
        let above = pred == ComparePredicate::Gt
            || pred == ComparePredicate::Ge
            || pred == ComparePredicate::Ugt
            || pred == ComparePredicate::Uge;
        if !(if continue_true { below } else { above }) {
            return false;
        }
        let Some(step) = producer(cmp.ops[0]) else {
            return false;
        };
        if step.op != Opcode::Binary
            || step.r#type != cmp.r#type
            || BinaryOp(step.sub) != BinaryOp::Add
            || step.ops[1].kind != ValueKind::Integer
            || Self::literal_from(body, extra_literals, step.ops[1]).low as i64 <= 0
        {
            return false;
        }
        let base = Self::resolve_allocation_alias(aliases, step.ops[0]);
        let bound = Self::resolve_allocation_alias(aliases, cmp.ops[1]);
        let Some(phi) = producer(base) else {
            return false;
        };
        if phi.op != Opcode::Phi
            || phi.r#type != cmp.r#type
            || base.kind != ValueKind::Temp
            || temps[base.index as usize].block != header
        {
            return false;
        }
        if bound.kind != ValueKind::Temp || bound.index < body.parameter_count {
            return true;
        }
        if temps[bound.index as usize].block as usize >= inner.len() {
            return false;
        }
        let mut at = inner[temps[bound.index as usize].block as usize];
        while at != kNoId {
            if at == loop_id {
                return false;
            }
            at = parent[at as usize];
        }
        true
    }
    pub fn block_weights(&mut self) -> Result<(), BadAlloc> {
        let body = self.body();
        let state = &mut *self.state_;
        block_frequencies::<false>(
            body,
            0,
            (&state.succ_first_, &state.succs_),
            (&state.preds_first_, &state.preds_),
            (
                &state.ra_cold_,
                &state.loop_splitter_.loop_first,
                &state.loop_splitter_.loop_blocks,
                |b| state.blocks_[b as usize].id,
            ),
            (
                |b| state.blocks_[b as usize].reachable,
                |loop_id, header, inner, parent, term, cont| {
                    Self::iteration_guard(
                        body,
                        &state.alias_,
                        &state.temps_,
                        &state.extra_literals_,
                        (loop_id, header, inner, parent),
                        term,
                        cont,
                    )
                },
            ),
            &mut state.loop_splitter_.weights,
        )
    }
}
impl<'q> Selecting<'q> {
    pub fn collect_uses(&mut self, index: &[i32]) -> Result<(), BadAlloc> {
        let body = self.body();
        let mut uses = Vec::new();
        let mut owner = Vec::new();
        let mut record = |s: &Self,
                          mut v: Value,
                          b: u32,
                          early: i32,
                          late: i32,
                          mut tied: bool,
                          whole: bool|
         -> Result<(), BadAlloc> {
            v = s.resolve(v);
            if v.kind != ValueKind::Temp {
                return Ok(());
            }
            let t = s.state_.temps_[v.index as usize];
            let mut parts = [v.index, kNoId, kNoId];
            if t.flags & TF_LAZY != 0 && t.addr != kNoId {
                let expr = s.state_.addrs_[t.addr as usize];
                parts[0] = kNoId;
                parts[1] = if expr.kind == AddrKind::Temp {
                    expr.base
                } else {
                    kNoId
                };
                parts[2] = expr.index;
                tied = whole;
            }
            for k in 0..3 {
                if parts[k] == kNoId || index[parts[k] as usize] < 0 {
                    continue;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut uses,
                    (
                        b,
                        if tied && (k == 0 || whole) {
                            early
                        } else {
                            late
                        }
                    ),
                ));
                crate::compat::cpp_try!(vector::push(&mut owner, index[parts[k] as usize] as u32,));
            }
            Ok(())
        };
        crate::compat::cpp_try!(self.for_each_allocation_inst(
            |s, id, b, inst| -> Result<(), BadAlloc> {
                if s.state_.marks_[id as usize] & IM_DEAD != 0
                    || (inst.result != kNoId
                        && s.state_.temps_[inst.result as usize].flags & TF_ALIAS != 0)
                {
                    return Ok(());
                }
                if inst.op == Opcode::Phi {
                    let mut k = 0;
                    while k + 1 < inst.extra_count {
                        let pred = s.state_.layout_of_
                            [body.operands[(inst.extra_first + k) as usize].index as usize];
                        if pred != kNoId && s.state_.blocks_[pred as usize].reachable {
                            let at = read_slot(
                                s.state_.ra_base_[pred as usize],
                                s.state_.blocks_[pred as usize].count as i32,
                            );
                            crate::compat::cpp_try!(record(
                                s,
                                body.operands[(inst.extra_first + k + 1) as usize],
                                pred,
                                at,
                                at,
                                false,
                                false,
                            ));
                        }
                        k += 2;
                    }
                    return Ok(());
                }
                let pos = s.read_pos(id);
                let early = read_slot(s.state_.ra_base_[b as usize], pos);
                let late = write_slot(s.state_.ra_base_[b as usize], pos);
                if ties_first_operand(inst) {
                    crate::compat::cpp_try!(record(s, inst.ops[0], b, early, late, true, false,));
                    // The result may take either register. A loop's sum is
                    // often the second operand.
                    let either = s.state_.level_ >= 3
                        && either_operand_ties(inst)
                        && s.resolve(inst.ops[0]) != s.resolve(inst.ops[1]);
                    for k in 1..3 {
                        crate::compat::cpp_try!(record(
                            s,
                            inst.ops[k],
                            b,
                            early,
                            late,
                            either && k == 1,
                            false,
                        ));
                    }
                    return Ok(());
                }
                if ties_any_operand(inst) {
                    for operand in inst.ops {
                        record(s, operand, b, early, late, true, false)?;
                    }
                    return Ok(());
                }
                if s.forms_address(inst) {
                    crate::compat::cpp_try!(record(s, inst.ops[0], b, early, late, true, false));
                    crate::compat::cpp_try!(record(s, inst.ops[1], b, early, late, true, false));
                    return Ok(());
                }
                if inst.op == Opcode::Load
                    && inst.result != kNoId
                    && s.state_.temps_[inst.result as usize].cls == VClass::Gpr
                    && pos == s.state_.pos_[id as usize]
                {
                    crate::compat::cpp_try!(record(s, inst.ops[0], b, early, late, true, true));
                    return Ok(());
                }
                if inst.op == Opcode::Select
                    && !inst.r#type.is_float()
                    && !inst.r#type.is_vector()
                    && inst.r#type.kind() != TypeKind::I128
                {
                    crate::compat::cpp_try!(record(s, inst.ops[0], b, early, late, false, false,));
                    crate::compat::cpp_try!(record(s, inst.ops[1], b, early, late, true, false,));
                    crate::compat::cpp_try!(record(s, inst.ops[2], b, early, late, true, false,));
                    return Ok(());
                }
                s.read_operands(inst, |v, _| record(s, v, b, early, late, false, false))
            },
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.ra_use_first_,
            self.state_.ra_candidates_.len() + 1,
            0,
        ));
        for owner_entry in owner.iter_mut() {
            self.state_.ra_use_first_[*owner_entry as usize + 1] += 1;
        }
        for c in 0..self.state_.ra_candidates_.len() {
            self.state_.ra_use_first_[c + 1] += self.state_.ra_use_first_[c];
        }
        crate::compat::cpp_try!(vector::resize(
            &mut self.state_.ra_uses_,
            uses.len(),
            (0, 0),
        ));
        let mut fill = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(
            &mut fill,
            &self.state_.ra_use_first_[..self.state_.ra_use_first_.len() - 1],
        ));
        for u in 0..owner.len() {
            let c = owner[u] as usize;
            let at = fill[c];
            fill[c] += 1;
            self.state_.ra_uses_[at as usize] = uses[u];
        }
        Ok(())
    }
    fn live_ranges(&mut self, index: &mut [i32]) -> Result<(), BadAlloc> {
        let body = self.body();
        let (stats, state) = self.stats_state();
        let n = state.blocks_.len();
        let mut segments = crate::compat::cpp_try!(SsaSegments::new(n as u32));
        let mut items = 0u64;
        for b in 0..n {
            if state.blocks_[b].reachable {
                items = items.wrapping_add(state.blocks_[b].count.wrapping_add(1) as u64);
            }
        }
        let mut walk =
            crate::compat::cpp_try!(SsaLiveness::new(&state.preds_first_, &state.preds_, items,));
        walk.exception_edges(&state.ra_exc_first_, &state.ra_exc_preds_);
        crate::compat::cpp_try!(vector::assign(&mut state.ra_range_first_, 1, 0,));
        state.ra_ranges_.clear();
        state.ra_range_block_.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut state.ra_freq_,
            state.ra_candidates_.len(),
            0,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut state.ra_looped_,
            state.ra_candidates_.len(),
            0,
        ));
        let mut c = 0;
        while c < state.ra_candidates_.len() {
            let temp = state.ra_candidates_[c];
            let t = state.temps_[temp as usize];
            let param = t.flags & TF_PARAM != 0;
            let phi = !param
                && body.instructions[body.temps[temp as usize].def as usize].op == Opcode::Phi;
            let def_block = if param { kNoId } else { t.block };
            segments.begin();
            let mut freq = if def_block == kNoId {
                kWeightScale
            } else {
                state.loop_splitter_.weights[def_block as usize]
            };
            let mut looped = def_block != kNoId && state.ra_depth_[def_block as usize] != 0;
            walk.begin(state.ra_use_first_[c + 1] - state.ra_use_first_[c]);
            for u in state.ra_use_first_[c]..state.ra_use_first_[c + 1] {
                let (b, at) = state.ra_uses_[u as usize];
                crate::compat::cpp_try!(segments.read(b, at));
                freq = freq.wrapping_add(state.loop_splitter_.weights[b as usize]);
                looped = looped || state.ra_depth_[b as usize] != 0;
                if b != def_block {
                    crate::compat::cpp_try!(walk.enter(b));
                }
            }
            if phi {
                walk.mark_entry(def_block);
                for k in state.preds_first_[def_block as usize]
                    ..state.preds_first_[def_block as usize + 1]
                {
                    crate::compat::cpp_try!(segments.transfer(state.preds_[k as usize]));
                }
            }
            if def_block != kNoId {
                crate::compat::cpp_try!(segments.define(def_block));
            }
            if !crate::compat::cpp_try!(walk.propagate(def_block, |q| segments.live_out(q))) {
                // The liveness walk still borrows the selector's tables, so
                // the statistics are reached through their field.
                #[cfg(not(feature = "telemetry-off"))]
                {
                    stats.hull_fallbacks = stats
                        .hull_fallbacks
                        .wrapping_add((state.ra_candidates_.len() - c) as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    stats
                        .hull_fallbacks
                        .add_value((state.ra_candidates_.len() - c) as u64);
                }
                // Hints, phi webs and ties all use the reverse map. Only
                // candidates with complete ranges can participate in them.
                for &discarded in &state.ra_candidates_[c..] {
                    index[discarded as usize] = -1;
                }
                state.ra_candidates_.truncate(c);
                break;
            }
            let columns = super::analysis_cpp::AllocationBlockColumns::new(
                &state.ra_base_,
                &state.blocks_,
                &state.succ_first_,
            );
            let written = if def_block == kNoId {
                0
            } else {
                write_slot(columns.row(def_block).base(), t.def)
            };
            crate::compat::cpp_try!(segments.emit(
                &walk,
                def_block,
                written,
                phi,
                |b| {
                    let row = columns.row(b);
                    let base = row.base();
                    BlockSlots {
                        entry: base,
                        edge_write: write_slot(base, row.instruction_count() as i32),
                        multiple_successors: row.successor_count() > 1,
                    }
                },
                |b, first, last| {
                    crate::compat::cpp_try!(vector::push(
                        &mut state.ra_ranges_,
                        AllocationRange::new(first, last)
                    ));
                    vector::push(&mut state.ra_range_block_, b)
                },
            ));
            crate::compat::cpp_try!(vector::push(
                &mut state.ra_range_first_,
                state.ra_ranges_.len() as u32,
            ));
            state.ra_freq_[c] = freq;
            state.ra_looped_[c] = u8::from(looped);
            c += 1;
        }
        let steps = walk.steps();
        #[cfg(not(feature = "telemetry-off"))]
        {
            stats.liveness_steps = stats.liveness_steps.wrapping_add(steps);
        }
        #[cfg(feature = "telemetry-off")]
        {
            stats.liveness_steps.add_value(steps);
        }
        Ok(())
    }
    pub fn install_splits(
        &mut self,
        split: &[(u32, u32)],
        homed: &mut [(u32, u32)],
    ) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.split_homes_.first,
            self.state_.blocks_.len() + 1,
            0,
        ));
        self.state_.split_homes_.temps.clear();
        sort::sort(homed, |a, b| a < b);
        for h in homed.iter() {
            self.state_.split_homes_.first[h.0 as usize + 1] += 1;
            crate::compat::cpp_try!(vector::push(&mut self.state_.split_homes_.temps, h.1,));
        }
        for b in 0..self.state_.blocks_.len() {
            self.state_.split_homes_.first[b + 1] += self.state_.split_homes_.first[b];
        }
        let mut range_first = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut range_first, 1, 0u32));
        let mut range_block = Vec::new();
        let mut ranges = Vec::new();
        for (c, split_entry) in split[..self.state_.ra_candidates_.len()].iter().enumerate() {
            let was_split = split_entry.1 != 0;
            let first = if was_split {
                split_entry.0
            } else {
                self.state_.ra_range_first_[c]
            };
            let past = if was_split {
                split_entry.1
            } else {
                self.state_.ra_range_first_[c + 1]
            };
            crate::compat::cpp_try!(vector::insert_copy(
                &mut ranges,
                &self.state_.ra_ranges_[first as usize..past as usize],
            ));
            crate::compat::cpp_try!(vector::insert_copy(
                &mut range_block,
                &self.state_.ra_range_block_[first as usize..past as usize],
            ));
            crate::compat::cpp_try!(vector::push(&mut range_first, ranges.len() as u32));
        }
        std::mem::swap(&mut self.state_.ra_range_first_, &mut range_first);
        std::mem::swap(&mut self.state_.ra_range_block_, &mut range_block);
        std::mem::swap(&mut self.state_.ra_ranges_, &mut ranges);
        sort::sort(&mut self.state_.split_moves_, |a, b| {
            if a.from != b.from {
                a.from < b.from
            } else if a.to != b.to {
                a.to < b.to
            } else {
                a.temp < b.temp
            }
        });
        Ok(())
    }
    pub fn choose_register(
        &self,
        c: u32,
        first: u32,
        past: u32,
        web: Reg,
        tied: Reg,
        mate: Reg,
    ) -> Reg {
        let body = self.body();
        let temp = self.state_.ra_candidates_[c as usize];
        let t = &self.state_.temps_[temp as usize];
        let gpr = t.cls == VClass::Gpr;
        let mut forbid = 0;
        for r in first..past {
            let (s, e) = self.state_.ra_ranges_[r as usize].bounds();
            forbid |=
                self.state_.register_clobbers(s + 1, e - 1) | self.state_.register_early(s + 1, e);
            let tree = if gpr {
                &self.state_.ra_gpr_pressure_
            } else {
                &self.state_.ra_xmm_pressure_
            };
            if tree.max_call(s as u32, e as u32) + 1
                > if gpr {
                    (if self.state_.i386_ {
                        self.state_.allocatable_gprs_.count_ones() as i32
                    } else {
                        kGprCapacity
                    }) + i32::from(self.state_.rbp_free_)
                        - i32::from(reserved_gprs(self.output()) != 0)
                } else {
                    kXmmCapacity
                }
            {
                return kNoReg;
            }
            forbid |= tree.regs_call(s as u32, e as u32);
        }
        if temp >= body.parameter_count && t.def >= 0 {
            let def = body.temps[temp as usize].def;
            let inst = &body.instructions[def as usize];
            let op = BinaryOp(inst.sub);
            if inst.op == Opcode::Binary
                && (op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr)
            {
                forbid |= self.state_.early_[def as usize];
            }
        }
        let mut allowed = (if gpr {
            (self.state_.allocatable_gprs_
                | if self.state_.rbp_free_ {
                    1u32 << RBP
                } else {
                    0
                })
                & !reserved_gprs(self.output())
        } else {
            kAllocatableXmms
        }) & !forbid;
        if gpr
            && self.state_.ra_freq_[c as usize]
                < if self.state_.ra_looped_[c as usize] != 0 {
                    kOpenWeight
                } else {
                    kOpenWeightStraight
                }
            && self.state_.used_callee_saved_ & (self.state_.callee_saved_gprs_ | (1u32 << RBP))
                != 0
        {
            allowed &= !((self.state_.callee_saved_gprs_ | (1u32 << RBP))
                & !self.state_.used_callee_saved_);
        }
        if allowed == 0 {
            return kNoReg;
        }
        let mut returned = kNoReg;
        if temp >= body.parameter_count
            && body.temps[temp as usize].def != kNoId
            && body.instructions[body.temps[temp as usize].def as usize].op == Opcode::Call
        {
            returned = if gpr { RAX } else { XMM0 };
        }
        let prefs = [
            web,
            tied,
            if t.flags & TF_PARAM != 0 {
                self.incoming_reg(temp)
            } else {
                kNoReg
            },
            returned,
            self.state_.ra_use_hint_[c as usize],
            mate,
        ];
        for pref_entry in prefs.iter() {
            if *pref_entry != kNoReg && allowed & (1u32 << *pref_entry) != 0 {
                return *pref_entry;
            }
        }
        if !gpr {
            return allowed.trailing_zeros() as Reg;
        }
        let mut held = 0;
        for h in &self.state_.ra_held_ {
            let mut r = first;
            while r < past && h.temp != temp && held & (1u32 << h.reg) == 0 {
                if self.state_.ra_ranges_[r as usize].first() <= h.last {
                    held |= 1u32 << h.reg;
                }
                r += 1;
            }
        }
        for caller_register in kGlobalCallerOrder.iter() {
            if allowed & !held & (1u32 << *caller_register) != 0 {
                return *caller_register;
            }
        }
        for caller_register in kGlobalCallerOrder.iter() {
            if allowed & (1u32 << *caller_register) != 0 {
                return *caller_register;
            }
        }
        for callee_register in kGlobalCalleeOrder.iter() {
            if allowed & self.state_.used_callee_saved_ & (1u32 << *callee_register) != 0 {
                return *callee_register;
            }
        }
        for callee_register in kGlobalCalleeOrder.iter() {
            if allowed & (1u32 << *callee_register) != 0 {
                return *callee_register;
            }
        }
        kNoReg
    }

    pub fn forms_address(&self, inst: &Instruction) -> bool {
        if inst.op != Opcode::Index || inst.result == kNoId {
            return false;
        }
        let t = self.state_.temps_[inst.result as usize];
        t.addr != kNoId
            && t.flags & (TF_LAZY | TF_ALIAS | TF_DEAD) == 0
            && self.state_.addrs_[t.addr as usize].kind == AddrKind::Temp
    }
    pub fn computed_from(&self, g: u32, from: u32) -> bool {
        {
            let body = self.body();
            let inst = &body.instructions[body.temps[g as usize].def as usize];
            if self.forms_address(inst) {
                let base = self.resolve(inst.ops[0]);
                let index = self.resolve(inst.ops[1]);
                return (base.kind == ValueKind::Temp && base.index == from)
                    || (index.kind == ValueKind::Temp && index.index == from);
            }
            if inst.op == Opcode::Select {
                let t = self.resolve(inst.ops[1]);
                let f = self.resolve(inst.ops[2]);
                return (t.kind == ValueKind::Temp && t.index == from)
                    || (f.kind == ValueKind::Temp && f.index == from);
            }
            if ties_any_operand(inst) {
                let source = Value::temp(from);
                return inst.ops.iter().any(|&v| self.resolve(v) == source);
            }
            let first = self.resolve(inst.ops[0]);
            if inst.op == Opcode::Load
                && (inst.r#type.is_integer() || inst.r#type.is_pointer())
                && inst.r#type.kind() != TypeKind::I128
                && first.kind == ValueKind::Temp
            {
                if first.index == from {
                    return true;
                }
                let address = self.state_.temps_[first.index as usize];
                if address.flags & TF_LAZY != 0 && address.addr != kNoId {
                    let expr = self.state_.addrs_[address.addr as usize];
                    if (expr.kind == AddrKind::Temp && expr.base == from) || expr.index == from {
                        return true;
                    }
                    if self.state_.level_ >= 3
                        && expr.index != kNoId
                        && expr.index >= body.parameter_count
                        && self.state_.temps_[expr.index as usize].flags & TF_FOLDED != 0
                    {
                        let idx_def = body.temps[expr.index as usize].def;
                        if idx_def != kNoId {
                            let conv = &body.instructions[idx_def as usize];
                            if conv.op == Opcode::Convert
                                && self.resolve(conv.ops[0]) == Value::temp(from)
                            {
                                return true;
                            }
                        }
                    }
                }
                return false;
            }
            // A constant rotate reads the common source of its two
            // folded shifts. It can overwrite that source at its last use.
            if self.state_.level_ >= 3
                && inst.op == Opcode::Binary
                && matches!(self.state_.rotate_[g as usize], 1..=63)
            {
                let shift = &body.instructions[body.temps[first.index as usize].def as usize];
                return self.resolve(shift.ops[0]) == Value::temp(from);
            }
            let eff_first = if self.state_.level_ >= 3 {
                self.unwrap_folded_int_convert(first)
            } else {
                first
            };
            let matches_first = eff_first.kind == ValueKind::Temp && eff_first.index == from;
            let matches_second =
                self.state_.level_ >= 3 && inst.op == Opcode::Binary && commutes(inst) && {
                    let second = self.unwrap_folded_int_convert(self.resolve(inst.ops[1]));
                    second.kind == ValueKind::Temp && second.index == from
                };
            if !matches_first && !matches_second {
                return false;
            }
            if inst.op == Opcode::Convert {
                let op = ConvertOp(inst.sub);
                return (op == ConvertOp::ZExt || op == ConvertOp::SExt || op == ConvertOp::Trunc)
                    && inst.r#type.is_integer()
                    && inst.r#type.kind() != TypeKind::I128
                    && convert_source_type(inst).kind() != TypeKind::I128;
            }
            if !ties_first_operand(inst) {
                return false;
            }
            if inst.op == Opcode::Vector {
                if self.state_.level_ >= 3 && matches_first {
                    return true;
                }
                let second = self.resolve(inst.ops[1]);
                return !(second.kind == ValueKind::Temp && second.index == from);
            }
            if inst.op == Opcode::Binary {
                let op = BinaryOp(inst.sub);
                let second = if self.state_.level_ >= 3 {
                    self.unwrap_folded_int_convert(self.resolve(inst.ops[1]))
                } else {
                    self.resolve(inst.ops[1])
                };
                if !inst.r#type.is_float()
                    && (op == BinaryOp::Div
                        || op == BinaryOp::Mod
                        || op == BinaryOp::UDiv
                        || op == BinaryOp::UMod)
                {
                    return false;
                }
                if matches_first && second.kind == ValueKind::Temp && second.index == from {
                    return false;
                }
            }
            true
        }
    }
    pub fn emission_facts(&mut self) -> Result<(), BadAlloc> {
        let body = self.body();
        let n = self.state_.blocks_.len();
        let mut entries = Vec::new();
        {
            // Each array is a distinct owner; naming them once keeps the
            // stores to block_def_gregs_ and entries from forcing every
            // extent to be reloaded per range. All accesses stay checked.
            let ra_candidates = self.state_.ra_candidates_.as_slice();
            let temps = self.state_.temps_.as_slice();
            let ra_range_first = self.state_.ra_range_first_.as_slice();
            let ra_range_block = self.state_.ra_range_block_.as_slice();
            let ra_ranges = self.state_.ra_ranges_.as_slice();
            let columns = super::analysis_cpp::AllocationBlockColumns::new(
                &self.state_.ra_base_,
                &self.state_.blocks_,
                &self.state_.succ_first_,
            );
            let block_def_gregs = self.state_.block_def_gregs_.as_mut_slice();
            for c in 0..ra_candidates.len() {
                let temp = ra_candidates[c];
                let reg = temps[temp as usize].greg;
                if reg == kNoReg {
                    continue;
                }
                let span = ra_range_first[c] as usize..ra_range_first[c + 1] as usize;
                for (&b, range) in ra_range_block[span.clone()].iter().zip(&ra_ranges[span]) {
                    let slots = columns.row(b);
                    let base = slots.base();
                    let count = slots.instruction_count() as i32;
                    let (first, last) = range.bounds();
                    let b = b as usize;
                    let live_in = first == base;
                    if !live_in && first >= write_slot(base, count) {
                        continue;
                    }
                    let entry = GlobalEntry {
                        temp,
                        live_in,
                        release: if last >= read_slot(base, count) {
                            i32::MAX
                        } else {
                            (last - base - 2) / 2
                        },
                    };
                    if !live_in {
                        block_def_gregs[b] |= 1u32 << reg;
                    }
                    crate::compat::cpp_try!(vector::push(
                        &mut entries,
                        (((b as u64) << 32) | temp as u64, entry),
                    ));
                }
            }
        }
        sort::sort(&mut entries, |a, b| a.0 < b.0);
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.block_globals_first_,
            n + 1,
            0,
        ));
        crate::compat::cpp_try!(vector::resize(
            &mut self.state_.block_entries_,
            entries.len(),
            GlobalEntry {
                temp: 0,
                release: 0,
                live_in: false,
            },
        ));
        {
            let block_globals_first = self.state_.block_globals_first_.as_mut_slice();
            let block_entries = self.state_.block_entries_.as_mut_slice();
            for k in 0..entries.len() {
                block_globals_first[(entries[k].0 >> 32) as usize + 1] += 1;
                block_entries[k] = entries[k].1;
            }
            for b in 0..n {
                block_globals_first[b + 1] += block_globals_first[b];
            }
        }
        for usual in (0..2).rev() {
            for b in 0..n {
                if !self.state_.blocks_[b].reachable {
                    continue;
                }
                let from = self.state_.blocks_[b].id;
                let only = self.state_.succ_first_[b + 1] - self.state_.succ_first_[b] == 1;
                for k in self.state_.succ_first_[b]..self.state_.succ_first_[b + 1] {
                    if (only || self.state_.succs_[k as usize] <= b as u32) != (usual != 0) {
                        continue;
                    }
                    let to = self.state_.blocks_[self.state_.succs_[k as usize] as usize].id;
                    let mut i = body.blocks[to as usize].first;
                    while i != kNoId {
                        let phi = &body.instructions[i as usize];
                        if phi.op != Opcode::Phi {
                            break;
                        }
                        let reg = self.state_.temps_[phi.result as usize].greg;
                        if reg != kNoReg
                            && Self::live_mark(self.state_.marks_[i as usize])
                            && phi.extra_count <= 16
                        {
                            let mut a = 0;
                            while a + 1 < phi.extra_count {
                                if body.operands[(phi.extra_first + a) as usize].index == from {
                                    self.hint_chain(
                                        self.resolve(
                                            body.operands[(phi.extra_first + a + 1) as usize],
                                        ),
                                        b as u32,
                                        reg,
                                        usual != 0,
                                    );
                                }
                                a += 2;
                            }
                        }
                        i = phi.next;
                    }
                }
            }
        }
        let mut defs = Vec::new();
        for k in 0..self.state_.global_temps_.len() {
            let temp = self.state_.global_temps_[k];
            let t = self.state_.temps_[temp as usize];
            if temp >= body.parameter_count && t.def >= 0 {
                crate::compat::cpp_try!(vector::push(
                    &mut defs,
                    (((t.block as u64) << 32) | (t.def as u32 as u64), temp),
                ));
            }
        }
        if defs.is_empty() {
            return Ok(());
        }
        sort::sort(&mut defs, |a, b| a < b);
        let mut homes = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut homes, self.state_.temps_.len(), 0u8,));
        for &temp in &self.state_.split_homes_.temps {
            homes[temp as usize] = 1;
        }
        let mut first = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut first, n + 1, 0u32));
        for k in 0..defs.len() {
            first[(defs[k].0 >> 32) as usize + 1] += 1;
        }
        for b in 0..n {
            first[b + 1] += first[b];
        }
        for (temp, home_entry) in homes[..self.state_.temps_.len()].iter().enumerate() {
            let t = self.state_.temps_[temp];
            if t.flags
                & (TF_ALIAS
                    | TF_DEAD
                    | TF_LAZY
                    | TF_FOLDED
                    | TF_FUSED
                    | TF_TESTED
                    | TF_ROTATED
                    | TF_RMW)
                != 0
                || (t.greg != kNoReg && *home_entry == 0)
                || t.block == kNoId
                || (t.cls != VClass::Gpr && t.cls != VClass::Xmm)
                || first[t.block as usize] == first[t.block as usize + 1]
            {
                continue;
            }
            let last = if t.last < t.def { t.def } else { t.last };
            let key = (((t.block as u64) << 32) | ((t.def + 1) as u32 as u64), 0u32);
            let begin = first[t.block as usize] as usize;
            let past = first[t.block as usize + 1] as usize;
            let mut k = begin + defs[begin..past].partition_point(|d| *d < key);
            while k < past && (defs[k].0 as u32 as i32) <= last {
                let g = defs[k].1;
                if self.state_.temps_[temp].greg == kNoReg
                    && self.state_.temps_[temp].last == self.state_.temps_[g as usize].def
                    && self.state_.temps_[temp].cls == self.state_.temps_[g as usize].cls
                    && self.computed_from(g, temp as u32)
                {
                    self.hint_chain(
                        Value::temp(temp as u32),
                        self.state_.temps_[temp].block,
                        self.state_.temps_[g as usize].greg,
                        false,
                    );
                    k += 1;
                    continue;
                }
                self.state_.temps_[temp].forbid |= 1u32 << self.state_.temps_[g as usize].greg;
                k += 1;
            }
        }
        Ok(())
    }
    pub fn allocate_globals_precise(&mut self) -> Result<(), Error> {
        self.state_.precise_globals_ = true;
        self.state_.block_entries_.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.block_def_gregs_,
            self.state_.blocks_.len(),
            0,
        ));
        if self.state_.has_eh_ && self.state_.eh_model_ != EhModel::Host {
            return Ok(());
        }
        let body = self.body();
        let mut index = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut index, self.state_.temps_.len(), -1i32,));
        self.state_.ra_candidates_.clear();
        for (t, &info) in self.state_.temps_.iter().enumerate() {
            if info.flags & TF_GLOBAL != 0
                && info.flags & TF_DEFINED != 0
                && info.flags & (TF_ALIAS | TF_DEAD | TF_LAZY) == 0
                && (info.cls == VClass::Gpr || info.cls == VClass::Xmm)
                && info.block != kNoId
                && info.uses != 0
                && !(self.state_.level_ == 0
                    && (t as u32) < body.parameter_count
                    && info.cls == VClass::Xmm)
            {
                index[t] = self.state_.ra_candidates_.len() as i32;
                crate::compat::cpp_try!(vector::push(&mut self.state_.ra_candidates_, t as u32,));
            }
        }
        if self.state_.ra_candidates_.is_empty()
            || !crate::compat::cpp_try!(self.exceptional_edges())
        {
            return Ok(());
        }
        let n = self.state_.blocks_.len();
        crate::compat::cpp_try!(vector::assign(&mut self.state_.ra_base_, n + 1, 0));
        let mut total = 0i32;
        for b in 0..n {
            self.state_.ra_base_[b] = total;
            if self.state_.blocks_[b].reachable {
                total += 2 * self.state_.blocks_[b].count as i32 + 4;
            }
        }
        self.state_.ra_base_[n] = total;
        crate::compat::cpp_try!(self.state_.reset_register_masks(total as usize + 1));
        crate::compat::cpp_try!(self.for_each_inst(|s, id, b| -> Result<(), BadAlloc> {
            if !Self::live_mark(s.state_.marks_[id as usize]) {
                return Ok(());
            }
            let mask = s.state_.clobber_[id as usize];
            let write =
                write_slot(s.state_.ra_base_[b as usize], s.state_.pos_[id as usize]) as usize;
            s.state_.add_register_clobber(write, mask);
            let mask = s.state_.early_[id as usize];
            let read =
                read_slot(s.state_.ra_base_[b as usize], s.state_.pos_[id as usize]) as usize;
            s.state_.add_register_early(read, mask);
            Ok(())
        },));
        crate::compat::cpp_try!(self.state_.build_register_masks());
        crate::compat::cpp_try!(self.loop_depths());
        crate::compat::cpp_try!(self.collect_uses(&index));
        crate::compat::cpp_try!(self.live_ranges(&mut index));
        crate::compat::cpp_try!(self.assign_registers(&index));
        crate::compat::cpp_try!(self.emission_facts());
        Ok(())
    }
}

struct WebAssignments<'w> {
    body: &'w FunctionBody,
    cand: &'w [i32],
    arriving: &'w [Reg],
    webs: &'w mut PhiWebs,
    group_reg: &'w mut [Reg],
    web_first: &'w [u32],
    web_members: &'w [u32],
    web_trials: &'w mut [u8],
    web_local: &'w mut [u32],
}

impl<'q> Selecting<'q> {
    fn assign_registers(&mut self, cand: &[i32]) -> Result<(), Error> {
        let body = self.body();
        let m = self.state_.ra_candidates_.len();
        let mut webs = PhiWebs::default();
        crate::compat::cpp_try!(webs.reset(m as u32));
        let mut tie = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut tie, m, -1i32));
        let mut arriving = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut arriving, m, kNoReg));
        crate::compat::cpp_try!(self.prepare_register_hints(
            body,
            cand,
            &mut webs,
            &mut tie,
            &mut arriving
        ));
        let mut order = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut order, m, 0u32));
        let mut span = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut span, m, 0i32));
        for c in 0..m {
            order[c] = c as u32;
            for r in self.state_.ra_range_first_[c]..self.state_.ra_range_first_[c + 1] {
                span[c] += self.state_.ra_ranges_[r as usize].last()
                    - self.state_.ra_ranges_[r as usize].first()
                    + 1;
            }
        }
        let level3 = self.state_.level_ >= 3;
        let mut occ = Vec::new();
        if level3 && m >= 2 {
            crate::compat::cpp_try!(vector::resize(&mut occ, m, 1u64));
            for c in 0..m {
                let s = (span[c].max(1) as u64).saturating_mul(16);
                let mut bit = 1u64 << ((63 - s.leading_zeros()) & !1);
                let mut rem = s;
                let mut root = 0u64;
                while bit != 0 {
                    let sum = root + bit;
                    root >>= 1;
                    if rem >= sum {
                        rem -= sum;
                        root += bit;
                    }
                    bit >>= 2;
                }
                occ[c] = root + 16;
            }
        }
        sort::sort(&mut order, |a, b| {
            let a = a as usize;
            let b = b as usize;
            if level3 && m >= 2 {
                let lhs = (self.state_.ra_freq_[a] as u128) * (occ[b] as u128);
                let rhs = (self.state_.ra_freq_[b] as u128) * (occ[a] as u128);
                if lhs != rhs {
                    return lhs > rhs;
                }
            }
            if self.state_.ra_freq_[a] != self.state_.ra_freq_[b] {
                self.state_.ra_freq_[a] > self.state_.ra_freq_[b]
            } else if span[a] != span[b] {
                span[a] < span[b]
            } else {
                self.state_.ra_candidates_[a] < self.state_.ra_candidates_[b]
            }
        });
        crate::compat::cpp_try!(local_pressure(self.state_, body));
        let mut group_reg = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut group_reg, m, kNoReg));
        let mut split = Vec::new();
        let mut homed = Vec::new();
        let mut web_first = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut web_first, m + 1, 0u32));
        let mut web_members = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut web_members, m, 0u32));
        for c in 0..m {
            web_first[webs.root(c as u32) as usize + 1] += 1;
        }
        for c in 0..m {
            web_first[c + 1] += web_first[c];
        }
        {
            let mut fill = Vec::new();
            crate::compat::cpp_try!(vector::assign_copy(&mut fill, &web_first[..m]));
            for c in 0..m {
                let root = webs.root(c as u32) as usize;
                web_members[fill[root] as usize] = c as u32;
                fill[root] += 1;
            }
        }

        let mut web_trials = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut web_trials, m, 0u8));
        let mut web_local = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut web_local, m, 0u32));

        let mut allocation = WebAssignments {
            body,
            cand,
            arriving: &arriving,
            webs: &mut webs,
            group_reg: &mut group_reg,
            web_first: &web_first,
            web_members: &web_members,
            web_trials: &mut web_trials,
            web_local: &mut web_local,
        };
        for ordered_id in order[..m].iter() {
            let c = *ordered_id;
            if self.state_.temps_[self.state_.ra_candidates_[c as usize] as usize].greg != kNoReg {
                continue;
            }
            let tied = if tie[c as usize] >= 0 {
                self.state_.temps_[self.state_.ra_candidates_[tie[c as usize] as usize] as usize]
                    .greg
            } else {
                kNoReg
            };

            if crate::compat::cpp_try!(self.assign_web(c, tied, &mut allocation)) {
                continue;
            }
            let root = allocation.webs.root(c) as usize;
            let mut w = allocation.web_first[root];
            while w < allocation.web_first[root + 1] && allocation.group_reg[root] == kNoReg {
                let member = allocation.web_members[w as usize];
                if member != c
                    && self.state_.temps_[self.state_.ra_candidates_[member as usize] as usize].greg
                        == kNoReg
                    && self.state_.temps_[self.state_.ra_candidates_[member as usize] as usize].cls
                        == self.state_.temps_[self.state_.ra_candidates_[c as usize] as usize].cls
                    && self.crosses_clobbers(member)
                {
                    crate::compat::cpp_try!(self.assign_alone(
                        member,
                        kNoReg,
                        &mut allocation,
                        &mut split,
                        &mut homed
                    ));
                }
                w += 1;
            }

            crate::compat::cpp_try!(self.assign_alone(
                c,
                tied,
                &mut allocation,
                &mut split,
                &mut homed
            ));
        }
        crate::compat::cpp_try!(self.share_phi_homes(body, cand, &split, &homed));
        if !self.state_.split_moves_.is_empty() || !homed.is_empty() {
            crate::compat::cpp_try!(self.install_splits(&split, &mut homed));
        }
        Ok(())
    }

    // A value that got no register lives in the frame, in a home of its own,
    // and a phi whose input is also in the frame is then a load and a store
    // on the edge every time it is taken. A phi and an input that are never
    // live together take one home here, and the move is no move. The hottest
    // edges are joined first; a group is the values of one home, and two
    // groups join when no range of one meets a range of the other.
    fn share_phi_homes(
        &mut self,
        body: &FunctionBody,
        cand: &[i32],
        split: &[(u32, u32)],
        homed: &[(u32, u32)],
    ) -> Result<(), BadAlloc> {
        let m = self.state_.ra_candidates_.len();
        let mut framed = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut framed, m, 0u8));
        let mut any = false;
        for c in 0..m {
            let temp = self.state_.ra_candidates_[c];
            let t = self.state_.temps_[temp as usize];
            if t.greg == kNoReg
                && t.home == 0
                && t.flags & (TF_PARAM | TF_HOMED) == 0
                && temp >= body.parameter_count
                && !(c < split.len() && split[c].1 != 0)
            {
                framed[c] = 1;
                any = true;
            }
        }
        if !any {
            return Ok(());
        }
        for h in homed {
            if cand[h.1 as usize] >= 0 {
                framed[cand[h.1 as usize] as usize] = 0;
            }
        }
        for transfer in &self.state_.split_moves_ {
            if cand[transfer.temp as usize] >= 0 {
                framed[cand[transfer.temp as usize] as usize] = 0;
            }
        }
        let mut pairs = Vec::new();
        for c in 0..m {
            let temp = self.state_.ra_candidates_[c];
            if framed[c] == 0 {
                continue;
            }
            let phi = &body.instructions[body.temps[temp as usize].def as usize];
            if phi.op != Opcode::Phi {
                continue;
            }
            let ty = body.temps[temp as usize].r#type;
            let mut o = 0;
            while o + 1 < phi.extra_count {
                let v = self.resolve(body.operands[(phi.extra_first + o + 1) as usize]);
                let pred = self.state_.layout_of_
                    [body.operands[(phi.extra_first + o) as usize].index as usize];
                o += 2;
                if v.kind != ValueKind::Temp
                    || cand[v.index as usize] < 0
                    || pred == kNoId
                    || !self.state_.blocks_[pred as usize].reachable
                {
                    continue;
                }
                let j = cand[v.index as usize] as usize;
                let from = body.temps[v.index as usize].r#type;
                if j == c
                    || framed[j] == 0
                    || self.state_.temps_[v.index as usize].cls
                        != self.state_.temps_[temp as usize].cls
                    || !(from.0 == ty.0 || (from.is_pointer() && ty.is_pointer()))
                {
                    continue;
                }
                crate::compat::cpp_try!(vector::push(
                    &mut pairs,
                    (
                        self.state_.loop_splitter_.weights[pred as usize],
                        c as u32,
                        j as u32
                    ),
                ));
            }
        }
        if pairs.is_empty() {
            return Ok(());
        }
        stable_sort::stable_sort(&mut pairs, |a, b| a.0 > b.0);
        let mut root = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut root, m, 0u32));
        let mut next = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut next, m, kNoId));
        let mut tail = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut tail, m, 0u32));
        let mut size = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut size, m, 1u32));
        for c in 0..m {
            root[c] = c as u32;
            tail[c] = c as u32;
        }
        let mut joined = false;
        for &(_, a, b) in &pairs {
            let ra = root[a as usize];
            let rb = root[b as usize];
            if ra == rb || size[ra as usize] + size[rb as usize] > kHomeGroup {
                continue;
            }
            let at = self.state_.ra_ranges_.len() as u32;
            for group in [ra, rb] {
                let mut x = group;
                while x != kNoId {
                    for r in self.state_.ra_range_first_[x as usize]
                        ..self.state_.ra_range_first_[x as usize + 1]
                    {
                        let range = self.state_.ra_ranges_[r as usize];
                        crate::compat::cpp_try!(vector::push(&mut self.state_.ra_ranges_, range));
                    }
                    x = next[x as usize];
                }
            }
            let past = self.state_.ra_ranges_.len() as u32;
            let apart = disjoint_ranges(&mut self.state_.ra_ranges_, at, past);
            self.state_.ra_ranges_.truncate(at as usize);
            if !apart {
                continue;
            }
            let mut x = rb;
            while x != kNoId {
                root[x as usize] = ra;
                x = next[x as usize];
            }
            next[tail[ra as usize] as usize] = rb;
            tail[ra as usize] = tail[rb as usize];
            size[ra as usize] += size[rb as usize];
            joined = true;
        }
        if !joined {
            return Ok(());
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.home_root_,
            self.state_.temps_.len(),
            kNoId,
        ));
        for c in 0..m {
            if size[root[c] as usize] >= 2 {
                self.state_.home_root_[self.state_.ra_candidates_[c] as usize] =
                    self.state_.ra_candidates_[root[c] as usize];
            }
        }
        Ok(())
    }

    fn assign_alone(
        &mut self,
        c: u32,
        tied: Reg,
        allocation: &mut WebAssignments<'_>,
        split: &mut Vec<(u32, u32)>,
        homed: &mut Vec<(u32, u32)>,
    ) -> Result<(), BadAlloc> {
        let body = allocation.body;
        let mut first = self.state_.ra_range_first_[c as usize];
        let mut past = self.state_.ra_range_first_[c as usize + 1];
        let web = allocation.group_reg[allocation.webs.root(c) as usize];
        let mut reg =
            self.choose_register(c, first, past, web, tied, allocation.arriving[c as usize]);
        let temp = self.state_.ra_candidates_[c as usize];
        let capacity = if self.state_.temps_[temp as usize].cls != VClass::Gpr {
            kXmmCapacity
        } else {
            (if self.state_.i386_ {
                self.state_.allocatable_gprs_.count_ones() as i32
            } else {
                kGprCapacity
            }) + i32::from(self.state_.rbp_free_)
                - i32::from(reserved_gprs(self.output()) != 0)
        };
        // Most small functions fit without splitting. Build the split
        // tables once, on the first failed assignment that can use them.
        if reg == kNoReg && body.code_labels.is_empty() && split.is_empty() {
            vector::resize(split, self.state_.ra_candidates_.len(), (0, 0))?;
            LoopSplitter::reset(self.state_)?;
        }
        let mut conflicts = Vec::new();
        let mut homes = false;
        let mut planned = body.code_labels.is_empty()
            && reg == kNoReg
            && crate::compat::cpp_try!(LoopSplitter::candidates(self.state_, body, c,))
            && {
                let allowed = self.split_registers(c);
                crate::compat::cpp_try!(split_choice(
                    self.state_,
                    body,
                    c,
                    allowed,
                    capacity,
                    false,
                    &mut conflicts,
                ))
            }
            && crate::compat::cpp_try!(LoopSplitter::plan(self.state_, c, Some(&conflicts),));
        if body.code_labels.is_empty() && reg == kNoReg && !planned {
            conflicts.clear();
            let allowed = self.split_registers(c);
            homes = crate::compat::cpp_try!(split_choice(
                self.state_,
                body,
                c,
                allowed,
                capacity,
                true,
                &mut conflicts,
            )) && crate::compat::cpp_try!(LoopSplitter::plan_homes(
                self.state_,
                body,
                c,
                &conflicts,
                u64::MAX,
            ));
            planned = homes;
        }
        if planned {
            first = self.state_.ra_ranges_.len() as u32;
            crate::compat::cpp_try!(vector::insert_copy(
                &mut self.state_.ra_ranges_,
                &self.state_.loop_splitter_.ranges,
            ));
            crate::compat::cpp_try!(vector::insert_copy(
                &mut self.state_.ra_range_block_,
                &self.state_.loop_splitter_.blocks,
            ));
            past = self.state_.ra_ranges_.len() as u32;
            let web = allocation.group_reg[allocation.webs.root(c) as usize];
            reg = self.choose_register(c, first, past, web, tied, kNoReg);
            if reg == kNoReg {
                self.state_.ra_ranges_.truncate(first as usize);
                self.state_.ra_range_block_.truncate(first as usize);
            } else {
                split[c as usize] = (first, past);
                for mut mv in self.state_.loop_splitter_.moves.iter().copied() {
                    mv.reg = reg;
                    crate::compat::cpp_try!(vector::push(&mut self.state_.split_moves_, mv,));
                }
                if homes {
                    for &b in &self.state_.loop_splitter_.homed {
                        crate::compat::cpp_try!(vector::push(
                            homed,
                            (b, self.state_.ra_candidates_[c as usize]),
                        ));
                    }
                }
                if homes {
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.stats().home_splits = self.stats().home_splits.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        self.stats().home_splits.pre_increment();
                    }
                } else {
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.stats().loop_splits = self.stats().loop_splits.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        self.stats().loop_splits.pre_increment();
                    }
                }
            }
        }
        if reg != kNoReg {
            crate::compat::cpp_try!(self.commit_register(
                c,
                reg,
                first,
                past,
                allocation.webs,
                allocation.group_reg,
            ));
        }
        Ok(())
    }

    fn weight_web_moves(
        &self,
        allocation: &mut WebAssignments<'_>,
        members: &[u32],
        moves: &mut [u64],
    ) {
        let n = members.len();
        let body = allocation.body;
        let web_local = &mut *allocation.web_local;
        let cand = allocation.cand;
        for k in 0..n {
            web_local[members[k] as usize] = k as u32 + 1;
        }
        for k in 0..n {
            let temp = self.state_.ra_candidates_[members[k] as usize];
            if temp < body.parameter_count
                || body.instructions[body.temps[temp as usize].def as usize].op != Opcode::Phi
            {
                continue;
            }
            let phi = &body.instructions[body.temps[temp as usize].def as usize];
            let mut o = 0;
            while o + 1 < phi.extra_count {
                let v = self.resolve(body.operands[(phi.extra_first + o + 1) as usize]);
                let pred = self.state_.layout_of_
                    [body.operands[(phi.extra_first + o) as usize].index as usize];
                let j = if v.kind == ValueKind::Temp && cand[v.index as usize] >= 0 {
                    web_local[cand[v.index as usize] as usize]
                } else {
                    0
                };
                if j != 0
                    && j as usize - 1 != k
                    && pred != kNoId
                    && self.state_.blocks_[pred as usize].reachable
                {
                    let carried =
                        self.state_.loop_splitter_.weights[pred as usize].wrapping_add(u64::from(
                            pred >= self.state_.inst_block_[body.temps[temp as usize].def as usize],
                        ));
                    moves[k * n + j as usize - 1] =
                        moves[k * n + j as usize - 1].wrapping_add(carried);
                    moves[(j as usize - 1) * n + k] =
                        moves[(j as usize - 1) * n + k].wrapping_add(carried);
                }
                o += 2;
            }
        }
        for k in 0..n {
            web_local[members[k] as usize] = 0;
        }
    }
    fn assign_web(
        &mut self,
        c: u32,
        tied: Reg,
        allocation: &mut WebAssignments<'_>,
    ) -> Result<bool, BadAlloc> {
        let root = allocation.webs.root(c) as usize;
        if allocation.web_first[root + 1] - allocation.web_first[root] < 2
            || allocation.web_trials[root] as usize == kWebTrials
        {
            return Ok(false);
        }
        allocation.web_trials[root] += 1;
        let first = self.state_.ra_ranges_.len() as u32;
        let mut weight = 0u64;
        let mut looped = 0u8;
        let mut members = Vec::new();
        crate::compat::cpp_try!(vector::assign_copy(
            &mut members,
            &allocation.web_members
                [allocation.web_first[root] as usize..allocation.web_first[root + 1] as usize],
        ));
        members.retain(|&w| {
            self.state_.temps_[self.state_.ra_candidates_[w as usize] as usize].greg == kNoReg
                && !(w != c && self.crosses_clobbers(w))
        });
        for &w in &members {
            if self.state_.temps_[self.state_.ra_candidates_[w as usize] as usize].cls
                != self.state_.temps_[self.state_.ra_candidates_[c as usize] as usize].cls
            {
                return Ok(false);
            }
        }
        stable_sort::stable_sort(&mut members, |a, b| {
            if *a == c {
                *b != c
            } else if *b == c {
                false
            } else {
                self.state_.ra_freq_[*a as usize] > self.state_.ra_freq_[*b as usize]
            }
        });
        if members.len() > kWebTrials {
            members.truncate(kWebTrials);
        }
        let n = members.len();
        let mut moves = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut moves, n * n, 0u64));
        self.weight_web_moves(allocation, &members, &mut moves);
        let mut order_in = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut order_in, n, 0u32));
        for (k, input_id) in order_in[..n].iter_mut().enumerate() {
            *input_id = k as u32;
        }
        stable_sort::stable_sort(
            &mut order_in[usize::from(n != 0 && members[0] == c)..],
            |a, b| moves[*a as usize] > moves[*b as usize],
        );
        let apart = |s: &mut Self, a: u32, b: u32| -> Result<bool, BadAlloc> {
            let at = s.state_.ra_ranges_.len() as u32;
            for x in [a, b] {
                for r in
                    s.state_.ra_range_first_[x as usize]..s.state_.ra_range_first_[x as usize + 1]
                {
                    let range = s.state_.ra_ranges_[r as usize];
                    crate::compat::cpp_try!(vector::push(&mut s.state_.ra_ranges_, range));
                }
            }
            let past = s.state_.ra_ranges_.len() as u32;
            let yes = disjoint_ranges(&mut s.state_.ra_ranges_, at, past);
            s.state_.ra_ranges_.truncate(at as usize);
            Ok(yes)
        };
        let mut kept_in = Vec::new();
        let mut is_kept = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut is_kept, n, 0u8));
        let mut taken = Vec::new();
        let fits = |s: &mut Self,
                    x: u32,
                    keep: bool,
                    taken: &[AllocationRange]|
         -> Result<bool, BadAlloc> {
            for r in s.state_.ra_range_first_[x as usize]..s.state_.ra_range_first_[x as usize + 1]
            {
                let range = s.state_.ra_ranges_[r as usize];
                crate::compat::cpp_try!(vector::push(&mut s.state_.ra_ranges_, range));
            }
            let past = s.state_.ra_ranges_.len() as u32;
            let yes = disjoint_ranges(&mut s.state_.ra_ranges_, first, past);
            if !yes || !keep {
                s.state_.ra_ranges_.truncate(first as usize);
                crate::compat::cpp_try!(vector::insert_copy(&mut s.state_.ra_ranges_, taken));
            }
            Ok(yes)
        };
        for input_id in order_in[..n].iter() {
            let i = *input_id as usize;
            let w = members[i];
            crate::compat::cpp_try!(vector::assign_copy(
                &mut taken,
                &self.state_.ra_ranges_[first as usize..]
            ));
            if !crate::compat::cpp_try!(fits(self, w, false, &taken)) {
                continue;
            }
            let mut stays = false;
            if w != c {
                let mut with = 0u64;
                for &j in &kept_in {
                    with = with.wrapping_add(moves[i * n + j as usize]);
                }
                let mut x = 0;
                while x < n && !stays {
                    stays = moves[i * n + x] > with
                        && is_kept[x] == 0
                        && x != i
                        && crate::compat::cpp_try!(apart(self, w, members[x]))
                        && !crate::compat::cpp_try!(fits(self, members[x], false, &taken));
                    x += 1;
                }
            }
            if stays {
                continue;
            }
            crate::compat::cpp_try!(fits(self, w, true, &taken));
            crate::compat::cpp_try!(vector::push(&mut kept_in, i as u32));
            is_kept[i] = 1;
            weight = weight.wrapping_add(self.state_.ra_freq_[w as usize]);
            looped |= self.state_.ra_looped_[w as usize];
        }
        {
            let mut kept_members = Vec::new();
            for &i in &kept_in {
                crate::compat::cpp_try!(vector::push(&mut kept_members, members[i as usize]));
            }
            std::mem::swap(&mut members, &mut kept_members);
        }
        let kept = members.len();
        let past = self.state_.ra_ranges_.len() as u32;
        crate::compat::cpp_try!(vector::resize(
            &mut self.state_.ra_range_block_,
            past as usize,
            0,
        ));
        let mut reg = kNoReg;
        if kept >= 2 {
            let own = self.state_.ra_freq_[c as usize];
            let own_looped = self.state_.ra_looped_[c as usize];
            self.state_.ra_freq_[c as usize] = weight;
            self.state_.ra_looped_[c as usize] = looped;
            let mut mate = kNoReg;
            // When a loop carries an argument through to the result,
            // prefer the result register to the incoming argument. The
            // entry move replaces an exit move and frees the argument
            // register for other values in the loop.
            if self.state_.level_ >= 3
                && looped != 0
                && members
                    .iter()
                    .any(|&m| self.state_.ra_use_hint_[m as usize] == RAX)
            {
                mate = RAX;
            }
            for &member in &members {
                if mate != kNoReg {
                    break;
                }
                if member != c
                    && self.state_.temps_[self.state_.ra_candidates_[member as usize] as usize]
                        .flags
                        & TF_PARAM
                        != 0
                {
                    mate = self.incoming_reg(self.state_.ra_candidates_[member as usize]);
                }
            }
            for &member in &members {
                if mate != kNoReg {
                    break;
                }
                mate = allocation.arriving[member as usize];
            }
            for &member in &members {
                if mate != kNoReg {
                    break;
                }
                if member != c {
                    mate = self.state_.ra_use_hint_[member as usize];
                }
            }
            reg = self.choose_register(c, first, past, kNoReg, tied, mate);
            self.state_.ra_freq_[c as usize] = own;
            self.state_.ra_looped_[c as usize] = own_looped;
        }
        let mut k = 0;
        while k < members.len() && reg != kNoReg {
            let temp = self.state_.ra_candidates_[members[k] as usize];
            let def = if temp < self.body().parameter_count {
                kNoId
            } else {
                (&self.body().temps)[temp as usize].def
            };
            if def == kNoId || (&self.body().instructions)[def as usize].op != Opcode::Binary {
                k += 1;
                continue;
            }
            let op = BinaryOp((&self.body().instructions)[def as usize].sub);
            if (op == BinaryOp::Shl || op == BinaryOp::Shr || op == BinaryOp::UShr)
                && self.state_.early_[def as usize] & (1u32 << reg) != 0
            {
                reg = kNoReg;
            }
            k += 1;
        }
        self.state_.ra_ranges_.truncate(first as usize);
        self.state_.ra_range_block_.truncate(first as usize);
        if reg == kNoReg {
            return Ok(false);
        }
        for &w in &members {
            crate::compat::cpp_try!(self.commit_register(
                w,
                reg,
                self.state_.ra_range_first_[w as usize],
                self.state_.ra_range_first_[w as usize + 1],
                allocation.webs,
                allocation.group_reg,
            ));
        }
        Ok(true)
    }

    fn crosses_clobbers(&self, c: u32) -> bool {
        let all = if self.state_.temps_[self.state_.ra_candidates_[c as usize] as usize].cls
            == VClass::Gpr
        {
            self.state_.allocatable_gprs_
        } else {
            kAllocatableXmms
        };
        let mut clobbered = 0;
        for r in
            self.state_.ra_range_first_[c as usize]..self.state_.ra_range_first_[c as usize + 1]
        {
            clobbered |= self.state_.register_clobbers(
                self.state_.ra_ranges_[r as usize].first() + 1,
                self.state_.ra_ranges_[r as usize].last() - 1,
            );
        }
        clobbered & all == all
    }

    fn commit_register(
        &mut self,
        c: u32,
        reg: Reg,
        first: u32,
        past: u32,
        webs: &mut PhiWebs,
        group_reg: &mut [Reg],
    ) -> Result<(), BadAlloc> {
        let temp = self.state_.ra_candidates_[c as usize];
        let gpr = self.state_.temps_[temp as usize].cls == VClass::Gpr;
        for r in first..past {
            let (a, b) = self.state_.ra_ranges_[r as usize].bounds();
            (if gpr {
                &mut self.state_.ra_gpr_pressure_
            } else {
                &mut self.state_.ra_xmm_pressure_
            })
            .add(a as u32, b as u32, 1, 1u32 << reg);
        }
        self.state_.temps_[temp as usize].greg = reg;
        crate::compat::cpp_try!(vector::push(&mut self.state_.global_temps_, temp));
        if group_reg[webs.root(c) as usize] == kNoReg {
            group_reg[webs.root(c) as usize] = reg;
        }
        if (self.state_.callee_saved_gprs_ | (1u32 << RBP)) & (1u32 << reg) != 0 {
            self.state_.used_callee_saved_ |= 1u32 << reg;
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.stats().global_registers = self.stats().global_registers.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.stats().global_registers.pre_increment();
        }
        Ok(())
    }

    fn split_registers(&self, c: u32) -> u32 {
        if self.state_.temps_[self.state_.ra_candidates_[c as usize] as usize].cls != VClass::Gpr {
            return kAllocatableXmms;
        }
        let mut allowed = (self.state_.allocatable_gprs_
            | if self.state_.rbp_free_ {
                1u32 << RBP
            } else {
                0
            })
            & !reserved_gprs(self.output());
        if self.state_.ra_freq_[c as usize]
            < if self.state_.ra_looped_[c as usize] != 0 {
                kOpenWeight
            } else {
                kOpenWeightStraight
            }
            && self.state_.used_callee_saved_ & (self.state_.callee_saved_gprs_ | (1u32 << RBP))
                != 0
        {
            allowed &= !((self.state_.callee_saved_gprs_ | (1u32 << RBP))
                & !self.state_.used_callee_saved_);
        }
        allowed
    }

    fn prepare_register_hints(
        &mut self,
        body: &FunctionBody,
        cand: &[i32],
        webs: &mut PhiWebs,
        tie: &mut [i32],
        arriving: &mut [Reg],
    ) -> Result<(), Error> {
        let m = tie.len();
        for c in 0..m {
            let temp = self.state_.ra_candidates_[c];
            if temp < body.parameter_count {
                continue;
            }
            let def = &body.instructions[body.temps[temp as usize].def as usize];
            if def.op == Opcode::Phi {
                let mut k = 1;
                while k < def.extra_count {
                    let v = self.resolve(body.operands[(def.extra_first + k) as usize]);
                    if v.kind == ValueKind::Temp && cand[v.index as usize] >= 0 {
                        webs.join(cand[v.index as usize] as u32, c as u32);
                    } else if v.kind == ValueKind::Temp
                        && arriving[c] == kNoReg
                        && self.state_.temps_[v.index as usize].flags & TF_PARAM != 0
                    {
                        arriving[c] = self.incoming_reg(v.index);
                    }
                    k += 2;
                }
            } else if ties_any_operand(def) {
                // The sum's register, or the first factor's when the
                // result does not end the sum's life.
                let at = self.state_.pos_[body.temps[temp as usize].def as usize];
                let held = |v: &Value| v.kind == ValueKind::Temp && cand[v.index as usize] >= 0;
                let operands = [2, 0, 1].map(|k| self.resolve(def.ops[k]));
                let ends = |v: &&Value| held(v) && self.state_.temps_[v.index as usize].last == at;
                if let Some(v) = operands.iter().find(ends) {
                    tie[c] = cand[v.index as usize];
                }
            } else if ties_first_operand(def) || self.forms_address(def) {
                let v = self.resolve(def.ops[0]);
                if v.kind == ValueKind::Temp && cand[v.index as usize] >= 0 {
                    tie[c] = cand[v.index as usize];
                }
            }
        }
        crate::compat::cpp_try!(vector::assign(&mut self.state_.ra_use_hint_, m, kNoReg,));
        crate::compat::cpp_try!(self.for_each_allocation_inst(
            |s, id, _, inst| -> Result<(), Error> {
                if s.state_.marks_[id as usize] & IM_DEAD != 0 {
                    return Ok(());
                }
                let hint = |s: &mut Self, mut v: Value, reg: Reg| {
                    v = s.resolve(v);
                    if v.kind == ValueKind::Temp
                        && cand[v.index as usize] >= 0
                        && s.state_.ra_use_hint_[cand[v.index as usize] as usize] == kNoReg
                    {
                        s.state_.ra_use_hint_[cand[v.index as usize] as usize] = reg;
                    }
                };
                if inst.op == Opcode::Return
                    && inst.ops[0].kind != ValueKind::None
                    && !inst.r#type.is_object()
                {
                    hint(
                        s,
                        inst.ops[0],
                        if inst.r#type.is_float() || inst.r#type.is_vector() {
                            XMM0
                        } else {
                            RAX
                        },
                    );
                } else if inst.op == Opcode::Call {
                    let Some(sig) = s.program().call_signature(inst) else {
                        return Ok(());
                    };
                    let layout =
                        crate::compat::cpp_try!(s.emission_layout_index(id, Some(sig), false));
                    for a in 0..inst.extra_count {
                        let reg = {
                            let layout = s.state_.call_layouts_.at(layout);
                            let arg = layout.args[a as usize];
                            (arg.part_count == 1
                                && layout.parts[arg.first_part as usize].reg != kNoReg
                                && (arg.cls == ArgClass::Gpr || arg.cls == ArgClass::Xmm))
                                .then(|| layout.parts[arg.first_part as usize].reg)
                        };
                        if let Some(reg) = reg {
                            hint(s, body.operands[(inst.extra_first + a) as usize], reg);
                        }
                    }
                }
                Ok(())
            }
        ));
        self.state_.ra_held_.clear();
        for temp in 0..body.parameter_count {
            let t = self.state_.temps_[temp as usize];
            let reg = if t.flags & TF_PARAM != 0 && t.cls == VClass::Gpr && t.uses != 0 {
                self.incoming_reg(temp)
            } else {
                kNoReg
            };
            if reg == kNoReg || reg >= 16 {
                continue;
            }
            let mut last = -1;
            if cand[temp as usize] >= 0 {
                let c = cand[temp as usize] as usize;
                let mut first = i32::MAX;
                for r in self.state_.ra_range_first_[c]..self.state_.ra_range_first_[c + 1] {
                    if self.state_.ra_ranges_[r as usize].first() < first {
                        first = self.state_.ra_ranges_[r as usize].first();
                        last = self.state_.ra_ranges_[r as usize].last();
                    }
                }
            } else if t.block != kNoId
                && self.state_.blocks_[t.block as usize].reachable
                && t.flags & (TF_ALIAS | TF_DEAD) == 0
            {
                last = read_slot(self.state_.ra_base_[t.block as usize], t.last.max(0));
            }
            if last >= 0 {
                crate::compat::cpp_try!(vector::push(
                    &mut self.state_.ra_held_,
                    super::selector_state_h::HeldParameter { temp, last, reg }
                ));
            }
        }

        Ok(())
    }
}
