//! Translation of dev/src/opt/loop_load_cache.cpp.
use super::function_ir_h::*;
use super::loops_cpp::{find_loops, in_loop, make_loop_preheader};
use super::loops_h::{Loop, LoopForest};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::ContextBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h;
use crate::compat::{BadAlloc, vector};

const K_PHIS: usize = 4;
const K_EDGES: usize = 16;
const K_REWRITES: u32 = 16;

#[derive(Clone, Copy)]
struct CacheEdge {
    pred: BlockId,
    pointer: Value,
    load: InstId,
    node: u32,
}
struct CacheNode {
    phi: InstId,
    block: BlockId,
    cached: Value,
    edges: Vec<CacheEdge>,
}
struct AdjacentLoads {
    first: InstId,
    second: InstId,
    update: BlockId,
    initial_index: Value,
    updated: Value,
}

impl Default for AdjacentLoads {
    fn default() -> Self {
        Self {
            first: kNoId,
            second: kNoId,
            update: kNoId,
            initial_index: Value::none(),
            updated: Value::none(),
        }
    }
}

// The body is the context's, reached through it at each use.
struct LoopLoadCache<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    forest: LoopForest,
    nodes: Vec<CacheNode>,
    load: InstId,
    index: InstId,
    entry: BlockId,
    edges: usize,
}
fn definition(body: &FunctionBody, value: Value) -> Option<&Instruction> {
    if !value.is(ValueKind::Temp) {
        return None;
    }
    let id = body.temps[value.index as usize].def;
    (id != kNoId).then(|| &body.instructions[id as usize])
}

fn increment_one(body: &FunctionBody, amount: Value) -> bool {
    amount.is(ValueKind::Integer)
        && body.literals[amount.index as usize].low == 1
        && body.literals[amount.index as usize].high == 0
}

fn same_index(body: &FunctionBody, a: Value, b: Value) -> bool {
    if a == b {
        return true;
    }
    let left = definition(body, a);
    let right = definition(body, b);
    let (Some(left), Some(right)) = (left, right) else {
        return false;
    };
    left.op == Opcode::Index
        && right.op == Opcode::Index
        && left.r#type == right.r#type
        && left.ops[0] == right.ops[0]
        && left.ops[1] == right.ops[1]
}

fn next_element(body: &FunctionBody, address: Value, first: Value, ty: Type) -> bool {
    definition(body, address).is_some_and(|ix| {
        ix.op == Opcode::Index
            && ix.r#type == ty
            && same_index(body, ix.ops[0], first)
            && increment_one(body, ix.ops[1])
    })
}

impl<'ctx> ContextBody<'ctx> for LoopLoadCache<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}

impl<'a, 'ctx> LoopLoadCache<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            nodes: Vec::new(),
            load: kNoId,
            index: kNoId,
            entry: kNoId,
            edges: 0,
        }
    }
}

impl LoopLoadCache<'_, '_> {
    fn adjacent_loads(&self, l: &Loop, latch: BlockId, pair: &mut AdjacentLoads) -> bool {
        // Body and block maps are read only for this query.
        {
            let body = self.body();
            let header = &body.blocks[l.header as usize];
            let mut i = header.first;
            while i != header.last {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Load
                    && inst.r#type.is_integer()
                    && inst.flags & (IF_TYPED.0 | IF_VOLATILE.0) == IF_TYPED.0
                {
                    if pair.first == kNoId {
                        pair.first = i;
                    } else if pair.second == kNoId {
                        pair.second = i;
                    } else {
                        return false;
                    }
                } else if !is_pure(inst) {
                    return false;
                }
                i = inst.next;
            }
            if pair.second == kNoId {
                return false;
            }
            let first = &body.instructions[pair.first as usize];
            let second = &body.instructions[pair.second as usize];
            let Some(address) = definition(body, first.ops[0]) else {
                return false;
            };
            if address.op != Opcode::Index
                || address.r#type != first.r#type
                || second.r#type != first.r#type
                || !next_element(body, second.ops[0], first.ops[0], first.r#type)
            {
                return false;
            }
            let (base, index) = (address.ops[0], address.ops[1]);
            let Some(phi) = definition(body, index) else {
                return false;
            };
            let c = &*self.c;
            if phi.op != Opcode::Phi
                || phi.extra_count != 4
                || c.block_of[body.temps[index.index as usize].def as usize] != l.header
            {
                return false;
            }
            if definition(body, base).is_some()
                && !c.cfg.dominates(
                    c.block_of[body.temps[base.index as usize].def as usize],
                    l.preheader,
                )
            {
                return false;
            }
            pair.initial_index = phi_incoming(body, phi, l.preheader);
            definition(body, phi_incoming(body, phi, latch)).is_some_and(|step| {
                step.op == Opcode::Binary
                    && step.sub == BinaryOp::Add.0
                    && step.flags & IF_NO_WRAP.0 != 0
                    && step.ops[0] == index
                    && increment_one(body, step.ops[1])
            })
        }
    }

    fn adjacent_update(&self, l: &Loop, pair: &mut AdjacentLoads) -> bool {
        // This only reads the linked instruction records and records a copied
        // operand in the separate pair.
        {
            let body = self.body();
            let first = &body.instructions[pair.first as usize];
            pair.updated = Value::temp(body.instructions[pair.second as usize].result);
            let update = &body.blocks[pair.update as usize];
            let mut i = update.first;
            while i != update.last {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Store
                    && inst.r#type == first.r#type
                    && inst.flags & (IF_TYPED.0 | IF_VOLATILE.0) == IF_TYPED.0
                {
                    if next_element(body, inst.ops[1], first.ops[0], first.r#type) {
                        pair.updated = inst.ops[0];
                    } else if !same_index(body, inst.ops[1], first.ops[0]) {
                        return false;
                    }
                } else if !is_pure(inst) {
                    return false;
                }
                i = inst.next;
            }
            let latch = &body.blocks[l.latches[0] as usize];
            let mut i = latch.first;
            while i != latch.last {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Phi || !is_pure(inst) {
                    return false;
                }
                i = inst.next;
            }
            true
        }
    }

    // loop_id is a loop of the forest, which nothing here changes.
    fn small_latch(&mut self, loop_id: u32) -> Result<bool, BadAlloc> {
        // Only the disjoint context use cache can change here. No body borrow
        // crosses the demand and the body stays read only.
        {
            if target_model_h::is_wasm(self.c.program().target) {
                return Ok(false);
            }
            let l = &self.forest.loops[loop_id as usize];
            let body = self.body();
            let latch = l.latches[0];
            let header = l.header;
            let block = body.blocks[latch as usize];
            let branch = &body.instructions[block.last as usize];
            let exit = branch.ops[if branch.ops[1].index == header { 2 } else { 1 }].index;
            let first = body.blocks[exit as usize].first;
            if first != kNoId && body.instructions[first as usize].op == Opcode::Phi {
                return Ok(false);
            }
            let mut count = 0;
            let mut i = block.first;
            while i != block.last {
                let inst = &body.instructions[i as usize];
                count += 1;
                if count > 3
                    || inst.result == kNoId
                    || inst.extra_count != 0
                    || (inst.op != Opcode::Binary
                        && inst.op != Opcode::Convert
                        && inst.op != Opcode::Compare)
                {
                    return Ok(false);
                }
                i = inst.next;
            }
            self.c
                .entry_uses(Some(&FORWARD_ADJACENT_LOOP_LOADS), true)?;
            let body = self.body();
            let uses = &self.c.uses;
            let mut i = block.first;
            while i != block.last {
                let inst = &body.instructions[i as usize];
                let result = Value::temp(inst.result);
                let mut local = 0u32;
                let mut j = inst.next;
                while j != kNoId {
                    let user = &body.instructions[j as usize];
                    let Ok(()) = for_each_operand_const(body, user, |v| {
                        local = local.wrapping_add(u32::from(*v == result));
                        Ok::<_, std::convert::Infallible>(())
                    });
                    j = user.next;
                }
                let mut p = body.blocks[header as usize].first;
                while p != kNoId && body.instructions[p as usize].op == Opcode::Phi {
                    let phi = &body.instructions[p as usize];
                    local = local.wrapping_add(u32::from(phi_incoming(body, phi, latch) == result));
                    p = phi.next;
                }
                if local != uses[result.index as usize] {
                    return Ok(false);
                }
                i = inst.next;
            }
            Ok(true)
        }
    }

    fn copy_latch(
        &mut self,
        latch: BlockId,
        update: BlockId,
        header: BlockId,
    ) -> Result<(), BadAlloc> {
        let mut values = Vec::new();
        let remap = |values: &[(TempId, Value)], value: Value| {
            for &(original, copy) in values {
                if value.is(ValueKind::Temp) && value.index == original {
                    return copy;
                }
            }
            value
        };
        // Latch records are copied before growth, and phi inputs are copied
        // into scratch before operand growth. Elements are reacquired by ID.
        {
            let body = self.body_mut();
            let jump = body.blocks[update as usize].last;
            let mut after = previous_in_block(body, update, jump);
            unlink_after(body, update, after, jump);
            let mut i = body.blocks[latch as usize].first;
            while i != kNoId {
                let mut inst = body.instructions[i as usize];
                for operand in &mut inst.ops {
                    *operand = remap(&values, *operand);
                }
                let id = append_copy(body, ArgumentFactsSource::SameBody, i, &inst)?;
                if inst.result != kNoId {
                    let ty = body.temps[inst.result as usize].r#type;
                    let result = append_temp(body, ty, id)?;
                    body.instructions[id as usize].result = result;
                    vector::push(&mut values, (inst.result, Value::temp(result)))?;
                }
                insert_after(body, update, after, id);
                after = id;
                i = body.instructions[i as usize].next;
            }
            let mut i = body.blocks[header as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let phi = body.instructions[i as usize];
                let mut inputs = Vec::new();
                vector::assign_copy(
                    &mut inputs,
                    &body.operands[phi.extra_first as usize
                        ..phi.extra_first.wrapping_add(phi.extra_count) as usize],
                )?;
                vector::push(&mut inputs, Value::block(update))?;
                vector::push(&mut inputs, remap(&values, phi_incoming(body, &phi, latch)))?;
                let first = append_operands(body, &inputs, inputs.len() as u32)?;
                body.instructions[i as usize].extra_first = first;
                body.instructions[i as usize].extra_count = inputs.len() as u32;
                i = body.instructions[i as usize].next;
            }
            self.c.invalidate_cfg();
        }
        Ok(())
    }

    // loop_id is a loop of the forest, which nothing here changes.
    fn use_pointer_end(
        &mut self,
        loop_id: u32,
        pair: &AdjacentLoads,
        seed: Value,
    ) -> Result<(), BadAlloc> {
        let l = &self.forest.loops[loop_id as usize];
        let (latch, preheader, header) = (l.latches[0], l.preheader, l.header);
        // Context demands only modify disjoint caches during the read phase.
        // IR records needed later are copied, and no body borrow crosses a
        // demand or emit.
        {
            let body = self.body();
            if !target_model_h::is_aarch64(self.c.program().target)
                || self.c.cfg.pred_count(preheader) != 1
                || !increment_one(body, pair.initial_index)
            {
                return Ok(());
            }
            let repeat = &body.instructions[body.blocks[latch as usize].last as usize];
            let test = definition(body, repeat.ops[0]);
            let i32 = Type::scalar(TypeKind::I32);
            let i64 = Type::scalar(TypeKind::I64);
            if repeat.ops[1].index != header {
                return Ok(());
            }
            let Some(test) = test else {
                return Ok(());
            };
            if test.op != Opcode::Compare
                || test.r#type != i32
                || test.sub != ComparePredicate::Lt.0
            {
                return Ok(());
            }
            let current = body.instructions[pair.first as usize].ops[0];
            let increment = *definition(body, body.instructions[pair.second as usize].ops[0])
                .expect("adjacent load has an index definition");
            let address_id = body.temps[current.index as usize].def;
            let address = body.instructions[address_id as usize];
            let iv = definition(body, address.ops[1]);
            let narrow = definition(body, test.ops[0]);
            if address.index_bounds() != IndexBounds::InBounds
                || self.c.block_of[address_id as usize] != header
            {
                return Ok(());
            }
            let Some(narrow) = narrow else {
                return Ok(());
            };
            if narrow.op != Opcode::Convert
                || narrow.r#type != i32
                || narrow.sub != ConvertOp::Trunc.0
                || convert_source_type(narrow) != i64
                || narrow.flags & IF_EXACT.0 == 0
                || narrow.ops[0]
                    != phi_incoming(
                        body,
                        iv.expect("adjacent index has a phi definition"),
                        latch,
                    )
            {
                return Ok(());
            }
            let upper = test.ops[1];
            let cfg = &self.c.cfg;
            let guard_end = body.blocks
                [cfg.pred.targets()[cfg.pred.offsets()[preheader as usize] as usize] as usize]
                .last;
            if guard_end == kNoId {
                return Ok(());
            }
            let guard = &body.instructions[guard_end as usize];
            let limit_test = definition(body, guard.ops[0]);
            if guard.op != Opcode::Branch
                || guard.ops[1].index != preheader
                || guard.ops[2].index == preheader
            {
                return Ok(());
            }
            let Some(limit_test) = limit_test else {
                return Ok(());
            };
            if limit_test.op != Opcode::Compare || limit_test.r#type != i32 {
                return Ok(());
            }
            let pred = ComparePredicate(limit_test.sub);
            if !(pred == ComparePredicate::Gt
                && limit_test.ops[0] == upper
                && increment_one(body, limit_test.ops[1]))
                && !(pred == ComparePredicate::Lt
                    && limit_test.ops[1] == upper
                    && increment_one(body, limit_test.ops[0]))
            {
                return Ok(());
            }
            let test_id = body.temps[repeat.ops[0].index as usize].def;
            if self.c.block_of[test_id as usize] != latch {
                return Ok(());
            }
            // The uses demand leaves the body as it is; the definitions it
            // tests are read before it.
            let iv_result = iv.expect("adjacent index has a phi definition").result;
            let (narrow_source, narrow_result) = (narrow.ops[0].index, narrow.result);
            let test_result = test.result;
            self.c
                .entry_uses(Some(&FORWARD_ADJACENT_LOOP_LOADS), true)?;
            let uses = &self.c.uses;
            if uses[iv_result as usize] != 2
                || uses[narrow_source as usize] != 2
                || uses[narrow_result as usize] != 1
                || uses[test_result as usize] != 1
            {
                return Ok(());
            }

            let mut widen = make_instruction(Opcode::Convert, i64);
            widen.sub = ConvertOp::ZExt.0;
            set_convert_source_type(&mut widen, i32);
            widen.ops[0] = upper;
            widen.location = address.location;
            let body = self.body_mut();
            let converted = append_instruction(body, widen)?;
            let extended = append_temp(body, i64, converted)?;
            body.instructions[converted as usize].result = extended;
            let before = previous_in_block(body, preheader, body.blocks[preheader as usize].last);
            insert_after(body, preheader, before, converted);
            let mut end = address;
            end.ops[1] = Value::temp(extended);
            let last = self.emit(preheader, end)?;

            let body = self.body_mut();
            let advanced = append_instruction(body, increment)?;
            let pointer_next = append_temp(body, body.pointer_type(), advanced)?;
            body.instructions[advanced as usize].result = pointer_next;
            let before = previous_in_block(body, latch, test_id);
            insert_after(body, latch, before, advanced);
            let next = Value::temp(pointer_next);
            let pointer_type = body.pointer_type();
            let comparison = &mut body.instructions[test_id as usize];
            comparison.r#type = pointer_type;
            comparison.sub = ComparePredicate::Ne.0;
            comparison.ops[0] = next;
            comparison.ops[1] = last;
            let mut pointer = make_instruction(Opcode::Phi, body.pointer_type());
            pointer.result = address.result;
            pointer.location = address.location;
            let inputs = [Value::block(preheader), seed, Value::block(latch), next];
            pointer.extra_count = 4;
            pointer.extra_first = append_operands(body, &inputs, 4)?;
            let before = previous_in_block(body, header, address_id);
            unlink_after(body, header, before, address_id);
            body.instructions[address_id as usize] = pointer;
            insert_after(body, header, kNoId, address_id);
        }
        Ok(())
    }

    // loop_id is a loop of the forest, which nothing here changes.
    fn carry_adjacent(&mut self, loop_id: u32, pair: &AdjacentLoads) -> Result<(), BadAlloc> {
        let separate = self.small_latch(loop_id)?;
        let (header, preheader) = {
            let l = &self.forest.loops[loop_id as usize];
            (l.header, l.preheader)
        };
        // Read/copy original instructions before any vector growth. Body
        // borrows end before emit, pointer conversion or latch copying and are
        // reacquired afterwards. Operand arrays are disjoint scratch.
        {
            let body = self.body();
            let first = body.instructions[pair.first as usize];
            let mut address = *definition(body, first.ops[0]).expect("adjacent load has an index");
            address.ops[1] = pair.initial_index;
            let mut load = first;
            load.ops[0] = self.emit(preheader, address)?;
            if separate {
                self.use_pointer_end(loop_id, pair, load.ops[0])?;
            }
            let body = &mut *self.c.body;
            let initial = append_instruction(body, load)?;
            let seed = Value::temp(append_temp(body, load.r#type, initial)?);
            body.instructions[initial as usize].result = seed.index;
            let jump = body.blocks[preheader as usize].last;
            let before = previous_in_block(body, preheader, jump);
            insert_after(body, preheader, before, initial);

            let mut phi = make_instruction(Opcode::Phi, first.r#type);
            phi.location = first.location;
            let latch = self.forest.loops[loop_id as usize].latches[0];
            let mut next = Value::temp(body.instructions[pair.second as usize].result);
            if separate {
                self.copy_latch(latch, pair.update, header)?;
            } else {
                let paths = [
                    Value::block(header),
                    next,
                    Value::block(pair.update),
                    pair.updated,
                ];
                phi.extra_count = 4;
                phi.extra_first = append_operands(body, &paths, 4)?;
                let merge = append_instruction(body, phi)?;
                next = Value::temp(append_temp(body, first.r#type, merge)?);
                body.instructions[merge as usize].result = next.index;
                insert_after(body, latch, kNoId, merge);
            }
            let body = self.body_mut();
            let incoming = [
                Value::block(preheader),
                seed,
                Value::block(latch),
                next,
                Value::block(pair.update),
                pair.updated,
            ];
            phi.extra_count = if separate { 6 } else { 4 };
            phi.extra_first = append_operands(body, &incoming, phi.extra_count)?;
            phi.result = first.result;
            let before = previous_in_block(body, header, pair.first);
            unlink_after(body, header, before, pair.first);
            body.instructions[pair.first as usize] = phi;
            insert_after(body, header, kNoId, pair.first);
            self.c.invalidate_block_of();
            self.c.invalidate_uses();
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.loads_reused = self.c.stats.loads_reused.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.loads_reused.pre_increment();
            }
        }
        Ok(())
    }

    // loop_id is a loop of the forest; the forest does not change while the
    // body is rewritten.
    fn forward_adjacent(&mut self, loop_id: u32) -> Result<bool, BadAlloc> {
        let l = &self.forest.loops[loop_id as usize];
        if l.blocks.len() != 3 || l.preheader == kNoId || l.latches.len() != 1 {
            return Ok(false);
        }
        let latch = l.latches[0];
        // The CFG and body are read while qualifying. All references into
        // them end before carry_adjacent rewrites the body and caches.
        {
            let body = self.body();
            let branch = &body.instructions[body.blocks[l.header as usize].last as usize];
            let repeat = &body.instructions[body.blocks[latch as usize].last as usize];
            if branch.op != Opcode::Branch
                || repeat.op != Opcode::Branch
                || (repeat.ops[1].index != l.header && repeat.ops[2].index != l.header)
            {
                return Ok(false);
            }
            let mut pair = AdjacentLoads::default();
            if branch.ops[1].index == latch {
                pair.update = branch.ops[2].index;
            } else if branch.ops[2].index == latch {
                pair.update = branch.ops[1].index;
            }
            let cfg = &self.c.cfg;
            if pair.update == kNoId
                || pair.update == latch
                || pair.update == l.header
                || cfg.pred_count(pair.update) != 1
                || cfg.pred_count(latch) != 2
            {
                return Ok(false);
            }
            let exit = repeat.ops[if repeat.ops[1].index == l.header {
                2
            } else {
                1
            }]
            .index;
            if exit == latch || exit == pair.update || exit == l.header {
                return Ok(false);
            }
            let jump = &body.instructions[body.blocks[pair.update as usize].last as usize];
            if jump.op != Opcode::Jump
                || jump.ops[0].index != latch
                || !self.adjacent_loads(l, latch, &mut pair)
                || !self.adjacent_update(l, &mut pair)
            {
                return Ok(false);
            }
            self.carry_adjacent(loop_id, &pair)?;
        }
        Ok(true)
    }

    fn eligible(&self, r#loop: &Loop) -> bool {
        let mut store = false;
        // This walk only reads the body; neither it nor the forest blocks
        // change in this query.
        {
            let body = self.body();
            let ptr = body.pointer_type();
            for &b in &r#loop.blocks {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    if inst.flags & IF_VOLATILE.0 != 0 {
                        return false;
                    }
                    if inst.op == Opcode::Store {
                        if inst.flags & IF_TYPED.0 == 0 || !typed_types_apart(inst.r#type, ptr) {
                            return false;
                        }
                        store = true;
                    } else if inst.op != Opcode::Load
                        && !is_pure(inst)
                        && inst.op != Opcode::Jump
                        && inst.op != Opcode::Branch
                    {
                        return false;
                    }
                    i = inst.next;
                }
            }
        }
        store
    }

    fn edge_load(&self, pred: BlockId, pointer: Value) -> InstId {
        // pred and the linked IDs belong to the read-only body.
        {
            let body = self.body();
            let mut i = body.blocks[pred as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Load
                    && inst.r#type.is_pointer()
                    && inst.ops[0] == pointer
                    && inst.flags & (IF_TYPED.0 | IF_VOLATILE.0) == IF_TYPED.0
                {
                    return i;
                }
                i = inst.next;
            }
        }
        kNoId
    }

    fn node(&mut self, r#loop: u32, phi: InstId) -> Result<u32, BadAlloc> {
        for n in 0..self.nodes.len() as u32 {
            if self.nodes[n as usize].phi == phi {
                return Ok(n);
            }
        }
        if self.nodes.len() == K_PHIS {
            return Ok(kNoId);
        }
        let n = self.nodes.len() as u32;
        // Only scratch nodes/edges grow during recursive planning. Copy the
        // instruction so no borrow of self crosses recursion or node
        // relocation; reacquire nodes[n] only after recursive calls finish.
        {
            let block = self.c.block_of[phi as usize];
            let inst = self.body().instructions[phi as usize];
            if !inst.r#type.is_pointer() || block == kNoId || !in_loop(&self.forest, r#loop, block)
            {
                return Ok(kNoId);
            }
            crate::compat::cpp_try!(vector::push(
                &mut self.nodes,
                CacheNode {
                    phi,
                    block,
                    cached: Value::none(),
                    edges: Vec::new(),
                },
            ));
            let mut k = 0u32;
            while k < inst.extra_count {
                self.edges = self.edges.wrapping_add(1);
                if self.edges > K_EDGES {
                    return Ok(kNoId);
                }
                let pred = self.body().operands[inst.extra_first.wrapping_add(k) as usize].index;
                let pointer =
                    self.body().operands[inst.extra_first.wrapping_add(k).wrapping_add(1) as usize];
                let mut edge = CacheEdge {
                    pred,
                    pointer,
                    load: kNoId,
                    node: kNoId,
                };
                if !in_loop(&self.forest, r#loop, pred) {
                    if n != 0 || pred != self.entry {
                        return Ok(kNoId);
                    }
                } else {
                    let def = if pointer.is(ValueKind::Temp) {
                        self.body().temps[pointer.index as usize].def
                    } else {
                        kNoId
                    };
                    if def != kNoId && self.body().instructions[def as usize].op == Opcode::Phi {
                        edge.node = crate::compat::cpp_try!(self.node(r#loop, def));
                        if edge.node == kNoId {
                            return Ok(kNoId);
                        }
                    } else {
                        edge.load = self.edge_load(pred, pointer);
                        if edge.load == kNoId {
                            return Ok(kNoId);
                        }
                    }
                }
                crate::compat::cpp_try!(vector::push(&mut self.nodes[n as usize].edges, edge,));
                k = k.wrapping_add(2);
            }
        }
        Ok(n)
    }

    fn plan(&mut self, r#loop: u32, index: InstId) -> Result<bool, BadAlloc> {
        // Body, context and forest are read-only through the eligibility
        // checks. Instructions and IDs are copied before scratch mutation and
        // recursion; no context demand occurs in planning.
        {
            let header = self.forest.loops[r#loop as usize].header;
            let c = &*self.c;
            let body = &*c.body;
            let ix = body.instructions[index as usize];
            if ix.op != Opcode::Index
                || !ix.ops[1].is(ValueKind::Integer)
                || !ix.ops[0].is(ValueKind::Temp)
                || ix.result == kNoId
                || c.uses[ix.result as usize] == 0
            {
                return Ok(false);
            }
            let load = body.temps[ix.ops[0].index as usize].def;
            if load == kNoId
                || c.block_of[load as usize] != header
                || c.uses[ix.ops[0].index as usize] != 1
            {
                return Ok(false);
            }
            let ld = body.instructions[load as usize];
            if ld.op != Opcode::Load
                || !ld.r#type.is_pointer()
                || ld.flags & (IF_TYPED.0 | IF_VOLATILE.0) != IF_TYPED.0
                || !ld.ops[0].is(ValueKind::Temp)
            {
                return Ok(false);
            }
            let phi = body.temps[ld.ops[0].index as usize].def;
            if phi == kNoId
                || c.block_of[phi as usize] != header
                || body.instructions[phi as usize].op != Opcode::Phi
            {
                return Ok(false);
            }
            self.entry = kNoId;
            let mut k = c.cfg.pred.offsets()[header as usize];
            while k < c.cfg.pred.offsets()[header.wrapping_add(1) as usize] {
                let pred = c.cfg.pred.targets()[k as usize];
                if !in_loop(&self.forest, r#loop, pred) {
                    if self.entry != kNoId || c.cfg.flags[pred as usize] & BF_EH != 0 {
                        return Ok(false);
                    }
                    self.entry = pred;
                }
                k = k.wrapping_add(1);
            }
            if self.entry == kNoId || !self.eligible(&self.forest.loops[r#loop as usize]) {
                return Ok(false);
            }
            self.nodes.clear();
            self.edges = 0;
            self.load = load;
            self.index = index;
            Ok(crate::compat::cpp_try!(self.node(r#loop, phi)) == 0)
        }
    }

    fn emit(&mut self, block: BlockId, inst: Instruction) -> Result<Value, BadAlloc> {
        // Only instruction IDs survive vector relocation.
        let body = self.body_mut();
        let id = crate::compat::cpp_try!(append_instruction(body, inst));
        let pointer = body.pointer_type();
        let result = crate::compat::cpp_try!(append_temp(body, pointer, id));
        body.instructions[id as usize].result = result;
        let before = previous_in_block(body, block, body.blocks[block as usize].last);
        insert_after(body, block, before, id);
        Ok(Value::temp(body.instructions[id as usize].result))
    }

    fn boundary(&mut self, block: BlockId, loaded: Value) -> Result<Value, BadAlloc> {
        // Copy the source instruction before emit can relocate its vector.
        let original = self.body().instructions[self.index as usize];
        let mut ix = make_instruction(Opcode::Index, original.r#type);
        ix.location = original.location;
        ix.ops[0] = loaded;
        ix.ops[1] = original.ops[1];
        self.emit(block, ix)
    }

    fn apply(&mut self, r#loop: u32) -> Result<bool, BadAlloc> {
        // The forest and scratch own separate allocations. Node/edge scalar
        // copies end all scratch borrows before emit/boundary reborrow self;
        // body appends retain IDs, never references.
        {
            let mut pre = self.forest.loops[r#loop as usize].preheader;
            if pre == kNoId {
                if !crate::compat::cpp_try!(make_loop_preheader(
                    &mut self.c.body,
                    &self.c.cfg,
                    &self.forest,
                    r#loop,
                )) {
                    return Ok(false);
                }
                pre = self.body().blocks.len().wrapping_sub(1) as BlockId;
            }
            for n in 0..self.nodes.len() {
                let body = &mut *self.c.body;
                let mut phi = make_instruction(Opcode::Phi, body.pointer_type());
                phi.location = body.instructions[self.nodes[n].phi as usize].location;
                let id = crate::compat::cpp_try!(append_instruction(body, phi));
                let result = crate::compat::cpp_try!(append_temp(body, phi.r#type, id));
                body.instructions[id as usize].result = result;
                self.nodes[n].cached = Value::temp(body.instructions[id as usize].result);
                insert_after(body, self.nodes[n].block, kNoId, id);
            }
            for n in 0..self.nodes.len() {
                let mut incoming = Vec::new();
                for e in 0..self.nodes[n].edges.len() {
                    let edge = self.nodes[n].edges[e];
                    let mut pred = edge.pred;

                    let value = if pred == self.entry {
                        pred = pre;
                        let mut ld = self.body().instructions[self.load as usize];
                        ld.ops[0] = edge.pointer;
                        ld.flags = 0;
                        let loaded = crate::compat::cpp_try!(self.emit(pred, ld));
                        crate::compat::cpp_try!(self.boundary(pred, loaded))
                    } else if edge.node != kNoId {
                        self.nodes[edge.node as usize].cached
                    } else {
                        let loaded = self.body().instructions[edge.load as usize].result;
                        crate::compat::cpp_try!(self.boundary(pred, Value::temp(loaded)))
                    };
                    crate::compat::cpp_try!(vector::push(&mut incoming, Value::block(pred),));
                    crate::compat::cpp_try!(vector::push(&mut incoming, value));
                }
                let body = &mut *self.c.body;
                let called = append_operands(body, &incoming, incoming.len() as u32);
                let first = crate::compat::cpp_try!(called);
                let def = body.temps[self.nodes[n].cached.index as usize].def;
                let phi = &mut body.instructions[def as usize];
                phi.extra_first = first;
                phi.extra_count = incoming.len() as u32;
            }
            let body = &mut *self.c.body;
            let result = body.instructions[self.index as usize].result;
            replace_all_uses(body, result, self.nodes[0].cached);
            self.c.invalidate_cfg();
            self.c.invalidate_block_of();
            self.c.invalidate_uses();
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.invariants_hoisted = self.c.stats.invariants_hoisted.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.invariants_hoisted.pre_increment();
            }
        }
        Ok(true)
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        // Loop/header IDs are copied before apply; live instruction next
        // links are reloaded afterwards.
        {
            for round in 0..K_REWRITES {
                crate::compat::cpp_try!(self.c.ensure_cfg());
                crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
                crate::compat::cpp_try!(self.c.entry_block_of(Some(&CACHE_LOOP_LOADS), round == 0));
                crate::compat::cpp_try!(self.c.entry_uses(Some(&CACHE_LOOP_LOADS), round == 0));
                let mut rewritten = false;
                let mut l = self.forest.loops.len() as u32;
                while l != 0 {
                    l = l.wrapping_sub(1);
                    if rewritten {
                        break;
                    }
                    let header = self.forest.loops[l as usize].header;
                    let mut i = self.body().blocks[header as usize].first;
                    while i != kNoId && !rewritten {
                        if crate::compat::cpp_try!(self.plan(l, i)) {
                            rewritten = crate::compat::cpp_try!(self.apply(l));
                        }
                        i = self.body().instructions[i as usize].next;
                    }
                }
                if !rewritten {
                    break;
                }
                changed = true;
            }
        }
        Ok(changed)
    }

    fn carry_adjacent_loads(&mut self) -> Result<bool, BadAlloc> {
        // Each cache demand finishes before the next; the rewrite re-indexes
        // the loop in the forest, which it does not change.
        self.c.ensure_cfg()?;
        find_loops(&self.c.body, &self.c.cfg, &mut self.forest)?;
        self.c
            .entry_block_of(Some(&FORWARD_ADJACENT_LOOP_LOADS), true)?;
        for l in (0..self.forest.loops.len() as u32).rev() {
            if self.forward_adjacent(l)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
impl Drop for LoopLoadCache<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.nodes));
        drop(std::mem::take(&mut self.forest));
    }
}

pub static CACHE_LOOP_LOADS: PassFunction = PassFunction {
    run: cache_loop_loads,
};

pub fn cache_loop_loads(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    LoopLoadCache::new(context).run()
}

pub static FORWARD_ADJACENT_LOOP_LOADS: PassFunction = PassFunction {
    run: forward_adjacent_loop_loads,
};

pub fn forward_adjacent_loop_loads(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    LoopLoadCache::new(context).carry_adjacent_loads()
}
