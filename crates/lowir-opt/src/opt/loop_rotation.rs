use super::function_ir_h::*;
use super::loops_cpp::{
    claim_loop, find_loops, in_loop, make_loop_preheader, separate_nested_loop,
};
use super::loops_h::{Loop, LoopForest};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::ContextBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h::{is_aarch64, is_wasm};
use crate::compat::{BadAlloc, sequence, vector};
use std::mem;

// Ephemeral field projections; no reference survives a growth or demand.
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
const kRotateCopy: u32 = 4;
// A latch that ends in a branch takes its own copy of the header's test.
// Loops written with several `continue`s (a filter over a list) have a
// handful of such latches; past this many the copies outgrow the jumps
// they remove.
const kConditionalLatches: usize = 8;
const kRotateRounds: u32 = 16;

fn rotation_copyable(inst: &Instruction) -> bool {
    if inst.flags & IF_VOLATILE.0 != 0 || inst.result == kNoId {
        return false;
    }
    match inst.op {
        Opcode::Compare
        | Opcode::Unary
        | Opcode::Convert
        | Opcode::Copy
        | Opcode::Index
        | Opcode::Select => !inst.r#type.is_object(),
        Opcode::Binary => {
            let op = BinaryOp(inst.sub);
            !inst.r#type.is_object()
                && op != BinaryOp::Div
                && op != BinaryOp::Mod
                && op != BinaryOp::UDiv
                && op != BinaryOp::UMod
        }
        Opcode::Load => !inst.r#type.is_object() && inst.r#type.kind() != TypeKind::I128,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Use {
    inst: InstId,
    block: BlockId,
    position: u32,
    def: InstId,
}
#[repr(C)]
struct Candidate {
    r#loop: u32,
    inside: BlockId,
    outside: BlockId,
    defined: Vec<InstId>,
    uses: Vec<Use>,
    ok: bool,
}
impl Drop for Candidate {
    fn drop(&mut self) {
        drop(mem::take(&mut self.uses));
        drop(mem::take(&mut self.defined));
    }
}
struct Entry {
    header: BlockId,
    edge: BlockId,
    from: BlockId,
}

struct LoopRotation<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    allow_conditional_latches: bool,
    // body_ and cfg_ are projected from c at each use, without a retained borrow.
    forest: LoopForest,
    candidates: Vec<Candidate>,
    owner: Vec<u32>,
    touched: Vec<u8>,
    preheader: Vec<BlockId>,
    entries: Vec<Entry>,
    position: Vec<u32>,
}
impl<'ctx> ContextBody<'ctx> for LoopRotation<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}

impl<'a, 'ctx> LoopRotation<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>, allow_conditional_latches: bool) -> Self {
        Self {
            c: context,
            allow_conditional_latches,
            forest: LoopForest::default(),
            candidates: Vec::new(),
            owner: Vec::new(),
            touched: Vec::new(),
            preheader: Vec::new(),
            entries: Vec::new(),
            position: Vec::new(),
        }
    }
}
impl LoopRotation<'_, '_> {
    fn invariant(&self, r#loop: u32, v: Value) -> bool {
        let body = self.body();
        let c = &*self.c;
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return true;
        }
        let def = r!(body, temps, v.index).def;
        def != kNoId
            && (def as usize) < c.block_of.len()
            && r!(c, block_of, def) != kNoId
            && !in_loop(&self.forest, r#loop, r!(c, block_of, def))
    }
    fn conditional_latch(
        &self,
        r#loop: &Loop,
        inside: BlockId,
        outside: BlockId,
        test: InstId,
        latch: InstId,
    ) -> bool {
        let body = self.body();
        let branch = r!(body, instructions, latch);
        if branch.op != Opcode::Branch
            || r#loop.blocks.len() != 2
            || r#loop.latches.len() != 1
            || r#loop.latches[0] != inside
            || (branch.ops[1].index != outside && branch.ops[2].index != outside)
            || !is_aarch64(self.c.program().target)
        {
            return false;
        }
        let comparison = |value: Value| {
            if value.is(ValueKind::Temp) && r!(body, temps, value.index).def != kNoId {
                let inst = r!(body, instructions, r!(body, temps, value.index).def);
                if inst.op == Opcode::Compare {
                    return inst.r#type;
                }
            }
            Type::scalar(TypeKind::Void)
        };
        comparison(r!(body, instructions, test).ops[0]).is_float()
            && comparison(branch.ops[0]).is_integer()
    }
    fn select_loop(&mut self, r#loop: u32) -> Result<bool, BadAlloc> {
        // The body and CFG are only read here; the forest owns independent
        // loop snapshots, and the pass's own vectors are disjoint members.
        let body = self.body();
        let cfg = &self.c.cfg;
        {
            let l = &self.forest.loops[r#loop as usize];
            let h = l.header;
            if r!(cfg, flags, h) & BF_HANDLER != 0 || l.latches.is_empty() || h == r!(cfg, rpo, 0) {
                return Ok(false);
            }
            for label in &body.code_labels {
                if in_loop(&self.forest, r#loop, label.block) {
                    return Ok(false);
                }
            }
            let term = r!(body, blocks, h).last;
            if term == kNoId || r!(body, instructions, term).op != Opcode::Branch {
                return Ok(false);
            }
            let t1 = r!(body, instructions, term).ops[1].index;
            let t2 = r!(body, instructions, term).ops[2].index;
            if t1 == t2 || in_loop(&self.forest, r#loop, t1) == in_loop(&self.forest, r#loop, t2) {
                return Ok(false);
            }
            let inside = if in_loop(&self.forest, r#loop, t1) {
                t1
            } else {
                t2
            };
            let outside = if inside == t1 { t2 } else { t1 };
            if inside == h || (r!(cfg, flags, inside) | r!(cfg, flags, outside)) & BF_HANDLER != 0 {
                return Ok(false);
            }
            for &lt in &l.latches {
                let last = r!(body, blocks, lt).last;
                if lt == h || last == kNoId {
                    return Ok(false);
                }
                let last_inst = r!(body, instructions, last);
                if last_inst.op != Opcode::Jump {
                    // Whatever the loop holds: the exit of an inner loop
                    // is the usual latch of the loop around it.
                    let o3_cond = self.allow_conditional_latches
                        && last_inst.op == Opcode::Branch
                        && l.latches.len() <= kConditionalLatches
                        && (last_inst.ops[1].index == h) != (last_inst.ops[2].index == h);
                    if !o3_cond && !self.conditional_latch(l, inside, outside, term, last) {
                        return Ok(false);
                    }
                }
            }
            for k in r!(cfg, pred_first, h)..r!(cfg, pred_first, h + 1) {
                if r!(cfg, flags, r!(cfg, preds, k)) & BF_HANDLER != 0
                    || r!(body, blocks, r!(cfg, preds, k)).last == kNoId
                {
                    return Ok(false);
                }
            }
            let mut defined = Vec::new();
            let mut plain = 0u32;
            let mut i = r!(body, blocks, h).first;
            while i != kNoId && i != term {
                let inst = r!(body, instructions, i);
                if inst.op == Opcode::Phi {
                    if plain != 0 || inst.r#type.is_object() {
                        return Ok(false);
                    }
                } else {
                    plain = plain.wrapping_add(1);
                    if plain > kRotateCopy || !rotation_copyable(&inst) {
                        return Ok(false);
                    }
                }
                crate::compat::cpp_try!(vector::push(&mut defined, i));
                i = r!(body, instructions, i).next;
            }
            let of_h = |v: Value| -> InstId {
                if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                    return kNoId;
                }
                let def = r!(body, temps, v.index).def;
                if def != kNoId && defined.contains(&def) {
                    def
                } else {
                    kNoId
                }
            };
            for &d in &defined {
                let phi = r!(body, instructions, d);
                if phi.op != Opcode::Phi {
                    break;
                }
                let mut k = 0u32;
                while k.wrapping_add(1) < phi.extra_count {
                    let def = of_h(r!(body, operands, phi.extra_first + k + 1));
                    if def != kNoId && r!(body, instructions, def).op == Opcode::Phi {
                        return Ok(false);
                    }
                    k = k.wrapping_add(2);
                }
            }
            if !crate::compat::cpp_try!(claim_loop(cfg, l, &mut self.touched)) {
                return Ok(false);
            }
            let candidate = self.candidates.len() as u32;
            for &d in &defined {
                self.owner[d as usize] = candidate;
            }
            self.owner[term as usize] = candidate;
            crate::compat::cpp_try!(vector::push(
                &mut self.candidates,
                Candidate {
                    r#loop,
                    inside,
                    outside,
                    defined,
                    uses: Vec::new(),
                    ok: true,
                },
            ));
            Ok(true)
        }
    }
    fn read_uses(&mut self) -> Result<(), BadAlloc> {
        // Only the separately owned candidate use vectors mutate, so the
        // body's instructions are read in place, as the source's reference does.
        let body = &*self.c.body;
        let cfg = &self.c.cfg;
        {
            let instructions = &(&body.instructions)[..body.instructions.len().min(kNoId as usize)];
            for &b in &body.layout {
                let mut i = r!(body, blocks, b).first;
                loop {
                    // One test ends the chain and bounds the record.
                    let Some(inst) = instructions.get(i as usize) else {
                        assert!(i == kNoId, "invalid instruction link");
                        break;
                    };
                    let mut position = 0u32;
                    crate::compat::cpp_try!(for_each_operand_const(
                        body,
                        inst,
                        #[inline(always)]
                        |v| -> Result<(), BadAlloc> {
                            let at = position;
                            position = position.wrapping_add(1);
                            if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                                return Ok(());
                            }
                            let def = r!(body, temps, v.index).def;
                            if def == kNoId || self.owner[def as usize] == kNoId {
                                return Ok(());
                            }
                            let c = &mut self.candidates[self.owner[def as usize] as usize];
                            let h = self.forest.loops[c.r#loop as usize].header;
                            let phi_input = inst.op == Opcode::Phi && at >= 3;
                            let from = if phi_input {
                                r!(body, operands, inst.extra_first + (at - 3) - 1).index
                            } else {
                                b
                            };
                            if r!(cfg, flags, from) & BF_HANDLER != 0 {
                                c.ok = false;
                            }
                            if b != h
                                && self.owner[i as usize] != kNoId
                                && self.owner[i as usize] != self.owner[def as usize]
                            {
                                c.ok = false;
                            }
                            let edge = if phi_input {
                                r!(body, blocks, from).last
                            } else {
                                kNoId
                            };
                            if edge != kNoId
                                && self.owner[edge as usize] != kNoId
                                && self.owner[edge as usize] != self.owner[def as usize]
                            {
                                c.ok = false;
                            }
                            if b == h && !phi_input && r!(body, instructions, def).op != Opcode::Phi
                            {
                                return Ok(());
                            }
                            vector::push(
                                &mut c.uses,
                                Use {
                                    inst: i,
                                    block: from,
                                    position: at,
                                    def,
                                },
                            )
                        },
                    ));
                    i = inst.next;
                }
            }
        }
        Ok(())
    }
    // The pass's members that rotation uses are passed apart, so the
    // candidate is borrowed from the pass's vector beside them.
    fn rotate(
        body: &mut FunctionBody,
        forest: &LoopForest,
        entries: &mut Vec<Entry>,
        preheader: &mut [BlockId],
        candidate: &Candidate,
    ) -> Result<(), BadAlloc> {
        let l = &forest.loops[candidate.r#loop as usize];
        let h = l.header;
        let inside = candidate.inside;
        let outside = candidate.outside;
        // Instructions are copied before growth; every element borrow ends
        // before an edit.
        let term = r!(body, blocks, h).last;
        let uses = &candidate.uses;
        let mut defined = crate::compat::cpp_try!(sequence::copy(&candidate.defined));
        let mut edges: Vec<(BlockId, BlockId)> = Vec::new();
        // Capture only the entries vector. Body IDs are copied across
        // appends, and the successor pointer is acquired after the final
        // append, so no instruction borrow survives vector growth.
        let mut entering = |body: &mut FunctionBody, from: BlockId| -> Result<BlockId, BadAlloc> {
            let last = r!(body, blocks, from).last;
            if r!(body, instructions, last).op == Opcode::Jump {
                return Ok(from);
            }
            for e in &edges {
                if e.0 == from {
                    return Ok(e.1);
                }
            }
            let edge = crate::compat::cpp_try!(append_block(body, BlockKind::Split));
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(h);
            let appended = append_instruction(body, jump);
            let id = crate::compat::cpp_try!(appended);
            insert_after(body, edge, kNoId, id);
            redirect_successors(body, last, h, edge);
            crate::compat::cpp_try!(vector::push(&mut edges, (from, edge)));
            crate::compat::cpp_try!(vector::push(
                entries,
                Entry {
                    header: h,
                    edge,
                    from
                }
            ));
            Ok(edge)
        };
        crate::compat::algorithm::stable_partition(&mut defined, |&d| {
            r!(body, instructions, d).op != Opcode::Phi
        });
        for &d in &defined {
            let value = r!(body, instructions, d);
            let r#type = r!(body, temps, value.result).r#type;
            let mut used = value.op == Opcode::Phi;
            for u in uses {
                used = used || u.def == d;
            }
            if !used {
                continue;
            }
            let slot = body.slots.len() as SlotId;
            crate::compat::cpp_try!(vector::push(
                &mut body.slots,
                Slot {
                    name: 0,
                    kind: SlotKind::Demote,
                    reserved: 0,
                    index: 0,
                    r#type,
                },
            ));
            if value.op == Opcode::Phi {
                let mut k = 0u32;
                while k.wrapping_add(1) < value.extra_count {
                    let pred = r!(body, operands, value.extra_first + k).index;
                    let from = crate::compat::cpp_try!(entering(body, pred));
                    let mut store = make_instruction(Opcode::Store, r#type);
                    store.ops[0] = r!(body, operands, value.extra_first + k + 1);
                    store.ops[1] = Value::slot(slot);
                    store.location = value.location;
                    let previous = previous_in_block(body, from, r!(body, blocks, from).last);
                    let appended = append_instruction(body, store);
                    let id = crate::compat::cpp_try!(appended);
                    insert_after(body, from, previous, id);
                    k = k.wrapping_add(2);
                }
            } else {
                let mut store = make_instruction(Opcode::Store, r#type);
                store.ops[0] = Value::temp(value.result);
                store.ops[1] = Value::slot(slot);
                store.location = value.location;
                let appended = append_instruction(body, store);
                let id = crate::compat::cpp_try!(appended);
                insert_after(body, h, d, id);
            }
            for u in uses {
                if u.def != d {
                    continue;
                }
                let mut load = make_instruction(Opcode::Load, r#type);
                load.ops[0] = Value::slot(slot);
                load.location = value.location;
                let appended = append_instruction(body, load);
                let id = crate::compat::cpp_try!(appended);
                let fresh = crate::compat::cpp_try!(append_temp(&mut *body, r#type, id));
                w!(body, instructions, id).result = fresh;
                let phi_input = r!(body, instructions, u.inst).op == Opcode::Phi && u.position >= 3;
                let before = if phi_input {
                    r!(body, blocks, u.block).last
                } else {
                    u.inst
                };
                let previous = previous_in_block(body, u.block, before);
                insert_after(body, u.block, previous, id);
                let result = Value::temp(r!(body, instructions, id).result);
                if u.position < 3 {
                    w!(body, instructions, u.inst).ops[u.position as usize] = result;
                } else {
                    let first = r!(body, instructions, u.inst).extra_first;
                    w!(body, operands, first + u.position - 3) = result;
                }
            }
            if value.op == Opcode::Phi {
                let previous = previous_in_block(body, h, d);
                unlink_after(body, h, previous, d);
            }
        }
        let pre = crate::compat::cpp_try!(append_block(body, BlockKind::LoopPreheader,));
        {
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(inside);
            let appended = append_instruction(body, jump);
            let id = crate::compat::cpp_try!(appended);
            insert_after(body, pre, kNoId, id);
            preheader[h as usize] = pre;
            let position = if r!(body, instructions, term).ops[1].index == inside {
                1
            } else {
                2
            };
            w!(body, instructions, term).ops[position] = Value::block(pre);
            rename_phi_incoming(body, inside, h, pre);
        }
        for &latch in &l.latches {
            let lt = crate::compat::cpp_try!(entering(body, latch));
            let mut renamed: Vec<(TempId, TempId)> = Vec::new();
            let mapped = |v: Value, renamed: &[(TempId, TempId)]| {
                for n in renamed {
                    if v.is(ValueKind::Temp) && v.index == n.0 {
                        return Value::temp(n.1);
                    }
                }
                v
            };
            let jump = r!(body, blocks, lt).last;
            let mut at = previous_in_block(body, lt, jump);
            let mut i = r!(body, blocks, h).first;
            while i != kNoId && i != term {
                let mut inst = r!(body, instructions, i);
                for v in &mut inst.ops {
                    *v = mapped(*v, &renamed);
                }
                let mut extra = Vec::new();
                for k in 0..inst.extra_count {
                    crate::compat::cpp_try!(vector::push(
                        &mut extra,
                        mapped(r!(body, operands, inst.extra_first + k), &renamed),
                    ));
                }
                inst.extra_first = if extra.is_empty() {
                    0
                } else {
                    let appended = append_operands(body, &extra, inst.extra_count);
                    crate::compat::cpp_try!(appended)
                };
                inst.next = kNoId;
                let old = inst.result;
                let appended = append_copy(body, ArgumentFactsSource::SameBody, i, &inst);
                let id = crate::compat::cpp_try!(appended);
                if old != kNoId {
                    let r#type = r!(body, temps, old).r#type;
                    let fresh = crate::compat::cpp_try!(append_temp(body, r#type, id));
                    w!(body, instructions, id).result = fresh;
                    crate::compat::cpp_try!(vector::push(&mut renamed, (old, fresh)));
                }
                insert_after(body, lt, at, id);
                at = id;
                i = r!(body, instructions, i).next;
            }
            w!(body, instructions, jump).op = Opcode::Branch;
            let cond = mapped(r!(body, instructions, term).ops[0], &renamed);
            w!(body, instructions, jump).ops[0] = cond;
            let t1 = if r!(body, instructions, term).ops[1].index == pre {
                inside
            } else {
                outside
            };
            w!(body, instructions, jump).ops[1] = Value::block(t1);
            let t2 = if r!(body, instructions, term).ops[2].index == pre {
                inside
            } else {
                outside
            };
            w!(body, instructions, jump).ops[2] = Value::block(t2);
            for to in &[(inside, pre), (outside, h)] {
                let mut i = r!(body, blocks, to.0).first;
                while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                    let phi = r!(body, instructions, i);
                    let mut pairs = crate::compat::cpp_try!(sequence::copy(
                        &body.operands[phi.extra_first as usize
                            ..(phi.extra_first + phi.extra_count) as usize],
                    ));
                    crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(lt),));
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        mapped(phi_incoming(body, &phi, to.1), &renamed),
                    ));
                    let appended = append_operands(body, &pairs, pairs.len() as u32);
                    let first = crate::compat::cpp_try!(appended);
                    w!(body, instructions, i).extra_first = first;
                    w!(body, instructions, i).extra_count = pairs.len() as u32;
                    i = r!(body, instructions, i).next;
                }
            }
        }
        Ok(())
    }
    fn place_preheaders(&mut self) -> Result<(), BadAlloc> {
        let body = &mut *self.c.body;
        let mut layout = Vec::new();
        // The new vector is disjoint. Swap only after the complete
        // source-order fill succeeds.
        crate::compat::cpp_try!(
            layout
                .try_reserve_exact(body.layout.len() + self.candidates.len() + self.entries.len(),)
                .map_err(|_| BadAlloc)
        );
        if !self.entries.is_empty() {
            vector::assign(&mut self.position, body.blocks.len(), kNoId)?;
            for (k, &b) in body.layout.iter().enumerate() {
                self.position[b as usize] = k as u32;
            }
        }
        let late = |e: &Entry| {
            self.position[e.from as usize] != kNoId
                && self.position[e.from as usize] >= self.position[e.header as usize]
        };
        for &b in &body.layout {
            for e in &self.entries {
                if e.header == b && !late(e) {
                    crate::compat::cpp_try!(vector::push(&mut layout, e.edge));
                }
            }
            crate::compat::cpp_try!(vector::push(&mut layout, b));
            for e in &self.entries {
                if e.from == b && late(e) {
                    crate::compat::cpp_try!(vector::push(&mut layout, e.edge));
                }
            }
            if self.preheader[b as usize] != kNoId {
                crate::compat::cpp_try!(vector::push(&mut layout, self.preheader[b as usize],));
            }
        }
        mem::swap(&mut body.layout, &mut layout);
        Ok(())
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut any = false;
        for _round in 0..kRotateRounds {
            // Context demands run with no live body or CFG borrow.
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
            crate::compat::cpp_try!(map_instruction_blocks(&self.c.body, &mut self.c.block_of,));
            self.c.invalidate_block_of();
            self.candidates.clear();
            crate::compat::cpp_try!(vector::assign(
                &mut self.owner,
                self.c.body.instructions.len(),
                kNoId,
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut self.touched,
                self.c.body.blocks.len(),
                0,
            ));
            let mut r#loop = self.forest.loops.len() as u32;
            loop {
                let previous = r#loop;
                r#loop = r#loop.wrapping_sub(1);
                if previous == 0 {
                    break;
                }
                crate::compat::cpp_try!(self.select_loop(r#loop));
            }
            if self.candidates.is_empty() {
                break;
            }
            crate::compat::cpp_try!(self.read_uses());
            crate::compat::cpp_try!(vector::assign(
                &mut self.preheader,
                self.c.body.blocks.len(),
                kNoId,
            ));
            self.entries.clear();
            let mut one = false;
            for i in 0..self.candidates.len() {
                if self.candidates[i].ok {
                    crate::compat::cpp_try!(Self::rotate(
                        &mut self.c.body,
                        &self.forest,
                        &mut self.entries,
                        &mut self.preheader,
                        &self.candidates[i],
                    ));
                    one = true;
                }
            }
            if !one {
                break;
            }
            crate::compat::cpp_try!(self.place_preheaders());
            any = true;
            self.c.invalidate_cfg();
        }
        Ok(any)
    }
}
impl Drop for LoopRotation<'_, '_> {
    fn drop(&mut self) {
        drop(mem::take(&mut self.position));
        drop(mem::take(&mut self.entries));
        drop(mem::take(&mut self.preheader));
        drop(mem::take(&mut self.touched));
        drop(mem::take(&mut self.owner));
        drop(mem::take(&mut self.candidates));
        drop(mem::take(&mut self.forest));
    }
}

pub static MERGE_LOOP_ENTRIES: PassFunction = PassFunction {
    run: merge_loop_entries,
};
pub fn merge_loop_entries(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    {
        crate::compat::cpp_try!(context.ensure_cfg());
        let mut forest = LoopForest::default();
        crate::compat::cpp_try!(find_loops(&context.body, &context.cfg, &mut forest));
        let mut any = false;
        for r#loop in 0..forest.loops.len() as u32 {
            let l = &forest.loops[r#loop as usize];
            let mut entry = kNoId;
            let mut several = false;
            for k in context.cfg.pred.offsets()[l.header as usize]
                ..context.cfg.pred.offsets()[(l.header + 1) as usize]
            {
                let p = context.cfg.pred.targets()[k as usize];
                if in_loop(&forest, r#loop, p) {
                    continue;
                }
                several = several || (entry != kNoId && entry != p);
                entry = p;
            }
            any = (several
                && crate::compat::cpp_try!(make_loop_preheader(
                    &mut context.body,
                    &context.cfg,
                    &forest,
                    r#loop,
                )))
                || any;
        }
        if any {
            context.invalidate_cfg();
        }
        Ok(any)
    }
}

pub static SEPARATE_LOOP_NESTS: PassFunction = PassFunction {
    run: separate_loop_nests,
};
pub fn separate_loop_nests(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut any = false;
    for _round in 0..kRotateRounds {
        {
            context.ensure_cfg()?;
            let mut forest = LoopForest::default();
            find_loops(&context.body, &context.cfg, &mut forest)?;
            let mut one = false;
            let mut index = 0;
            while index < forest.loops.len() && !one {
                one = separate_nested_loop(&mut context.body, &context.cfg, &forest, index as u32)?;
                index += 1;
            }
            if !one {
                break;
            }
            context.invalidate_cfg();
            any = true;
        }
    }
    Ok(any)
}

pub static MERGE_LOOP_LATCHES: PassFunction = PassFunction {
    run: merge_loop_latches,
};
pub fn merge_loop_latches(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    // Forest and touched are local; element snapshots and successor slots
    // never survive vector growth. Invalidations follow all edits.
    crate::compat::cpp_try!(context.ensure_cfg());
    let mut forest = LoopForest::default();
    crate::compat::cpp_try!(find_loops(&context.body, &context.cfg, &mut forest));
    let body = &mut *context.body;
    let mut touched = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut touched, body.blocks.len(), 0));
    let mut joined = 0u32;
    let mut r#loop = forest.loops.len() as u32;
    loop {
        let previous = r#loop;
        r#loop = r#loop.wrapping_sub(1);
        if previous == 0 || joined >= kRotateRounds {
            break;
        }
        let l = &forest.loops[r#loop as usize];
        if l.latches.len() < 2 || l.latches.len() > 4 || l.blocks.len() > 4 {
            continue;
        }
        let term = r!(body, blocks, l.header).last;
        if term == kNoId || r!(body, instructions, term).op != Opcode::Branch {
            continue;
        }
        let mut plain = true;
        let mut count = 0u32;
        let mut i = r!(body, blocks, l.header).first;
        while i != term && plain {
            if r!(body, instructions, i).op != Opcode::Phi {
                count = count.wrapping_add(1);
                plain = count <= kRotateCopy && rotation_copyable(&r!(body, instructions, i));
            }
            i = r!(body, instructions, i).next;
        }
        if !plain || !crate::compat::cpp_try!(claim_loop(&context.cfg, l, &mut touched)) {
            continue;
        }
        let latch = crate::compat::cpp_try!(append_block(body, BlockKind::LoopPreheader,));
        crate::compat::cpp_try!(vector::push(&mut body.layout, latch));
        let mut tail = kNoId;
        let mut i = r!(body, blocks, l.header).first;
        while i != term && r!(body, instructions, i).op == Opcode::Phi {
            let phi = r!(body, instructions, i);
            let mut outside = Vec::new();
            let mut incoming = Vec::new();
            let mut common = Value::none();
            let mut same = true;
            let mut k = 0u32;
            while k < phi.extra_count {
                let pred = r!(body, operands, phi.extra_first + k);
                let value = r!(body, operands, phi.extra_first + k + 1);
                let pairs = if in_loop(&forest, r#loop, pred.index) {
                    &mut incoming
                } else {
                    &mut outside
                };
                if in_loop(&forest, r#loop, pred.index) {
                    if common.is(ValueKind::None) {
                        common = value;
                    } else {
                        same = same && common == value;
                    }
                }
                crate::compat::cpp_try!(vector::push(pairs, pred));
                crate::compat::cpp_try!(vector::push(pairs, value));
                k = k.wrapping_add(2);
            }
            if !same {
                let mut merge = make_instruction(Opcode::Phi, phi.r#type);
                merge.location = phi.location;
                let appended = append_operands(body, &incoming, incoming.len() as u32);
                merge.extra_first = crate::compat::cpp_try!(appended);
                merge.extra_count = incoming.len() as u32;
                let appended = append_instruction(body, merge);
                let id = crate::compat::cpp_try!(appended);
                let fresh = crate::compat::cpp_try!(append_temp(body, phi.r#type, id));
                w!(body, instructions, id).result = fresh;
                insert_after(body, latch, tail, id);
                tail = id;
                common = Value::temp(r!(body, instructions, id).result);
            }
            crate::compat::cpp_try!(vector::push(&mut outside, Value::block(latch)));
            crate::compat::cpp_try!(vector::push(&mut outside, common));
            let appended = append_operands(body, &outside, outside.len() as u32);
            let first = crate::compat::cpp_try!(appended);
            w!(body, instructions, i).extra_first = first;
            w!(body, instructions, i).extra_count = outside.len() as u32;
            i = r!(body, instructions, i).next;
        }
        let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
        jump.ops[0] = Value::block(l.header);
        let appended = append_instruction(body, jump);
        let id = crate::compat::cpp_try!(appended);
        insert_after(body, latch, tail, id);
        for &from in &l.latches {
            let last = r!(body, blocks, from).last;
            redirect_successors(body, last, l.header, latch);
        }
        joined = joined.wrapping_add(1);
    }
    if joined != 0 {
        context.invalidate_cfg();
        context.invalidate_block_of();
        context.invalidate_uses();
    }
    Ok(joined != 0)
}

pub static ROTATE_LOOPS: PassFunction = PassFunction { run: rotate_loops };
pub static ROTATE_LOOPS_O3: PassFunction = PassFunction {
    run: rotate_loops_o3,
};
pub fn rotate_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopRotation::new(context, false);
    pass.run()
}
pub fn rotate_loops_o3(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    // Splitting a conditional back edge adds moves at Wasm loop exits and
    // can stop AArch64 loop phis sharing the incoming parameter registers.
    // AArch64 keeps its dedicated two-block rotation in conditional_latch.
    let target = context.program().target;
    let conditional = !is_wasm(target) && !is_aarch64(target);
    let mut pass = LoopRotation::new(context, conditional);
    pass.run()
}
