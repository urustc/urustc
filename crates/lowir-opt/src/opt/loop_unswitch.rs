//! Translation of dev/src/opt/loop_unswitch.cpp.
use super::function_ir_h::*;
use super::loops_cpp::{claim_loop, find_loops, in_loop, make_loop_preheader};
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_program_h::{FunctionBody, Slot};
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use crate::compat::{BadAlloc, sequence, sort, vector};

const kUnswitchBody: u32 = 64;
const kUnswitchLoop: u32 = 256;
const kUnswitchRounds: u32 = 8;

#[repr(C)]
#[derive(Clone, Copy)]
struct Use {
    inst: InstId,
    block: BlockId,
    position: u32,
    temp: TempId,
}
#[repr(C)]
struct Candidate {
    loop_id: u32,
    branch: InstId,
    ok: bool,
    uses: Vec<Use>,
}
struct LoopUnswitch<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    // cfg_ is projected from c.cfg, rather than borrowed across c's demands.
    forest: LoopForest,
    candidates: Vec<Candidate>,
    owner: Vec<u32>,
    touched: Vec<u8>,
    done: Vec<u8>,
    temp_map: Vec<TempId>,
    block_map: Vec<BlockId>,
}
impl<'a, 'ctx> LoopUnswitch<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: HeldFunction::new(context),
            forest: LoopForest::default(),
            candidates: Vec::new(),
            owner: Vec::new(),
            touched: Vec::new(),
            done: Vec::new(),
            temp_map: Vec::new(),
            block_map: Vec::new(),
        }
    }
}
impl LoopUnswitch<'_, '_> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    fn invariant(&self, loop_id: u32, v: Value) -> bool {
        let body_ref = self.body();
        {
            if v.kind != ValueKind::Temp || v.index < body_ref.parameter_count {
                return true;
            }
            let def = (&body_ref.temps)[v.index as usize].def;
            def != kNoId
                && (def as usize) < self.c.context().block_of.len()
                && self.c.context().block_of[def as usize] != kNoId
                && !in_loop(
                    &self.forest,
                    loop_id,
                    self.c.context().block_of[def as usize],
                )
        }
    }
    fn test_of(&self, loop_id: u32) -> InstId {
        {
            let body = self.body();
            let l = &self.forest.loops[loop_id as usize];
            for &b in &l.blocks {
                let term = body.blocks[b as usize].last;
                if term == kNoId || body.instructions[term as usize].op != Opcode::Branch {
                    continue;
                }
                let branch = &body.instructions[term as usize];
                let (t1, t2) = (branch.ops[1].index, branch.ops[2].index);
                if t1 == t2
                    || !in_loop(&self.forest, loop_id, t1)
                    || !in_loop(&self.forest, loop_id, t2)
                    || branch.ops[0].kind != ValueKind::Temp
                {
                    continue;
                }
                if self.invariant(loop_id, branch.ops[0]) {
                    return term;
                }
                let test =
                    &body.instructions[body.temps[branch.ops[0].index as usize].def as usize];
                if test.op == Opcode::Compare
                    && self.invariant(loop_id, test.ops[0])
                    && self.invariant(loop_id, test.ops[1])
                {
                    return term;
                }
            }
        }
        kNoId
    }
    fn kept(&self, loop_id: u32, branch: InstId, side: u32) -> Result<u32, BadAlloc> {
        {
            let body = self.body();
            let l = &self.forest.loops[loop_id as usize];
            let dropped = body.instructions[branch as usize].ops[(3 - side) as usize].index;
            let mut test = kNoId;
            for &b in &l.blocks {
                if body.blocks[b as usize].last == branch {
                    test = b;
                }
            }
            let mut stack = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut stack, 1, l.header));
            let mut seen = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut seen, body.blocks.len(), 0u8));
            seen[l.header as usize] = 1;
            let mut size = 0u32;
            while !stack.is_empty() {
                let b = *stack.last().unwrap();
                stack.pop();
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    size = size.wrapping_add(1);
                    i = body.instructions[i as usize].next;
                }
                for k in self.c.context().cfg.succ.offsets()[b as usize]
                    ..self.c.context().cfg.succ.offsets()[b as usize + 1]
                {
                    let s = self.c.context().cfg.succ.targets()[k as usize];
                    if (b == test && s == dropped)
                        || seen[s as usize] != 0
                        || !in_loop(&self.forest, loop_id, s)
                    {
                        continue;
                    }
                    seen[s as usize] = 1;
                    crate::compat::cpp_try!(vector::push(&mut stack, s));
                }
            }
            Ok(size)
        }
    }
    fn wanted(&self, loop_id: u32) -> Result<bool, BadAlloc> {
        let l = &self.forest.loops[loop_id as usize];
        if self.forest.innermost[l.header as usize] != loop_id || self.done[l.header as usize] != 0
        {
            return Ok(false);
        }
        let mut size = 0u32;
        {
            let body = self.body();
            for &b in &l.blocks {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    size = size.wrapping_add(1);
                    if size > kUnswitchLoop
                        || inst.op == Opcode::Switch
                        || (!self.c.context().cfg.handler.targets().is_empty()
                            && may_unwind(self.c.context().program(), inst))
                        || is_eh_instruction(inst.op)
                        || is_stack_instruction(inst.op)
                        || (inst.op == Opcode::Load && inst.r#type.is_object())
                    {
                        return Ok(false);
                    }
                    i = body.instructions[i as usize].next;
                }
            }
        }
        let branch = self.test_of(loop_id);
        Ok(branch != kNoId
            && (size <= kUnswitchBody
                || crate::compat::cpp_try!(self.kept(loop_id, branch, 1))
                    .wrapping_add(crate::compat::cpp_try!(self.kept(loop_id, branch, 2)))
                    <= size.wrapping_add(kUnswitchBody)))
    }
    fn select_loop(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        let l = &self.forest.loops[loop_id as usize];
        if l.preheader == kNoId
            || (self.c.context().cfg.flags[l.preheader as usize] & BF_HANDLER) != 0
            || !crate::compat::cpp_try!(self.wanted(loop_id))
            || !crate::compat::cpp_try!(claim_loop(&self.c.context().cfg, l, &mut self.touched))
        {
            return Ok(());
        }
        let candidate = self.candidates.len() as u32;
        for &b in &l.blocks {
            self.owner[b as usize] = candidate;
        }
        let branch = self.test_of(loop_id);
        vector::push(
            &mut self.candidates,
            Candidate {
                loop_id,
                branch,
                ok: true,
                uses: Vec::new(),
            },
        )
    }
    fn read_uses(&mut self) -> Result<(), BadAlloc> {
        {
            let body = self.c.lent_body();
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    let mut position = 0u32;
                    crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                        let at = position;
                        position = position.wrapping_add(1);
                        if v.kind != ValueKind::Temp || v.index < body.parameter_count {
                            return Ok(());
                        }
                        let def = body.temps[v.index as usize].def;
                        if def == kNoId
                            || def as usize >= self.c.context().block_of.len()
                            || self.c.context().block_of[def as usize] == kNoId
                        {
                            return Ok(());
                        }
                        let own = self.owner[self.c.context().block_of[def as usize] as usize];
                        if own == kNoId || self.owner[b as usize] == own {
                            return Ok(());
                        }
                        let c = &mut self.candidates[own as usize];
                        let phi_input = inst.op == Opcode::Phi && at >= 3;
                        let from = if phi_input {
                            body.operands
                                [inst.extra_first.wrapping_add(at - 3).wrapping_sub(1) as usize]
                                .index
                        } else {
                            b
                        };
                        if phi_input && self.owner[from as usize] == own {
                            return Ok(());
                        }
                        if self.owner[b as usize] != kNoId
                            || self.owner[from as usize] != kNoId
                            || (self.c.context().cfg.flags[from as usize] & BF_HANDLER) != 0
                        {
                            c.ok = false;
                        }
                        vector::push(
                            &mut c.uses,
                            Use {
                                inst: i,
                                block: from,
                                position: at,
                                temp: v.index,
                            },
                        )
                    }));
                    i = body.instructions[i as usize].next;
                }
            }
        }
        Ok(())
    }
    fn demote(c: &mut HeldFunction<'_, '_>, candidate: &Candidate) -> Result<(), BadAlloc> {
        // No body element reference spans an append.
        let mut temps = Vec::new();
        for u in &candidate.uses {
            crate::compat::cpp_try!(vector::push(&mut temps, u.temp));
        }
        sort::sort(&mut temps, |a, b| a < b);
        temps.dedup();
        for t in temps.iter().copied() {
            let (body, block_map) = c.body_with_block_map();
            let r#type = body.temps[t as usize].r#type;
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
            let def = body.temps[t as usize].def;
            let block = block_map[def as usize];
            let mut after = def;
            while body.instructions[after as usize].op == Opcode::Phi
                && body.instructions[body.instructions[after as usize].next as usize].op
                    == Opcode::Phi
            {
                after = body.instructions[after as usize].next;
            }
            let mut store = make_instruction(Opcode::Store, r#type);
            store.ops[0] = Value::temp(t);
            store.ops[1] = Value::slot(slot);
            store.location = body.instructions[def as usize].location;
            let appended = append_instruction(body, store);
            let id = crate::compat::cpp_try!(appended);
            insert_after(body, block, after, id);
            for u in &candidate.uses {
                if u.temp != t {
                    continue;
                }
                let mut load = make_instruction(Opcode::Load, r#type);
                load.ops[0] = Value::slot(slot);
                load.location = body.instructions[def as usize].location;
                let appended = append_instruction(body, load);
                let id = crate::compat::cpp_try!(appended);
                let result = crate::compat::cpp_try!(append_temp(body, r#type, id));
                body.instructions[id as usize].result = result;
                let phi_input =
                    body.instructions[u.inst as usize].op == Opcode::Phi && u.position >= 3;
                let before = if phi_input {
                    body.blocks[u.block as usize].last
                } else {
                    u.inst
                };
                let previous = previous_in_block(body, u.block, before);
                insert_after(body, u.block, previous, id);
                let result = Value::temp(body.instructions[id as usize].result);
                let reader = &mut body.instructions[u.inst as usize];
                if u.position < 3 {
                    reader.ops[u.position as usize] = result;
                } else {
                    body.operands[reader.extra_first.wrapping_add(u.position - 3) as usize] =
                        result;
                }
            }
        }
        Ok(())
    }
    fn mapped(&self, v: Value) -> Value {
        if v.kind == ValueKind::Temp
            && (v.index as usize) < self.temp_map.len()
            && self.temp_map[v.index as usize] != kNoId
        {
            return Value::temp(self.temp_map[v.index as usize]);
        }
        if v.kind == ValueKind::Block
            && (v.index as usize) < self.block_map.len()
            && self.block_map[v.index as usize] != kNoId
        {
            return Value::block(self.block_map[v.index as usize]);
        }
        v
    }
    fn unswitch(&mut self, candidate: usize) -> Result<(), BadAlloc> {
        // Neither the candidate nor its forest record changes during
        // demotion. Lend that step just the disjoint context and candidate.
        let candidate = &self.candidates[candidate];
        let (loop_id, branch) = (candidate.loop_id, candidate.branch);
        let l = &self.forest.loops[loop_id as usize];
        let pre = l.preheader;
        let blocks_before = self.body().blocks.len() as u32;
        crate::compat::cpp_try!(Self::demote(&mut self.c, candidate));
        let mut copies = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut self.block_map,
            blocks_before as usize,
            kNoId,
        ));
        let body = self.c.lent_body_mut();
        crate::compat::cpp_try!(vector::assign(&mut self.temp_map, body.temps.len(), kNoId,));
        for &b in &l.blocks {
            let copy = crate::compat::cpp_try!(append_block(body, BlockKind::LoopPreheader,));
            self.block_map[b as usize] = copy;
            crate::compat::cpp_try!(vector::push(&mut copies, copy));
            crate::compat::cpp_try!(vector::resize(&mut self.done, body.blocks.len(), 0,));
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                let result = body.instructions[i as usize].result;
                if result != kNoId {
                    let r#type = body.temps[result as usize].r#type;
                    self.temp_map[result as usize] =
                        crate::compat::cpp_try!(append_temp(body, r#type, kNoId));
                }
                i = body.instructions[i as usize].next;
            }
        }
        self.done[l.header as usize] = 1;
        self.done[self.block_map[l.header as usize] as usize] = 1;
        let branch_copy_source = branch;
        let mut branch_copy = kNoId;
        for (k, copie_entry) in copies[..l.blocks.len()].iter().enumerate() {
            let mut tail = kNoId;
            let mut i = self.body().blocks[l.blocks[k] as usize].first;
            while i != kNoId {
                let mut inst = self.body().instructions[i as usize];
                for v in &mut inst.ops {
                    *v = self.mapped(*v);
                }
                let mut extra = Vec::new();
                for e in 0..inst.extra_count {
                    crate::compat::cpp_try!(vector::push(
                        &mut extra,
                        self.mapped(
                            self.body().operands[inst.extra_first.wrapping_add(e) as usize]
                        ),
                    ));
                }
                let body = self.c.lent_body_mut();
                inst.extra_first = if extra.is_empty() {
                    0
                } else {
                    let appended = append_operands(body, &extra, inst.extra_count);
                    crate::compat::cpp_try!(appended)
                };
                inst.next = kNoId;
                if inst.result != kNoId {
                    inst.result = self.temp_map[inst.result as usize];
                }
                let appended = append_copy(body, ArgumentFactsSource::SameBody, i, &inst);
                let id = crate::compat::cpp_try!(appended);
                if inst.result != kNoId {
                    body.temps[inst.result as usize].def = id;
                }
                insert_after(body, *copie_entry, tail, id);
                tail = id;
                if i == branch_copy_source {
                    branch_copy = id;
                }
                i = body.instructions[i as usize].next;
            }
        }
        for (k, copie_entry) in copies[..l.blocks.len()].iter().enumerate() {
            let b = l.blocks[k] as usize;
            for s in
                self.c.context().cfg.succ.offsets()[b]..self.c.context().cfg.succ.offsets()[b + 1]
            {
                let exit = self.c.context().cfg.succ.targets()[s as usize];
                if in_loop(&self.forest, loop_id, exit)
                    || (s > self.c.context().cfg.succ.offsets()[b]
                        && self.c.context().cfg.succ.targets()[(s - 1) as usize] == exit)
                {
                    continue;
                }
                let mut i = self.body().blocks[exit as usize].first;
                while i != kNoId && self.body().instructions[i as usize].op == Opcode::Phi {
                    let body = self.body();
                    let phi = body.instructions[i as usize];
                    let mut pairs = crate::compat::cpp_try!(sequence::copy(
                        &body.operands[phi.extra_first as usize
                            ..phi.extra_first.wrapping_add(phi.extra_count) as usize],
                    ));
                    crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(*copie_entry),));
                    let incoming = phi_incoming(body, &phi, l.blocks[k]);
                    crate::compat::cpp_try!(vector::push(&mut pairs, self.mapped(incoming)));
                    let body = self.c.lent_body_mut();
                    let appended = append_operands(body, &pairs, pairs.len() as u32);
                    let first = crate::compat::cpp_try!(appended);
                    body.instructions[i as usize].extra_first = first;
                    body.instructions[i as usize].extra_count = pairs.len() as u32;
                    i = body.instructions[i as usize].next;
                }
            }
        }
        let body = self.body();
        let jump = body.blocks[pre as usize].last;
        let test = body.instructions[branch as usize];
        let mut tested = test.ops[0];
        let at = previous_in_block(body, pre, jump);
        if !self.invariant(loop_id, tested) {
            let body = self.c.lent_body_mut();
            let mut compare = body.instructions[body.temps[tested.index as usize].def as usize];
            compare.next = kNoId;
            let appended = append_instruction(body, compare);
            let id = crate::compat::cpp_try!(appended);
            let result =
                crate::compat::cpp_try!(append_temp(body, Type::scalar(TypeKind::I64), id,));
            body.instructions[id as usize].result = result;
            insert_after(body, pre, at, id);
            tested = Value::temp(result);
        }
        let body = self.c.lent_body_mut();
        let enter = [
            crate::compat::cpp_try!(append_block(body, BlockKind::LoopPreheader,)),
            crate::compat::cpp_try!(append_block(body, BlockKind::LoopPreheader,)),
        ];
        crate::compat::cpp_try!(vector::resize(&mut self.done, body.blocks.len(), 0,));
        let headers = [l.header, self.block_map[l.header as usize]];
        for k in 0..2 {
            let mut into = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            into.ops[0] = Value::block(headers[k]);
            let appended = append_instruction(body, into);
            let id = crate::compat::cpp_try!(appended);
            insert_after(body, enter[k], kNoId, id);
            rename_phi_incoming(body, headers[k], pre, enter[k]);
        }
        let entry = &mut body.instructions[jump as usize];
        entry.op = Opcode::Branch;
        entry.ops = [tested, Value::block(enter[0]), Value::block(enter[1])];
        let one = Literal { low: 1, high: 0 };
        let zero = Literal { low: 0, high: 0 };
        let value = crate::compat::cpp_try!(integer_value(body, one));
        body.instructions[branch as usize].ops[0] = value;
        let value = crate::compat::cpp_try!(integer_value(body, zero));
        body.instructions[branch_copy as usize].ops[0] = value;
        let mut layout = Vec::new();
        crate::compat::cpp_try!(
            layout
                .try_reserve_exact(body.layout.len().wrapping_add(copies.len()).wrapping_add(2),)
                .map_err(|_| BadAlloc)
        );
        for &b in &body.layout {
            if b == l.header {
                crate::compat::cpp_try!(vector::push(&mut layout, enter[0]));
            }
            crate::compat::cpp_try!(vector::push(&mut layout, b));
            if b == *l.blocks.last().unwrap() {
                crate::compat::cpp_try!(vector::push(&mut layout, enter[1]));
                crate::compat::cpp_try!(vector::insert_copy(&mut layout, &copies));
            }
        }
        std::mem::swap(&mut body.layout, &mut layout);
        #[cfg(not(feature = "telemetry-off"))]
        {
            let stats = self.c.stats_mut();
            stats.loops_unswitched = stats.loops_unswitched.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats_mut().loops_unswitched.pre_increment();
        }
        Ok(())
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut any = false;
        // Context demands run with no live body or CFG borrow.
        crate::compat::cpp_try!(vector::assign(
            &mut self.done,
            self.c.lent_body().blocks.len(),
            0,
        ));
        for _round in 0..kUnswitchRounds {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(
                self.c.lent_body(),
                &self.c.context().cfg,
                &mut self.forest,
            ));
            if self.forest.loops.is_empty() {
                break;
            }
            let mut placed = false;
            for loop_id in 0..self.forest.loops.len() as u32 {
                placed = (self.forest.loops[loop_id as usize].preheader == kNoId
                    && crate::compat::cpp_try!(self.wanted(loop_id))
                    && {
                        let (body, cfg) = self.c.body_with_cfg();
                        crate::compat::cpp_try!(make_loop_preheader(
                            body,
                            cfg,
                            &self.forest,
                            loop_id
                        ))
                    })
                    || placed;
            }
            if placed {
                any = true;
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                crate::compat::cpp_try!(find_loops(
                    self.c.lent_body(),
                    &self.c.context().cfg,
                    &mut self.forest,
                ));
                crate::compat::cpp_try!(vector::resize(
                    &mut self.done,
                    self.c.lent_body().blocks.len(),
                    0,
                ));
            }
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&UNSWITCH_LOOPS), true));
            {
                let (body, blocks) = self.c.body_with_block_map_mut();
                crate::compat::cpp_try!(map_instruction_blocks(body, blocks));
            }
            self.c.invalidate_block_of();
            self.candidates.clear();
            crate::compat::cpp_try!(vector::assign(
                &mut self.owner,
                self.c.lent_body().blocks.len(),
                kNoId,
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut self.touched,
                self.c.lent_body().blocks.len(),
                0,
            ));
            for loop_id in (0..self.forest.loops.len() as u32).rev() {
                crate::compat::cpp_try!(self.select_loop(loop_id));
            }
            if self.candidates.is_empty() {
                break;
            }
            crate::compat::cpp_try!(self.read_uses());
            let mut one = false;
            for k in 0..self.candidates.len() {
                if self.candidates[k].ok {
                    let unswitched = self.unswitch(k);
                    crate::compat::cpp_try!(unswitched);
                    one = true;
                }
            }
            if !one {
                break;
            }
            any = true;
            self.c.invalidate_cfg();
        }
        Ok(any)
    }
}
impl Drop for LoopUnswitch<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.block_map));
        drop(std::mem::take(&mut self.temp_map));
        drop(std::mem::take(&mut self.done));
        drop(std::mem::take(&mut self.touched));
        drop(std::mem::take(&mut self.owner));
        drop(std::mem::take(&mut self.candidates));
        drop(std::mem::take(&mut self.forest));
    }
}
pub static UNSWITCH_LOOPS: PassFunction = PassFunction {
    run: unswitch_loops,
};
pub fn unswitch_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopUnswitch::new(context);
    if !crate::compat::cpp_try!(pass.run()) {
        return Ok(false);
    }
    crate::compat::cpp_try!(pass.c.restore_definition_order());
    Ok(true)
}
