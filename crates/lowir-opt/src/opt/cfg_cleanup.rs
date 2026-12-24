use super::function_ir_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{ContextBody, FunctionContext, PassFunction};
use super::scalar_fold_h::*;
use crate::compat::indexed::{
    DenseSlice, DenseSliceMut, IndexSpace, OptIdx, OwnedCsr, ValidIdx, VerifiedCsr,
};
use crate::compat::{BadAlloc, heap, sequence, vector};

#[path = "cfg_cleanup/graph_edits.rs"]
mod graph_edits;
use graph_edits::{EDITED, GONE, HandlerRows, REACHED, TOOK_EH};

pub(super) struct CfgCompactKey(());

const kCfgRounds: u32 = 8;
const kBypassPreds: u32 = 32;
const kSwitchRangeInputs: u32 = 32;

#[inline(always)]
fn literal_constant_checked(body: &FunctionBody, value: Value) -> Option<Constant> {
    if !value.is_literal() {
        return None;
    }
    let bits = *body.literals.get(value.index as usize)?;
    Some(Constant {
        kind: value.kind,
        float_kind: value.float_kind,
        bits,
    })
}

#[cold]
#[inline(never)]
fn grow_passed(passed: &mut Vec<u32>, count: usize) -> Result<(), BadAlloc> {
    vector::resize(passed, count, 0)
}

#[cold]
#[inline(never)]
fn reset_passed(passed: &mut [u32], stamp: &mut u32) -> u32 {
    passed.fill(0);
    *stamp = 1;
    1
}

#[derive(Clone, Copy)]
struct PreserveFrame<'t> {
    temp: ValidIdx<'t>,
    operand: u32,
}

fn preserve_check<'b, 'i, 't>(
    (blks, insts, tmps): (IndexSpace<'b>, IndexSpace<'i>, IndexSpace<'t>),
    dead_d: DenseSlice<'b, '_, u8>,
    body: &FunctionBody,
    t: ValidIdx<'t>,
    state_d: &DenseSliceMut<'t, '_, u8>,
    failed_d: &mut DenseSliceMut<'t, '_, u8>,
    bo_d: &DenseSliceMut<'i, '_, BlockId>,
) -> i32 {
    if t.raw() < body.parameter_count || state_d[t] == 1 {
        return 1;
    }
    let d = tmps.slice(&body.temps)[t].def;
    let Some(d_id) = insts.next_link(d) else {
        return 0;
    };
    if failed_d[t] != 0 {
        return 0;
    }
    let Some(b_id) = blks.next_link(bo_d[d_id]) else {
        failed_d[t] = 1;
        return 0;
    };
    let inst = &insts.slice(&body.instructions)[d_id];
    if dead_d[b_id] == 0 || !is_pure(inst) || inst.op == Opcode::Phi {
        failed_d[t] = 1;
        return 0;
    }
    -1
}

fn preserve_movable<'b, 'i, 't>(
    (blks, insts, tmps): (IndexSpace<'b>, IndexSpace<'i>, IndexSpace<'t>),
    dead_d: DenseSlice<'b, '_, u8>,
    (entry, at, stack, root): (
        BlockId,
        &mut InstId,
        &mut Vec<PreserveFrame<'t>>,
        ValidIdx<'t>,
    ),
    (state_d, failed_d): (
        &mut DenseSliceMut<'t, '_, u8>,
        &mut DenseSliceMut<'t, '_, u8>,
    ),
    body: &mut FunctionBody,
    bo_d: &mut DenseSliceMut<'i, '_, BlockId>,
) -> Result<bool, BadAlloc> {
    let first = preserve_check(
        (blks, insts, tmps),
        dead_d,
        body,
        root,
        state_d,
        failed_d,
        bo_d,
    );
    if first >= 0 {
        return Ok(first == 1);
    }
    crate::compat::cpp_try!(vector::assign(
        stack,
        1,
        PreserveFrame {
            temp: root,
            operand: 0,
        },
    ));
    let mut result = true;
    while !stack.is_empty() {
        if !result {
            if let Some(frame) = stack.pop() {
                failed_d[frame.temp] = 1;
            }
            continue;
        }
        let (t, mut op_idx) = match stack.last() {
            Some(f) => (f.temp, f.operand),
            None => break,
        };
        let Some(d_id) = insts.next_link(tmps.slice(&body.temps)[t].def) else {
            result = false;
            continue;
        };
        let inst = insts.slice(&body.instructions)[d_id];
        let total = 3u32.wrapping_add(inst.extra_count);
        let mut next_temp = None;
        while op_idx < total {
            let k = op_idx;
            op_idx = op_idx.wrapping_add(1);
            let v = if k < 3 {
                inst.ops[k as usize]
            } else {
                body.operands
                    .get(inst.extra_first.wrapping_add(k).wrapping_sub(3) as usize)
                    .copied()
                    .unwrap_or(Value::none())
            };
            if !v.is(ValueKind::Temp) {
                continue;
            }
            let Some(vt) = tmps.get(v.index) else {
                continue;
            };
            let r = preserve_check(
                (blks, insts, tmps),
                dead_d,
                body,
                vt,
                state_d,
                failed_d,
                bo_d,
            );
            if r == 1 {
                continue;
            }
            if r == 0 {
                result = false;
                break;
            }
            next_temp = Some(vt);
            break;
        }
        if let Some(top) = stack.last_mut() {
            top.operand = op_idx;
        }
        if let Some(vt) = next_temp {
            crate::compat::cpp_try!(vector::push(
                stack,
                PreserveFrame {
                    temp: vt,
                    operand: 0,
                },
            ));
            continue;
        }
        if !result {
            continue;
        }
        let b = bo_d[d_id];
        unlink_after(body, b, previous_in_block(body, b, d_id.raw()), d_id.raw());
        insert_after(body, entry, *at, d_id.raw());
        let moved_inst = &mut insts.slice_mut(&mut body.instructions)[d_id];
        moved_inst.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0 | IF_NONNULL.0);
        if moved_inst.op == Opcode::Index {
            moved_inst.set_index_bounds(IndexBounds::None);
        }
        bo_d[d_id] = entry;
        *at = d_id.raw();
        state_d[t] = 1;
        stack.pop();
    }
    Ok(result)
}

// Record candidates while folding terminators. These facts belong to one
// walk only. A rewrite can introduce jumps or expose an empty block.
#[derive(Default)]
struct Terminators {
    bare_unreachable: bool,
    jump: bool,
    bare_jump: bool,
}

struct CfgCleanup<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
}

impl<'ctx> ContextBody<'ctx> for CfgCleanup<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}

impl<'a, 'ctx> CfgCleanup<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self { c: context }
    }
    #[inline(always)]
    fn ensure_cfg(&mut self) -> Result<(), BadAlloc> {
        if !self.c.cfg_valid && !self.c.cfg_light {
            crate::compat::cpp_try!(self.ensure_cfg_slow());
        }
        Ok(())
    }

    #[inline(never)]
    fn ensure_cfg_slow(&mut self) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.c.ensure_cfg_light());
        Ok(())
    }

    fn make_jump(&mut self, term: InstId, target: BlockId) {
        if let Some(inst) = self.body_mut().instructions.get_mut(term as usize) {
            inst.op = Opcode::Jump;
            inst.sub = 0;
            inst.flags = 0;
            inst.r#type = Type::scalar(TypeKind::Void);
            inst.ops[0] = Value::block(target);
            inst.ops[1] = Value::none();
            inst.ops[2] = Value::none();
            inst.extra_count = 0;
        }
    }
    // Constant inputs bound a small phi's selector. A self input retains
    // its previous value.
    fn drop_impossible_switch_cases(
        &mut self,
        pred: BlockId,
        id: InstId,
        retained: &mut Vec<BlockId>,
    ) -> Result<bool, BadAlloc> {
        let body = self.body_mut();
        let Some(&term) = body.instructions.get(id as usize) else {
            return Ok(false);
        };
        let selector = term.ops[0];
        if !selector.is(ValueKind::Temp)
            || !term.r#type.is_integer()
            || term.r#type.kind() == TypeKind::I128
        {
            return Ok(false);
        }
        let Some(def) = body.temps.get(selector.index as usize).map(|t| t.def) else {
            return Ok(false);
        };
        if def == kNoId {
            return Ok(false);
        }
        let Some(&phi) = body.instructions.get(def as usize) else {
            return Ok(false);
        };
        if phi.op != Opcode::Phi
            || phi.r#type != term.r#type
            || phi.extra_count / 2 > kSwitchRangeInputs
        {
            return Ok(false);
        }
        let mut low = u64::MAX;
        let mut high = 0;
        let phi_start = phi.extra_first as usize;
        let phi_end = phi_start + phi.extra_count as usize;
        if let Some(phi_ops) = body.operands.get(phi_start..phi_end) {
            for pair in phi_ops.as_chunks::<2>().0 {
                let v = pair[1];
                if v == selector {
                    continue;
                }
                if !v.is(ValueKind::Integer) {
                    return Ok(false);
                }
                let Some(&lit) = body.literals.get(v.index as usize) else {
                    return Ok(false);
                };
                let bits = normalize_integer(term.r#type, lit).low;
                low = low.min(bits);
                high = high.max(bits);
            }
        }
        if low > high {
            return Ok(false);
        }
        let mut removed = Vec::new();
        let first = term.extra_first as usize;
        let count = (term.extra_count & !1) as usize;
        let mut kept: u32 = 0;
        if let Some(ops) = body.operands.get_mut(first..first + count) {
            let mut k = 0usize;
            while let Some(&[key, target]) = ops.get(k..k + 2) {
                let bits = if key.is(ValueKind::Integer) {
                    if let Some(&lit) = body.literals.get(key.index as usize) {
                        normalize_integer(term.r#type, lit).low
                    } else {
                        low
                    }
                } else {
                    low
                };
                if bits < low || bits > high {
                    crate::compat::cpp_try!(vector::push(&mut removed, target.index));
                } else {
                    let kept_usize = kept as usize;
                    if kept_usize != k
                        && let Some([d0, d1]) = ops.get_mut(kept_usize..kept_usize + 2)
                    {
                        *d0 = key;
                        *d1 = target;
                    }
                    kept = kept.wrapping_add(2);
                }
                k += 2;
            }
        }
        if removed.is_empty() {
            return Ok(false);
        }
        if let Some(inst) = body.instructions.get_mut(id as usize) {
            inst.extra_count = kept;
        }
        if retained.is_empty() {
            crate::compat::cpp_try!(vector::assign(retained, body.blocks.len(), kNoId));
        }
        IndexSpace::with(body.blocks.len(), |blks| {
            let mut retained_d = blks.slice_mut(retained);
            if let Some(t) = blks.get(term.ops[1].index) {
                retained_d[t] = pred;
            }
            if let Some(kept_ops) = body.operands.get(first..first + kept as usize) {
                for pair in kept_ops.as_chunks::<2>().0 {
                    if let Some(t) = blks.get(pair[1].index) {
                        retained_d[t] = pred;
                    }
                }
            }
            for &target in &removed {
                if let Some(t) = blks.get(target)
                    && retained_d[t] != pred
                {
                    remove_phi_incoming(body, target, pred);
                    retained_d[t] = pred;
                }
            }
        });
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        Ok(true)
    }

    // A switch on one masked bit has only its zero and set cases.
    fn fold_exhaustive_bit_switch(&mut self, pred: BlockId, id: InstId) -> bool {
        let body = self.body_mut();
        let Some(&term) = body.instructions.get(id as usize) else {
            return false;
        };
        let selector = term.ops[0];
        if term.extra_count != 4
            || !selector.is(ValueKind::Temp)
            || !term.r#type.is_integer()
            || super::lowir_types_h::integer_bits(term.r#type.kind()) > 64
        {
            return false;
        }
        let Some(def) = body.temps.get(selector.index as usize).map(|t| t.def) else {
            return false;
        };
        if def == kNoId {
            return false;
        }
        let Some(&value) = body.instructions.get(def as usize) else {
            return false;
        };
        if value.op != Opcode::Binary || BinaryOp(value.sub) != BinaryOp::And {
            return false;
        }
        let Some(bit) = literal_constant_checked(body, value.ops[1]) else {
            return false;
        };
        if bit.kind != ValueKind::Integer {
            return false;
        }
        let mask = normalize_integer(term.r#type, bit.bits);
        let first = term.extra_first as usize;
        if mask.low == 0 || (mask.low & (mask.low - 1)) != 0 {
            return false;
        }
        let Some(&[k0, zero_target, k1, set_target]) = body.operands.get(first..first + 4) else {
            return false;
        };
        let Some(zero) = literal_constant_checked(body, k0) else {
            return false;
        };
        if !is_integer(term.r#type, &zero, 0) {
            return false;
        }
        let Some(set) = literal_constant_checked(body, k1) else {
            return false;
        };
        if !same_constant(term.r#type, &bit, &set) {
            return false;
        }
        let otherwise = term.ops[1].index;
        if let Some(term) = body.instructions.get_mut(id as usize) {
            term.op = Opcode::Branch;
            term.r#type = Type::scalar(TypeKind::Void);
            term.flags = 0;
            term.sub = 0;
            term.ops[1] = set_target;
            term.ops[2] = zero_target;
            term.extra_count = 0;
        }
        if otherwise != set_target.index && otherwise != zero_target.index {
            remove_phi_incoming(body, otherwise, pred);
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        true
    }

    #[inline(never)]
    fn fold_switch_terminator(
        &mut self,
        b: BlockId,
        id: InstId,
        retained: &mut Vec<BlockId>,
    ) -> Result<bool, BadAlloc> {
        if self.fold_exhaustive_bit_switch(b, id) {
            return Ok(true);
        }
        let mut changed =
            crate::compat::cpp_try!(self.drop_impossible_switch_cases(b, id, retained,));
        let mut target = kNoId;
        {
            let body = self.body();
            let Some(term) = body.instructions.get(id as usize) else {
                return Ok(changed);
            };
            let count = (term.extra_count & !1) as usize;
            let first = term.extra_first as usize;
            let row = if count > 0 {
                body.operands.get(first..first + count).unwrap_or(&[])
            } else {
                &[]
            };
            let mut single = true;
            for pair in row.as_chunks::<2>().0 {
                if pair[1].index != term.ops[1].index {
                    single = false;
                    break;
                }
            }
            if single {
                target = term.ops[1].index;
            } else if let Some(c) = literal_constant_checked(body, term.ops[0])
                && c.kind == ValueKind::Integer
            {
                let ty = if term.r#type.is_void() {
                    Type::scalar(TypeKind::I64)
                } else {
                    term.r#type
                };
                target = term.ops[1].index;
                for pair in row.as_chunks::<2>().0 {
                    if let Some(label) = literal_constant_checked(body, pair[0])
                        && same_constant(ty, &label, &c)
                    {
                        target = pair[1].index;
                        break;
                    }
                }
            }
        }
        if target == kNoId {
            return Ok(changed);
        }
        let body = self.body_mut();
        let mut dropped = Vec::new();
        if let Some(&term) = body.instructions.get(id as usize) {
            let mut push_dropped = |s: BlockId| -> Result<(), BadAlloc> {
                if s == target || dropped.contains(&s) {
                    return Ok(());
                }
                vector::push(&mut dropped, s)
            };
            crate::compat::cpp_try!(push_dropped(term.ops[1].index));
            let first = term.extra_first as usize;
            let count = (term.extra_count & !1) as usize;
            if let Some(extra) = body.operands.get(first..first + count) {
                for pair in extra.as_chunks::<2>().0 {
                    crate::compat::cpp_try!(push_dropped(pair[1].index));
                }
            }
        }
        for &s in &dropped {
            remove_phi_incoming(body, s, b);
        }
        self.make_jump(id, target);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats.branches_folded.pre_increment();
        }
        changed = true;
        Ok(changed)
    }

    fn fold_terminators(&mut self, seen: &mut Terminators) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let mut retained = Vec::new();
        let layout_len = self.body().layout.len();
        let mut k = 0;
        while k < layout_len {
            let (step, b, id, op, target, s1, s2) = {
                let body = &*self.c.body;
                let blocks = &body.blocks;
                let instructions = &body.instructions;
                let literals = &body.literals;
                let tail = body.layout.get(k..).unwrap_or(&[]);
                let mut found = None;
                for (offset, &b) in tail.iter().enumerate() {
                    let Some(blk) = blocks.get(b as usize) else {
                        continue;
                    };
                    let id = blk.last;
                    let Some(term) = instructions.get(id as usize) else {
                        debug_assert_eq!(id, kNoId);
                        continue;
                    };
                    if term.op == Opcode::Branch {
                        let t1 = term.ops[1].index;
                        let t2 = term.ops[2].index;
                        let target = if t1 == t2 {
                            t1
                        } else if term.ops[0].is(ValueKind::Integer)
                            && let Some(bits) = literals.get(term.ops[0].index as usize)
                        {
                            if bits.low | bits.high != 0 { t1 } else { t2 }
                        } else {
                            continue;
                        };
                        found = Some((offset + 1, b, id, Opcode::Branch, target, t1, t2));
                        break;
                    } else if term.op == Opcode::Switch {
                        found = Some((offset + 1, b, id, Opcode::Switch, kNoId, kNoId, kNoId));
                        break;
                    } else if term.op == Opcode::Jump {
                        seen.jump = true;
                        seen.bare_jump |= blk.first == id;
                    } else if term.op == Opcode::Unreachable && blk.first == id {
                        seen.bare_unreachable = true;
                    }
                }
                match found {
                    Some(hit) => hit,
                    None => break,
                }
            };
            k += step;
            if op == Opcode::Switch {
                changed =
                    crate::compat::cpp_try!(self.fold_switch_terminator(b, id, &mut retained,))
                        || changed;
                continue;
            }
            let body = self.body_mut();
            let mut dropped = Vec::new();
            if s1 != target {
                crate::compat::cpp_try!(vector::push(&mut dropped, s1));
            }
            if s2 != target && !dropped.contains(&s2) {
                crate::compat::cpp_try!(vector::push(&mut dropped, s2));
            }
            for &s in &dropped {
                remove_phi_incoming(body, s, b);
            }
            self.make_jump(id, target);
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.branches_folded = self.c.stats.branches_folded.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.branches_folded.pre_increment();
            }
            changed = true;
        }
        Ok(changed)
    }

    fn remove_block_from_layout(&mut self, dead: &[u8]) -> Result<(), BadAlloc> {
        let mut layout = Vec::new();
        let body = self.body_mut();
        for &b in &body.layout {
            if dead.get(b as usize).copied().unwrap_or(0) == 0 {
                crate::compat::cpp_try!(vector::push(&mut layout, b));
            }
        }
        std::mem::swap(&mut body.layout, &mut layout);
        Ok(())
    }

    #[inline]
    fn preserve_definitions(&mut self, dead: &[u8]) -> Result<bool, BadAlloc> {
        self.c.invalidate_block_of();
        let count = self.body().instructions.len();
        if self.c.passed.len() < count {
            crate::compat::cpp_try!(grow_passed(&mut self.c.passed, count));
        }
        let next_stamp = self.c.passed_stamp.wrapping_add(1);
        let stamp = if next_stamp == 0 {
            reset_passed(&mut self.c.passed, &mut self.c.passed_stamp)
        } else {
            self.c.passed_stamp = next_stamp;
            next_stamp
        };
        let count = self.c.body.instructions.len();
        let defined = IndexSpace::with2(dead.len(), count, |blks, insts| {
            let dead_d = blks.slice(dead);
            let body = &*self.c.body;
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let mut passed = insts.slice_mut(&mut self.c.passed);
            for &b in &body.layout {
                let Some(blk) = blks.get(b) else {
                    continue;
                };
                if dead_d[blk] != 0 {
                    let mut i = blocks[blk].first;
                    while let Some(id) = insts.next_link(i) {
                        passed[id] = stamp;
                        i = instructions[id].next;
                    }
                }
            }
            let passed_ref = passed.as_slice();
            body.temps
                .get(body.parameter_count as usize..)
                .unwrap_or_default()
                .iter()
                .any(|temp| {
                    passed_ref
                        .get(temp.def as usize)
                        .is_some_and(|&p| p == stamp)
                })
        });
        if !defined {
            return Ok(true);
        }
        self.preserve_definitions_slow(dead)
    }

    #[inline(never)]
    fn preserve_definitions_slow(&mut self, dead: &[u8]) -> Result<bool, BadAlloc> {
        let body_ref = &*self.c.body;
        crate::compat::cpp_try!(map_instruction_blocks(body_ref, &mut self.c.block_of));
        let temps_len = self.c.body.temps.len();
        let mut state = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut state, temps_len, 0u8));
        let entry = self.c.body.layout.first().copied().unwrap_or(kNoId);
        let mut at = kNoId;
        let mut failed = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut failed, temps_len, 0u8));
        let block_of = &mut self.c.block_of;
        let body = &mut *self.c.body;
        let mut kept = true;
        let layout_len = body.layout.len();
        crate::compat::cpp_try!(IndexSpace::with3(
            dead.len(),
            body.instructions.len(),
            temps_len,
            |blks, insts, tmps| -> Result<(), BadAlloc> {
                let dead_d = blks.slice(dead);
                let mut state_d = tmps.slice_mut(&mut state);
                let mut failed_d = tmps.slice_mut(&mut failed);
                let mut bo_d = insts.slice_mut(block_of);
                let mut stack: Vec<PreserveFrame<'_>> = Vec::new();
                let mut k = 0usize;
                let mut resume_i = kNoId;
                while k < layout_len {
                    let mut hit_id = None;
                    {
                        let blocks_s = blks.slice(&body.blocks);
                        let inst_s = insts.slice(&body.instructions);
                        let temps_s = tmps.slice(&body.temps);
                        let bo_s = bo_d.as_ref();
                        let operands = body.operands.as_slice();
                        let params = body.parameter_count;
                        let is_dead_use = |v: Value| -> bool {
                            if !v.is(ValueKind::Temp) || v.index < params {
                                return false;
                            }
                            let Some(vt) = tmps.get(v.index) else {
                                return false;
                            };
                            let Some(d_id) = insts.next_link(temps_s[vt].def) else {
                                return false;
                            };
                            let Some(def_blk) = blks.next_link(bo_s[d_id]) else {
                                return false;
                            };
                            dead_d[def_blk] != 0
                        };
                        'scan: while let Some(&b_raw) = body.layout.get(k) {
                            let Some(b_idx) = blks.get(b_raw) else {
                                k += 1;
                                continue;
                            };
                            if dead_d[b_idx] != 0 {
                                k += 1;
                                continue;
                            }
                            let mut i = if resume_i != kNoId {
                                std::mem::replace(&mut resume_i, kNoId)
                            } else {
                                blocks_s[b_idx].first
                            };
                            while let Some(id) = insts.next_link(i) {
                                let inst = &inst_s[id];
                                let mut hit = is_dead_use(inst.ops[0])
                                    || is_dead_use(inst.ops[1])
                                    || is_dead_use(inst.ops[2]);
                                if !hit && inst.extra_count != 0 {
                                    let start = inst.extra_first as usize;
                                    let end = start + inst.extra_count as usize;
                                    if let Some(extra) = operands.get(start..end) {
                                        for &v in extra {
                                            if is_dead_use(v) {
                                                hit = true;
                                                break;
                                            }
                                        }
                                    }
                                }
                                if hit {
                                    hit_id = Some(id);
                                    resume_i = inst.next;
                                    break 'scan;
                                }
                                i = inst.next;
                            }
                            k += 1;
                        }
                    }
                    let Some(id) = hit_id else {
                        break;
                    };
                    let mut edit_val = |body: &mut FunctionBody,
                                        value: Value|
                     -> Result<Option<Value>, BadAlloc> {
                        if !value.is(ValueKind::Temp) || value.index < body.parameter_count {
                            return Ok(None);
                        }
                        let Some(vt) = tmps.get(value.index) else {
                            return Ok(None);
                        };
                        let Some(d_id) = insts.next_link(tmps.slice(&body.temps)[vt].def) else {
                            return Ok(None);
                        };
                        let Some(def_blk) = blks.next_link(bo_d[d_id]) else {
                            return Ok(None);
                        };
                        if dead_d[def_blk] == 0 {
                            return Ok(None);
                        }
                        if state_d[vt] == 1
                            || crate::compat::cpp_try!(preserve_movable(
                                (blks, insts, tmps),
                                dead_d,
                                (entry, &mut at, &mut stack, vt),
                                (&mut state_d, &mut failed_d),
                                body,
                                &mut bo_d,
                            ))
                        {
                            return Ok(None);
                        }
                        let ty = tmps.slice(&body.temps)[vt].r#type;
                        if ty.is_object() {
                            kept = false;
                            return Ok(None);
                        }
                        let zero = Literal { low: 0, high: 0 };
                        let value = if ty.is_float() {
                            crate::compat::cpp_try!(literal_value(
                                body,
                                ValueKind::Float,
                                ty.kind(),
                                zero,
                            ))
                        } else {
                            crate::compat::cpp_try!(integer_value(body, zero))
                        };
                        Ok(Some(value))
                    };
                    for op_k in 0..3 {
                        let value = insts.slice(&body.instructions)[id].ops[op_k];
                        if let Some(replacement) = crate::compat::cpp_try!(edit_val(body, value)) {
                            insts.slice_mut(&mut body.instructions)[id].ops[op_k] = replacement;
                        }
                    }
                    let (extra_first, extra_count) = {
                        let inst = &insts.slice(&body.instructions)[id];
                        (inst.extra_first, inst.extra_count)
                    };
                    for op_k in 0..extra_count {
                        let at_op = extra_first.wrapping_add(op_k) as usize;
                        let Some(&value) = body.operands.get(at_op) else {
                            break;
                        };
                        if let Some(replacement) = crate::compat::cpp_try!(edit_val(body, value))
                            && let Some(slot) = body.operands.get_mut(at_op)
                        {
                            *slot = replacement;
                        }
                    }
                    if resume_i == kNoId {
                        k += 1;
                    }
                }
                Ok(())
            },
        ));
        Ok(kept)
    }

    #[inline(never)]
    fn mark_code_labels_live(&mut self, dead: &mut [u8]) -> Result<bool, BadAlloc> {
        let n = self.c.cfg.block_count as usize;
        crate::compat::cpp_try!(IndexSpace::with(n, |blks| -> Result<(), BadAlloc> {
            let cfg = &self.c.cfg;
            let body = &*self.c.body;
            let mut dead_d = blks.slice_mut(dead);
            let mut work_vec = Vec::new();
            let mut work = blks.bounded_vec(&mut work_vec);
            for label in &body.code_labels {
                if let Some(blk) = blks.get(label.block) {
                    crate::compat::cpp_try!(work.push(blk));
                }
            }
            let succs = cfg.succ.bind(blks, blks);
            let handlers = cfg.handler.bind(blks, blks);
            while let Some(b) = work.pop() {
                if dead_d[b] == 0 {
                    continue;
                }
                dead_d[b] = 0;
                for &s in succs.row(b) {
                    crate::compat::cpp_try!(work.push(s));
                }
                for &h in handlers.row(b) {
                    crate::compat::cpp_try!(work.push(h));
                }
            }
            Ok(())
        }));
        Ok(dead.contains(&1))
    }

    #[inline(never)]
    fn remove_unreachable_dead(&mut self, dead: &[u8]) -> Result<bool, BadAlloc> {
        if !crate::compat::cpp_try!(self.preserve_definitions(dead)) {
            return Ok(false);
        }
        let n = self.c.cfg.block_count as usize;
        IndexSpace::with(n, |blks| {
            let cfg = &self.c.cfg;
            let body = &mut *self.c.body;
            let dead_d = blks.slice(dead);
            let succs = cfg.succ.bind(blks, blks);
            let layout_len = body.layout.len();
            for k in 0..layout_len {
                let Some(&b_raw) = body.layout.get(k) else {
                    break;
                };
                let Some(b) = blks.get(b_raw) else {
                    continue;
                };
                if dead_d[b] == 0 {
                    continue;
                }
                for &s in succs.row(b) {
                    if dead_d[s] == 0 {
                        remove_phi_incoming(body, s.raw(), b.raw());
                    }
                }
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.c.stats.blocks_removed = self.c.stats.blocks_removed.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.c.stats.blocks_removed.pre_increment();
                }
            }
        });
        crate::compat::cpp_try!(self.remove_block_from_layout(dead));
        crate::compat::cpp_try!(self.drop_blocks(dead));
        Ok(true)
    }

    fn remove_unreachable(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.ensure_cfg());
        // The DFS visits each reachable layout block once. When it saw
        // them all there is no dead set to allocate or populate.
        if self.c.cfg.rpo.len() == self.c.body.layout.len() {
            return Ok(false);
        }
        let n = self.c.cfg.block_count as usize;
        let mut dead = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut dead, n, 0u8));
        let mut any = false;
        IndexSpace::with(n, |blks| {
            let flags = blks.slice(&self.c.cfg.flags);
            let mut dead_d = blks.slice_mut(&mut dead);
            for &b in &self.c.body.layout {
                if let Some(blk) = blks.get(b)
                    && flags[blk] & BF_REACHABLE == 0
                {
                    dead_d[blk] = 1;
                    any = true;
                }
            }
        });
        if !any {
            return Ok(false);
        }
        if !self.body().code_labels.is_empty() {
            any = crate::compat::cpp_try!(self.mark_code_labels_live(&mut dead));
        }
        if !any {
            return Ok(false);
        }
        self.remove_unreachable_dead(&dead)
    }

    fn drop_blocks(&mut self, dead: &[u8]) -> Result<(), BadAlloc> {
        let cfg = self.c.cfg.compact_tables(CfgCompactKey(()));
        let n = cfg.block_count as usize;
        OwnedCsr::compact_pair_with_flags(
            &mut cfg.succ,
            &mut cfg.handler,
            &mut cfg.flags,
            BF_HANDLER,
            dead,
        );
        IndexSpace::with(n, |blks| {
            let mut flags = blks.slice_mut(&mut cfg.flags);
            let handlers = cfg.handler.bind(blks, blks);
            for &handler in handlers.targets() {
                flags[handler] |= BF_HANDLER;
            }
        });
        crate::compat::cpp_try!(cfg.pred.build_transpose(&cfg.succ, &mut cfg.scratch));
        Ok(())
    }

    // Both exits of check are bare unreachable blocks. A phi in its
    // predecessor can prove that specific inputs have no valid continuation.
    // Remove those edges before folding the tag test loses that information.
    #[inline(never)]
    fn prune_impossible_inputs(
        body: &mut FunctionBody,
        join: BlockId,
        check: BlockId,
        dead: BlockId,
    ) -> bool {
        let term = &body.instructions[body.blocks[join as usize].last as usize];
        if term.op != Opcode::Branch
            || !term.ops[0].is(ValueKind::Temp)
            || term.ops[1] == term.ops[2]
        {
            return false;
        }
        let on_true = term.ops[1].index == check;
        if !on_true && term.ops[2].index != check {
            return false;
        }

        // A truncation feeding the second test can be in either block.
        // Never bypass a call, memory access or any other observable effect.
        let mut selector = kNoId;
        for b in [join, check] {
            let block = body.blocks[b as usize];
            let mut i = block.first;
            while i != block.last {
                let inst = &body.instructions[i as usize];
                match inst.op {
                    Opcode::Phi if b == join => {
                        if inst.result == term.ops[0].index {
                            selector = i;
                        }
                    }
                    Opcode::Compare if inst.r#type.is_integer() => {}
                    Opcode::Convert if ConvertOp(inst.sub) == ConvertOp::Trunc => {}
                    _ => return false,
                }
                i = inst.next;
            }
        }
        let Some(&phi) = body.instructions.get(selector as usize) else {
            return false;
        };
        if !phi.r#type.is_integer() || phi.extra_count / 2 > kBypassPreds {
            return false;
        }

        // Removing an input shifts later operands in place. Walk backwards
        // and leave at least one input for the regular phi simplifier.
        let mut changed = false;
        for k in (0..phi.extra_count / 2).rev() {
            if body.instructions[selector as usize].extra_count <= 2 {
                break;
            }
            let at = (phi.extra_first + 2 * k) as usize;
            let input = body.operands[at + 1];
            if !input.is(ValueKind::Integer) {
                continue;
            }
            let bits = normalize_integer(phi.r#type, body.literals[input.index as usize]);
            if ((bits.low | bits.high) != 0) != on_true {
                continue;
            }
            let pred = body.operands[at].index;
            let last = body.blocks[pred as usize].last;
            if pred == join
                || !matches!(
                    body.instructions[last as usize].op,
                    Opcode::Jump | Opcode::Branch
                )
            {
                continue;
            }
            redirect_successors(body, last, join, dead);
            remove_phi_incoming(body, join, pred);
            changed = true;
        }
        changed
    }

    fn drop_unreachable_edges(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let n = self.c.cfg.block_count as usize;
        let inst_len = self.c.body.instructions.len();
        let layout_len = self.c.body.layout.len();
        IndexSpace::with2(n, inst_len, |blks, insts| {
            let flags = blks.slice(&self.c.cfg.flags);
            let body = &mut *self.c.body;
            let mut k = 0;
            while k < layout_len {
                let (step, b_raw, id, t_raw, f_raw) = {
                    let blocks = blks.slice(&body.blocks);
                    let instructions = insts.slice(&body.instructions);
                    let tail = body.layout.get(k..).unwrap_or(&[]);
                    let mut hit = None;
                    for (offset, &b_raw) in tail.iter().enumerate() {
                        let Some(b) = blks.get(b_raw) else {
                            continue;
                        };
                        let Some(id) = insts.next_link(blocks[b].last) else {
                            continue;
                        };
                        let term = &instructions[id];
                        if term.op != Opcode::Branch {
                            continue;
                        }
                        let (t_raw, f_raw) = (term.ops[1].index, term.ops[2].index);
                        if t_raw == f_raw {
                            continue;
                        }
                        let (Some(t), Some(f)) = (blks.get(t_raw), blks.get(f_raw)) else {
                            continue;
                        };
                        if flags[t] & BF_HANDLER != 0 || flags[f] & BF_HANDLER != 0 {
                            continue;
                        }
                        let only_unreach = |blk| {
                            let bb = &blocks[blk];
                            bb.first == bb.last
                                && insts
                                    .next_link(bb.first)
                                    .is_some_and(|i| instructions[i].op == Opcode::Unreachable)
                        };
                        let dead_t = only_unreach(t);
                        let dead_f = only_unreach(f);
                        if dead_t == dead_f {
                            if dead_t
                                && self.c.level >= 3
                                && self.c.cfg.pred_count(b_raw) == 1
                                && flags[b] & BF_HANDLER == 0
                            {
                                // No surviving successor to jump to.
                                hit = Some((offset + 1, b_raw, id, t_raw, kNoId));
                                break;
                            }
                            continue;
                        }
                        hit = Some(if dead_t {
                            (offset + 1, b_raw, id, t_raw, f_raw)
                        } else {
                            (offset + 1, b_raw, id, f_raw, t_raw)
                        });
                        break;
                    }
                    match hit {
                        Some(x) => x,
                        None => break,
                    }
                };
                k += step;
                if f_raw == kNoId {
                    let join = self.c.cfg.pred.row_slice(b_raw)[0];
                    if self.c.cfg.flags[join as usize] & BF_HANDLER == 0 {
                        changed |= Self::prune_impossible_inputs(body, join, b_raw, t_raw);
                    }
                    continue;
                }
                remove_phi_incoming(body, t_raw, b_raw);
                let inst = &mut insts.slice_mut(&mut body.instructions)[id];
                inst.op = Opcode::Jump;
                inst.sub = 0;
                inst.flags = 0;
                inst.r#type = Type::scalar(TypeKind::Void);
                inst.ops[0] = Value::block(f_raw);
                inst.ops[1] = Value::none();
                inst.ops[2] = Value::none();
                inst.extra_count = 0;
                changed = true;
            }
        });
        Ok(changed)
    }

    fn bypass_empty_blocks(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.ensure_cfg());
        let mut changed = false;
        let entry = self.body().layout.first().copied().unwrap_or(kNoId);
        let whole = self.reaches_all();
        let n = self.c.cfg.block_count as usize;
        let inst_len = self.c.body.instructions.len();
        let mut touched = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut touched, n, 0u8));
        crate::compat::cpp_try!(IndexSpace::with2(
            n,
            inst_len,
            |blks, insts| -> Result<(), BadAlloc> {
                let flags = blks.slice(&self.c.cfg.flags);
                let mut touched_d = blks.slice_mut(&mut touched);
                let preds_csr = self.c.cfg.pred.bind(blks, blks);
                let layout_len = self.c.body.layout.len();
                let mut k = 0;
                while k < layout_len {
                    let (step, b, b_raw, target, target_raw) = {
                        let body = &*self.c.body;
                        let blocks_s = blks.slice(&body.blocks);
                        let instructions = insts.slice(&body.instructions);
                        let tail = body.layout.get(k..).unwrap_or(&[]);
                        let mut hit = None;
                        for (offset, &b_raw) in tail.iter().enumerate() {
                            let Some(b) = blks.get(b_raw) else {
                                continue;
                            };
                            if b_raw == entry
                                || flags[b] & (BF_HANDLER | BF_ADDRESS) != 0
                                || flags[b] & BF_REACHABLE == 0
                                || touched_d[b] != 0
                            {
                                continue;
                            }
                            let bb = &blocks_s[b];
                            if bb.first != bb.last {
                                continue;
                            }
                            let Some(first_id) = insts.next_link(bb.first) else {
                                continue;
                            };
                            let first_inst = &instructions[first_id];
                            if first_inst.op != Opcode::Jump {
                                continue;
                            }
                            let target_raw = first_inst.ops[0].index;
                            let Some(target) = blks.get(target_raw) else {
                                continue;
                            };
                            if target == b || touched_d[target] != 0 {
                                continue;
                            }
                            let p_row = preds_csr.row(b);
                            if p_row.is_empty() {
                                continue;
                            }
                            let target_first = blocks_s[target].first;
                            let target_has_phi = insts
                                .next_link(target_first)
                                .is_some_and(|i| instructions[i].op == Opcode::Phi);
                            if target_has_phi && preds_csr.row_len(target) > kBypassPreds {
                                continue;
                            }
                            let mut safe = true;
                            for &p in p_row {
                                if p == b || touched_d[p] != 0 {
                                    safe = false;
                                    break;
                                }
                                if target_has_phi {
                                    let mut i = target_first;
                                    while let Some(phi_id) = insts.next_link(i) {
                                        let phi = &instructions[phi_id];
                                        if phi.op != Opcode::Phi {
                                            break;
                                        }
                                        let direct = phi_incoming(body, phi, p.raw());
                                        let through = phi_incoming(body, phi, b_raw);
                                        if !direct.is(ValueKind::None)
                                            && direct != through
                                            && !literal_constant_checked(body, direct).is_some_and(
                                                |x| {
                                                    literal_constant_checked(body, through)
                                                        .is_some_and(|y| {
                                                            same_constant(phi.r#type, &x, &y)
                                                        })
                                                },
                                            )
                                        {
                                            safe = false;
                                            break;
                                        }
                                        i = phi.next;
                                    }
                                    if !safe {
                                        break;
                                    }
                                }
                            }
                            if !safe {
                                continue;
                            }
                            hit = Some((offset + 1, b, b_raw, target, target_raw));
                            break;
                        }
                        match hit {
                            Some(x) => x,
                            None => break,
                        }
                    };
                    k += step;
                    let preds = crate::compat::cpp_try!(sequence::copy(preds_csr.row(b)));
                    let body = &mut *self.c.body;
                    for &p in &preds {
                        let mut i = blks.slice(&body.blocks)[target].first;
                        while let Some(iid) = insts.next_link(i) {
                            let phi = insts.slice(&body.instructions)[iid];
                            if phi.op != Opcode::Phi {
                                break;
                            }
                            if phi_incoming(body, &phi, p.raw()).is(ValueKind::None) {
                                let through = phi_incoming(body, &phi, b_raw);
                                let pair = [Value::block(p.raw()), through];
                                let start = phi.extra_first as usize;
                                let end = start + phi.extra_count as usize;
                                let mut pairs = crate::compat::cpp_try!(sequence::copy(
                                    body.operands.get(start..end).unwrap_or(&[]),
                                ));
                                crate::compat::cpp_try!(vector::push(&mut pairs, pair[0]));
                                crate::compat::cpp_try!(vector::push(&mut pairs, pair[1]));
                                let at = crate::compat::cpp_try!(append_operands(
                                    body,
                                    &pairs,
                                    pairs.len() as u32,
                                ));
                                let phi_mut = &mut insts.slice_mut(&mut body.instructions)[iid];
                                phi_mut.extra_first = at;
                                phi_mut.extra_count = pairs.len() as u32;
                            }
                            i = phi.next;
                        }
                        let last = blks.slice(&body.blocks)[p].last;
                        redirect_successors(body, last, b_raw, target_raw);
                    }
                    remove_phi_incoming(body, target_raw, b_raw);
                    touched_d[b] = GONE;
                    touched_d[target] = REACHED;
                    for &p in &preds {
                        touched_d[p] = EDITED;
                    }
                    changed = true;
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.c.stats.blocks_removed = self.c.stats.blocks_removed.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        self.c.stats.blocks_removed.pre_increment();
                    }
                }
                Ok(())
            },
        ));
        if changed {
            if whole {
                crate::compat::cpp_try!(self.take_out(&touched, &HandlerRows::default()));
            } else {
                self.c.invalidate_cfg();
            }
        }
        Ok(changed)
    }

    fn merge_blocks(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.ensure_cfg());
        let mut changed = false;
        let n = self.c.cfg.block_count as usize;
        let mut state = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut state, n, 0u8));
        let mut handlers = HandlerRows::default();
        let mut repl = Vec::new();
        let temps_len = self.body().temps.len();
        crate::compat::cpp_try!(vector::assign(&mut repl, temps_len, Value::none()));
        let mut replaced = false;
        let inst_len = self.body().instructions.len();
        let joined = IndexSpace::with3(n, inst_len, temps_len, |blks, insts, temps| {
            let cfg = &self.c.cfg;
            let body = &mut *self.c.body;
            let flags = blks.slice(&cfg.flags);
            let preds = cfg.pred.bind(blks, blks);
            let mut state_d = blks.slice_mut(&mut state);
            let mut repl_d = temps.slice_mut(&mut repl);
            let entry = body.layout.first().copied().unwrap_or(kNoId);
            let layout_len = body.layout.len();
            let mut k = 0;
            while k < layout_len {
                let (step, a, a_raw, mut last_id, mut b_raw, mut b) = {
                    let blocks_s = blks.slice(&body.blocks);
                    let insts_s = insts.slice(&body.instructions);
                    let tail = body.layout.get(k..).unwrap_or(&[]);
                    let mut hit = None;
                    for (offset, &a_raw) in tail.iter().enumerate() {
                        let Some(a) = blks.get(a_raw) else {
                            continue;
                        };
                        if state_d[a] & GONE != 0 {
                            continue;
                        }
                        let Some(last_id) = insts.next_link(blocks_s[a].last) else {
                            continue;
                        };
                        let last_inst = &insts_s[last_id];
                        if last_inst.op != Opcode::Jump {
                            continue;
                        }
                        let b_raw = last_inst.ops[0].index;
                        let Some(b) = blks.get(b_raw) else {
                            continue;
                        };
                        if b == a
                            || state_d[b] & GONE != 0
                            || b_raw == entry
                            || flags[b] & (BF_HANDLER | BF_ADDRESS) != 0
                            || preds.row_len(b) != 1
                        {
                            continue;
                        }
                        hit = Some((offset + 1, a, a_raw, last_id, b_raw, b));
                        break;
                    }
                    match hit {
                        Some(x) => x,
                        None => break,
                    }
                };
                k += step;
                let mut before_last = OptIdx::NONE;
                let mut before_known = false;
                loop {
                    let a_last_for_rename = {
                        let mut blocks_m = blks.slice_mut(&mut body.blocks);
                        let mut insts_m = insts.slice_mut(&mut body.instructions);
                        let mut first = blocks_m[b].first;
                        while let Some(fid) = insts.next_link(first) {
                            let phi = insts_m[fid];
                            if phi.op != Opcode::Phi {
                                break;
                            }
                            if let Some(res) = temps.get(phi.result) {
                                repl_d[res] = if phi.extra_count >= 2 {
                                    body.operands
                                        .get(phi.extra_first as usize + 1)
                                        .copied()
                                        .unwrap_or(Value::none())
                                } else {
                                    Value::none()
                                };
                            }
                            replaced = true;
                            first = phi.next;
                        }
                        let prev = if before_known {
                            before_last
                        } else {
                            let mut p = OptIdx::NONE;
                            let mut cur = blocks_m[a].first;
                            while cur != last_id.raw() {
                                let Some(cid) = insts.next_link(cur) else {
                                    break;
                                };
                                p = cid.opt();
                                cur = insts_m[cid].next;
                            }
                            p
                        };
                        unlink_after_dense(&mut blocks_m, &mut insts_m, a, prev, last_id);
                        before_known = false;
                        if first != kNoId {
                            before_last = prev;
                            let b_last = blocks_m[b].last;
                            let mut i = first;
                            while i != b_last {
                                let Some(iid) = insts.next_link(i) else {
                                    break;
                                };
                                before_last = iid.opt();
                                i = insts_m[iid].next;
                            }
                            before_known = true;
                            let a_last = blocks_m[a].last;
                            if let Some(al) = insts.next_link(a_last) {
                                insts_m[al].next = first;
                            } else {
                                blocks_m[a].first = first;
                            }
                            blocks_m[a].last = b_last;
                        }
                        blocks_m[b].first = kNoId;
                        blocks_m[b].last = kNoId;
                        blocks_m[a].last
                    };
                    if a_last_for_rename != kNoId {
                        rename_phi_successors(body, a_last_for_rename, b_raw, a_raw);
                    }
                    let mut taken = EDITED | (state_d[b] & TOOK_EH);
                    if flags[b] & BF_EH != 0 {
                        taken |= TOOK_EH;
                    }
                    state_d[a] |= taken;
                    state_d[b] = GONE;
                    if !cfg.handler.is_empty() {
                        crate::compat::cpp_try!(handlers.join(&cfg.handler, a_raw, b_raw));
                    }
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.c.stats.blocks_merged = self.c.stats.blocks_merged.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        self.c.stats.blocks_merged.pre_increment();
                    }
                    changed = true;
                    let blocks_s = blks.slice(&body.blocks);
                    let insts_s = insts.slice(&body.instructions);
                    let Some(next_last_id) = insts.next_link(blocks_s[a].last) else {
                        break;
                    };
                    let last_inst = &insts_s[next_last_id];
                    if last_inst.op != Opcode::Jump {
                        break;
                    }
                    let next_b_raw = last_inst.ops[0].index;
                    let Some(next_b) = blks.get(next_b_raw) else {
                        break;
                    };
                    if next_b == a
                        || state_d[next_b] & GONE != 0
                        || next_b_raw == entry
                        || flags[next_b] & (BF_HANDLER | BF_ADDRESS) != 0
                        || preds.row_len(next_b) != 1
                    {
                        break;
                    }
                    last_id = next_last_id;
                    b_raw = next_b_raw;
                    b = next_b;
                }
            }
            Ok(())
        });
        crate::compat::cpp_try!(joined);
        if !changed {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.take_out(&state, &handlers));
        if replaced {
            apply_merge_replacements(&mut self.c.body, &mut repl);
        }
        Ok(true)
    }

    fn truncate_noreturn(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let layout_len = self.body().layout.len();
        let mut k = 0;
        while k < layout_len {
            let (step, b, found) = {
                let body = &*self.c.body;
                let program = self.c.program();
                let blocks = &body.blocks;
                let instructions =
                    &body.instructions[..body.instructions.len().min(kNoId as usize)];
                let tail = body.layout.get(k..).unwrap_or(&[]);
                let mut hit = None;
                for (offset, &b) in tail.iter().enumerate() {
                    let Some(blk) = blocks.get(b as usize) else {
                        continue;
                    };
                    let mut i = blk.first;
                    let mut found_call = kNoId;
                    let mut found_next = kNoId;
                    while let Some(inst) = instructions.get(i as usize) {
                        if inst.op == Opcode::Call
                            && inst.next != kNoId
                            && program.may_end_block(inst)
                        {
                            found_call = i;
                            found_next = inst.next;
                            break;
                        }
                        i = inst.next;
                    }
                    if found_call == kNoId {
                        continue;
                    }
                    let last = blk.last;
                    if found_next == last
                        && instructions
                            .get(last as usize)
                            .is_some_and(|l| l.op == Opcode::Unreachable)
                    {
                        continue;
                    }
                    hit = Some((offset + 1, b, found_call));
                    break;
                }
                match hit {
                    Some(x) => x,
                    None => break,
                }
            };
            k += step;
            crate::compat::cpp_try!(truncate_noreturn_hit(self.body_mut(), b, found));
            changed = true;
        }
        Ok(changed)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut any = false;
        let step = |changed: bool, c: &mut FunctionContext<'ctx>| {
            if changed {
                c.invalidate_cfg();
            }
            changed
        };
        for round in 0..kCfgRounds {
            let mut changed =
                round == 0 && step(crate::compat::cpp_try!(self.truncate_noreturn()), self.c);
            let mut seen = Terminators::default();
            changed = step(
                crate::compat::cpp_try!(self.fold_terminators(&mut seen)),
                self.c,
            ) || changed;
            changed = crate::compat::cpp_try!(self.remove_unreachable()) || changed;
            if changed || seen.bare_unreachable {
                crate::compat::cpp_try!(self.ensure_cfg());
                changed = step(
                    crate::compat::cpp_try!(self.drop_unreachable_edges()),
                    self.c,
                ) || changed;
            }
            if changed || seen.bare_jump {
                changed = crate::compat::cpp_try!(self.bypass_empty_blocks()) || changed;
            }
            if changed {
                crate::compat::cpp_try!(self.remove_unreachable());
            }
            if changed || seen.jump {
                changed = crate::compat::cpp_try!(self.merge_blocks()) || changed;
            }
            if !changed {
                break;
            }
            any = true;
        }
        Ok(any)
    }
}

#[inline(never)]
fn apply_merge_replacements(body: &mut FunctionBody, repl: &mut [Value]) {
    IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        repl.len(),
        |blks, insts, temps| {
            {
                let mut repl_d = temps.slice_mut(repl);
                for t in temps.iter() {
                    let mut r = repl_d[t];
                    if !r.is(ValueKind::None) {
                        while r.is(ValueKind::Temp) {
                            let Some(next_t) = temps.get(r.index) else {
                                break;
                            };
                            let next_r = repl_d[next_t];
                            if next_r.is(ValueKind::None) {
                                break;
                            }
                            r = next_r;
                        }
                        repl_d[t] = r;
                    }
                }
            }
            let repl_d = temps.slice(repl);
            {
                let blocks = blks.slice(&body.blocks);
                let mut instructions = insts.slice_mut(&mut body.instructions);
                let operands = body.operands.as_mut_slice();
                let rewrite = |v: &mut Value| {
                    if v.is(ValueKind::Temp)
                        && let Some(t) = temps.get(v.index)
                    {
                        let r = repl_d[t];
                        if !r.is(ValueKind::None) {
                            *v = r;
                        }
                    }
                };
                for &blk_raw in &body.layout {
                    let Some(blk) = blks.get(blk_raw) else {
                        continue;
                    };
                    let mut i = blocks[blk].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &mut instructions[id];
                        for v in &mut inst.ops {
                            rewrite(v);
                        }
                        if inst.extra_count != 0 {
                            let start = inst.extra_first as usize;
                            let end = start + inst.extra_count as usize;
                            if let Some(extra) = operands.get_mut(start..end) {
                                for v in extra {
                                    rewrite(v);
                                }
                            }
                        }
                        i = inst.next;
                    }
                }
            }
            {
                let mut blocks = blks.slice_mut(&mut body.blocks);
                let mut instructions = insts.slice_mut(&mut body.instructions);
                for &blk_raw in &body.layout {
                    let Some(blk) = blks.get(blk_raw) else {
                        continue;
                    };
                    let mut prev = OptIdx::NONE;
                    let mut i = blocks[blk].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = instructions[id];
                        let next = inst.next;
                        if inst.op == Opcode::Phi
                            && temps
                                .next_link(inst.result)
                                .is_some_and(|r| !repl_d[r].is(ValueKind::None))
                        {
                            unlink_after_dense(&mut blocks, &mut instructions, blk, prev, id);
                        } else {
                            prev = id.opt();
                        }
                        i = next;
                    }
                }
            }
        },
    );
}

#[cold]
#[inline(never)]
fn truncate_noreturn_hit(
    body: &mut FunctionBody,
    b: BlockId,
    found: InstId,
) -> Result<(), BadAlloc> {
    let Some(last) = body.blocks.get(b as usize).map(|blk| blk.last) else {
        return Ok(());
    };
    let mut dropped = Vec::new();
    if let Some(&term) = body.instructions.get(last as usize) {
        let mut push_dropped = |s: BlockId| -> Result<(), BadAlloc> {
            if dropped.contains(&s) {
                return Ok(());
            }
            vector::push(&mut dropped, s)
        };
        if term.op == Opcode::Jump {
            crate::compat::cpp_try!(push_dropped(term.ops[0].index));
        } else if term.op == Opcode::Branch {
            crate::compat::cpp_try!(push_dropped(term.ops[1].index));
            crate::compat::cpp_try!(push_dropped(term.ops[2].index));
        } else if term.op == Opcode::Switch {
            crate::compat::cpp_try!(push_dropped(term.ops[1].index));
            let start = term.extra_first as usize;
            let end = start + term.extra_count as usize;
            if let Some(extra) = body.operands.get(start..end) {
                for pair in extra.as_chunks::<2>().0 {
                    crate::compat::cpp_try!(push_dropped(pair[1].index));
                }
            }
        } else if term.op == Opcode::IndirectJump {
            let start = term.extra_first as usize;
            let end = start + term.extra_count as usize;
            if let Some(extra) = body.operands.get(start..end) {
                for op in extra {
                    crate::compat::cpp_try!(push_dropped(op.index));
                }
            }
        }
    }
    for &s in &dropped {
        remove_phi_incoming(body, s, b);
    }
    let end = crate::compat::cpp_try!(append_instruction(
        body,
        make_instruction(Opcode::Unreachable, Type::scalar(TypeKind::Void)),
    ));
    if let Some(inst) = body.instructions.get_mut(found as usize) {
        inst.next = end;
    }
    if let Some(blk) = body.blocks.get_mut(b as usize) {
        blk.last = end;
    }
    Ok(())
}

#[inline(never)]
fn defines_before_uses(body: &FunctionBody, layout: &[BlockId]) -> Result<bool, BadAlloc> {
    let mut position = Vec::new();
    crate::compat::cpp_try!(vector::assign(
        &mut position,
        body.instructions.len(),
        kNoId,
    ));
    Ok(IndexSpace::with2(
        body.blocks.len(),
        body.instructions.len(),
        |blks, insts| {
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let operands = body.operands.as_slice();
            let parameter_count = body.parameter_count;
            let non_param_temps = body.temps.get(parameter_count as usize..).unwrap_or(&[]);
            let layout_d = blks.validate_slice(layout);
            let mut pos = insts.slice_mut(&mut position);
            let mut at = 0u32;
            for &b in layout_d {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    pos[id] = at;
                    at = at.wrapping_add(1);
                    i = instructions[id].next;
                }
            }
            let pos = pos.into_shared();
            for &b in layout_d {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instructions[id];
                    if inst.op != Opcode::Phi {
                        let my_pos = pos[id];
                        let ok_operand = |v: &Value| {
                            if v.is(ValueKind::Temp)
                                && let Some(temp) = non_param_temps
                                    .get(v.index.wrapping_sub(parameter_count) as usize)
                            {
                                return insts.next_link(temp.def).is_some_and(|d| {
                                    let dp = pos[d];
                                    dp != kNoId && dp < my_pos
                                });
                            }
                            true
                        };
                        let mut ok = inst.ops.iter().all(ok_operand);
                        if ok && inst.extra_count != 0 {
                            let start = inst.extra_first as usize;
                            let end = start + inst.extra_count as usize;
                            ok = operands
                                .get(start..end)
                                .is_some_and(|extra| extra.iter().all(ok_operand));
                        }
                        if !ok {
                            return false;
                        }
                    }
                    i = inst.next;
                }
            }
            true
        },
    ))
}

#[inline(never)]
fn topological_layout(body: &FunctionBody, fallback: &[BlockId]) -> Result<Vec<BlockId>, BadAlloc> {
    let n = body.blocks.len();
    let mut rank = Vec::new();
    let mut block_of = Vec::new();
    IndexSpace::with3(
        n,
        body.instructions.len(),
        body.layout.len(),
        |blks, insts, lays| -> Result<Vec<BlockId>, BadAlloc> {
            let layout_d = blks.validate_slice(&body.layout);
            let layout_by_rank = lays.slice(layout_d);
            let mut rank_d = crate::compat::cpp_try!(blks.assign_opt_table(lays, &mut rank));
            for (k, &b) in lays.iter().zip(layout_d) {
                rank_d[b] = k.opt();
            }
            let rank_d = rank_d.into_shared();
            let mut block_of_d =
                crate::compat::cpp_try!(insts.assign_opt_table(blks, &mut block_of));
            let blocks = blks.slice(&body.blocks);
            let instructions = insts.slice(&body.instructions);
            let operands = body.operands.as_slice();
            let parameter_count = body.parameter_count;
            let non_param_temps = body.temps.get(parameter_count as usize..).unwrap_or(&[]);
            for &b in layout_d {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    block_of_d[id] = b.opt();
                    i = instructions[id].next;
                }
            }
            let block_of_d = block_of_d.into_shared();
            let mut edges: Vec<(ValidIdx<'_>, ValidIdx<'_>)> = Vec::new();
            for &b in layout_d {
                let mut i = blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instructions[id];
                    if inst.op != Opcode::Phi {
                        let mut visit_operand = |v: Value| -> Result<(), BadAlloc> {
                            if v.is(ValueKind::Temp)
                                && let Some(temp) = non_param_temps
                                    .get(v.index.wrapping_sub(parameter_count) as usize)
                                && let Some(def_id) = insts.next_link(temp.def)
                                && let Some(d) = block_of_d[def_id].get()
                                && d != b
                            {
                                crate::compat::cpp_try!(vector::push(&mut edges, (d, b)));
                            }
                            Ok(())
                        };
                        for &v in &inst.ops {
                            crate::compat::cpp_try!(visit_operand(v));
                        }
                        if inst.extra_count != 0 {
                            let start = inst.extra_first as usize;
                            let end = start + inst.extra_count as usize;
                            if let Some(extra) = operands.get(start..end) {
                                for &v in extra {
                                    crate::compat::cpp_try!(visit_operand(v));
                                }
                            }
                        }
                    }
                    i = inst.next;
                }
            }
            let mut first = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut first, n + 1, 0u32));
            let mut indegree = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut indegree, n, 0u32));
            if let Some((_, first_rest)) = first.split_first_mut() {
                let mut first_tail = blks.slice_mut(first_rest);
                let mut indeg_d = blks.slice_mut(&mut indegree);
                for &(a, b) in &edges {
                    first_tail[a] = first_tail[a].wrapping_add(1);
                    indeg_d[b] = indeg_d[b].wrapping_add(1);
                }
                let mut sum = 0u32;
                for slot in first_tail.as_mut_slice() {
                    sum = sum.wrapping_add(*slot);
                    *slot = sum;
                }
            }
            let mut fill = crate::compat::cpp_try!(sequence::copy(first.get(..n).unwrap_or(&[])));
            let mut next = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut next, edges.len(), 0u32));
            {
                let mut fill_d = blks.slice_mut(&mut fill);
                for &(a, b) in &edges {
                    let pos = fill_d[a] as usize;
                    if let Some(slot) = next.get_mut(pos) {
                        *slot = b.raw();
                    }
                    fill_d[a] = fill_d[a].wrapping_add(1);
                }
            }
            let layout = crate::compat::cpp_try!(VerifiedCsr::validate(
                blks,
                blks,
                &first,
                &next,
                |_, csr| -> Result<Vec<BlockId>, BadAlloc> {
                    let mut indeg_d = blks.slice_mut(&mut indegree);
                    let mut ready: Vec<ValidIdx<'_>> = Vec::new();
                    for &b in layout_d {
                        if indeg_d[b] == 0
                            && let Some(r) = rank_d[b].get()
                        {
                            crate::compat::cpp_try!(vector::push(&mut ready, r));
                            heap::push_heap(&mut ready, |a, b| a > b);
                        }
                    }
                    let mut layout = Vec::new();
                    crate::compat::cpp_try!(
                        layout
                            .try_reserve_exact(body.layout.len())
                            .map_err(|_| BadAlloc)
                    );
                    while let Some(&top) = ready.first() {
                        let b = layout_by_rank[top];
                        heap::pop_heap(&mut ready, |a, b| a > b);
                        ready.pop();
                        crate::compat::cpp_try!(vector::push(&mut layout, b.raw()));
                        for &target in csr.row(b) {
                            indeg_d[target] = indeg_d[target].wrapping_sub(1);
                            if indeg_d[target] == 0
                                && let Some(r) = rank_d[target].get()
                            {
                                crate::compat::cpp_try!(vector::push(&mut ready, r));
                                heap::push_heap(&mut ready, |a, b| a > b);
                            }
                        }
                    }
                    Ok(layout)
                },
            ));
            if layout.len() != body.layout.len() || layout.first() != body.layout.first() {
                return sequence::copy(fallback);
            }
            Ok(layout)
        },
    )
}

pub fn cleanup_cfg(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut cleanup = CfgCleanup::new(context);
    let changed = crate::compat::cpp_try!(cleanup.run());
    if changed {
        crate::compat::cpp_try!(restore_definition_order(context));
    }
    Ok(changed)
}

#[inline(never)]
fn restore_definition_order_slow(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    crate::compat::cpp_try!(context.ensure_cfg_light());
    let mut layout = crate::compat::cpp_try!(sequence::copy(&context.cfg.rpo));
    let flags = context.cfg.flags.as_slice();
    for &b in &context.body.layout {
        if flags
            .get(b as usize)
            .is_some_and(|&f| f & BF_REACHABLE == 0)
        {
            crate::compat::cpp_try!(vector::push(&mut layout, b));
        }
    }
    if crate::compat::cpp_try!(defines_before_uses(&context.body, &layout)) {
        context.left_ordered = true;
    } else {
        layout = crate::compat::cpp_try!(topological_layout(&context.body, &layout));
    }
    let moved = layout != context.body.layout;
    std::mem::swap(&mut context.body.layout, &mut layout);
    Ok(moved)
}

pub fn restore_definition_order(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let count = context.body.instructions.len();
    if context.passed.len() < count {
        crate::compat::cpp_try!(grow_passed(&mut context.passed, count));
    }
    let next_stamp = context.passed_stamp.wrapping_add(1);
    let stamp = if next_stamp == 0 {
        reset_passed(&mut context.passed, &mut context.passed_stamp)
    } else {
        context.passed_stamp = next_stamp;
        next_stamp
    };
    let body = &*context.body;
    let count = body.instructions.len();
    let ordered = IndexSpace::with(count, |insts| {
        let blocks = body.blocks.as_slice();
        let instructions = insts.slice(&body.instructions);
        let operands = body.operands.as_slice();
        let mut passed = insts.slice_mut(&mut context.passed);
        let parameter_count = body.parameter_count;
        let non_param_temps = body.temps.get(parameter_count as usize..).unwrap_or(&[]);
        let mut ordered = true;
        'walk: for &b in &body.layout {
            let Some(blk) = blocks.get(b as usize) else {
                debug_assert!(false, "invalid block id in layout");
                continue;
            };
            let mut i = blk.first;
            while let Some(id) = insts.next_link(i) {
                let inst = &instructions[id];
                if inst.op != Opcode::Phi {
                    let passed_ref = passed.as_slice();
                    let placed = |v: &Value| {
                        if v.is(ValueKind::Temp)
                            && let Some(temp) =
                                non_param_temps.get(v.index.wrapping_sub(parameter_count) as usize)
                        {
                            return passed_ref
                                .get(temp.def as usize)
                                .is_some_and(|&p| p == stamp);
                        }
                        true
                    };
                    let mut in_order = inst.ops.iter().all(placed);
                    if in_order && inst.extra_count != 0 {
                        let start = inst.extra_first as usize;
                        let end = start + inst.extra_count as usize;
                        in_order = operands
                            .get(start..end)
                            .is_some_and(|extra| extra.iter().all(placed));
                    }
                    if !in_order {
                        passed[id] = stamp;
                        ordered = false;
                        break 'walk;
                    }
                }
                passed[id] = stamp;
                i = inst.next;
            }
        }
        ordered
    });
    context.left_ordered = ordered;
    if ordered {
        return Ok(false);
    }
    restore_definition_order_slow(context)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColdTailKey {
    Unreachable,
    Call {
        callee: SymbolId,
        flags: u8,
        arg_count: u8,
        args: [(u8, u64, u64); 4],
    },
}

fn cold_tail_key(body: &FunctionBody, block: BlockId) -> Option<ColdTailKey> {
    let bb = &body.blocks[block as usize];
    if bb.first == kNoId || bb.last == kNoId {
        return None;
    }
    let first = &body.instructions[bb.first as usize];
    if first.op == Opcode::Phi {
        return None;
    }
    if bb.first == bb.last {
        if first.flags != 0 || first.op != Opcode::Unreachable {
            return None;
        }
        return Some(ColdTailKey::Unreachable);
    }
    if first.next != bb.last {
        return None;
    }
    let term = &body.instructions[bb.last as usize];
    if term.flags != 0 || term.op != Opcode::Unreachable {
        return None;
    }
    if first.op != Opcode::Call
        || first.result != kNoId
        || first.r#type.kind() != TypeKind::Void
        || first.flags & IF_SIGNATURE.0 != 0
        || !first.ops[0].is(ValueKind::Symbol)
        || first.extra_count > 4
    {
        return None;
    }
    if !body.argument_facts.is_empty() && body.argument_facts.iter().any(|f| f.call == bb.first) {
        return None;
    }
    let mut args = [(0u8, 0u64, 0u64); 4];
    for k in 0..first.extra_count {
        let v = body.operands[first.extra_first.wrapping_add(k) as usize];
        args[k as usize] = if v.is(ValueKind::Symbol) {
            (0, v.index as u64, 0)
        } else if v.is(ValueKind::Integer) {
            let lit = body.literals[v.index as usize];
            (1, lit.low, lit.high)
        } else {
            return None;
        };
    }
    Some(ColdTailKey::Call {
        callee: first.ops[0].index,
        flags: first.flags,
        arg_count: first.extra_count as u8,
        args,
    })
}

#[path = "cfg_cleanup/tail_merge.rs"]
mod tail_merge;
pub(crate) use tail_merge::phi_same_for_succ;
pub use tail_merge::{TAIL_MERGE, tail_merge, tail_merge_pre_inline};

pub static MERGE_COLD_TRAPS: PassFunction = PassFunction {
    run: merge_cold_traps,
};

pub fn merge_cold_traps(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !context.body.code_labels.is_empty()
        || !context.program().debug.is_null()
        || context.body.layout.len() < 3
    {
        return Ok(false);
    }
    let body = &*context.body;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            if is_eh_instruction(body.instructions[i as usize].op) {
                return Ok(false);
            }
            i = body.instructions[i as usize].next;
        }
    }
    let entry = body.layout[0];
    let mut seen: Vec<(ColdTailKey, BlockId)> = Vec::new();
    let mut remap: Vec<BlockId> = Vec::new();
    let mut any_dup = false;
    for &b in &body.layout {
        if b == entry {
            continue;
        }
        let Some(key) = cold_tail_key(body, b) else {
            continue;
        };
        if let Some(&(_, canon)) = seen.iter().find(|&&(k, _)| k == key) {
            if remap.is_empty() {
                vector::assign(&mut remap, body.blocks.len(), kNoId)?;
            }
            remap[b as usize] = canon;
            any_dup = true;
        } else if seen.len() < 64 {
            vector::push(&mut seen, (key, b))?;
        }
    }
    if !any_dup {
        return Ok(false);
    }
    let body = &mut *context.body;
    let mut changed = false;
    for at in 0..body.layout.len() {
        let b = body.layout[at];
        if remap[b as usize] != kNoId {
            continue;
        }
        let last = body.blocks[b as usize].last;
        if last == kNoId {
            continue;
        }
        let term = &mut body.instructions[last as usize];
        let operands = &mut body.operands;
        for_each_successor_mut(operands, term, |target| {
            let mapped = remap[*target as usize];
            if mapped != kNoId && mapped != *target {
                *target = mapped;
                changed = true;
            }
            Ok::<(), BadAlloc>(())
        })?;
    }
    if changed {
        context.invalidate_cfg();
    }
    Ok(changed)
}
