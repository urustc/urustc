use super::*;
impl<'a, 'ctx> MemoryForwarding<'a, 'ctx> {
    #[inline(never)]
    pub(super) fn replay_arms(&mut self) -> Result<(), BadAlloc> {
        if self.store.is_live_empty() && self.zeros.is_empty() {
            return Ok(());
        }
        let mut at = 0;
        while let Some(&p) = self.arms.get(at) {
            at += 1;
            let Some(blk) = self.c.body.blocks.get(p as usize) else {
                continue;
            };
            let mut i = blk.first;
            while let Some(inst) = self.c.body.instructions.get(i as usize) {
                let next = inst.next;
                if inst.op == Opcode::Store {
                    let store = *inst;
                    crate::compat::cpp_try!(self.invalidate(
                        store.ops[1],
                        storage_bytes(store.r#type),
                        Some(&store),
                    ));
                    if self.store.is_live_empty() && self.zeros.is_empty() {
                        return Ok(());
                    }
                } else if inst.op == Opcode::CopyObject {
                    let ops1 = inst.ops[1];
                    let bytes = inst.immediate as u64;
                    crate::compat::cpp_try!(self.invalidate(ops1, bytes, None));
                    if self.store.is_live_empty() && self.zeros.is_empty() {
                        return Ok(());
                    }
                } else if inst.op == Opcode::ZeroInit {
                    let ops0 = inst.ops[0];
                    let bytes = inst.immediate as u64;
                    crate::compat::cpp_try!(self.invalidate(ops0, bytes, None));
                    if self.store.is_live_empty() && self.zeros.is_empty() {
                        return Ok(());
                    }
                } else if inst.op != Opcode::Load
                    && inst.op != Opcode::Exception
                    && inst.op != Opcode::ExceptionSelector
                    && writes_memory(self.c.program(), inst)
                {
                    let call = *inst;
                    crate::compat::cpp_try!(self.invalidate(Value::none(), u64::MAX >> 1, None,));
                    if self.any_passed && call.op == Opcode::Call {
                        crate::compat::cpp_try!(self.forget_passed(&call));
                    }
                    if self.store.is_live_empty() && self.zeros.is_empty() {
                        return Ok(());
                    }
                }
                i = next;
            }
        }
        Ok(())
    }
    #[inline(never)]
    pub(super) fn run(&mut self) -> Result<bool, BadAlloc> {
        // Tree fields are copied per access, so no CFG borrow spans a demand
        // or edit. Blocks come from rpo and the dominator tree, so they are
        // below block_count; a child index is read only after it was tested to
        // be below the next first entry (dominator tree offsets). A frame's
        // live and zeros marks are lengths saved_live and saved_zeros had when
        // it was pushed, and both only grow until that frame is popped.
        {
            self.store_blocks.clear();
            self.uses_counted = false;
            crate::compat::cpp_try!(self.c.ensure_cfg());
            if self.c.cfg.rpo.is_empty() {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.store.clear_expected(self.body().instructions.len()));
            self.zeros.clear();
            self.saved_zeros.clear();
            crate::compat::cpp_try!(self.escapes());
            crate::compat::cpp_try!(vector::assign(
                &mut self.repl,
                self.c.body.temps.len(),
                Value::none(),
            ));
            crate::compat::cpp_try!(self.c.ensure_dom());
            #[derive(Clone, Copy)]
            struct Frame {
                block: BlockId,
                child: u32,
                undo: usize,
                generation: u32,
                loops: u16,
                live: usize,
                zeros: usize,
            }
            let mut stack = Vec::new();
            let Some(&root) = self.c.cfg.rpo.first() else {
                return Ok(false);
            };
            let mut next_block = root;
            'enter: loop {
                crate::compat::cpp_try!(vector::push(
                    &mut stack,
                    Frame {
                        block: next_block,
                        child: 0,
                        undo: self.store.undo_len(),
                        generation: self.generation,
                        loops: self.loops,
                        live: self.store.saved_live_len(),
                        zeros: self.saved_zeros.len(),
                    },
                ));
                if !self.store.is_live_empty() {
                    crate::compat::cpp_try!(self.store.save_live());
                }
                if !self.zeros.is_empty() {
                    crate::compat::cpp_try!(sequence::insert(&mut self.saved_zeros, &self.zeros));
                }
                let inherits = (!self.store.is_live_empty() || !self.zeros.is_empty())
                    && self
                        .c
                        .cfg
                        .idom
                        .get(next_block as usize)
                        .is_some_and(|&d| d != kNoId)
                    && self
                        .c
                        .cfg
                        .flags
                        .get(next_block as usize)
                        .is_some_and(|&f| f & BF_HANDLER == 0)
                    && {
                        let joined = self.diamond_join(next_block);
                        crate::compat::cpp_try!(joined)
                    };
                if !inherits {
                    self.clock = self.clock.wrapping_add(1);
                    self.generation = self.clock;
                    self.store.clear_live();
                    self.zeros.clear();
                } else if !self.arms.is_empty() {
                    // A loop's blocks are among the arms of its first block.
                    if self.begins_loop(next_block) {
                        self.loops = self.loops.saturating_add(1);
                    }
                    crate::compat::cpp_try!(self.replay_arms());
                }
                crate::compat::cpp_try!(self.process(next_block));
                while let Some(top) = stack.last_mut() {
                    let children = self.c.cfg.tree.csr.row_slice(top.block);
                    if let Some(&child) = children.get(top.child as usize) {
                        top.child = top.child.wrapping_add(1);
                        next_block = child;
                        continue 'enter;
                    }
                    let top = *top;
                    if self.store.undo_len() != top.undo {
                        self.store.rollback_undo(top.undo, |slot, known| {
                            slot.known = known;
                        });
                    }
                    self.generation = top.generation;
                    self.loops = top.loops;
                    if top.live == self.store.saved_live_len() {
                        self.store.clear_live();
                    } else {
                        crate::compat::cpp_try!(self.store.restore_live_from(top.live));
                    }
                    if top.zeros == self.saved_zeros.len() {
                        self.zeros.clear();
                    } else if let Some(saved) = self.saved_zeros.get(top.zeros..) {
                        crate::compat::cpp_try!(sequence::assign(&mut self.zeros, saved));
                    }
                    self.store.truncate_saved_live(top.live);
                    self.saved_zeros.truncate(top.zeros);
                    stack.pop();
                }
                break;
            }
            if self.replaced {
                let b = &mut *self.c.body;
                let repl = &self.repl;
                IndexSpace::with2(b.blocks.len(), b.instructions.len(), |blks, insts| {
                    let blocks = blks.slice(&b.blocks);
                    let mut instructions = insts.slice_mut(&mut b.instructions);
                    for &blk_raw in &b.layout {
                        let blk = blks.expect(blk_raw);
                        let mut i = blocks[blk].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &mut instructions[id];
                            let next = inst.next;
                            let Ok(()) = for_each_operand_mut(
                                &mut b.operands,
                                inst,
                                #[inline(always)]
                                |v| {
                                    while v.is(ValueKind::Temp) {
                                        let Some(&r) = repl.get(v.index as usize) else {
                                            break;
                                        };
                                        if r.is(ValueKind::None) {
                                            break;
                                        }
                                        *v = r;
                                    }
                                    Ok::<(), std::convert::Infallible>(())
                                },
                            );
                            i = next;
                        }
                    }
                });
            }
            crate::compat::cpp_try!(self.drop_unread_writes());
            if !self.store_blocks.is_empty() {
                crate::compat::cpp_try!(self.drop_overwritten_stores());
            }
            if self.c.level >= 2
                && !self.body().slots.is_empty()
                && self.body().code_labels.is_empty()
            {
                crate::compat::cpp_try!(self.sink_slot_stores());
            }
            crate::compat::cpp_try!(self.phi_loads());
            Ok(self.changed)
        }
    }
    /// Whether `block` has a predecessor that it dominates.
    fn begins_loop(&self, block: BlockId) -> bool {
        let cfg = &self.c.cfg;
        let from = cfg.pred.row_slice(block);
        from.iter().any(|&p| cfg.dominates(block, p))
    }
    pub(super) fn may_clobber(
        &mut self,
        inst: &Instruction,
        key: &Key,
        want: &AddressFacts,
        t: Type,
        typed: bool,
    ) -> Result<bool, BadAlloc> {
        if inst.op == Opcode::Store {
            let f = self.facts_of(inst.ops[1]);
            if inst.flags & IF_VOLATILE.0 != 0
                || Self::key_of_facts(f, inst.ops[1], inst.r#type) == *key
            {
                return Ok(true);
            }
            let apart = typed_apart(inst.flags & IF_TYPED.0 != 0, inst.r#type, typed, t)
                && !(f.base != ValueKind::None && f.base == want.base && f.index == want.index);
            return Ok(!apart
                && !self.noalias_write_apart(&f, want, false)
                && crate::compat::cpp_try!(self.may_alias(
                    &f,
                    storage_bytes(inst.r#type),
                    want,
                    storage_bytes(t),
                )));
        }
        if inst.op == Opcode::CopyObject || inst.op == Opcode::ZeroInit {
            let dst = if inst.op == Opcode::CopyObject {
                inst.ops[1]
            } else {
                inst.ops[0]
            };
            let f = self.facts_of(dst);
            if self.noalias_write_apart(&f, want, false) {
                return Ok(false);
            }
            return self.may_alias(&f, inst.immediate as u64, want, storage_bytes(t));
        }
        if want.base == ValueKind::Slot && self.passes_slot(inst, want.index) {
            return Ok(true);
        }
        Ok(!((want.base == ValueKind::Slot
            && self.escaped.get(want.index as usize).copied() == Some(0))
            || self.private_allocation(*want)))
    }
    pub(super) fn value_at_end(
        &mut self,
        block: BlockId,
        address: Value,
        t: Type,
        typed: bool,
    ) -> Result<Value, BadAlloc> {
        let at = self.facts_of(address);
        self.value_at_end_key(block, &Self::key_of_facts(at, address, t), &at, t, typed)
    }
    pub(super) fn value_at_end_key(
        &mut self,
        mut block: BlockId,
        key: &Key,
        want: &AddressFacts,
        t: Type,
        typed: bool,
    ) -> Result<Value, BadAlloc> {
        // The graph is only read. Scratch builders only allocate in disjoint
        // storage, and the list slice ends before it can be grown by a later
        // block_list call. Blocks are block ids of the body and of the Cfg.
        let mut budget = kPhiLoadScan;
        for _depth in 0..kPhiLoadDepth {
            if block == kNoId {
                break;
            }
            let list = self.block_list(block);
            let list = crate::compat::cpp_try!(list);
            let first = list.0 as usize;
            let end = first.wrapping_add(list.1 as usize);
            let mut k = end;
            while k > first {
                k -= 1;
                let old = budget;
                budget = budget.wrapping_sub(1);
                if old == 0 {
                    return Ok(Value::none());
                }
                let Some(&id) = self.list_arena.get(k) else {
                    continue;
                };
                let Some(inst) = self.c.body.instructions.get(id as usize) else {
                    continue;
                };
                if inst.op == Opcode::Load {
                    if inst.flags & IF_VOLATILE.0 == 0
                        && type_key(inst.r#type) == key.r#type
                        && Self::key_of_facts(self.facts_of(inst.ops[0]), inst.ops[0], inst.r#type)
                            == *key
                    {
                        return Ok(Value::temp(inst.result));
                    }
                    continue;
                }
                if !writes_memory(self.c.program(), inst) {
                    continue;
                }
                if inst.op == Opcode::Store
                    && inst.flags & IF_VOLATILE.0 == 0
                    && type_key(inst.r#type) == key.r#type
                    && Self::key_of_facts(self.facts_of(inst.ops[1]), inst.ops[1], inst.r#type)
                        == *key
                {
                    let v = inst.ops[0];
                    let exact = if v.is_literal() {
                        !t.is_float() || v.is(ValueKind::Float)
                    } else {
                        v.is(ValueKind::Temp)
                            && self
                                .c
                                .body
                                .temps
                                .get(v.index as usize)
                                .is_some_and(|tmp| tmp.r#type == t)
                    };
                    return Ok(if exact { v } else { Value::none() });
                }
                let writer = *inst;
                if crate::compat::cpp_try!(self.may_clobber(&writer, key, want, t, typed)) {
                    return Ok(Value::none());
                }
            }
            let cfg = &self.c.cfg;
            if cfg
                .flags
                .get(block as usize)
                .is_none_or(|&f| f & (BF_HANDLER | BF_ADDRESS) != 0)
            {
                return Ok(Value::none());
            }
            let preds = cfg.pred.row_slice(block);
            if preds.len() == 1 {
                block = preds[0];
                continue;
            }
            let joined = self.diamond_join(block);
            if !crate::compat::cpp_try!(joined) {
                return Ok(Value::none());
            }
            let mut arm_idx = 0;
            while let Some(&p) = self.arms.get(arm_idx) {
                arm_idx += 1;
                let mut i = self
                    .c
                    .body
                    .blocks
                    .get(p as usize)
                    .map_or(kNoId, |blk| blk.first);
                while let Some(inst) = self.c.body.instructions.get(i as usize) {
                    let next = inst.next;
                    let old = budget;
                    budget = budget.wrapping_sub(1);
                    if old == 0 {
                        return Ok(Value::none());
                    }
                    if writes_memory(self.c.program(), inst) {
                        let writer = *inst;
                        if crate::compat::cpp_try!(self.may_clobber(&writer, key, want, t, typed)) {
                            return Ok(Value::none());
                        }
                    }
                    i = next;
                }
            }
            block = self
                .c
                .cfg
                .idom
                .get(block as usize)
                .copied()
                .unwrap_or(kNoId);
        }
        Ok(Value::none())
    }
    #[inline(never)]
    pub(super) fn phi_loads(&mut self) -> Result<(), BadAlloc> {
        // Partial redundancy elimination and chain loads need a join.
        // A load through an address phi can also forward directly, even
        // before cleanup removes a phi with a single incoming edge.
        let body = self.body();
        if !body.layout.iter().any(|&b| {
            self.c.cfg.pred_count(b) >= 2
                || body
                    .instructions
                    .get(body.blocks[b as usize].first as usize)
                    .is_some_and(|i| i.op == Opcode::Phi)
        }) {
            return Ok(());
        }

        // The cache demand completes before the graph is read; copied load
        // records survive graph appends.
        crate::compat::cpp_try!(self.c.entry_block_of(Some(&FORWARD_MEMORY), !self.changed));
        crate::compat::cpp_try!(vector::assign(
            &mut self.lists,
            self.c.body.blocks.len(),
            (0, 0),
        ));
        self.list_arena.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut self.writes,
            self.c.body.blocks.len(),
            0,
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut self.headers,
            self.c.body.blocks.len(),
            0,
        ));
        let layout_len = self.body().layout.len();
        let allow_vector = self.c.level >= 2;
        let mut at = 0;
        while at < layout_len {
            let mut b = kNoId;
            let mut prev = kNoId;
            let mut i = kNoId;
            let mut next = kNoId;
            let mut phi_address = false;
            let mut def = kNoId;
            {
                let body = &*self.c.body;
                let cfg = &self.c.cfg;
                let program = self.c.program();
                let block_of = &self.c.block_of;
                IndexSpace::with3(
                    body.blocks.len(),
                    body.instructions.len(),
                    body.temps.len(),
                    |blks, insts, tmps| {
                        let blocks = blks.slice(&body.blocks);
                        let instructions = insts.slice(&body.instructions);
                        let temps = tmps.slice(&body.temps);
                        let flags = blks.slice(&cfg.flags);
                        let bo = insts.slice(block_of);
                        'outer: while let Some(&b_raw) = body.layout.get(at) {
                            let blk = blks.expect(b_raw);
                            at += 1;
                            if flags[blk] & (BF_HANDLER | BF_ADDRESS) != 0 {
                                continue;
                            }
                            let mut p = kNoId;
                            let mut cur = blocks[blk].first;
                            while let Some(cur_id) = insts.next_link(cur) {
                                let inst = &instructions[cur_id];
                                if inst.op == Opcode::Load {
                                    if inst.flags & IF_VOLATILE.0 == 0
                                        && if inst.r#type.is_integer() {
                                            inst.r#type.kind() != TypeKind::I128
                                        } else {
                                            inst.r#type.is_pointer()
                                                || inst.r#type.kind() == TypeKind::F32
                                                || inst.r#type.kind() == TypeKind::F64
                                                || (allow_vector && inst.r#type.is_vector())
                                        }
                                    {
                                        let mut address = inst.ops[0];
                                        for _step in 0..3 {
                                            if !address.is(ValueKind::Temp) {
                                                break;
                                            }
                                            let Some(tid) = tmps.get(address.index) else {
                                                break;
                                            };
                                            let Some(did) = insts.get(temps[tid].def) else {
                                                break;
                                            };
                                            let dinst = &instructions[did];
                                            if dinst.op != Opcode::Copy {
                                                break;
                                            }
                                            address = dinst.ops[0];
                                        }
                                        def = if address.is(ValueKind::Temp) {
                                            tmps.get(address.index)
                                                .map_or(kNoId, |tid| temps[tid].def)
                                        } else {
                                            kNoId
                                        };
                                        phi_address = insts.get(def).is_some_and(|did| {
                                            instructions[did].op == Opcode::Phi
                                                && bo[did] == blk.raw()
                                        });
                                        b = blk.raw();
                                        prev = p;
                                        i = cur;
                                        next = inst.next;
                                        break 'outer;
                                    }
                                } else if inst.op != Opcode::Phi
                                    && (writes_memory(program, inst) || inst.op == Opcode::Store)
                                {
                                    // Once written is true, no subsequent load in this block can be
                                    // eligible, so skip the rest of the block immediately!
                                    break;
                                }
                                p = cur;
                                cur = inst.next;
                            }
                        }
                    },
                );
            }
            if b == kNoId {
                break;
            }
            // Process the found load and any remaining loads in block `b` before a memory write.
            let mut first_load = true;
            while i != kNoId {
                let (cur_next, cur_phi_addr, cur_def) = if first_load {
                    first_load = false;
                    (next, phi_address, def)
                } else {
                    let body = &*self.c.body;
                    let Some(inst) = body.instructions.get(i as usize) else {
                        break;
                    };
                    if inst.op == Opcode::Load
                        && inst.flags & IF_VOLATILE.0 == 0
                        && if inst.r#type.is_integer() {
                            inst.r#type.kind() != TypeKind::I128
                        } else {
                            inst.r#type.is_pointer()
                                || inst.r#type.kind() == TypeKind::F32
                                || inst.r#type.kind() == TypeKind::F64
                                || (allow_vector && inst.r#type.is_vector())
                        }
                    {
                        let mut address = inst.ops[0];
                        for _step in 0..3 {
                            if !address.is(ValueKind::Temp) {
                                break;
                            }
                            let Some(t) = body.temps.get(address.index as usize) else {
                                break;
                            };
                            let Some(dinst) = body.instructions.get(t.def as usize) else {
                                break;
                            };
                            if dinst.op != Opcode::Copy {
                                break;
                            }
                            address = dinst.ops[0];
                        }
                        let d = if address.is(ValueKind::Temp) {
                            body.temps
                                .get(address.index as usize)
                                .map_or(kNoId, |t| t.def)
                        } else {
                            kNoId
                        };
                        let pa = body
                            .instructions
                            .get(d as usize)
                            .is_some_and(|di| di.op == Opcode::Phi)
                            && self.c.block_of.get(d as usize).copied() == Some(b);
                        (inst.next, pa, d)
                    } else {
                        if inst.op != Opcode::Phi
                            && inst.op != Opcode::Load
                            && (writes_memory(self.c.program(), inst) || inst.op == Opcode::Store)
                        {
                            break;
                        }
                        prev = i;
                        i = inst.next;
                        continue;
                    }
                };
                let rewritten = if cur_phi_addr {
                    let loaded = self.phi_load(b, prev, i, cur_def);
                    crate::compat::cpp_try!(loaded) || {
                        let loaded = self.pre_load(b, prev, i);
                        crate::compat::cpp_try!(loaded)
                    }
                } else if self.c.cfg.pred_count(b) == 1 {
                    let header = self.chain_header(b);
                    header != kNoId && {
                        let loaded = self.chain_load(b, prev, i);
                        crate::compat::cpp_try!(loaded)
                    }
                } else {
                    let loaded = self.pre_load(b, prev, i);
                    crate::compat::cpp_try!(loaded)
                };
                if !rewritten {
                    prev = i;
                } else {
                    if let Some(slot) = self.lists.get_mut(b as usize) {
                        slot.1 = 0;
                    }
                    prev = if cur_next == kNoId {
                        kNoId
                    } else {
                        previous_in_block(self.body(), b, cur_next)
                    };
                }
                i = cur_next;
            }
        }
        if !self.edge_loads.is_empty() {
            return self.place_edge_loads();
        }
        Ok(())
    }
    #[inline(never)]
    pub(super) fn place_edge_loads(&mut self) -> Result<(), BadAlloc> {
        if self.edge_loads.is_empty() {
            return Ok(());
        }
        crate::compat::stable_sort::stable_sort(&mut self.edge_loads, |a, b| {
            if a.join != b.join {
                a.join < b.join
            } else {
                a.pred < b.pred
            }
        });
        // All graph records and edge identities are copied before fallible
        // appends; fresh projections follow relocation.
        {
            let b = &mut *self.c.body;
            let mut k = 0;
            while let Some(&first_el) = self.edge_loads.get(k) {
                let pred = first_el.pred;
                let join = first_el.join;
                let at = crate::compat::cpp_try!(append_block(b, BlockKind::Split));
                let mut tail = kNoId;
                while let Some(&el) = self.edge_loads.get(k)
                    && el.pred == pred
                    && el.join == join
                {
                    insert_after(b, at, tail, el.inst);
                    tail = el.inst;
                    k += 1;
                }
                let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
                jump.ops[0] = Value::block(join);
                if let Some(tail_inst) = b.instructions.get(tail as usize) {
                    jump.location = tail_inst.location;
                }
                let id = crate::compat::cpp_try!(append_instruction(&mut *b, jump));
                insert_after(b, at, tail, id);
                let where_ = b
                    .layout
                    .iter()
                    .position(|&x| x == join)
                    .unwrap_or(b.layout.len());
                crate::compat::cpp_try!(vector::insert_fill(&mut b.layout, where_, 1, at));
                if let Some(pred_blk) = b.blocks.get(pred as usize) {
                    let last = pred_blk.last;
                    redirect_successors(b, last, join, at);
                }
                rename_phi_incoming(b, join, pred, at);
            }
            self.edge_loads.clear();
            self.c.invalidate_cfg();
            self.c.invalidate_block_of();
        }
        Ok(())
    }
    #[inline(always)]
    pub(super) fn block_list(&mut self, block: BlockId) -> Result<(u32, u32), BadAlloc> {
        let Some(&entry) = self.lists.get(block as usize) else {
            return Ok((0, 0));
        };
        if entry.1 != 0 {
            return Ok(entry);
        }
        self.fill_block_list(block)
    }
    #[inline(never)]
    pub(super) fn fill_block_list(&mut self, block: BlockId) -> Result<(u32, u32), BadAlloc> {
        let start = self.list_arena.len() as u32;
        if let Some(slot) = self.lists.get_mut(block as usize) {
            slot.0 = start;
        }
        // The graph is only read; only list_arena may grow.
        {
            let body = &*self.c.body;
            let instructions = InstructionWindow::new(body);
            if let Some(blk) = body.blocks.get(block as usize) {
                let mut i = blk.first;
                while let Some(inst) = instructions.link(i) {
                    crate::compat::cpp_try!(vector::push(&mut self.list_arena, i));
                    i = inst.next;
                }
            }
        }
        let result = (start, (self.list_arena.len() as u32).wrapping_sub(start));
        if let Some(slot) = self.lists.get_mut(block as usize) {
            *slot = result;
        }
        Ok(result)
    }
    #[inline(never)]
    pub(super) fn phi_load(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
        phi_id: InstId,
    ) -> Result<bool, BadAlloc> {
        // Phi is copied before any query or append; operand values are read
        // before mutable scratch/graph operations.
        {
            let (phi, t, typed) = {
                let instructions = &self.body().instructions;
                let (Some(&phi), Some(load)) = (
                    instructions.get(phi_id as usize),
                    instructions.get(id as usize),
                ) else {
                    return Ok(false);
                };
                (phi, load.r#type, load.flags & IF_TYPED.0 != 0)
            };
            let mut pairs = Vec::new();
            for k in (0..phi.extra_count).step_by(2) {
                let idx = phi.extra_first.wrapping_add(k) as usize;
                let Some(&[pred_val, address]) = self.body().operands.get(idx..idx + 2) else {
                    break;
                };
                let pred = pred_val.index;
                let v = self.value_at_end(pred, address, t, typed);
                let v = crate::compat::cpp_try!(v);
                if v.is(ValueKind::None) {
                    return Ok(false);
                }
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(pred)));
                crate::compat::cpp_try!(vector::push(&mut pairs, v));
            }
            crate::compat::cpp_try!(self.replace_with_phi(block, prev, id, &pairs));
            Ok(true)
        }
    }
    pub(super) fn block_writes(&mut self, block: BlockId) -> u8 {
        let Some(&entry) = self.writes.get(block as usize) else {
            return kWritesKnown;
        };
        if entry == 0 {
            let mut flags = kWritesKnown;
            let body = &*self.c.body;
            let program = self.c.program();
            if let Some(blk) = body.blocks.get(block as usize) {
                let instructions = InstructionWindow::new(body);
                let mut i = blk.first;
                while let Some(inst) = instructions.link(i) {
                    if inst.op == Opcode::Store
                        || inst.op == Opcode::CopyObject
                        || inst.op == Opcode::ZeroInit
                    {
                        flags |= kWritesStore;
                    } else if inst.op != Opcode::Load
                        && inst.op != Opcode::Phi
                        && writes_memory(program, inst)
                    {
                        flags |= kWritesOpaque;
                    }
                    i = inst.next;
                }
            }
            if let Some(slot) = self.writes.get_mut(block as usize) {
                *slot = flags;
            }
            return flags;
        }
        entry
    }
    #[inline(always)]
    pub(super) fn chain_header(&mut self, block: BlockId) -> BlockId {
        let entry = self.headers.get(block as usize).copied().unwrap_or(1);
        if entry == 0 {
            return self.compute_chain_header(block);
        }
        if entry == 1 {
            kNoId
        } else {
            entry.wrapping_sub(2)
        }
    }
    #[inline(never)]
    pub(super) fn compute_chain_header(&mut self, block: BlockId) -> BlockId {
        // The CFG is only read; only the separate headers cache is updated.
        let cfg = &self.c.cfg;
        let mut chain = [kNoId; kChainBlocks];
        let length = chain_above(cfg, block, &mut chain);
        let encoded = if let Some(&join) = chain.get(length.wrapping_sub(1))
            && length != 0
            && cfg.pred_count(join) <= kPreLoadPreds
            && cfg.rpo.first().copied() != Some(join)
        {
            let mut header = false;
            for &pred in cfg.pred.row_slice(join) {
                if cfg_dominates(cfg, join, pred) {
                    header = true;
                    break;
                }
            }
            if header { join.wrapping_add(2) } else { 1 }
        } else {
            1
        };
        if let Some(slot) = self.headers.get_mut(block as usize) {
            *slot = encoded;
        }
        if encoded == 1 {
            kNoId
        } else {
            encoded.wrapping_sub(2)
        }
    }
    #[inline(never)]
    pub(super) fn chain_load(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        // The caller selected a valid chain header; all graph records are
        // copied before mutable demands.
        let mut chain = [kNoId; kChainBlocks];
        let length = chain_above(&self.c.cfg, block, &mut chain);
        let Some(&join) = chain.get(length.wrapping_sub(1)) else {
            return Ok(false);
        };
        if length == 0 {
            return Ok(false);
        }
        let Some(&load) = self.c.body.instructions.get(id as usize) else {
            return Ok(false);
        };
        let address = load.ops[0];
        let t = load.r#type;
        let typed = load.flags & IF_TYPED.0 != 0;
        let want = self.facts_of(address);
        let private_slot = want.base == ValueKind::Slot
            && self.escaped.get(want.index as usize).copied() == Some(0);
        let mut base_phi = kNoId;
        if want.base != ValueKind::Slot && want.base != ValueKind::Symbol {
            let base = if want.base == ValueKind::Temp {
                Value::temp(want.index)
            } else {
                address
            };
            if base.is(ValueKind::Temp)
                && let Some(bt) = self.c.body.temps.get(base.index as usize)
            {
                let def = bt.def;
                if def != kNoId {
                    let Some(&db) = self.c.block_of.get(def as usize) else {
                        return Ok(false);
                    };
                    if !cfg_dominates(&self.c.cfg, db, join) {
                        return Ok(false);
                    }
                    if db == join {
                        if self
                            .c
                            .body
                            .instructions
                            .get(def as usize)
                            .is_none_or(|di| di.op != Opcode::Phi)
                            || want.base != ValueKind::Temp
                        {
                            return Ok(false);
                        }
                        base_phi = def;
                    }
                }
            }
        }
        let key = Self::key_of_facts(want, address, t);
        let mut budget = kPhiLoadScan;
        for &cb in &chain[..length.min(kChainBlocks)] {
            let w = self.block_writes(cb);
            if w & kWritesOpaque != 0 && !private_slot {
                return Ok(false);
            }
            if w & (kWritesStore | kWritesOpaque) == 0 {
                continue;
            }
            let mut i = self
                .c
                .body
                .blocks
                .get(cb as usize)
                .map_or(kNoId, |blk| blk.first);
            while let Some(inst) = self.c.body.instructions.get(i as usize) {
                let next = inst.next;
                let old = budget;
                budget = budget.wrapping_sub(1);
                if old == 0 {
                    return Ok(false);
                }
                if writes_memory(self.c.program(), inst) {
                    let writer = *inst;
                    if crate::compat::cpp_try!(self.may_clobber(&writer, &key, &want, t, typed)) {
                        return Ok(false);
                    }
                }
                i = next;
            }
        }
        let join_preds = self.c.cfg.pred.row_slice(join);
        let count = join_preds.len().min(kPreLoadPreds as usize);
        let mut pred_list = [kNoId; kPreLoadPreds as usize];
        let mut pred_dom = [false; kPreLoadPreds as usize];
        for (k, &p) in join_preds[..count].iter().enumerate() {
            pred_list[k] = p;
            pred_dom[k] = cfg_dominates(&self.c.cfg, join, p);
        }
        let mut known = [Value::none(); kPreLoadPreds as usize];
        for pass in 0..2 {
            for k in 0..count {
                if pred_dom[k] != (pass == 1) {
                    continue;
                }
                let pred = pred_list[k];
                let val = if base_phi == kNoId {
                    let v = self.value_at_end(pred, address, t, typed);
                    crate::compat::cpp_try!(v)
                } else {
                    let body = self.body();
                    let Some(phi_inst) = body.instructions.get(base_phi as usize) else {
                        return Ok(false);
                    };
                    let input = phi_incoming(body, phi_inst, pred);
                    let mut f = self.facts_of(input);
                    if f.base == ValueKind::None {
                        if !input.is(ValueKind::Temp) {
                            return Ok(false);
                        }
                        f.base = ValueKind::Temp;
                        f.index = input.index;
                    }
                    f.offset = f.offset.wrapping_add(want.offset);
                    let v =
                        self.value_at_end_key(pred, &Self::key_of_facts(f, input, t), &f, t, typed);
                    crate::compat::cpp_try!(v)
                };
                if val.is(ValueKind::None) {
                    return Ok(false);
                }
                known[k] = val;
            }
        }
        let mut pairs = Vec::new();
        for k in 0..count {
            crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(pred_list[k])));
            crate::compat::cpp_try!(vector::push(&mut pairs, known[k]));
        }
        unlink_after(self.body_mut(), block, prev, id);
        crate::compat::cpp_try!(self.place_phi(join, load.result, t, &pairs));
        if let Some(slot) = self.lists.get_mut(join as usize) {
            slot.1 = 0;
        }
        Ok(true)
    }
    #[inline(never)]
    pub(super) fn pre_load(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        // The graph stays read-only through the availability and end-of-block
        // queries, and the load is copied before any graph append.
        let pred_row = self.c.cfg.pred.row_slice(block);
        let preds = pred_row.len();
        if preds < 2
            || preds > kPreLoadPreds as usize
            || self.c.cfg.rpo.first().copied() == Some(block)
        {
            return Ok(false);
        }
        let mut pred_list = [kNoId; kPreLoadPreds as usize];
        pred_list[..preds].copy_from_slice(pred_row);
        let (load_address, load_type, load_flags) = {
            let Some(load) = self.c.body.instructions.get(id as usize) else {
                return Ok(false);
            };
            (load.ops[0], load.r#type, load.flags)
        };
        let (address, step, base_phi, fixed, want) = {
            let body = &*self.c.body;
            let cfg = &self.c.cfg;
            let block_of = &self.c.block_of;
            let available = |v: Value| {
                if !v.is(ValueKind::Temp) {
                    return v.is(ValueKind::Slot) || v.is(ValueKind::Symbol);
                }
                let Some(t) = body.temps.get(v.index as usize) else {
                    return false;
                };
                let def = t.def;
                def == kNoId
                    || block_of
                        .get(def as usize)
                        .copied()
                        .is_some_and(|db| db != block && cfg_dominates(cfg, db, block))
            };
            let mut address = load_address;
            for _ in 0..4 {
                if !address.is(ValueKind::Temp) || available(address) {
                    break;
                }
                let Some(t) = body.temps.get(address.index as usize) else {
                    break;
                };
                let Some(inst) = body.instructions.get(t.def as usize) else {
                    break;
                };
                if inst.op != Opcode::Copy
                    || !inst.r#type.is_pointer()
                    || !inst.ops[0].is(ValueKind::Temp)
                    || body
                        .temps
                        .get(inst.ops[0].index as usize)
                        .is_none_or(|t0| !t0.r#type.is_pointer())
                {
                    break;
                }
                address = inst.ops[0];
            }
            let join_phi = |mut v: Value| {
                for _copies in 0..4 {
                    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                        break;
                    }
                    let Some(&temp) = body.temps.get(v.index as usize) else {
                        break;
                    };
                    if !temp.r#type.is_pointer() {
                        break;
                    }
                    let def = temp.def;
                    if block_of.get(def as usize).copied() != Some(block) {
                        break;
                    }
                    let Some(inst) = body.instructions.get(def as usize) else {
                        break;
                    };
                    if inst.op == Opcode::Phi {
                        return def;
                    }
                    if inst.op != Opcode::Copy {
                        break;
                    }
                    v = inst.ops[0];
                }
                kNoId
            };
            let mut step = kNoId;
            let mut base_phi = kNoId;
            let mut fixed = false;
            if !available(address) {
                if !address.is(ValueKind::Temp) {
                    return Ok(false);
                }
                base_phi = join_phi(address);
                step = if base_phi == kNoId {
                    body.temps
                        .get(address.index as usize)
                        .map_or(kNoId, |t| t.def)
                } else {
                    kNoId
                };
                let def_raw = if base_phi == kNoId { step } else { base_phi };
                let Some(def) = body.instructions.get(def_raw as usize) else {
                    return Ok(false);
                };
                if base_phi == kNoId
                    && !((def.op == Opcode::Index && def.ops[1].is(ValueKind::Integer))
                        || def.op == Opcode::Addr)
                {
                    return Ok(false);
                }
                if base_phi == kNoId && !available(def.ops[0]) {
                    base_phi = if def.op == Opcode::Index {
                        join_phi(def.ops[0])
                    } else {
                        kNoId
                    };
                    if base_phi == kNoId {
                        let at = Self::facts_in(&self.address, body, address);
                        if at.base != ValueKind::Slot && at.base != ValueKind::Symbol {
                            return Ok(false);
                        }
                        fixed = true;
                        step = kNoId;
                    }
                }
            }
            let want = Self::facts_in(&self.address, body, address);
            if let Some(bp) = body.instructions.get(base_phi as usize)
                && (want.base != ValueKind::Temp || want.index != bp.result)
            {
                return Ok(false);
            }
            (address, step, base_phi, fixed, want)
        };
        let mut pairs = Vec::new();
        let mut missing = Vec::new();
        let mut edges = 0u32;
        for &pred in &pred_list[..preds] {
            let v = if base_phi == kNoId {
                let v = self.value_at_end(pred, address, load_type, load_flags & IF_TYPED.0 != 0);
                crate::compat::cpp_try!(v)
            } else {
                let body = self.body();
                let Some(phi_inst) = body.instructions.get(base_phi as usize) else {
                    return Ok(false);
                };
                let input = phi_incoming(body, phi_inst, pred);
                let mut f = self.facts_of(input);
                if f.base == ValueKind::None {
                    if !input.is(ValueKind::Temp) {
                        return Ok(false);
                    }
                    f.base = ValueKind::Temp;
                    f.index = input.index;
                }
                f.offset = f.offset.wrapping_add(want.offset);
                let v = self.value_at_end_key(
                    pred,
                    &Self::key_of_facts(f, input, load_type),
                    &f,
                    load_type,
                    load_flags & IF_TYPED.0 != 0,
                );
                crate::compat::cpp_try!(v)
            };
            if v.is(ValueKind::None) {
                if fixed && step == kNoId {
                    return Ok(false);
                }
                let body = self.body();
                let Some(pred_blk) = body.blocks.get(pred as usize) else {
                    return Ok(false);
                };
                let Some(term) = body.instructions.get(pred_blk.last as usize) else {
                    return Ok(false);
                };
                if self
                    .c
                    .cfg
                    .flags
                    .get(pred as usize)
                    .is_none_or(|&f| f & BF_HANDLER != 0)
                {
                    return Ok(false);
                }
                let dominated = cfg_dominates(&self.c.cfg, block, pred);
                let edge =
                    term.op == Opcode::Branch && term.ops[1] != term.ops[2] && !dominated && {
                        edges += 1;
                        edges <= kPreLoadEdges
                    };
                if !(self.c.cfg.succ_count(pred) == 1 && term.op == Opcode::Jump) && !edge {
                    return Ok(false);
                }
                crate::compat::cpp_try!(vector::push(&mut missing, pred));
            }
            crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(pred)));
            crate::compat::cpp_try!(vector::push(&mut pairs, v));
        }
        if missing.len() == preds {
            return Ok(false);
        }
        self.fill_missing_loads(
            block,
            prev,
            id,
            (address, step, base_phi, want.offset),
            pairs,
            missing,
        )
    }

    fn fill_missing_loads(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
        (address, step, base_phi, offset): (Value, InstId, InstId, i64),
        mut pairs: Vec<Value>,
        missing: Vec<u32>,
    ) -> Result<bool, BadAlloc> {
        let mut speculates = false;
        let body = self.body();
        let program = self.c.program();
        let instructions = InstructionWindow::new(body);
        if let Some(blk) = body.blocks.get(block as usize) {
            let mut i = blk.first;
            while i != id && !speculates {
                let Some(inst) = instructions.link(i) else {
                    break;
                };
                speculates = may_unwind(program, inst);
                i = inst.next;
            }
        }
        // Take the original load snapshot before any predecessor append
        // can move the instruction buffer.
        let Some(&load) = body.instructions.get(id as usize) else {
            return Ok(false);
        };
        for pair in pairs.as_chunks_mut::<2>().0 {
            if !pair[1].is(ValueKind::None) {
                continue;
            }
            let pred = pair[0].index;
            let edge = if self.c.cfg.succ_count(pred) == 1 {
                kNoId
            } else {
                block
            };
            let mut at_address = address;
            if step != kNoId {
                let body = self.body();
                let Some(&step_inst) = body.instructions.get(step as usize) else {
                    return Ok(false);
                };
                let mut recompute = step_inst;
                if base_phi != kNoId
                    && let Some(phi_inst) = body.instructions.get(base_phi as usize)
                {
                    recompute.ops[0] = phi_incoming(body, phi_inst, pred);
                }
                at_address =
                    crate::compat::cpp_try!(self.append_before_jump(pred, recompute, edge));
                if base_phi != kNoId {
                    // The incoming pointer may already include the loop stride.
                    // Keep that displacement when translating the original address step.
                    let mut facts = self.facts_of(recompute.ops[0]);
                    facts.offset = facts.offset.wrapping_add(offset);
                    self.address[at_address.index as usize] = facts;
                }
            } else if base_phi != kNoId {
                let body = self.body();
                if let Some(phi_inst) = body.instructions.get(base_phi as usize) {
                    at_address = phi_incoming(body, phi_inst, pred);
                }
            }
            let mut copy = load;
            copy.ops[0] = at_address;
            if speculates {
                copy.flags &= !IF_TYPED.0;
            }
            pair[1] = crate::compat::cpp_try!(self.append_before_jump(pred, copy, edge));
        }
        let result = self.replace_with_phi(block, prev, id, &pairs).map(|_| true);
        drop(missing);
        drop(pairs);
        result
    }

    pub(super) fn append_before_jump(
        &mut self,
        block: BlockId,
        mut copy: Instruction,
        join: BlockId,
    ) -> Result<Value, BadAlloc> {
        // Append takes a stack copy; all later accesses reproject vectors,
        // with no retained element borrow.
        {
            let b = self.body_mut();
            let original = copy.result;
            copy.next = kNoId;
            let at = crate::compat::cpp_try!(append_instruction(&mut *b, copy));
            let temp_type = b
                .temps
                .get(original as usize)
                .map_or(Type::scalar(TypeKind::Void), |t| t.r#type);
            let result = crate::compat::cpp_try!(append_temp(b, temp_type, at,));
            if let Some(inst) = b.instructions.get_mut(at as usize) {
                inst.result = result;
            }
            if let Some(&orig) = self.address.get(original as usize) {
                crate::compat::cpp_try!(vector::resize(
                    &mut self.address,
                    result.wrapping_add(1) as usize,
                    AddressFacts::default(),
                ));
                if let Some(slot) = self.address.get_mut(result as usize) {
                    *slot = orig;
                }
            }
            if join != kNoId {
                crate::compat::cpp_try!(vector::push(
                    &mut self.edge_loads,
                    EdgeLoad {
                        pred: block,
                        join,
                        inst: at
                    }
                ));
                return Ok(Value::temp(result));
            }
            let b = self.body_mut();
            let last = b.blocks.get(block as usize).map_or(kNoId, |blk| blk.last);
            let after = previous_in_block(b, block, last);
            insert_after(b, block, after, at);
            if self.c.block_of.len() <= at as usize {
                crate::compat::cpp_try!(vector::resize(
                    &mut self.c.block_of,
                    at.wrapping_add(1) as usize,
                    kNoId,
                ));
            }
            if let Some(slot) = self.c.block_of.get_mut(at as usize) {
                *slot = block;
            }
            self.c.invalidate_block_of();
            if let Some(slot) = self.lists.get_mut(block as usize) {
                slot.1 = 0;
            }
            Ok(Value::temp(result))
        }
    }
    pub(super) fn replace_with_phi(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
        pairs: &[Value],
    ) -> Result<(), BadAlloc> {
        // Fields are copied before unlinking; no graph borrow spans
        // place_phi's fallible appends.
        let Some(&inst) = self.body().instructions.get(id as usize) else {
            return Ok(());
        };
        unlink_after(self.body_mut(), block, prev, id);
        self.place_phi(block, inst.result, inst.r#type, pairs)
    }
    #[inline(never)]
    pub(super) fn place_phi(
        &mut self,
        block: BlockId,
        result: TempId,
        t: Type,
        pairs: &[Value],
    ) -> Result<(), BadAlloc> {
        // Each graph/context mutation has a temporary borrow ending before the
        // next demand.
        {
            let b = self.body_mut();
            let mut merged = make_instruction(Opcode::Phi, t);
            merged.extra_first = {
                let hoisted = append_operands(b, pairs, pairs.len() as u32);
                crate::compat::cpp_try!(hoisted)
            };
            merged.extra_count = pairs.len() as u32;
            merged.result = result;
            let m = crate::compat::cpp_try!(append_instruction(&mut *b, merged));
            if let Some(temp) = b.temps.get_mut(result as usize) {
                temp.def = m;
            }
            insert_after(b, block, kNoId, m);
            if self.c.block_of.len() <= m as usize {
                crate::compat::cpp_try!(vector::resize(
                    &mut self.c.block_of,
                    m.wrapping_add(1) as usize,
                    kNoId,
                ));
            }
            if let Some(slot) = self.c.block_of.get_mut(m as usize) {
                *slot = block;
            }
            self.c.invalidate_block_of();
            increment_loads(self.c.stats);
            self.changed = true;
            Ok(())
        }
    }
}
pub(super) fn chain_above(cfg: &Cfg, block: BlockId, chain: &mut [BlockId; kChainBlocks]) -> usize {
    let mut length = 0;
    let Some(&first_pred) = cfg.pred.row_slice(block).first() else {
        return 0;
    };
    let mut b = first_pred;
    loop {
        if length == kChainBlocks
            || cfg
                .flags
                .get(b as usize)
                .is_none_or(|&f| f & (BF_HANDLER | BF_ADDRESS) != 0)
            || b == block
        {
            return 0;
        }
        chain[length] = b;
        length += 1;
        let row = cfg.pred.row_slice(b);
        if row.len() >= 2 {
            return length;
        }
        let Some(&next_b) = row.first() else {
            return 0;
        };
        b = next_b;
    }
}
// Narrow counter adaptations preserve the telemetry-off no-op and wrapping.
pub(super) fn increment_loads(stats: &mut super::super::optimizer_h::OptimizerStats) {
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.loads_reused = stats.loads_reused.wrapping_add(1);
    }
    #[cfg(feature = "telemetry-off")]
    {
        stats.loads_reused.pre_increment();
    }
}
pub(super) fn increment_stores(stats: &mut super::super::optimizer_h::OptimizerStats) {
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.stores_removed = stats.stores_removed.wrapping_add(1);
    }
    #[cfg(feature = "telemetry-off")]
    {
        stats.stores_removed.pre_increment();
    }
}
// Process teardown occurs after all compiler users end; the callback holds no
// stack identities and takes the pool exactly once without unwinding.
pub(super) extern "C" fn drop_pool(_: *mut std::ffi::c_void) {
    POOL.with(|cell| drop(cell.borrow_mut().take()));
}
// Walk linked instructions only. Earlier passes often leave detached
// loads and stores in the arena after promoting the last slot. Calls can
// be reused even in a body without explicit memory operations.
fn has_forwarding_candidate(body: &FunctionBody) -> bool {
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while let Some(inst) = body.instructions.get(i as usize) {
            if matches!(
                inst.op,
                Opcode::Load | Opcode::Store | Opcode::CopyObject | Opcode::ZeroInit | Opcode::Call
            ) {
                return true;
            }
            i = inst.next;
        }
    }
    false
}

pub fn forward_memory(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !has_forwarding_candidate(&context.body) {
        return Ok(false);
    }
    let changed = POOL.with(|cell| {
        let mut pool = cell.borrow_mut();
        let slot = pool.get_or_insert_with(|| {
            let created = Pool::default();
            crate::compat::static_destructors::register(drop_pool, 0);
            created
        });
        let mut pass = MemoryForwarding::new(context);
        pass.exchange(slot);
        let changed = crate::compat::cpp_try!(pass.run());
        pass.exchange(slot);
        Ok(changed)
    })?;
    if changed {
        crate::compat::cpp_try!(super::super::cfg_cleanup_cpp::restore_definition_order(
            context,
        ));
    }
    Ok(changed)
}
