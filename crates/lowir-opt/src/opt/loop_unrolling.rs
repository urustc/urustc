use super::function_ir_h::*;
use super::loops_cpp::{find_loops, in_loop, make_loop_preheader};
use super::loops_h::{CountedUnrollGuard, Loop, LoopForest};
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::ContextBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::*;
use super::target_model_h;
use crate::compat::{BadAlloc, sequence, vector};
use std::mem;

macro_rules! r {
    ($p:expr, pred_first, $i:expr) => {
        ((*$p).pred.offsets())[$i as usize]
    };
    ($p:expr, preds, $i:expr) => {
        ((*$p).pred.targets())[$i as usize]
    };
    ($p:expr, succ_first, $i:expr) => {
        ((*$p).succ.offsets())[$i as usize]
    };
    ($p:expr, succs, $i:expr) => {
        ((*$p).succ.targets())[$i as usize]
    };
    ($p:expr, handler_first, $i:expr) => {
        ((*$p).handler.offsets())[$i as usize]
    };
    ($p:expr, handlers, $i:expr) => {
        ((*$p).handler.targets())[$i as usize]
    };
    ($p:expr,$f:ident,$i:expr) => {
        (&(*$p).$f)[$i as usize]
    };
}
macro_rules! w {
    ($p:expr,$f:ident,$i:expr) => {
        (&mut (*$p).$f)[$i as usize]
    };
}
const kGroupPasses: u32 = 8;
const kGroupSize: u32 = 28;
const kSearchPasses: usize = 4;
const kGroupStep: i64 = 1 << 16;
struct Shape {
    pre: BlockId,
    header: BlockId,
    latch: BlockId,
    exit: BlockId,
    conditional: BlockId,
    bottom: bool,
    stepped: bool,
    narrowed: bool,
    narrow: Type,
    compare: InstId,
    truth: Value,
    stays_true: bool,
    stays: ComparePredicate,
    iv: TempId,
    init: Value,
    bound: Value,
    next: Value,
    step: i64,
    passes: u32,
    chain: Vec<BlockId>,
}
impl Default for Shape {
    fn default() -> Self {
        Self {
            pre: kNoId,
            header: kNoId,
            latch: kNoId,
            exit: kNoId,
            conditional: kNoId,
            bottom: false,
            stepped: false,
            narrowed: false,
            narrow: Type::scalar(TypeKind::Void),
            compare: kNoId,
            truth: Value::none(),
            stays_true: false,
            stays: ComparePredicate::Ne,
            iv: kNoId,
            init: Value::none(),
            bound: Value::none(),
            next: Value::none(),
            step: 0,
            passes: 0,
            chain: Vec::new(),
        }
    }
}
struct Search {
    header: BlockId,
    latch: BlockId,
    guard: BlockId,
    early: BlockId,
    phi: InstId,
}

struct ShortLoopUnrolling<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    // body_ and cfg_ are projected from c at each use, without a retained borrow.
    forest: LoopForest,
    block_of: Vec<BlockId>,
    uses: Vec<u32>,
    escapes: Vec<u8>,
    map: Vec<Value>,
    member: Vec<u8>,
    location: u32,
}
impl Drop for ShortLoopUnrolling<'_, '_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.member));
        drop(mem::take(&mut self.map));
        drop(mem::take(&mut self.escapes));
        drop(mem::take(&mut self.uses));
        drop(mem::take(&mut self.block_of));
        drop(mem::take(&mut self.forest));
    }
}
impl<'ctx> ContextBody<'ctx> for ShortLoopUnrolling<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}
impl<'a, 'ctx> ShortLoopUnrolling<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            block_of: Vec::new(),
            uses: Vec::new(),
            escapes: Vec::new(),
            map: Vec::new(),
            member: Vec::new(),
            location: 0,
        }
    }
}

#[derive(Clone, Copy)]
struct GroupEntry {
    zero: bool,
    guarded: bool,
    sized: BlockId,
    enter: BlockId,
    group: BlockId,
    left: BlockId,
    tail: BlockId,
    out: BlockId,
    stop: Value,
}
struct GroupCursor {
    current: BlockId,
    g: InstId,
    finish: BlockId,
    group_end: Value,
}
impl ShortLoopUnrolling<'_, '_> {
    fn r#in(&self, lp: u32, v: Value) -> bool {
        let body = self.body();
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return false;
        }
        let def = r!(body, temps, v.index).def;
        def != kNoId
            && (def as usize) < self.block_of.len()
            && in_loop(&self.forest, lp, self.block_of[def as usize])
    }
    fn mapped(&self, v: Value) -> Value {
        if v.is(ValueKind::Temp)
            && (v.index as usize) < self.map.len()
            && !self.map[v.index as usize].is(ValueKind::None)
        {
            self.map[v.index as usize]
        } else {
            v
        }
    }
    fn wanted(&mut self, lp: u32) -> Result<bool, BadAlloc> {
        // The CFG is only read, and its borrow ends before tested.
        let cfg = &self.c.cfg;
        {
            let header = self.forest.loops[lp as usize].header;
            let mut s = Shape::default();
            let mut k = r!(cfg, pred_first, header);
            while k < r!(cfg, pred_first, header + 1) && s.pre == kNoId {
                if !in_loop(&self.forest, lp, r!(cfg, preds, k)) {
                    s.pre = r!(cfg, preds, k);
                }
                k += 1;
            }
            Ok(self.forest.loops[lp as usize].preheader == kNoId
                && crate::compat::cpp_try!(self.chain(lp, &mut s))
                && crate::compat::cpp_try!(self.tested(lp, &mut s))
                && self.sized(&mut s))
        }
    }
    fn chain(&self, lp: u32, s: &mut Shape) -> Result<bool, BadAlloc> {
        // Only shared reads of the body and CFG occur; the independently owned
        // Shape chain may allocate or fail.
        let body = self.body();
        let cfg = &self.c.cfg;
        {
            let l = &self.forest.loops[lp as usize];
            if l.preheader != kNoId {
                s.pre = l.preheader;
            }
            if l.latches.len() != 1 || s.pre == kNoId {
                return Ok(false);
            }
            s.header = l.header;
            s.latch = l.latches[0];
            if r!(body, blocks, s.header).kind == BlockKind::UnrolledGroup
                || r!(body, blocks, s.pre).kind == BlockKind::WideTail
                || r!(body, blocks, s.pre).kind == BlockKind::FillSized
            {
                return Ok(false);
            }
            for k in r!(cfg, pred_first, s.pre)..r!(cfg, pred_first, s.pre + 1) {
                let p = r!(cfg, preds, k);
                if r!(body, blocks, p).kind == BlockKind::WideLoop {
                    return Ok(false);
                }
                let mut j = r!(cfg, pred_first, p);
                while r!(body, blocks, p).kind == BlockKind::LoopExit
                    && j < r!(cfg, pred_first, p + 1)
                {
                    if r!(body, blocks, r!(cfg, preds, j)).kind == BlockKind::WideLoop {
                        return Ok(false);
                    }
                    j += 1;
                }
            }
            let last = |b: BlockId| r!(body, instructions, r!(body, blocks, b).last);
            s.bottom = s.header == s.latch || last(s.header).op != Opcode::Branch;
            if !s.bottom && l.blocks.len() == 3 && !target_model_h::is_wasm(self.c.program().target)
            {
                let test = last(s.header);
                for side in 1..=2 {
                    let guarded = test.ops[side].index;
                    if test.ops[3 - side].index == s.latch
                        && guarded != s.header
                        && guarded != s.latch
                        && in_loop(&self.forest, lp, guarded)
                        && last(guarded).op == Opcode::Jump
                        && last(guarded).ops[0].index == s.latch
                        && cfg.pred_count(guarded) == 1
                    {
                        s.conditional = guarded;
                        s.bottom = true;
                    }
                }
            }
            let exiting = if s.bottom { s.latch } else { s.header };
            let branch = last(exiting);
            if branch.op != Opcode::Branch || !branch.ops[0].is(ValueKind::Temp) {
                return Ok(false);
            }
            let on_true = branch.ops[1].index;
            let on_false = branch.ops[2].index;
            s.stays_true = in_loop(&self.forest, lp, on_true);
            if s.stays_true == in_loop(&self.forest, lp, on_false) {
                return Ok(false);
            }
            s.exit = if s.stays_true { on_false } else { on_true };
            let stays = if s.stays_true { on_true } else { on_false };
            if s.bottom && stays != s.header {
                return Ok(false);
            }
            s.chain.clear();
            let mut b = s.header;
            loop {
                if self.forest.innermost[b as usize] != lp || s.chain.len() == l.blocks.len() {
                    return Ok(false);
                }
                crate::compat::cpp_try!(vector::push(&mut s.chain, b));
                if b == s.latch {
                    break;
                }
                let mut next = stays;
                if s.conditional != kNoId && b == s.header {
                    next = s.conditional;
                } else if b != exiting {
                    if last(b).op != Opcode::Jump {
                        return Ok(false);
                    }
                    next = last(b).ops[0].index;
                }
                if next == s.header
                    || cfg.pred_count(next)
                        != if s.conditional != kNoId && next == s.latch {
                            2
                        } else {
                            1
                        }
                {
                    return Ok(false);
                }
                b = next;
            }
            if s.chain.len() != l.blocks.len() || (!s.bottom && last(s.latch).op != Opcode::Jump) {
                return Ok(false);
            }
            let compare = r!(body, temps, branch.ops[0].index).def;
            if compare == kNoId || branch.ops[0].index < body.parameter_count {
                return Ok(false);
            }
            s.truth = branch.ops[0];
            s.compare = kNoId;
            if r!(body, instructions, compare).op != Opcode::Compare {
                return Ok(r!(body, temps, s.truth.index).r#type.is_integer()
                    || r!(body, temps, s.truth.index).r#type.is_pointer());
            }
            if self.block_of[compare as usize] != exiting
                || self.uses[branch.ops[0].index as usize] != 1
            {
                return Ok(false);
            }
            s.compare = compare;
            Ok(true)
        }
    }
    fn literal_limit(
        &mut self,
        r#type: Type,
        stays: &mut ComparePredicate,
        init: Value,
        bound: Value,
        step: u64,
    ) -> Result<Value, BadAlloc> {
        // Literal snapshots end before integer_value can grow literals.
        let body = self.body_mut();
        {
            let is_unsigned = *stays == ComparePredicate::Ule;
            if (*stays != ComparePredicate::Le && !is_unsigned)
                || !bound.is(ValueKind::Integer)
                || !r#type.is_integer()
                || super::lowir_types_h::integer_bits(r#type.kind()) > 64
            {
                return Ok(bound);
            }
            let bits = super::lowir_types_h::integer_bits(r#type.kind());
            let mask = if bits == 64 {
                u64::MAX
            } else {
                (1u64 << bits) - 1
            };
            let last = if is_unsigned { mask } else { mask >> 1 };
            let at = r!(body, literals, bound.index).low & mask;
            if at >= last {
                return Ok(bound);
            }
            let mut past = at + 1;
            if init.is(ValueKind::Integer) {
                let first = r!(body, literals, init.index).low & mask;
                if first <= at && step - (at - first) % step <= last - at {
                    past = at + step - (at - first) % step;
                }
            }
            *stays = if is_unsigned {
                ComparePredicate::Ult
            } else {
                ComparePredicate::Lt
            };
            integer_value(
                body,
                normalize_integer(r#type, Literal { low: past, high: 0 }),
            )
        }
    }
    fn tested(&mut self, lp: u32, s: &mut Shape) -> Result<bool, BadAlloc> {
        // Instruction snapshots cross fallible literal insertion; no body
        // element reference survives growth or the nested limit demand.
        {
            let mut cmp = make_instruction(
                Opcode::Compare,
                r!(self.body(), temps, s.truth.index).r#type,
            );
            cmp.sub = ComparePredicate::Ne.0;
            cmp.ops[0] = s.truth;
            cmp.ops[1] = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                Literal { low: 0, high: 0 }
            ));
            if s.compare != kNoId {
                cmp = r!(self.body(), instructions, s.compare);
            }
            for side in 0..2 {
                let mut value = cmp.ops[side];
                let bound = cmp.ops[1 - side];
                if !value.is(ValueKind::Temp) || self.r#in(lp, bound) || !self.r#in(lp, value) {
                    continue;
                }
                let body = self.body();
                let mut def = r!(body, instructions, r!(body, temps, value.index).def);
                let narrowed = def.op == Opcode::Convert
                    && ConvertOp(def.sub) == ConvertOp::Trunc
                    && def.r#type == cmp.r#type
                    && self.r#in(lp, def.ops[0]);
                if narrowed {
                    value = def.ops[0];
                    def = r!(body, instructions, r!(body, temps, value.index).def);
                }
                let stepped = def.op != Opcode::Phi;
                if stepped {
                    if !s.bottom || !def.ops[0].is(ValueKind::Temp) || !self.r#in(lp, def.ops[0]) {
                        continue;
                    }
                    def = r!(body, instructions, r!(body, temps, def.ops[0].index).def);
                }
                let phi = def;
                if phi.op != Opcode::Phi
                    || phi.extra_count != 4
                    || self.block_of[r!(body, temps, phi.result).def as usize] != s.header
                {
                    continue;
                }
                let next = phi_incoming(body, &phi, s.latch);
                if !next.is(ValueKind::Temp)
                    || !self.r#in(lp, next)
                    || (stepped && next.index != value.index)
                {
                    continue;
                }
                let step = r!(body, instructions, r!(body, temps, next.index).def);
                if !step.ops[0].is(ValueKind::Temp)
                    || step.ops[0].index != phi.result
                    || !step.ops[1].is(ValueKind::Integer)
                {
                    continue;
                }
                let mut by = 0i64;
                if step.op == Opcode::Index && phi.r#type.is_pointer() && !narrowed {
                    let count = r!(body, literals, step.ops[1].index).low as i64;
                    let size = storage_bytes(step.r#type) as i64;
                    if !(-kGroupStep..=kGroupStep).contains(&count) || size > kGroupStep {
                        continue;
                    }
                    by = count * size;
                } else if step.op == Opcode::Binary
                    && step.r#type == phi.r#type
                    && (narrowed || cmp.r#type == phi.r#type)
                    && phi.r#type.is_integer()
                    && phi.r#type.kind() != TypeKind::I128
                    && cmp.r#type.is_integer()
                    && super::lowir_types_h::integer_bits(cmp.r#type.kind()) >= 32
                    && (BinaryOp(step.sub) == BinaryOp::Add || BinaryOp(step.sub) == BinaryOp::Sub)
                {
                    by = normalize_integer(step.r#type, r!(body, literals, step.ops[1].index)).low
                        as i64;
                    let bits = super::lowir_types_h::integer_bits(step.r#type.kind());
                    if bits < 64 {
                        by = ((by as u64) << (64 - bits)) as i64 >> (64 - bits);
                    }
                    if BinaryOp(step.sub) == BinaryOp::Sub {
                        by = by.wrapping_neg();
                    }
                }
                let size = if by < 0 { by.wrapping_neg() } else { by };
                if size == 0 || size > kGroupStep || (size & size.wrapping_sub(1)) != 0 {
                    continue;
                }
                let mut stays = ComparePredicate(cmp.sub);
                stays = if s.stays_true { stays } else { inverted(stays) };
                stays = if side == 0 { stays } else { swapped(stays) };
                let init = phi_incoming(body, &phi, s.pre);
                let limit = if by > 0 {
                    crate::compat::cpp_try!(
                        self.literal_limit(cmp.r#type, &mut stays, init, bound, by as u64)
                    )
                } else {
                    bound
                };
                if s.conditional != kNoId && by > 0 && stepped && s.bottom {
                    if stays == ComparePredicate::Le {
                        stays = ComparePredicate::Lt;
                    }
                    if stays == ComparePredicate::Ule {
                        stays = ComparePredicate::Ult;
                    }
                }
                let before = if by > 0 {
                    stays == ComparePredicate::Lt || stays == ComparePredicate::Ult
                } else {
                    stays == ComparePredicate::Gt || stays == ComparePredicate::Ugt
                };
                if stays != ComparePredicate::Ne && !(before && (stepped || !s.bottom)) {
                    continue;
                }
                s.stays = stays;
                s.stepped = stepped;
                s.narrowed = narrowed;
                s.narrow = cmp.r#type;
                s.iv = phi.result;
                s.init = init;
                s.bound = limit;
                s.next = next;
                s.step = by;
                return Ok(true);
            }
            Ok(false)
        }
    }
    pub(super) fn sized(&self, s: &mut Shape) -> bool {
        // Only shared reads of the body and context; Shape is separate.
        let body = self.body();
        let c = &*self.c;
        {
            let block_has_vector = |b: BlockId| -> bool {
                if b == kNoId {
                    return false;
                }
                let k = r!(body, blocks, b).kind;
                if k == BlockKind::WideLoop || k == BlockKind::WideTail {
                    return true;
                }
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Vector || inst.r#type.is_vector() {
                        return true;
                    }
                    i = inst.next;
                }
                false
            };
            let strip_copy = |mut v: Value| -> Value {
                for _ in 0..4 {
                    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                        break;
                    }
                    let def = r!(body, temps, v.index).def;
                    if def == kNoId || r!(body, instructions, def).op != Opcode::Copy {
                        break;
                    }
                    v = r!(body, instructions, def).ops[0];
                }
                v
            };
            let exit_matches_bound = |edge_b: BlockId, iv_val: Value| -> bool {
                let last_id = r!(body, blocks, edge_b).last;
                if last_id == kNoId {
                    return true;
                }
                let term = r!(body, instructions, last_id);
                if term.op != Opcode::Branch {
                    return true;
                }
                let cond = strip_copy(term.ops[0]);
                if !cond.is(ValueKind::Temp) || cond.index < body.parameter_count {
                    return true;
                }
                let cdef = r!(body, temps, cond.index).def;
                if cdef == kNoId || r!(body, instructions, cdef).op != Opcode::Compare {
                    return true;
                }
                let cmp = r!(body, instructions, cdef);
                let a = strip_copy(cmp.ops[0]);
                let b = strip_copy(cmp.ops[1]);
                let bnd = strip_copy(s.bound);
                (a == iv_val && b == bnd) || (b == iv_val && a == bnd)
            };
            let init_v = strip_copy(s.init);
            if super::loop_passes_cpp::is_wide_fill_tail(body, init_v, s.bound) {
                return false;
            }
            if init_v.is(ValueKind::Temp) && init_v.index >= body.parameter_count {
                let def = r!(body, temps, init_v.index).def;
                if def != kNoId {
                    if block_has_vector(self.block_of.get(def as usize).copied().unwrap_or(kNoId)) {
                        return false;
                    }
                    let inst = r!(body, instructions, def);
                    if inst.op == Opcode::Phi && inst.extra_count == 4 {
                        let preds = [
                            body.operands[inst.extra_first as usize].index,
                            body.operands[(inst.extra_first + 2) as usize].index,
                        ];
                        let vals = [
                            strip_copy(body.operands[(inst.extra_first + 1) as usize]),
                            strip_copy(body.operands[(inst.extra_first + 3) as usize]),
                        ];
                        for slot in 0..2 {
                            let iv = vals[slot];
                            if iv.is(ValueKind::Temp) && iv.index >= body.parameter_count {
                                let idef = r!(body, temps, iv.index).def;
                                if idef != kNoId {
                                    let wide_b =
                                        self.block_of.get(idef as usize).copied().unwrap_or(kNoId);
                                    // A predecessor made by an earlier unroll of
                                    // this run has no place in the dominator
                                    // tree yet, and is taken to be the way
                                    // around the wide block.
                                    let other = preds[1 - slot];
                                    if block_has_vector(wide_b)
                                        && (other >= c.cfg.block_count
                                            || c.cfg.dominates(other, wide_b))
                                        && exit_matches_bound(preds[slot], iv)
                                    {
                                        return false;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if s.conditional != kNoId {
                let mut stores = 0u32;
                let mut id = r!(body, blocks, s.conditional).first;
                while id != r!(body, blocks, s.conditional).last {
                    let inst = r!(body, instructions, id);
                    id = inst.next;
                    if matches!(
                        inst.op,
                        Opcode::Index | Opcode::Addr | Opcode::Convert | Opcode::Binary
                    ) {
                        continue;
                    }
                    if inst.op != Opcode::Store
                        || !inst.ops[0].is(ValueKind::Integer)
                        || inst.flags & IF_VOLATILE.0 != 0
                    {
                        return false;
                    }
                    stores += 1;
                }
                if stores != 1 {
                    return false;
                }
            }
            let mut size = 0u32;
            let mut floating_stores = 0u32;
            for &b in &s.chain {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Phi {
                        if b != s.header || inst.extra_count != 4 {
                            return false;
                        }
                    } else if i != s.compare && i != r!(body, blocks, b).last {
                        if (inst.op == Opcode::ZeroInit || inst.op == Opcode::CopyObject)
                            && inst.extra_count == 0
                            && inst.immediate <= 16
                        {
                            size += (if inst.immediate > 8 { 2 } else { 1 })
                                * (if inst.op == Opcode::CopyObject { 2 } else { 1 });
                        } else {
                            if inst.extra_count != 0 || inst.r#type.is_object() {
                                return false;
                            }
                            match inst.op {
                                Opcode::Copy | Opcode::Addr => {}
                                Opcode::Index => {
                                    size += if c.costs.scaled_memory_operands {
                                        if inst.ops[1].is(ValueKind::Integer) {
                                            0
                                        } else {
                                            1
                                        }
                                    } else {
                                        2
                                    }
                                }
                                Opcode::Convert => {
                                    size += if ConvertOp(inst.sub) == ConvertOp::Trunc {
                                        0
                                    } else {
                                        1
                                    }
                                }
                                Opcode::Store => {
                                    floating_stores += u32::from(inst.r#type.is_float());
                                    size += 1;
                                }
                                Opcode::Load
                                | Opcode::Binary
                                | Opcode::Unary
                                | Opcode::Compare
                                | Opcode::Select
                                | Opcode::Vector => size += 1,
                                _ => return false,
                            }
                        }
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            if size == 0 || floating_stores > 1 {
                return false;
            }
            s.passes = kGroupPasses;
            while s.passes > 1
                && size.wrapping_mul(s.passes).wrapping_add(2)
                    > if s.conditional == kNoId {
                        kGroupSize
                    } else {
                        2 * kGroupSize
                    }
            {
                s.passes /= 2;
            }
            s.passes > 1
        }
    }
    fn emit(
        &mut self,
        block: BlockId,
        after: &mut InstId,
        mut inst: Instruction,
        result: Type,
        placed: bool,
    ) -> Result<Value, BadAlloc> {
        // The independently copied inst crosses body growth; every indexed
        // write reacquires storage after growth.
        let body = &mut *self.c.body;
        {
            if !placed {
                inst.location = self.location;
            }
            inst.next = kNoId;
            let appended = append_instruction(body, inst);
            let id = crate::compat::cpp_try!(appended);
            if !result.is_void() {
                let temp = crate::compat::cpp_try!(append_temp(body, result, id));
                w!(body, instructions, id).result = temp;
            }
            insert_after(body, block, *after, id);
            *after = id;
            Ok(if result.is_void() {
                Value::none()
            } else {
                Value::temp(r!(body, instructions, id).result)
            })
        }
    }
    fn guard_load(&self, s: &Shape) -> InstId {
        // This shape query only reads the original instructions.
        let body = self.body();
        {
            let kind = r!(body, temps, s.iv).r#type.kind();
            let bits = super::lowir_types_h::integer_bits(kind);
            let ordered = (s.stays == ComparePredicate::Lt && !is_unsigned(kind))
                || (s.stays == ComparePredicate::Ult && is_unsigned(kind));
            if s.conditional == kNoId
                || s.chain.len() != 3
                || s.passes < 4
                || s.passes & 1 != 0
                || s.step != 1
                || (bits != 64 && !(bits == 32 && ordered && !s.narrowed))
            {
                return kNoId;
            }
            let mut id = r!(body, blocks, s.header).first;
            if id == kNoId
                || r!(body, instructions, id).op != Opcode::Phi
                || r!(body, instructions, id).result != s.iv
            {
                return kNoId;
            }
            id = r!(body, instructions, id).next;
            if id == kNoId {
                return kNoId;
            }
            let ix = r!(body, instructions, id);
            if ix.op != Opcode::Index
                || storage_bytes(ix.r#type) != 4
                || ix.ops[1] != Value::temp(s.iv)
                || ix.next == kNoId
            {
                return kNoId;
            }
            let end = r!(body, blocks, s.header).last;
            let test = r!(body, instructions, end);
            let load = r!(body, instructions, ix.next);
            if load.op != Opcode::Load
                || load.flags & IF_VOLATILE.0 != 0
                || !load.r#type.is_integer()
                || storage_bytes(load.r#type) != 4
                || load.ops[0] != Value::temp(ix.result)
                || load.next != end
                || test.ops[0] != Value::temp(load.result)
                || test.ops[1].index != s.conditional
            {
                return kNoId;
            }
            let mut j = r!(body, blocks, s.latch).first;
            while j != r!(body, blocks, s.latch).last {
                let op = r!(body, instructions, j);
                if op.result == kNoId
                    || !(op.result == s.next.index
                        || j == s.compare
                        || (op.op == Opcode::Convert && op.sub == ConvertOp::Trunc.0))
                {
                    return kNoId;
                }
                j = op.next;
            }
            ix.next
        }
    }

    fn nonzero_words(
        &mut self,
        block: BlockId,
        after: &mut InstId,
        base: Value,
        words: u32,
    ) -> Result<Value, BadAlloc> {
        // Only scalar types and IDs cross growth of literals or instructions.
        {
            let pointer_type = self.body().pointer_type();
            let i64 = Type::scalar(TypeKind::I64);
            let mut any = Value::none();
            for at in (0..words).step_by(2) {
                let mut pointer = base;
                if at != 0 {
                    let mut ix = make_instruction(Opcode::Index, i64);
                    ix.ops[0] = base;
                    ix.ops[1] = crate::compat::cpp_try!(integer_value(
                        self.body_mut(),
                        integer_literal(i64::from(at / 2))
                    ));
                    pointer =
                        crate::compat::cpp_try!(self.emit(block, after, ix, pointer_type, false));
                }
                let mut wide = make_instruction(Opcode::Load, i64);
                wide.ops[0] = pointer;
                let word_pair = crate::compat::cpp_try!(self.emit(block, after, wide, i64, false));
                if at == 0 {
                    any = word_pair;
                } else {
                    let mut join = make_instruction(Opcode::Binary, i64);
                    join.sub = BinaryOp::Or.0;
                    join.ops[0] = any;
                    join.ops[1] = word_pair;
                    any = crate::compat::cpp_try!(self.emit(block, after, join, i64, false));
                }
            }
            Ok(any)
        }
    }

    fn rewrite(&mut self, s: &Shape) -> Result<(), BadAlloc> {
        // Copied records and numeric IDs cross vector growth. Each body borrow
        // ends before a method call on the pass; closures take the pass or the
        // body as a parameter, and cfg/forest are not mutated here.
        {
            let body = &*self.c.body;
            let none = Type::scalar(TypeKind::Void);
            let i64 = Type::scalar(TypeKind::I64);
            let r#type = r!(body, temps, s.iv).r#type;
            let pointer = r#type.is_pointer();
            let word = if pointer {
                i64
            } else if s.narrowed {
                s.narrow
            } else {
                r#type
            };
            let ordered = s.stays != ComparePredicate::Ne;
            self.location = r!(body, instructions, r!(body, blocks, s.header).last).location;
            let entry @ GroupEntry {
                zero,
                guarded,
                sized,
                enter,
                group,
                left,
                tail,
                out,
                stop,
            } = self.start_group(s, (r#type, pointer, word, i64, none), ordered)?;
            let mut phis = Vec::new();
            let mut group_phis = Vec::new();
            let body = &*self.c.body;
            let mut i = r!(body, blocks, s.header).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                crate::compat::cpp_try!(vector::push(&mut phis, i));
                i = r!(body, instructions, i).next;
            }
            crate::compat::cpp_try!(vector::assign(
                &mut self.map,
                body.temps.len(),
                Value::none()
            ));
            crate::compat::cpp_try!(vector::assign(&mut self.member, body.blocks.len(), 0u8));
            for &b in &s.chain {
                self.member[b as usize] = 1;
            }
            let mut g = kNoId;
            let mut first = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut first, phis.len(), Value::none()));
            let mut step_of = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut step_of, phis.len(), kNoId));
            for k in 0..phis.len() {
                let phi = r!(self.body(), instructions, phis[k]);
                first[k] = crate::compat::cpp_try!(self.emit(
                    group,
                    &mut g,
                    make_instruction(Opcode::Phi, phi.r#type),
                    phi.r#type,
                    false
                ));
                crate::compat::cpp_try!(vector::push(&mut group_phis, g));
                self.map[phi.result as usize] = first[k];
                let body = self.body();
                let next = phi_incoming(body, &phi, s.latch);
                if !next.is(ValueKind::Temp)
                    || next.index < body.parameter_count
                    || r!(body, temps, next.index).def == kNoId
                {
                    continue;
                }
                let def = r!(body, temps, next.index).def;
                let step = r!(body, instructions, def);
                let sum = step.op == Opcode::Binary
                    && step.r#type == phi.r#type
                    && phi.r#type.is_integer()
                    && phi.r#type.kind() != TypeKind::I128
                    && phi.r#type.kind() != TypeKind::I1
                    && (BinaryOp(step.sub) == BinaryOp::Add || BinaryOp(step.sub) == BinaryOp::Sub);
                if (def as usize) < self.block_of.len()
                    && self.member[self.block_of[def as usize] as usize] != 0
                    && (sum || step.op == Opcode::Index)
                    && step.ops[0] == Value::temp(phi.result)
                    && step.ops[1].is(ValueKind::Integer)
                {
                    step_of[k] = def;
                }
            }
            let is_signed = !is_unsigned(r#type.kind());
            let same_order = if is_signed {
                s.stays == ComparePredicate::Lt || s.stays == ComparePredicate::Gt
            } else {
                s.stays == ComparePredicate::Ult || s.stays == ComparePredicate::Ugt
            };
            let held = !pointer
                && !s.narrowed
                && if guarded {
                    same_order
                } else {
                    zero && if is_signed {
                        s.stays == ComparePredicate::Lt
                    } else {
                        s.stays != ComparePredicate::Lt
                    }
                };

            let mut stepped = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut stepped, phis.len(), Value::none()));
            let mut address = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut address,
                self.body().temps.len(),
                Value::none()
            ));
            let mut guarded_blocks = Vec::new();
            let test_load = self.guard_load(s);
            let finish = kNoId;
            let group_end = Value::none();
            let current = group;
            let GroupCursor {
                mut current,
                mut g,
                finish,
                group_end,
            } = self.emit_group_passes(
                s,
                (r#type, i64, none),
                (is_signed, held),
                (&phis, &step_of, &first),
                (&mut stepped, &mut address, &mut guarded_blocks),
                (
                    test_load,
                    GroupCursor {
                        current,
                        g,
                        finish,
                        group_end,
                    },
                ),
            )?;
            if finish != kNoId {
                crate::compat::cpp_try!(self.emit(
                    current,
                    &mut g,
                    Self::group_jump(none, finish),
                    none,
                    false
                ));
                crate::compat::cpp_try!(vector::push(&mut guarded_blocks, finish));
                current = finish;
                g = kNoId;
                self.map[s.next.index as usize] = group_end;
                stepped[0] = group_end;
            }
            let reached = crate::compat::cpp_try!(self.emit_group_word(
                s,
                (r#type, pointer, word, i64),
                current,
                &mut g,
                self.mapped(s.next)
            ));
            let more = crate::compat::cpp_try!(self.emit(
                current,
                &mut g,
                Self::group_compare(word, ComparePredicate::Ne, reached, stop),
                i64,
                false
            ));
            crate::compat::cpp_try!(self.emit(
                current,
                &mut g,
                Self::group_branch(none, more, group, if s.bottom { left } else { tail }),
                none,
                false
            ));
            let body = self.body_mut();
            for k in 0..phis.len() {
                let pairs = [
                    Value::block(enter),
                    phi_incoming(body, &r!(body, instructions, phis[k]), s.pre),
                    Value::block(current),
                    stepped[k],
                ];
                let appended = append_operands(body, &pairs, 4);
                let extra = crate::compat::cpp_try!(appended);
                w!(body, instructions, group_phis[k]).extra_first = extra;
                w!(body, instructions, group_phis[k]).extra_count = 4;
            }
            if s.bottom {
                crate::compat::cpp_try!(self.join_exit(s, left));
            }
            let mut t = kNoId;
            rename_phi_incoming(self.body_mut(), s.header, s.pre, tail);
            for k in 0..phis.len() {
                let body = self.body();
                let of = r!(body, instructions, phis[k]).r#type;
                let start = phi_incoming(body, &r!(body, instructions, phis[k]), tail);
                let mut pairs = crate::compat::cpp_try!(sequence::copy(&[
                    Value::block(s.pre),
                    start,
                    Value::block(out),
                    stepped[k]
                ]));
                if guarded {
                    crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(sized)));
                    crate::compat::cpp_try!(vector::push(&mut pairs, start));
                }
                let joined = crate::compat::cpp_try!(self.emit(
                    tail,
                    &mut t,
                    make_instruction(Opcode::Phi, of),
                    of,
                    false
                ));
                let body = self.body_mut();
                let appended = append_operands(body, &pairs, pairs.len() as u32);
                let extra = crate::compat::cpp_try!(appended);
                w!(body, instructions, t).extra_first = extra;
                w!(body, instructions, t).extra_count = pairs.len() as u32;
                let phi = r!(body, instructions, phis[k]);
                for o in (0..phi.extra_count).step_by(2) {
                    if r!(body, operands, phi.extra_first + o) == Value::block(tail) {
                        w!(body, operands, phi.extra_first + o + 1) = joined;
                    }
                }
            }
            crate::compat::cpp_try!(self.emit(
                tail,
                &mut t,
                Self::group_jump(none, s.header),
                none,
                false
            ));
            self.install_group_layout(s, entry, &guarded_blocks)
        }
    }

    fn install_group_layout(
        &mut self,
        s: &Shape,
        entry: GroupEntry,
        guarded_blocks: &[BlockId],
    ) -> Result<(), BadAlloc> {
        let GroupEntry {
            guarded,
            sized,
            enter,
            group,
            left,
            tail,
            ..
        } = entry;
        let body = self.body_mut();
        let mut layout = Vec::new();
        for &b in &body.layout {
            crate::compat::cpp_try!(vector::push(&mut layout, b));
            if b != s.pre {
                continue;
            }
            if guarded {
                crate::compat::cpp_try!(vector::push(&mut layout, sized));
            }
            crate::compat::cpp_try!(vector::push(&mut layout, enter));
            crate::compat::cpp_try!(vector::push(&mut layout, group));
            crate::compat::cpp_try!(sequence::insert(&mut layout, guarded_blocks));
            if s.bottom {
                crate::compat::cpp_try!(vector::push(&mut layout, left));
            }
            crate::compat::cpp_try!(vector::push(&mut layout, tail));
        }
        vector::swap(&mut body.layout, &mut layout);
        Ok(())
    }

    fn emit_group_passes(
        &mut self,
        s: &Shape,
        (r#type, i64, none): (Type, Type, Type),
        (is_signed, held): (bool, bool),
        (phis, step_of, first): (&[InstId], &[InstId], &[Value]),
        (stepped, address, guarded_blocks): (&mut [Value], &mut [Value], &mut Vec<BlockId>),
        (test_load, cursor): (InstId, GroupCursor),
    ) -> Result<GroupCursor, BadAlloc> {
        let GroupCursor {
            mut current,
            mut g,
            mut finish,
            mut group_end,
        } = cursor;
        for pass in 0..s.passes {
            if pass != 0 {
                let body = &*self.c.body;
                for k in 0..phis.len() {
                    self.map[r!(body, instructions, phis[k]).result as usize] = stepped[k];
                }
            }
            let mut merge = kNoId;
            for &b in &s.chain {
                let mut i = r!(self.body(), blocks, b).first;
                while i != kNoId {
                    let body = self.body();
                    let mut inst = r!(body, instructions, i);
                    if inst.op != Opcode::Phi && i != s.compare && i != r!(body, blocks, b).last {
                        if pass == 0 && i == test_load {
                            let any = crate::compat::cpp_try!(self.nonzero_words(
                                current,
                                &mut g,
                                self.mapped(inst.ops[0]),
                                s.passes
                            ));
                            let mut step = make_instruction(Opcode::Binary, r#type);
                            step.sub = BinaryOp::Add.0;
                            step.ops[0] = first[0];
                            step.ops[1] = crate::compat::cpp_try!(integer_value(
                                self.body_mut(),
                                integer_literal(i64::from(s.passes))
                            ));
                            group_end = crate::compat::cpp_try!(
                                self.emit(current, &mut g, step, r#type, false)
                            );
                            let body = self.body_mut();
                            let fallback = crate::compat::cpp_try!(append_block(
                                body,
                                BlockKind::UnrolledGroup
                            ));
                            finish = crate::compat::cpp_try!(append_block(
                                body,
                                BlockKind::UnrolledGroup
                            ));
                            crate::compat::cpp_try!(vector::push(guarded_blocks, fallback));
                            crate::compat::cpp_try!(self.emit(
                                current,
                                &mut g,
                                Self::group_branch(none, any, fallback, finish),
                                none,
                                false
                            ));
                            current = fallback;
                            g = kNoId;
                        }
                        let mut k = 0;
                        let mut by = 0i64;
                        while k < phis.len() && step_of[k] != i {
                            k += 1;
                        }
                        if k < phis.len() {
                            let of = if inst.op == Opcode::Index {
                                i64
                            } else {
                                inst.r#type
                            };
                            let body = self.body_mut();
                            let by = normalize_integer(of, r!(body, literals, inst.ops[1].index));
                            inst.ops[0] = first[k];
                            inst.ops[1] = crate::compat::cpp_try!(integer_value(
                                body,
                                normalize_integer(
                                    of,
                                    integer_literal(by.low.wrapping_mul((pass + 1) as u64) as i64)
                                )
                            ));
                            if held && inst.result == s.next.index {
                                inst.flags |= IF_NO_WRAP.0;
                            }
                        } else if pass != 0
                            && b != s.conditional
                            && self.by_induction(
                                s,
                                (phis, step_of),
                                (is_signed, held),
                                &inst,
                                &mut by,
                            )
                        {
                            inst.ops[0] = address[inst.result as usize];
                            inst.ops[1] = crate::compat::cpp_try!(integer_value(
                                self.body_mut(),
                                normalize_integer(
                                    i64,
                                    integer_literal(by.wrapping_mul(pass as i64))
                                )
                            ));
                        } else {
                            for o in 0..3 {
                                inst.ops[o] = self.mapped(inst.ops[o]);
                            }
                        }
                        let result = inst.result;
                        let of = if result == kNoId {
                            none
                        } else {
                            r!(self.body(), temps, result).r#type
                        };
                        let copy =
                            crate::compat::cpp_try!(self.emit(current, &mut g, inst, of, true));
                        if result != kNoId {
                            self.map[result as usize] = copy;
                        }
                        if pass == 0 && inst.op == Opcode::Index {
                            address[result as usize] = copy;
                        }
                    }
                    i = r!(self.body(), instructions, i).next;
                }
                if s.conditional != kNoId && b == s.header {
                    let body = self.body_mut();
                    let test = r!(body, instructions, r!(body, blocks, b).last);
                    let on_true = test.ops[1].index == s.conditional;
                    let arm = crate::compat::cpp_try!(append_block(body, BlockKind::UnrolledGroup));
                    merge = crate::compat::cpp_try!(append_block(body, BlockKind::UnrolledGroup));
                    crate::compat::cpp_try!(vector::push(guarded_blocks, arm));
                    crate::compat::cpp_try!(vector::push(guarded_blocks, merge));
                    crate::compat::cpp_try!(self.emit(
                        current,
                        &mut g,
                        Self::group_branch(
                            none,
                            self.mapped(test.ops[0]),
                            if on_true { arm } else { merge },
                            if on_true { merge } else { arm }
                        ),
                        none,
                        false,
                    ));
                    current = arm;
                    g = kNoId;
                } else if b == s.conditional {
                    crate::compat::cpp_try!(self.emit(
                        current,
                        &mut g,
                        Self::group_jump(none, merge),
                        none,
                        false
                    ));
                    current = merge;
                    g = kNoId;
                }
            }
            let body = self.body();
            for k in 0..phis.len() {
                stepped[k] = self.mapped(phi_incoming(
                    body,
                    &r!(body, instructions, phis[k]),
                    s.latch,
                ));
            }
        }

        Ok(GroupCursor {
            current,
            g,
            finish,
            group_end,
        })
    }

    fn by_induction(
        &self,
        s: &Shape,
        (phis, step_of): (&[InstId], &[InstId]),
        (is_signed, held): (bool, bool),
        inst: &Instruction,
        by: &mut i64,
    ) -> bool {
        let body = self.body();
        let made_here = |v: Value| {
            let def = if v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                r!(body, temps, v.index).def
            } else {
                kNoId
            };
            if def != kNoId
                && (def as usize) < self.block_of.len()
                && self.member[self.block_of[def as usize] as usize] != 0
            {
                def
            } else {
                kNoId
            }
        };
        if inst.op != Opcode::Index
            || made_here(inst.ops[0]) != kNoId
            || made_here(inst.ops[1]) == kNoId
        {
            return false;
        }
        let mut counter = inst.ops[1];
        let mut def = r!(body, instructions, made_here(counter));
        let mut scale = 1i64;
        if def.op == Opcode::Binary
            && def.r#type.is_integer()
            && super::lowir_types_h::integer_bits(def.r#type.kind()) == 64
            && def.ops[1].is(ValueKind::Integer)
            && made_here(def.ops[0]) != kNoId
        {
            let literal = r!(body, literals, def.ops[1].index).low;
            let op = BinaryOp(def.sub);
            if !(op == BinaryOp::Mul && literal != 0 && literal <= 4096)
                && !(op == BinaryOp::Shl && literal <= 12)
            {
                return false;
            }
            scale = if op == BinaryOp::Mul {
                literal
            } else {
                1u64 << literal
            } as i64;
            counter = def.ops[0];
            def = r!(body, instructions, made_here(counter));
        }
        let extended = def.op == Opcode::Convert
            && def.r#type.kind() == TypeKind::I64
            && ConvertOp(def.sub)
                == if is_signed {
                    ConvertOp::SExt
                } else {
                    ConvertOp::ZExt
                };
        if extended {
            counter = def.ops[0];
        }
        for k in 0..phis.len() {
            let phi = r!(body, instructions, phis[k]);
            if !counter.is(ValueKind::Temp) || phi.result != counter.index || step_of[k] == kNoId {
                continue;
            }
            let step = r!(body, instructions, step_of[k]);
            let bits = if phi.r#type.is_integer() {
                super::lowir_types_h::integer_bits(phi.r#type.kind())
            } else {
                0
            };
            if step.op != Opcode::Binary
                || if extended {
                    !held || phi.result != s.iv || bits < 32
                } else {
                    bits != 64
                }
            {
                return false;
            }
            *by = (r!(body, literals, step.ops[1].index).low << (64 - bits)) as i64 >> (64 - bits);
            *by = (if BinaryOp(step.sub) == BinaryOp::Sub {
                by.wrapping_neg()
            } else {
                *by
            })
            .wrapping_mul(scale);
            return true;
        }
        false
    }

    fn start_group(
        &mut self,
        s: &Shape,
        (r#type, pointer, word, i64, none): (Type, bool, Type, Type, Type),
        ordered: bool,
    ) -> Result<GroupEntry, BadAlloc> {
        let body = &*self.c.body;
        let literal = move |body: &mut FunctionBody, v: i64| {
            integer_value(body, normalize_integer(word, integer_literal(v)))
        };
        let binary = |op: BinaryOp, a: Value, b: Value| {
            let mut inst = make_instruction(Opcode::Binary, word);
            inst.sub = op.0;
            inst.ops[0] = a;
            inst.ops[1] = b;
            inst
        };
        let zero = s.init.is(ValueKind::Integer)
            && r!(body, literals, s.init.index).low == 0
            && r!(body, literals, s.init.index).high == 0
            && s.step > 0;
        let guarded = ordered && !zero;
        let body = self.body_mut();
        let sized = if guarded {
            crate::compat::cpp_try!(append_block(body, BlockKind::LoopPreheader))
        } else {
            s.pre
        };
        let enter = crate::compat::cpp_try!(append_block(body, BlockKind::LoopPreheader));
        let group = crate::compat::cpp_try!(append_block(body, BlockKind::UnrolledGroup));
        let left = if s.bottom {
            crate::compat::cpp_try!(append_block(body, BlockKind::LoopExit))
        } else {
            kNoId
        };
        let tail = crate::compat::cpp_try!(append_block(body, BlockKind::WideTail));
        let out = if s.bottom { left } else { group };
        let mut at = previous_in_block(body, s.pre, r!(body, blocks, s.pre).last);
        let from = crate::compat::cpp_try!(self.emit_group_word(
            s,
            (r#type, pointer, word, i64),
            s.pre,
            &mut at,
            s.init
        ));
        let mut to = if pointer {
            crate::compat::cpp_try!(self.emit_group_word(
                s,
                (r#type, pointer, word, i64),
                s.pre,
                &mut at,
                s.bound
            ))
        } else {
            s.bound
        };
        if guarded {
            let runs = crate::compat::cpp_try!(self.emit(
                s.pre,
                &mut at,
                Self::group_compare(word, s.stays, from, to),
                i64,
                false
            ));
            let body = &mut *self.c.body;
            w!(body, instructions, r!(body, blocks, s.pre).last) =
                Self::group_branch(none, runs, sized, tail);
            w!(body, instructions, r!(body, blocks, s.pre).last).location = self.location;
            at = kNoId;
        }
        if s.bottom && !s.stepped {
            let step = crate::compat::cpp_try!(literal(self.body_mut(), s.step));
            to = crate::compat::cpp_try!(self.emit(
                sized,
                &mut at,
                binary(BinaryOp::Add, to, step),
                word,
                false
            ));
        }
        let stride = (if s.step < 0 { -s.step } else { s.step }) as u64 * s.passes as u64;
        let distance = crate::compat::cpp_try!(self.emit(
            sized,
            &mut at,
            if s.step > 0 {
                binary(BinaryOp::Sub, to, from)
            } else {
                binary(BinaryOp::Sub, from, to)
            },
            word,
            false
        ));
        let mask = crate::compat::cpp_try!(literal(self.body_mut(), -(stride as i64)));
        let range = crate::compat::cpp_try!(self.emit(
            sized,
            &mut at,
            binary(BinaryOp::And, distance, mask),
            word,
            false
        ));
        let some = if s.stays == ComparePredicate::Lt {
            ComparePredicate::Gt
        } else {
            ComparePredicate::Ne
        };
        let zero_value = crate::compat::cpp_try!(literal(self.body_mut(), 0));
        let any = crate::compat::cpp_try!(self.emit(
            sized,
            &mut at,
            Self::group_compare(word, some, range, zero_value),
            i64,
            false
        ));
        if guarded {
            crate::compat::cpp_try!(self.emit(
                sized,
                &mut at,
                Self::group_branch(none, any, enter, tail),
                none,
                false
            ));
        } else {
            let body = &mut *self.c.body;
            w!(body, instructions, r!(body, blocks, s.pre).last) =
                Self::group_branch(none, any, enter, tail);
            w!(body, instructions, r!(body, blocks, s.pre).last).location = self.location;
        }
        let mut e = kNoId;
        let stop = crate::compat::cpp_try!(self.emit(
            enter,
            &mut e,
            binary(
                if s.step > 0 {
                    BinaryOp::Add
                } else {
                    BinaryOp::Sub
                },
                from,
                range
            ),
            word,
            false
        ));
        crate::compat::cpp_try!(self.emit(
            enter,
            &mut e,
            Self::group_jump(none, group),
            none,
            false
        ));

        Ok(GroupEntry {
            zero,
            guarded,
            sized,
            enter,
            group,
            left,
            tail,
            out,
            stop,
        })
    }

    fn emit_group_word(
        &mut self,
        s: &Shape,
        (r#type, pointer, word, i64): (Type, bool, Type, Type),
        b: BlockId,
        after: &mut InstId,
        v: Value,
    ) -> Result<Value, BadAlloc> {
        if pointer {
            let mut copy = make_instruction(Opcode::Copy, i64);
            copy.ops[0] = v;
            return self.emit(b, after, copy, i64, false);
        }
        if !s.narrowed {
            return Ok(v);
        }
        if v.is(ValueKind::Integer) {
            let body = self.body_mut();
            let bits = normalize_integer(word, r!(body, literals, v.index));
            return integer_value(body, bits);
        }
        let mut narrow = make_instruction(Opcode::Convert, word);
        narrow.sub = ConvertOp::Trunc.0;
        narrow.ops[0] = v;
        set_convert_source_type(&mut narrow, r#type);
        self.emit(b, after, narrow, word, false)
    }

    fn group_jump(none: Type, to: BlockId) -> Instruction {
        let mut inst = make_instruction(Opcode::Jump, none);
        inst.ops[0] = Value::block(to);
        inst
    }

    fn group_branch(none: Type, on: Value, yes: BlockId, no: BlockId) -> Instruction {
        let mut inst = make_instruction(Opcode::Branch, none);
        inst.ops[0] = on;
        inst.ops[1] = Value::block(yes);
        inst.ops[2] = Value::block(no);
        inst
    }

    fn group_compare(word: Type, pred: ComparePredicate, a: Value, b: Value) -> Instruction {
        let mut inst = make_instruction(Opcode::Compare, word);
        inst.sub = pred.0;
        inst.ops[0] = a;
        inst.ops[1] = b;
        inst
    }

    fn join_exit(&mut self, s: &Shape, left: BlockId) -> Result<(), BadAlloc> {
        // Instructions are copied before growth; maps/pairs own separate
        // allocations. Each body borrow ends before a method call on the pass.
        {
            let none = Type::scalar(TypeKind::Void);
            let mut x = kNoId;
            let mut on = self.mapped(s.truth);
            if s.compare != kNoId {
                let mut test = r!(self.body(), instructions, s.compare);
                for k in 0..2 {
                    test.ops[k] = self.mapped(test.ops[k]);
                }
                let of = r!(self.body(), temps, test.result).r#type;
                on = crate::compat::cpp_try!(self.emit(left, &mut x, test, of, false));
            }
            let body = self.body();
            let mut leave = r!(body, instructions, r!(body, blocks, s.latch).last);
            let tail = r!(body, instructions, r!(body, blocks, s.pre).last).ops[2].index;
            leave.ops[0] = on;
            for k in 1..3 {
                if leave.ops[k].index == s.header {
                    leave.ops[k] = Value::block(tail);
                }
            }
            crate::compat::cpp_try!(self.emit(left, &mut x, leave, none, false));
            let mut i = r!(self.body(), blocks, s.exit).first;
            while i != kNoId && r!(self.body(), instructions, i).op == Opcode::Phi {
                let body = self.body();
                let phi = r!(body, instructions, i);
                let mut pairs = crate::compat::cpp_try!(sequence::copy(
                    &body.operands
                        [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize]
                ));
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(left)));
                crate::compat::cpp_try!(vector::push(
                    &mut pairs,
                    self.mapped(phi_incoming(body, &phi, s.latch))
                ));
                let body = self.body_mut();
                let appended = append_operands(body, &pairs, pairs.len() as u32);
                let extra = crate::compat::cpp_try!(appended);
                w!(body, instructions, i).extra_first = extra;
                w!(body, instructions, i).extra_count = pairs.len() as u32;
                i = r!(body, instructions, i).next;
            }
            let body = self.body();
            let mut read = Vec::new();
            for &b in &s.chain {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.result != kNoId && self.escapes[inst.result as usize] != 0 {
                        crate::compat::cpp_try!(vector::push(&mut read, inst.result));
                    }
                    i = inst.next;
                }
            }
            if read.is_empty() {
                return Ok(());
            }
            let mut through = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut through,
                body.temps.len(),
                Value::none()
            ));
            let mut joins = Vec::new();
            let body = &mut *self.c.body;
            for &v in &read {
                let of = r!(body, temps, v).r#type;
                let inst = make_instruction(Opcode::Phi, of);
                let appended = append_instruction(body, inst);
                let id = crate::compat::cpp_try!(appended);
                let temp = crate::compat::cpp_try!(append_temp(body, of, id));
                w!(body, instructions, id).result = temp;
                w!(body, instructions, id).location = self.location;
                through[v as usize] = Value::temp(temp);
                crate::compat::cpp_try!(vector::push(&mut joins, id));
            }
            let outside =
                |b: BlockId| (b as usize) >= self.member.len() || self.member[b as usize] == 0;
            let replaced = |v: &mut Value| {
                if v.is(ValueKind::Temp)
                    && (v.index as usize) < through.len()
                    && !through[v.index as usize].is(ValueKind::None)
                {
                    *v = through[v.index as usize];
                }
            };
            for &b in &body.layout {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op != Opcode::Phi {
                        if outside(b) {
                            for k in 0..3 {
                                replaced(&mut w!(body, instructions, i).ops[k]);
                            }
                            for k in 0..inst.extra_count {
                                replaced(&mut w!(body, operands, inst.extra_first + k));
                            }
                        }
                    } else {
                        for k in (1..inst.extra_count).step_by(2) {
                            if outside(r!(body, operands, inst.extra_first + k - 1).index) {
                                replaced(&mut w!(body, operands, inst.extra_first + k));
                            }
                        }
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            let cfg = &self.c.cfg;
            let mut after = kNoId;
            for k in 0..read.len() {
                let mut pairs = Vec::new();
                for p in r!(cfg, pred_first, s.exit)..r!(cfg, pred_first, s.exit + 1) {
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        Value::block(r!(cfg, preds, p))
                    ));
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        if r!(cfg, preds, p) == s.latch {
                            Value::temp(read[k])
                        } else {
                            through[read[k] as usize]
                        }
                    ));
                }
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(left)));
                crate::compat::cpp_try!(vector::push(
                    &mut pairs,
                    self.mapped(Value::temp(read[k]))
                ));
                let body = &mut *self.c.body;
                let appended = append_operands(body, &pairs, pairs.len() as u32);
                let extra = crate::compat::cpp_try!(appended);
                w!(body, instructions, joins[k]).extra_first = extra;
                w!(body, instructions, joins[k]).extra_count = pairs.len() as u32;
                insert_after(body, s.exit, after, joins[k]);
                after = joins[k];
            }
            Ok(())
        }
    }
}
const kFoldDepth: u32 = 6;

const EMPTY_CONSTANT: Constant = Constant {
    kind: ValueKind::None,
    float_kind: TypeKind::Void,
    bits: Literal { low: 0, high: 0 },
};

pub static UNROLL_SHORT_LOOPS: PassFunction = PassFunction {
    run: unroll_short_loops,
};

const kPassDepth: u32 = 8;
const kFinalInstructions: u32 = 8;
fn pass_constant(
    c: &FunctionContext,
    forest: &LoopForest,
    lp: u32,
    v: Value,
    pass: u32,
    depth: u32,
    out: &mut Constant,
) -> Result<bool, BadAlloc> {
    {
        let body = &*c.body;
        if literal_constant(body, v, out) {
            return Ok(true);
        }
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count || depth == 0 {
            return Ok(false);
        }
        let def = body.temps[v.index as usize].def;
        if def == kNoId
            || (def as usize) >= c.block_of.len()
            || c.block_of[def as usize] == kNoId
            || !in_loop(forest, lp, c.block_of[def as usize])
        {
            return Ok(false);
        }
        let l = &forest.loops[lp as usize];
        let inst = &body.instructions[def as usize];
        if inst.op == Opcode::Phi {
            if c.block_of[def as usize] != l.header || inst.extra_count != 4 {
                return Ok(false);
            }
            let input = phi_incoming(body, inst, l.latches[0]);
            let mut k = 0;
            while k < 4 && pass == 0 {
                if body.operands[(inst.extra_first + k) as usize].index != l.latches[0] {
                    return Ok(literal_constant(
                        body,
                        body.operands[(inst.extra_first + k + 1) as usize],
                        out,
                    ));
                }
                k += 2;
            }
            return Ok(pass == 1
                && !input.is(ValueKind::None)
                && crate::compat::cpp_try!(pass_constant(
                    c,
                    forest,
                    lp,
                    input,
                    0,
                    depth - 1,
                    out
                )));
        }
        let mut a = EMPTY_CONSTANT;
        let mut b = EMPTY_CONSTANT;
        let unary =
            inst.op == Opcode::Unary || inst.op == Opcode::Convert || inst.op == Opcode::Copy;
        if !(unary || inst.op == Opcode::Compare || inst.op == Opcode::Binary)
            || !crate::compat::cpp_try!(pass_constant(
                c,
                forest,
                lp,
                inst.ops[0],
                pass,
                depth - 1,
                &mut a
            ))
            || (!unary
                && !crate::compat::cpp_try!(pass_constant(
                    c,
                    forest,
                    lp,
                    inst.ops[1],
                    pass,
                    depth - 1,
                    &mut b
                )))
        {
            return Ok(false);
        }
        fold_instruction(inst, &a, &b, out)
    }
}
fn pass_stays(
    c: &FunctionContext,
    forest: &LoopForest,
    lp: u32,
    pass: u32,
    stay: &mut bool,
) -> Result<bool, BadAlloc> {
    {
        let body = &*c.body;
        let test = &body.instructions
            [body.blocks[forest.loops[lp as usize].header as usize].last as usize];
        let mut value = EMPTY_CONSTANT;
        if !crate::compat::cpp_try!(pass_constant(
            c,
            forest,
            lp,
            test.ops[0],
            pass,
            kPassDepth,
            &mut value
        )) || value.kind != ValueKind::Integer
        {
            return Ok(false);
        }
        *stay = ((value.bits.low | value.bits.high) != 0) == in_loop(forest, lp, test.ops[1].index);
        Ok(true)
    }
}
pub fn straighten_single_pass_loop(
    c: &mut FunctionContext,
    forest: &LoopForest,
    lp: u32,
) -> Result<bool, BadAlloc> {
    // Only copied instructions/IDs cross fallible appends. The CFG stays
    // read-only. Operand/successor callbacks access their current slot only
    // and do not allocate or retain references.
    {
        let cfg = &c.cfg;
        let l = &forest.loops[lp as usize];
        let header = l.header;
        let test = r!(c.body, blocks, header).last;
        if l.latches.len() != 1
            || l.latches[0] == header
            || cfg.pred_count(header) != 2
            || (cfg.flags[header as usize] & (BF_HANDLER | BF_EH)) != 0
            || r!(c.body, instructions, test).op != Opcode::Branch
        {
            return Ok(false);
        }
        let latch = l.latches[0];
        let first_stays = in_loop(forest, lp, r!(c.body, instructions, test).ops[1].index);
        let mut stay = false;
        if first_stays == in_loop(forest, lp, r!(c.body, instructions, test).ops[2].index)
            || !crate::compat::cpp_try!(pass_stays(c, forest, lp, 0, &mut stay))
            || !stay
            || !crate::compat::cpp_try!(pass_stays(c, forest, lp, 1, &mut stay))
            || stay
        {
            return Ok(false);
        }
        let body = &mut *c.body;
        let inside = r!(body, instructions, test).ops[if first_stays { 1 } else { 2 }].index;
        let exit = r!(body, instructions, test).ops[if first_stays { 2 } else { 1 }].index;
        let mut final_value = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut final_value,
            body.temps.len(),
            Value::none()
        ));
        let mut count = 0u32;
        let mut i = r!(body, blocks, header).first;
        while i != test {
            let inst = r!(body, instructions, i);
            if inst.op == Opcode::Phi {
                final_value[inst.result as usize] = phi_incoming(body, &inst, latch);
            } else {
                count += 1;
                if count > kFinalInstructions
                    || inst.result == kNoId
                    || !is_pure(&inst)
                    || inst.extra_count != 0
                {
                    return Ok(false);
                }
                final_value[inst.result as usize] = Value::temp(inst.result);
            }
            i = inst.next;
        }
        let alone = cfg.pred_count(exit) == 1;
        let mut reached = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut reached, body.blocks.len(), 0u8));
        let mut work = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut work, 1, exit));
        reached[exit as usize] = 1;
        while let Some(b) = work.pop() {
            for k in cfg.succ.offsets()[b as usize]..cfg.succ.offsets()[b as usize + 1] {
                if reached[cfg.succ.targets()[k as usize] as usize] == 0 {
                    reached[cfg.succ.targets()[k as usize] as usize] = 1;
                    crate::compat::cpp_try!(vector::push(
                        &mut work,
                        cfg.succ.targets()[k as usize]
                    ));
                }
            }
        }
        let reads = |at: BlockId| -> u32 {
            if at == header || (alone && cfg.reachable(at) && cfg.dominates(exit, at)) {
                return 1;
            }
            if in_loop(forest, lp, at) || reached[at as usize] == 0 {
                0
            } else {
                2
            }
        };
        // The layout is walked by index, as nothing here changes it, so no
        // borrow of it spans the operand walk's whole-body identity.
        let visit = move |body: &mut FunctionBody, apply: bool, final_value: &[Value]| {
            for bi in 0..body.layout.len() {
                let b = body.layout[bi];
                let mut i = if in_loop(forest, lp, b) {
                    kNoId
                } else {
                    r!(body, blocks, b).first
                };
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    let mut mixed = false;
                    let mut k = 1;
                    while k < inst.extra_count && inst.op == Opcode::Phi {
                        let v = r!(body, operands, inst.extra_first + k);
                        if v.is(ValueKind::Temp)
                            && !final_value[v.index as usize].is(ValueKind::None)
                        {
                            let kind = reads(r!(body, operands, inst.extra_first + k - 1).index);
                            mixed = mixed || kind == 2;
                            if apply && kind == 1 {
                                w!(body, operands, inst.extra_first + k) =
                                    final_value[v.index as usize];
                            }
                        }
                        k += 2;
                    }
                    if inst.op != Opcode::Phi {
                        for_each_operand_mut(
                            &mut body.operands,
                            &mut body.instructions[i as usize],
                            |v| {
                                if !(*v).is(ValueKind::Temp)
                                    || final_value[v.index as usize].is(ValueKind::None)
                                {
                                    return Ok::<(), std::convert::Infallible>(());
                                }
                                mixed = mixed || reads(b) == 2;
                                if apply && reads(b) == 1 {
                                    *v = final_value[v.index as usize];
                                }
                                Ok(())
                            },
                        )
                        .unwrap();
                    }
                    if mixed {
                        return false;
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            true
        };
        if !visit(body, false, &final_value) {
            return Ok(false);
        }
        let final_block = crate::compat::cpp_try!(append_block(body, BlockKind::Plain));
        let mut i = r!(body, blocks, header).first;
        while i != test {
            let mut inst = r!(body, instructions, i);
            if inst.op != Opcode::Phi {
                for v in &mut inst.ops {
                    if v.is(ValueKind::Temp) && !final_value[v.index as usize].is(ValueKind::None) {
                        *v = final_value[v.index as usize];
                    }
                }
                let result = inst.result;
                let appended = append_copy(body, ArgumentFactsSource::SameBody, i, &inst);
                let id = crate::compat::cpp_try!(appended);
                let r#type = r!(body, temps, result).r#type;
                let fresh = crate::compat::cpp_try!(append_temp(body, r#type, id));
                w!(body, instructions, id).result = fresh;
                crate::compat::cpp_try!(vector::resize(
                    &mut final_value,
                    body.temps.len(),
                    Value::none()
                ));
                final_value[result as usize] = Value::temp(fresh);
                let last = r!(body, blocks, final_block).last;
                insert_after(body, final_block, last, id);
            }
            i = r!(body, instructions, i).next;
        }
        let mut leave = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        leave.ops[0] = Value::block(exit);
        let appended = append_instruction(body, leave);
        let id = crate::compat::cpp_try!(appended);
        let last = r!(body, blocks, final_block).last;
        insert_after(body, final_block, last, id);
        visit(body, true, &final_value);
        rename_phi_incoming(body, exit, header, final_block);
        let latch_last = r!(body, blocks, latch).last;
        redirect_successors(body, latch_last, header, final_block);
        remove_phi_incoming(body, header, latch);
        let branch = &mut w!(body, instructions, test);
        branch.op = Opcode::Jump;
        branch.sub = 0;
        branch.flags = 0;
        branch.r#type = Type::scalar(TypeKind::Void);
        branch.ops[0] = Value::block(inside);
        branch.ops[1] = Value::none();
        branch.ops[2] = Value::none();
        for k in 0..body.layout.len() {
            if body.layout[k] == latch {
                crate::compat::cpp_try!(vector::insert_fill(
                    &mut body.layout,
                    k + 1,
                    1,
                    final_block
                ));
                break;
            }
        }
        let mut i = r!(body, blocks, header).first;
        while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
            let next = r!(body, instructions, i).next;
            let result = r!(body, instructions, i).result;
            let entering = r!(body, operands, r!(body, instructions, i).extra_first + 1);
            unlink_after(body, header, kNoId, i);
            replace_all_uses(body, result, entering);
            i = next;
        }
        Ok(true)
    }
}

fn dispatch_unroll(
    body: &mut FunctionBody,
    l: &Loop,
    guard: &CountedUnrollGuard,
    trips: i64,
    fast: BlockId,
) -> Result<(), BadAlloc> {
    let end = body.blocks[l.preheader as usize].last;
    let location = body.instructions[end as usize].location;
    let mut prev = previous_in_block(body, l.preheader, end);
    let i32 = Type::scalar(TypeKind::I32);
    let i64 = Type::scalar(TypeKind::I64);
    let emit = |body: &mut FunctionBody, mut inst: Instruction, ty: Type, prev: &mut InstId| {
        inst.location = location;
        let appended = append_instruction(body, inst);
        let id = crate::compat::cpp_try!(appended);
        let result = crate::compat::cpp_try!(append_temp(body, ty, id));
        body.instructions[id as usize].result = result;
        insert_after(body, l.preheader, *prev, id);
        *prev = id;
        Ok(Value::temp(result))
    };
    let extend = |body: &mut FunctionBody, v: Value, prev: &mut InstId| {
        let mut inst = make_instruction(Opcode::Convert, i64);
        inst.sub = ConvertOp::SExt.0;
        set_convert_source_type(&mut inst, i32);
        inst.ops[0] = v;
        emit(body, inst, i64, prev)
    };
    let mut add = make_instruction(Opcode::Binary, i64);
    add.sub = BinaryOp::Add.0;
    add.ops[0] = crate::compat::cpp_try!(extend(body, guard.start, &mut prev));
    add.ops[1] = crate::compat::cpp_try!(integer_value(body, integer_literal(trips - 1)));
    let mut cmp = make_instruction(Opcode::Compare, i64);
    cmp.sub = ComparePredicate::Lt.0;
    cmp.ops[0] = crate::compat::cpp_try!(emit(body, add, i64, &mut prev));
    cmp.ops[1] = crate::compat::cpp_try!(extend(body, guard.bound, &mut prev));
    let full = crate::compat::cpp_try!(emit(body, cmp, i64, &mut prev));
    let mut dispatch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
    dispatch.location = location;
    dispatch.ops[0] = full;
    dispatch.ops[1] = Value::block(fast);
    dispatch.ops[2] = Value::block(l.header);
    body.instructions[end as usize] = dispatch;

    let header_end = body.blocks[l.header as usize].last;
    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
    jump.location = body.instructions[header_end as usize].location;
    jump.ops[0] = Value::block(guard.block);
    body.instructions[header_end as usize] = jump;
    remove_phi_incoming(body, guard.exit, l.header);
    Ok(())
}

/// Clone the counted loop using the body, CFG and stats lent by the context.
/// The loop and member maps describe the original CFG.
pub fn clone_counted_loop(
    context: &mut FunctionContext,
    l: &Loop,
    trips: i64,
    member: &[u8],
    owned: &[u8],
    guard: &CountedUnrollGuard,
    exact_header: bool,
) -> Result<(), BadAlloc> {
    let body = &mut *context.body;
    let cfg = &context.cfg;
    let versioned = guard.block != kNoId;
    let header = l.header;
    let pre = l.preheader;
    // Only Copy records and indices cross growth; the successor callback edits
    // one slot at a time and does not grow or reborrow the body.
    {
        let mut order = Vec::new();
        for &b in &cfg.rpo {
            if member[b as usize] != 0 || owned[b as usize] != 0 {
                crate::compat::cpp_try!(vector::push(&mut order, b));
            }
        }
        let mut blocks = Vec::<Vec<BlockId>>::new();
        crate::compat::cpp_try!(
            blocks
                .try_reserve_exact(trips as usize + 1)
                .map_err(|_| BadAlloc)
        );
        blocks.resize_with(trips as usize + 1, Vec::new);
        let mut map = {
            let mut v = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut v, body.temps.len(), Value::none(),));
            v
        };
        let phis = map_unrolled_phis(body, l, header, &mut map)?;
        let mapped = |v: Value, map: &[Value]| {
            if v.is(ValueKind::Temp)
                && (v.index as usize) < map.len()
                && !map[v.index as usize].is(ValueKind::None)
            {
                map[v.index as usize]
            } else {
                v
            }
        };
        let mut copied = Vec::new();
        crate::compat::cpp_try!(copy_unrolled_blocks(
            body,
            trips,
            header,
            member,
            owned,
            &mut blocks,
            &mut copied
        ));
        let dead = crate::compat::cpp_try!(append_block(body, BlockKind::Dead));
        let inst = make_instruction(Opcode::Unreachable, Type::scalar(TypeKind::Void));
        let appended = append_instruction(body, inst);
        let id = crate::compat::cpp_try!(appended);
        insert_after(body, dead, kNoId, id);
        crate::compat::cpp_try!(vector::push(&mut copied, dead));
        let mut exit_pairs = Vec::<Vec<Value>>::new();
        crate::compat::cpp_try!(
            exit_pairs
                .try_reserve_exact(body.blocks.len())
                .map_err(|_| BadAlloc)
        );
        exit_pairs.resize_with(body.blocks.len(), Vec::new);
        let mut exit_blocks = Vec::new();
        let mut late = Vec::new();
        for pass in 0..=trips {
            let mine = &blocks[pass as usize];
            let target = |t: BlockId| {
                if t == header {
                    return if pass < trips {
                        blocks[pass as usize + 1][header as usize]
                    } else {
                        dead
                    };
                }
                if member[t as usize] != 0 || owned[t as usize] != 0 {
                    return if mine[t as usize] != kNoId {
                        mine[t as usize]
                    } else {
                        dead
                    };
                }
                t
            };
            late.clear();
            for &b in &order {
                if mine[b as usize] == kNoId {
                    continue;
                }
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let mut inst = r!(body, instructions, i);
                    if !(inst.op == Opcode::Phi && b == header) {
                        if versioned && b == guard.block && inst.op == Opcode::Branch {
                            inst.ops[0] =
                                crate::compat::cpp_try!(integer_value(body, integer_literal(1)));
                        }
                        // A proved header test visits its exit only on the
                        // final copy. Leave other exits and effects in order.
                        if exact_header && b == header && inst.op == Opcode::Branch {
                            let in_loop = member[inst.ops[1].index as usize] != 0;
                            let take = in_loop == (pass < trips);
                            inst.ops[0] = crate::compat::cpp_try!(integer_value(
                                body,
                                integer_literal(if take { 1 } else { 0 })
                            ));
                        }
                        let phi = inst.op == Opcode::Phi;
                        for v in &mut inst.ops {
                            *v = if v.is(ValueKind::Block) {
                                Value::block(target(v.index))
                            } else {
                                mapped(*v, &map)
                            };
                        }
                        let mut extra = Vec::new();
                        for k in 0..inst.extra_count {
                            let v = r!(body, operands, inst.extra_first + k);
                            crate::compat::cpp_try!(vector::push(
                                &mut extra,
                                if v.is(ValueKind::Block) {
                                    Value::block(if inst.op == Opcode::Phi {
                                        mine[v.index as usize]
                                    } else {
                                        target(v.index)
                                    })
                                } else if phi {
                                    v
                                } else {
                                    mapped(v, &map)
                                },
                            ));
                        }
                        inst.extra_first = if inst.extra_count != 0 {
                            let appended = append_operands(body, &extra, inst.extra_count);
                            crate::compat::cpp_try!(appended)
                        } else {
                            0
                        };
                        let old_result = inst.result;
                        let appended = append_copy(body, ArgumentFactsSource::SameBody, i, &inst);
                        let id = crate::compat::cpp_try!(appended);
                        if phi {
                            crate::compat::cpp_try!(vector::push(&mut late, id));
                        }
                        if old_result != kNoId {
                            let ty = r!(body, temps, old_result).r#type;
                            let fresh = crate::compat::cpp_try!(append_temp(body, ty, id,));
                            w!(body, instructions, id).result = fresh;
                            crate::compat::cpp_try!(vector::resize(
                                &mut map,
                                body.temps.len(),
                                Value::none(),
                            ));
                            map[old_result as usize] = Value::temp(fresh);
                        }
                        let last = r!(body, blocks, mine[b as usize]).last;
                        insert_after(body, mine[b as usize], last, id);
                    }
                    i = r!(body, instructions, i).next;
                }
                if member[b as usize] == 0 {
                    continue;
                }
                for edge in r!(cfg, succ_first, b)..r!(cfg, succ_first, b + 1) {
                    let t = r!(cfg, succs, edge);
                    if member[t as usize] != 0 || owned[t as usize] != 0 {
                        continue;
                    }
                    let mut i = r!(body, blocks, t).first;
                    while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                        if exit_pairs[t as usize].is_empty() {
                            crate::compat::cpp_try!(vector::push(&mut exit_blocks, t));
                        }
                        crate::compat::cpp_try!(vector::push(
                            &mut exit_pairs[t as usize],
                            Value::make(ValueKind::Integer, i),
                        ));
                        crate::compat::cpp_try!(vector::push(
                            &mut exit_pairs[t as usize],
                            Value::block(mine[b as usize]),
                        ));
                        crate::compat::cpp_try!(vector::push(
                            &mut exit_pairs[t as usize],
                            mapped(phi_incoming(body, &r!(body, instructions, i), b), &map),
                        ));
                        i = r!(body, instructions, i).next;
                    }
                }
            }
            for &id in &late {
                let phi = r!(body, instructions, id);
                for k in (1..phi.extra_count).step_by(2) {
                    let value = r!(body, operands, phi.extra_first + k);
                    w!(body, operands, phi.extra_first + k) = mapped(value, &map);
                }
            }
            let mut next = Vec::new();
            for p in &phis {
                crate::compat::cpp_try!(vector::push(&mut next, mapped(p.1, &map)));
            }
            if pass < trips {
                for k in 0..phis.len() {
                    map[phis[k].0 as usize] = next[k];
                }
            }
        }
        // Keep the source owner alive through entry/layout publication.
        crate::compat::cpp_try!(repair_unrolled_exit_phis(
            body,
            &exit_blocks,
            &exit_pairs,
            versioned,
            member
        ));
        crate::compat::cpp_try!(publish_unrolled_loop(
            body,
            l,
            guard,
            trips,
            (versioned, header, pre),
            (&copied, &blocks),
            (member, owned)
        ));
        #[cfg(not(feature = "telemetry-off"))]
        {
            context.stats.loops_unrolled = context.stats.loops_unrolled.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        context.stats.loops_unrolled.pre_increment();
        Ok(())
    }
}

fn map_unrolled_phis(
    body: &FunctionBody,
    l: &Loop,
    header: BlockId,
    map: &mut [Value],
) -> Result<Vec<(TempId, Value)>, BadAlloc> {
    let mut phis = Vec::new();
    let mut i = r!(body, blocks, header).first;
    while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
        let phi = r!(body, instructions, i);
        let mut init = Value::none();
        let mut back = Value::none();
        for k in (0..phi.extra_count).step_by(2) {
            if r!(body, operands, phi.extra_first + k).index == l.latches[0] {
                back = r!(body, operands, phi.extra_first + k + 1);
            } else {
                init = r!(body, operands, phi.extra_first + k + 1);
            }
        }
        map[phi.result as usize] = init;
        crate::compat::cpp_try!(vector::push(&mut phis, (phi.result, back)));
        i = r!(body, instructions, i).next;
    }

    Ok(phis)
}

fn publish_unrolled_loop(
    body: &mut FunctionBody,
    l: &Loop,
    guard: &CountedUnrollGuard,
    trips: i64,
    (versioned, header, pre): (bool, BlockId, BlockId),
    (copied, blocks): (&[BlockId], &[Vec<BlockId>]),
    (member, owned): (&[u8], &[u8]),
) -> Result<(), BadAlloc> {
    if versioned {
        crate::compat::cpp_try!(dispatch_unroll(
            body,
            l,
            guard,
            trips,
            blocks[0][header as usize]
        ));
    } else {
        let term = r!(body, blocks, pre).last;
        crate::compat::cpp_try!(for_each_successor_mut(
            &mut body.operands,
            &mut body.instructions[term as usize],
            |t| {
                if *t == header {
                    *t = blocks[0][header as usize];
                }
                Ok::<_, BadAlloc>(())
            },
        ));
    }
    let mut layout = Vec::new();
    for &b in &body.layout {
        if b == header {
            crate::compat::cpp_try!(sequence::insert(&mut layout, copied));
        }
        if versioned || (member[b as usize] == 0 && owned[b as usize] == 0) {
            crate::compat::cpp_try!(vector::push(&mut layout, b));
        }
    }
    mem::swap(&mut body.layout, &mut layout);

    Ok(())
}

fn repair_unrolled_exit_phis(
    body: &mut FunctionBody,
    exit_blocks: &[BlockId],
    exit_pairs: &[Vec<Value>],
    versioned: bool,
    member: &[u8],
) -> Result<(), BadAlloc> {
    for &t in exit_blocks {
        let add = &exit_pairs[t as usize];
        let mut i = r!(body, blocks, t).first;
        while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
            let phi = r!(body, instructions, i);
            let mut pairs = Vec::new();
            for k in (0..phi.extra_count).step_by(2) {
                if versioned || member[r!(body, operands, phi.extra_first + k).index as usize] == 0
                {
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        r!(body, operands, phi.extra_first + k),
                    ));
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        r!(body, operands, phi.extra_first + k + 1),
                    ));
                }
            }
            let mut k = 0;
            while k + 2 < add.len() + 1 {
                if add[k].index == i {
                    crate::compat::cpp_try!(vector::push(&mut pairs, add[k + 1]));
                    crate::compat::cpp_try!(vector::push(&mut pairs, add[k + 2]));
                }
                k += 3;
            }
            let appended = append_operands(body, &pairs, pairs.len() as u32);
            let first = crate::compat::cpp_try!(appended);
            w!(body, instructions, i).extra_first = first;
            w!(body, instructions, i).extra_count = pairs.len() as u32;
            i = r!(body, instructions, i).next;
        }
    }

    Ok(())
}

fn copy_unrolled_blocks(
    body: &mut FunctionBody,
    trips: i64,
    header: BlockId,
    member: &[u8],
    owned: &[u8],
    blocks: &mut [Vec<BlockId>],
    copied: &mut Vec<BlockId>,
) -> Result<(), BadAlloc> {
    for pass in 0..=trips {
        let mine = &mut blocks[pass as usize];
        crate::compat::cpp_try!(vector::assign(mine, body.blocks.len(), kNoId));
        for bi in 0..body.layout.len() {
            let b = r!(body, layout, bi);
            if (member[b as usize] != 0 || owned[b as usize] != 0)
                && (pass < trips || b == header || owned[b as usize] != 0)
            {
                let kind = r!(body, blocks, b).kind;
                mine[b as usize] = crate::compat::cpp_try!(append_block(
                    body,
                    if kind != BlockKind::Plain {
                        kind
                    } else {
                        BlockKind::Unrolled
                    },
                ));
                crate::compat::cpp_try!(vector::push(copied, mine[b as usize],));
            }
        }
    }

    Ok(())
}

fn indirect_word_load(body: &FunctionBody, inst: &Instruction) -> bool {
    if inst.op != Opcode::Load
        || inst.r#type.kind() != TypeKind::I32
        || !inst.ops[0].is(ValueKind::Temp)
    {
        return false;
    }
    let address = body.temps[inst.ops[0].index as usize].def;
    if address == kNoId || body.instructions[address as usize].op != Opcode::Index {
        return false;
    }
    let base = body.instructions[address as usize].ops[0];
    if !base.is(ValueKind::Temp) {
        return false;
    }
    let entry = body.temps[base.index as usize].def;
    entry != kNoId && body.instructions[entry as usize].op == Opcode::Load
}

pub fn indexes_local_array(body: &FunctionBody, lp: &Loop, iv: TempId) -> bool {
    for &b in &lp.blocks {
        let mut id = body.blocks[b as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            id = inst.next;
            if inst.op != Opcode::Index
                || inst.ops[1] != Value::temp(iv)
                || !inst.ops[0].is(ValueKind::Temp)
            {
                continue;
            }
            let def = body.temps[inst.ops[0].index as usize].def;
            if def != kNoId
                && body.instructions[def as usize].op == Opcode::Addr
                && body.instructions[def as usize].ops[0].is(ValueKind::Slot)
            {
                return true;
            }
        }
    }
    false
}

pub fn has_contiguous_float_work(body: &FunctionBody, lp: &Loop) -> bool {
    if lp.blocks.len() > 3 {
        return false;
    }
    let mut loads = 0u32;
    let mut stores = 0u32;
    let mut arithmetic = 0u32;
    let mut size = 0u32;
    for &block in &lp.blocks {
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            id = inst.next;
            size += 1;
            if size > 80 || inst.op == Opcode::Call {
                return false;
            }
            if inst.r#type.kind() != TypeKind::F64 {
                continue;
            }
            arithmetic += u32::from(inst.op == Opcode::Binary);
            let store = inst.op == Opcode::Store;
            if (!store && inst.op != Opcode::Load) || inst.flags & IF_VOLATILE.0 != 0 {
                continue;
            }
            let address = inst.ops[usize::from(store)];
            if !address.is(ValueKind::Temp) || body.temps[address.index as usize].def == kNoId {
                continue;
            }
            let index = &body.instructions[body.temps[address.index as usize].def as usize];
            if index.op != Opcode::Index
                || storage_bytes(index.r#type) != 8
                || !index.ops[1].is(ValueKind::Temp)
            {
                continue;
            }
            loads += u32::from(!store);
            stores += u32::from(store);
        }
    }
    loads >= 2 && stores >= 2 && arithmetic >= 3
}

pub fn loop_uses_vectors(body: &FunctionBody, lp: &Loop) -> bool {
    for &block in &lp.blocks {
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            if inst.op == Opcode::Vector && inst.r#type.kind() == TypeKind::V128 {
                return true;
            }
            id = inst.next;
        }
    }
    false
}

pub fn indirect_word_reduction(body: &FunctionBody, lp: &Loop) -> bool {
    let mut multiply = false;
    let mut indirect_load = false;
    for &b in &lp.blocks {
        let mut id = body.blocks[b as usize].first;
        while id != kNoId {
            let inst = &body.instructions[id as usize];
            if inst.flags & IF_VOLATILE.0 != 0
                || inst.op == Opcode::Store
                || inst.op == Opcode::CopyObject
                || inst.op == Opcode::ZeroInit
            {
                return false;
            }
            multiply |= inst.op == Opcode::Binary
                && inst.r#type.kind() == TypeKind::I32
                && BinaryOp(inst.sub) == BinaryOp::Mul;
            indirect_load |= indirect_word_load(body, inst);
            id = inst.next;
        }
    }
    multiply && indirect_load
}

#[path = "loop_unrolling/byte_copies.rs"]
mod byte_copies;

#[path = "loop_unrolling/search_loops.rs"]
mod search_loops;
use search_loops::fold_instruction;
pub use search_loops::{from_induction, recurrence_bound, unroll_short_loops, unrolled_size};
