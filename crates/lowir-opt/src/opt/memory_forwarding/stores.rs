use super::*;

/// Sets the bits `start..end`.
fn cover(bits: &mut [u64], start: usize, end: usize) {
    for (w, word) in bits.iter_mut().enumerate() {
        let from = start.max(w * 64);
        let to = end.min(w * 64 + 64);
        if from < to {
            *word |= (u64::MAX >> (64 - (to - from))) << (from - w * 64);
        }
    }
}

impl<'a, 'ctx> MemoryForwarding<'a, 'ctx> {
    #[inline(never)]
    pub(super) fn absorb_zero_store(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
        zero: InstId,
    ) -> Option<Instruction> {
        // Copy the store and end the zero instruction's element borrow before
        // unlinking the store.
        let (&store, zero_op0) = {
            let instructions = &self.body().instructions;
            (
                instructions.get(id as usize)?,
                instructions.get(zero as usize)?.ops[0],
            )
        };
        let width = storage_bytes(store.r#type);
        let a = self.facts_of(store.ops[1]);
        let b = self.facts_of(zero_op0);
        let body = self.body_mut();
        let zero_inst = body.instructions.get_mut(zero as usize)?;
        if zero_inst.flags & IF_VOLATILE.0 != 0
            || a.base == ValueKind::None
            || a.base != b.base
            || a.index != b.index
            || a.offset.wrapping_add(width as i64) != b.offset
        {
            return None;
        }
        let mut align = u32::from(zero_inst.sub).min(width.trailing_zeros());
        if a.base == ValueKind::Slot
            && a.offset >= 0
            && let Some(slot) = body.slots.get(a.index as usize)
        {
            let offset_align = if a.offset == 0 {
                63
            } else {
                (a.offset as u64).trailing_zeros()
            };
            align = align.max((slot.r#type.align_log2() as u32).min(offset_align));
        }
        zero_inst.ops[0] = store.ops[1];
        zero_inst.immediate = zero_inst.immediate.wrapping_add(width as i64);
        zero_inst.sub = align as u8;
        let updated = *zero_inst;
        unlink_after(body, block, prev, id);
        increment_stores(self.c.stats);
        self.changed = true;
        Some(updated)
    }
    #[inline(never)]
    pub(super) fn known_copy(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
    ) -> Result<InstId, BadAlloc> {
        // Instructions are copied before relocation; each subsequent write
        // reprojects current storage.
        {
            let Some(&copy) = self.body().instructions.get(id as usize) else {
                return Ok(kNoId);
            };
            let bytes = copy.immediate as u64;
            let src = self.facts_of(copy.ops[0]);
            if copy.flags & IF_VOLATILE.0 != 0
                || bytes == 0
                || bytes > kKnownCopyBytes
                || src.base == ValueKind::None
            {
                return Ok(kNoId);
            }
            // Which bytes are known, by bit. Most copies are not known whole.
            let mut covered = [0u64; (kKnownCopyBytes / 64) as usize];
            for r in &self.zeros {
                if r.base.base == src.base && r.base.index == src.index {
                    let start = r.start.max(src.offset);
                    let end = r.end.min(src.offset.wrapping_add(bytes as i64));
                    if start < end {
                        let lo = start.wrapping_sub(src.offset) as usize;
                        let hi = end.wrapping_sub(src.offset) as usize;
                        cover(&mut covered, lo, hi);
                    }
                }
            }
            let b = self.body();
            // The bytes of the source that a store of a literal left, and the
            // literal's low half.
            let stored = |found: &Known| {
                if found.generation != self.generation
                    || !found.value.is(ValueKind::Integer)
                    || !(found.r#type.is_pointer()
                        || (found.r#type.is_integer() && found.r#type.kind() != TypeKind::I128))
                {
                    return None;
                }
                let at = found.at;
                let offset = at.offset.wrapping_sub(src.offset);
                let size = found.bytes as i64;
                if at.base != src.base
                    || at.index != src.index
                    || offset < 0
                    || offset.wrapping_add(size) > bytes as i64
                {
                    return None;
                }
                let lit = b.literals.get(found.value.index as usize)?;
                Some((offset as usize, (offset + size) as usize, lit.low))
            };
            for entry in self.store.live_values() {
                if let Some((start, end, _)) = stored(&entry.known) {
                    cover(&mut covered, start, end);
                }
            }
            let mut all = [0u64; (kKnownCopyBytes / 64) as usize];
            cover(&mut all, 0, bytes as usize);
            if covered != all {
                return Ok(kNoId);
            }
            let mut image = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut image, bytes as usize, 0u8));
            for entry in self.store.live_values() {
                if let Some((start, end, low)) = stored(&entry.known) {
                    for (x, byte) in image[start..end].iter_mut().enumerate() {
                        *byte = (low >> (8 * x)) as u8;
                    }
                }
            }
            let mut narrow = Vec::new();
            let mut whole = Vec::new();
            for (chunk_idx, chunk) in image.chunks(8).enumerate() {
                let c = (chunk_idx as u64) * 8;
                let mut lo = 8u64;
                let mut hi = 0u64;
                for (x, &byte) in chunk.iter().enumerate() {
                    if byte != 0 {
                        lo = lo.min(x as u64);
                        hi = (x as u64) + 1;
                    }
                }
                let mut at = c;
                let mut width = 8u64;
                while at < c + 8 && at < bytes {
                    if at + width <= bytes {
                        crate::compat::cpp_try!(vector::push(&mut whole, (at, width)));
                        at += width;
                    }
                    width >>= 1;
                }
                if hi == 0 {
                    continue;
                }
                let mut shift = 0u32;
                while (lo >> shift) != ((hi - 1) >> shift) {
                    shift += 1;
                }
                let width = 1u64 << shift;
                let at = c + ((lo >> shift) << shift);
                if at + width > bytes {
                    return Ok(kNoId);
                }
                crate::compat::cpp_try!(vector::push(&mut narrow, (at, width)));
            }
            let zeroing = !(whole.len() <= kWholeCopyStores
                && whole.len() < (narrow.len() as u64 + bytes.div_ceil(16) + 1) as usize);
            if zeroing && narrow.len() > kKnownCopyStores {
                return Ok(kNoId);
            }
            let parts = if zeroing { &narrow } else { &whole };
            let dst = copy.ops[1];
            let dst_facts = self.facts_of(dst);
            let b = &mut *self.c.body;
            if let Some(zero) = b.instructions.get_mut(id as usize) {
                zero.op = Opcode::ZeroInit;
                zero.r#type = Type::scalar(TypeKind::Void);
                zero.ops[0] = dst;
                zero.ops[1] = Value::none();
            }
            let mut after = id;
            for &(offset, width) in parts {
                let mut address = dst;
                if offset != 0 {
                    let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                    index.sub = super::super::ir_symbol_model_h::IPK_FIELD.0;
                    index.ops[0] = dst;
                    index.ops[1] =
                        crate::compat::cpp_try!(integer_value(b, integer_literal(offset as i64),));
                    index.location = copy.location;
                    let at = crate::compat::cpp_try!(append_instruction(&mut *b, index));
                    let pointer = b.pointer_type();
                    let t = crate::compat::cpp_try!(append_temp(b, pointer, at,));
                    if let Some(inst_mut) = b.instructions.get_mut(at as usize) {
                        inst_mut.result = t;
                    }
                    insert_after(b, block, after, at);
                    after = at;
                    crate::compat::cpp_try!(vector::resize(
                        &mut self.address,
                        b.temps.len(),
                        AddressFacts::default(),
                    ));
                    crate::compat::cpp_try!(vector::resize(
                        &mut self.repl,
                        b.temps.len(),
                        Value::none(),
                    ));
                    if dst_facts.base != ValueKind::None
                        && let Some(addr_slot) = self.address.get_mut(t as usize)
                    {
                        *addr_slot = dst_facts;
                        addr_slot.offset = addr_slot.offset.wrapping_add(offset as i64);
                    }
                    address = Value::temp(t);
                }
                let mut value = 0u64;
                if let Some(slice) = image.get(offset as usize..(offset + width) as usize) {
                    for (x, &byte) in slice.iter().enumerate() {
                        value |= (byte as u64) << (8 * x);
                    }
                }
                let kind = if width == 1 {
                    TypeKind::U8
                } else if width == 2 {
                    TypeKind::U16
                } else if width == 4 {
                    TypeKind::U32
                } else {
                    TypeKind::I64
                };
                let mut store = make_instruction(Opcode::Store, Type::scalar(kind));
                store.ops[0] =
                    crate::compat::cpp_try!(integer_value(b, integer_literal(value as i64),));
                store.ops[1] = address;
                store.location = copy.location;
                let at = crate::compat::cpp_try!(append_instruction(&mut *b, store));
                insert_after(b, block, after, at);
                after = at;
            }
            increment_loads(self.c.stats);
            self.changed = true;
            let b = self.body_mut();
            let first = if zeroing {
                id
            } else {
                let first = b
                    .instructions
                    .get(id as usize)
                    .map_or(kNoId, |inst| inst.next);
                unlink_after(b, block, prev, id);
                first
            };
            drop(whole);
            drop(narrow);
            drop(image);
            Ok(first)
        }
    }
    #[inline(never)]
    pub(super) fn tile_parts(
        &self,
        at: AddressFacts,
        bytes: u64,
        floats: bool,
        parts: &mut [MovedPart; kWholeCopyStores],
    ) -> usize {
        {
            let body = self.body();
            let mut count = 0;
            for entry in self.store.live_values() {
                let found = &entry.known;
                // Most values that are known belong to another object.
                if found.at.index != at.index
                    || found.at.base != at.base
                    || found.generation != self.generation
                {
                    continue;
                }
                let real = floats && matches!(found.r#type.kind(), TypeKind::F32 | TypeKind::F64);
                if !(found.value.is(ValueKind::Integer)
                    || found.value.is(ValueKind::Temp)
                    || (real && found.value.is(ValueKind::Float)))
                    || !(real
                        || found.r#type.is_pointer()
                        || found.r#type.is_vector()
                        || (found.r#type.is_integer() && found.r#type.kind() != TypeKind::I128))
                    || (found.value.is(ValueKind::Temp)
                        && body
                            .temps
                            .get(found.value.index as usize)
                            .is_some_and(|t| t.r#type != found.r#type))
                {
                    continue;
                }
                let offset = found.at.offset.wrapping_sub(at.offset);
                if offset < 0 || offset.wrapping_add(found.bytes as i64) > bytes as i64 {
                    continue;
                }
                if count >= kWholeCopyStores {
                    return 0;
                }
                let mut k = count;
                count += 1;
                while k > 0 && parts[k - 1].offset > offset as u64 {
                    parts[k] = parts[k - 1];
                    k -= 1;
                }
                if let Some(slot) = parts.get_mut(k) {
                    *slot = MovedPart {
                        offset: offset as u64,
                        r#type: found.r#type,
                        value: found.value,
                        written: found.written,
                        recent: found.loops == self.loops,
                    };
                }
            }
            let mut next = 0u64;
            let count = count.min(kWholeCopyStores);
            for part in &parts[..count] {
                if part.offset != next {
                    return 0;
                }
                next = next.wrapping_add(storage_bytes(part.r#type));
            }
            if next == bytes { count } else { 0 }
        }
    }
    #[inline(never)]
    pub(super) fn store_parts(
        &mut self,
        block: BlockId,
        mut after: InstId,
        dst: Value,
        parts: &[MovedPart],
        location: u32,
    ) -> Result<InstId, BadAlloc> {
        // IDs and copied values survive appends; each subsequent write
        // reprojects the relocated storage.
        {
            let dst_facts = self.facts_of(dst);
            let b = &mut *self.c.body;
            for part in parts {
                let mut address = dst;
                if part.offset != 0 {
                    let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                    index.sub = super::super::ir_symbol_model_h::IPK_FIELD.0;
                    index.ops[0] = dst;
                    index.ops[1] = crate::compat::cpp_try!(integer_value(
                        b,
                        integer_literal(part.offset as i64),
                    ));
                    index.location = location;
                    let at = crate::compat::cpp_try!(append_instruction(&mut *b, index));
                    let pointer = b.pointer_type();
                    let t = crate::compat::cpp_try!(append_temp(b, pointer, at,));
                    if let Some(inst_mut) = b.instructions.get_mut(at as usize) {
                        inst_mut.result = t;
                    }
                    insert_after(b, block, after, at);
                    after = at;
                    crate::compat::cpp_try!(vector::resize(
                        &mut self.address,
                        b.temps.len(),
                        AddressFacts::default(),
                    ));
                    crate::compat::cpp_try!(vector::resize(
                        &mut self.repl,
                        b.temps.len(),
                        Value::none(),
                    ));
                    if dst_facts.base != ValueKind::None
                        && let Some(addr_slot) = self.address.get_mut(t as usize)
                    {
                        *addr_slot = dst_facts;
                        addr_slot.offset = addr_slot.offset.wrapping_add(part.offset as i64);
                    }
                    address = Value::temp(t);
                }
                let mut store = make_instruction(Opcode::Store, part.r#type);
                store.ops[0] = part.value;
                store.ops[1] = address;
                store.location = location;
                let at = crate::compat::cpp_try!(append_instruction(&mut *b, store));
                insert_after(b, block, after, at);
                after = at;
            }
            Ok(after)
        }
    }
    #[inline(never)]
    pub(super) fn field_copy(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
    ) -> Result<InstId, BadAlloc> {
        // Copy the original instruction before insertion, and read its link
        // after growth.
        {
            let Some(&copy) = self.body().instructions.get(id as usize) else {
                return Ok(kNoId);
            };
            let bytes = copy.immediate as u64;
            let src = self.facts_of(copy.ops[0]);
            if copy.flags & IF_VOLATILE.0 != 0
                || bytes == 0
                || bytes > 8 * kWholeCopyStores as u64
                || src.base == ValueKind::None
            {
                return Ok(kNoId);
            }
            let mut parts = [MovedPart {
                offset: 0,
                r#type: Type::scalar(TypeKind::Void),
                value: Value::none(),
                written: false,
                recent: false,
            }; kWholeCopyStores];
            let count = self.tile_parts(src, bytes, false, &mut parts);
            if count == 0 {
                return Ok(kNoId);
            }
            crate::compat::cpp_try!(self.store_parts(
                block,
                id,
                copy.ops[1],
                &parts[..count.min(kWholeCopyStores)],
                copy.location
            ));
            increment_loads(self.c.stats);
            self.changed = true;
            let b = self.body_mut();
            let first = b
                .instructions
                .get(id as usize)
                .map_or(kNoId, |inst| inst.next);
            unlink_after(b, block, prev, id);
            Ok(first)
        }
    }
    #[inline(never)]
    pub(super) fn moved_load(
        &mut self,
        block: BlockId,
        prev: InstId,
        id: InstId,
        load: Instruction,
        at: AddressFacts,
    ) -> Result<InstId, BadAlloc> {
        // Instruction copies and IDs are saved across store emission, and
        // operand walks are limited to read-only scopes between graph edits.
        {
            let t = load.r#type;
            let scalar = t.is_pointer()
                || matches!(t.kind(), TypeKind::F32 | TypeKind::F64)
                || (t.is_integer() && !matches!(t.kind(), TypeKind::I128 | TypeKind::I1));
            if at.base == ValueKind::None
                || load.flags & IF_TYPED.0 != 0
                || !(scalar || t.is_vector())
            {
                return Ok(kNoId);
            }
            let mut parts = [MovedPart {
                offset: 0,
                r#type: Type::scalar(TypeKind::Void),
                value: Value::none(),
                written: false,
                recent: false,
            }; kWholeCopyStores];
            let count = self.tile_parts(at, storage_bytes(t), true, &mut parts);
            let count = count.min(kWholeCopyStores);
            if count == 0 || (count == 1 && parts[0].r#type == t) {
                return Ok(kNoId);
            }
            let mut written = false;
            for part in &parts[..count] {
                written = written || part.written;
            }
            if !written {
                return Ok(kNoId);
            }
            let value = Value::temp(load.result);
            let b = &*self.c.body;
            let instructions = InstructionWindow::new(b);
            let reads = |inst: &Instruction| {
                let mut found = false;
                for_each_operand_const(b, inst, |v| {
                    found = found || *v == value;
                    Ok::<(), std::convert::Infallible>(())
                })
                .unwrap();
                found
            };
            let mut before = id;
            let mut use_id = load.next;
            let mut n = 0;
            let mut store = None;
            while let Some(inst) = instructions.link(use_id) {
                if reads(inst) {
                    store = Some(*inst);
                    break;
                }
                if n == kMoveScan {
                    return Ok(kNoId);
                }
                before = use_id;
                use_id = inst.next;
                n += 1;
            }
            let Some(store) = store else {
                return Ok(kNoId);
            };
            if store.op != Opcode::Store
                || store.flags & IF_VOLATILE.0 != 0
                || store.ops[0] != value
                || store.ops[1] == value
                || store.r#type != t
            {
                return Ok(kNoId);
            }
            if !self.uses_counted {
                crate::compat::cpp_try!(count_uses(b, &mut self.uses));
                self.uses_counted = true;
            }
            if self.uses.get(load.result as usize) != Some(&1) {
                return Ok(kNoId);
            }
            let mut dst = store.ops[1];
            while dst.is(ValueKind::Temp)
                && let Some(&r) = self.repl.get(dst.index as usize)
                && !r.is(ValueKind::None)
            {
                dst = r;
            }
            let last = crate::compat::cpp_try!(self.store_parts(
                block,
                use_id,
                dst,
                &parts[..count],
                store.location
            ));
            let b = &*self.c.body;
            crate::compat::cpp_try!(vector::resize(&mut self.uses, b.temps.len(), 0));
            let mut count_operands = |inst: &Instruction, step: i32| {
                for_each_operand_const(b, inst, |v| {
                    if v.is(ValueKind::Temp)
                        && let Some(uses) = self.uses.get_mut(v.index as usize)
                    {
                        *uses = uses.wrapping_add_signed(step);
                    }
                    Ok::<(), std::convert::Infallible>(())
                })
                .unwrap();
            };
            let instructions = InstructionWindow::new(b);
            let stop = instructions.link(last).map_or(kNoId, |inst| inst.next);
            let mut k = instructions.link(use_id).map_or(kNoId, |inst| inst.next);
            while k != stop {
                let Some(inst) = instructions.link(k) else {
                    break;
                };
                count_operands(inst, 1);
                k = inst.next;
            }
            count_operands(&store, -1);
            count_operands(&load, -1);
            let b = &mut *self.c.body;
            unlink_after(b, block, before, use_id);
            unlink_after(b, block, prev, id);
            increment_loads(self.c.stats);
            self.changed = true;
            Ok(if prev == kNoId {
                b.blocks.get(block as usize).map_or(kNoId, |blk| blk.first)
            } else {
                b.instructions
                    .get(prev as usize)
                    .map_or(kNoId, |inst| inst.next)
            })
        }
    }
    #[inline(never)]
    pub(super) fn drop_unread_writes(&mut self) -> Result<(), BadAlloc> {
        // Traversal indexes and copied records outlive no structural mutation.
        // read has one entry per slot, assigned here, and escaped one per slot
        // (escapes); a fact whose base is Slot carries a slot id (address
        // facts).
        let b = &mut *self.c.body;
        crate::compat::cpp_try!(vector::resize(
            &mut self.address,
            b.temps.len(),
            AddressFacts::default(),
        ));
        if !self.escaped.contains(&0) {
            return Ok(());
        }
        let mut read = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut read, b.slots.len(), 0u8));
        if self.any_passed {
            for (dst, &src) in read.iter_mut().zip(&self.passed) {
                *dst = src;
            }
        }
        let mut unread = self
            .escaped
            .iter()
            .zip(&read)
            .filter(|&(&e, &r)| e == 0 && r == 0)
            .count();
        if unread == 0 {
            return Ok(());
        }
        #[inline(always)]
        fn slot_of(address: &[AddressFacts], v: Value) -> Option<u32> {
            if v.is(ValueKind::Slot) {
                Some(v.index)
            } else if v.is(ValueKind::Temp) {
                let f = address.get(v.index as usize)?;
                (f.base == ValueKind::Slot).then_some(f.index)
            } else {
                None
            }
        }
        IndexSpace::with3(
            b.blocks.len(),
            b.instructions.len(),
            b.slots.len(),
            |blks, insts, slots| {
                let blocks = blks.slice(&b.blocks);
                let instructions = insts.slice(&b.instructions);
                let escaped_d = slots.slice(&self.escaped);
                let mut read_d = slots.slice_mut(&mut read);
                'scan: for &blk_raw in &b.layout {
                    let mut i = blocks[blks.expect(blk_raw)].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &instructions[id];
                        if (inst.op == Opcode::Load || inst.op == Opcode::CopyObject)
                            && let Some(slot) = slot_of(&self.address, inst.ops[0])
                        {
                            let s = slots.expect(slot);
                            if read_d[s] == 0 {
                                read_d[s] = 1;
                                if escaped_d[s] == 0 {
                                    unread -= 1;
                                    if unread == 0 {
                                        break 'scan;
                                    }
                                }
                            }
                        }
                        i = inst.next;
                    }
                }
            },
        );
        if unread == 0 {
            return Ok(());
        }
        IndexSpace::with3(
            b.blocks.len(),
            b.instructions.len(),
            b.slots.len(),
            |blks, insts, slots| {
                let escaped_d = slots.slice(&self.escaped);
                let read_d = slots.slice(&read);
                let mut blocks_d = blks.slice_mut(&mut b.blocks);
                let mut insts_d = insts.slice_mut(&mut b.instructions);
                for &block_raw in &b.layout {
                    let block = blks.expect(block_raw);
                    let mut prev = OptIdx::NONE;
                    let mut i = blocks_d[block].first;
                    while let Some(id) = insts.next_link(i) {
                        let (op, next, flags, op0, op1) = {
                            let inst = &insts_d[id];
                            (inst.op, inst.next, inst.flags, inst.ops[0], inst.ops[1])
                        };
                        let remove = flags & IF_VOLATILE.0 == 0
                            && (op == Opcode::Store
                                || op == Opcode::CopyObject
                                || op == Opcode::ZeroInit)
                            && slot_of(
                                &self.address,
                                if op == Opcode::ZeroInit { op0 } else { op1 },
                            )
                            .and_then(|slot| slots.get(slot))
                            .is_some_and(|s| escaped_d[s] == 0 && read_d[s] == 0);
                        if remove {
                            unlink_after_dense(&mut blocks_d, &mut insts_d, block, prev, id);
                            increment_stores(self.c.stats);
                            self.changed = true;
                        } else {
                            prev = id.opt();
                        }
                        i = next;
                    }
                }
            },
        );
        Ok(())
    }
    #[inline(never)]
    pub(super) fn may_read_slot(
        &mut self,
        inst: &Instruction,
        slot: u32,
        bytes: u64,
    ) -> Result<bool, BadAlloc> {
        if inst.op == Opcode::Asm
            || inst.op == Opcode::Call
            || is_eh_instruction(inst.op)
            || inst.op == Opcode::Throw
            || inst.op == Opcode::Resume
        {
            return Ok(true);
        }
        if inst.op == Opcode::Addr
            || inst.op == Opcode::Index
            || (inst.op == Opcode::Copy && inst.r#type.is_pointer())
        {
            return Ok(false);
        }
        let own = AddressFacts {
            base: ValueKind::Slot,
            index: slot,
            offset: 0,
        };
        if inst.op == Opcode::Load {
            if inst.flags & IF_VOLATILE.0 != 0 {
                return Ok(true);
            }
            let size = storage_bytes(inst.r#type);
            let f = self.facts_of(inst.ops[0]);
            if f.base == ValueKind::Slot && f.index == slot {
                return Ok(true);
            }
            return Ok(f.base != ValueKind::Slot
                && f.base != ValueKind::Symbol
                && size <= bytes
                && crate::compat::cpp_try!(self.may_alias(&f, size, &own, bytes)));
        }
        if inst.op == Opcode::CopyObject {
            let size = inst.immediate as u64;
            let f = self.facts_of(inst.ops[0]);
            if (f.base == ValueKind::Slot && f.index == slot)
                || (f.base != ValueKind::Slot
                    && f.base != ValueKind::Symbol
                    && size <= bytes
                    && crate::compat::cpp_try!(self.may_alias(&f, size, &own, bytes)))
            {
                return Ok(true);
            }
        }
        let mut named = false;
        let mut position = 0u32;
        let body = &*self.c.body;
        let address = &self.address;
        // The visitor mutates only local scalars.
        let result = for_each_operand_const(
            body,
            inst,
            #[inline(always)]
            |v| {
                let at = position;
                position = position.wrapping_add(1);
                let address_use = (inst.op == Opcode::Load && at == 0)
                    || (inst.op == Opcode::Store && at == 1)
                    || (inst.op == Opcode::CopyObject && at <= 1)
                    || (inst.op == Opcode::ZeroInit && at == 0);
                if !address_use {
                    let f = Self::facts_in(address, body, *v);
                    named = named || (f.base == ValueKind::Slot && f.index == slot);
                }
                Ok::<(), std::convert::Infallible>(())
            },
        );
        let Ok(()) = result;
        Ok(named)
    }
    pub(super) fn may_write_slot(
        &mut self,
        inst: &Instruction,
        slot: u32,
        bytes: u64,
    ) -> Result<bool, BadAlloc> {
        if inst.op == Opcode::Asm {
            return Ok(true);
        }
        let (target, size) = if inst.op == Opcode::Store {
            (inst.ops[1], storage_bytes(inst.r#type))
        } else if inst.op == Opcode::ZeroInit || inst.op == Opcode::CopyObject {
            (
                if inst.op == Opcode::ZeroInit {
                    inst.ops[0]
                } else {
                    inst.ops[1]
                },
                inst.immediate as u64,
            )
        } else {
            return Ok(false);
        };
        let own = AddressFacts {
            base: ValueKind::Slot,
            index: slot,
            offset: 0,
        };
        let f = self.facts_of(target);
        self.may_alias(&f, size, &own, bytes)
    }
    pub(super) fn overwrites_slot(&self, inst: &Instruction, slot: u32, bytes: u64) -> bool {
        let (target, size) = if inst.op == Opcode::Store {
            (inst.ops[1], storage_bytes(inst.r#type))
        } else if inst.op == Opcode::ZeroInit || inst.op == Opcode::CopyObject {
            (
                if inst.op == Opcode::ZeroInit {
                    inst.ops[0]
                } else {
                    inst.ops[1]
                },
                inst.immediate as u64,
            )
        } else {
            (Value::none(), 0)
        };
        let f = if target.is(ValueKind::None) {
            AddressFacts::default()
        } else {
            self.facts_of(target)
        };
        f.base == ValueKind::Slot && f.index == slot && f.offset == 0 && size >= bytes
    }
    #[inline(never)]
    pub(super) fn slot_dead_from(
        &mut self,
        start: BlockId,
        slot: u32,
        bytes: u64,
    ) -> Result<bool, BadAlloc> {
        let mut work = crate::compat::cpp_try!(sequence::copy(&[start]));
        let mut seen = crate::compat::cpp_try!(sequence::copy(&[start]));
        let result = (|| {
            while let Some(block) = work.pop() {
                if self
                    .c
                    .cfg
                    .flags
                    .get(block as usize)
                    .is_none_or(|&f| f & BF_HANDLER != 0)
                {
                    return Ok(false);
                }
                let mut overwritten = false;
                let mut i = self
                    .c
                    .body
                    .blocks
                    .get(block as usize)
                    .map_or(kNoId, |blk| blk.first);
                while !overwritten && i != kNoId {
                    let Some(&inst) = self.c.body.instructions.get(i as usize) else {
                        break;
                    };
                    if crate::compat::cpp_try!(self.may_read_slot(&inst, slot, bytes)) {
                        return Ok(false);
                    }
                    overwritten = self.overwrites_slot(&inst, slot, bytes);
                    i = inst.next;
                }
                if overwritten {
                    continue;
                }
                for &s in self.c.cfg.succ.row_slice(block) {
                    if seen.contains(&s) {
                        continue;
                    }
                    if seen.len() >= kSinkBlocks {
                        return Ok(false);
                    }
                    crate::compat::cpp_try!(vector::push(&mut seen, s));
                    crate::compat::cpp_try!(vector::push(&mut work, s));
                }
            }
            Ok(true)
        })();
        drop(seen);
        drop(work);
        result
    }
    #[inline(never)]
    pub(super) fn sink_slot_stores(&mut self) -> Result<(), BadAlloc> {
        // Moves reuse instruction identities; no element borrow spans
        // unlink/insert, and the CFG is only read.
        if self.c.level < 2 {
            return Ok(());
        }
        let layout_len = self.body().layout.len();
        let mut at = 0;
        while at < layout_len {
            let mut candidate: Option<StoreCandidate> = None;
            {
                let b = &*self.c.body;
                let cfg = &self.c.cfg;
                IndexSpace::with3(
                    b.blocks.len(),
                    b.instructions.len(),
                    b.slots.len(),
                    |blks, insts, slots| {
                        let blocks = blks.slice(&b.blocks);
                        let instructions = insts.slice(&b.instructions);
                        let slots_d = slots.slice(&b.slots);
                        let succs_csr = cfg.succ.bind(blks, blks);
                        'outer: while let Some(&block_raw) = b.layout.get(at) {
                            at += 1;
                            let block = blks.expect(block_raw);
                            let succs = succs_csr.row(block);
                            let Some(last_id) = insts.get(blocks[block].last) else {
                                continue;
                            };
                            let term = &instructions[last_id];
                            if term.op != Opcode::Branch || succs.len() != 2 || succs[0] == succs[1]
                            {
                                continue;
                            }
                            let mut prev = kNoId;
                            let mut i = blocks[block].first;
                            while let Some(id) = insts.next_link(i) {
                                let inst = &instructions[id];
                                if inst.op == Opcode::Store
                                    && inst.flags & IF_VOLATILE.0 == 0
                                    && inst.ops[1].is(ValueKind::Slot)
                                {
                                    let slot = inst.ops[1].index;
                                    let slot_bytes =
                                        storage_bytes(slots_d[slots.expect(slot)].r#type);
                                    candidate = Some((
                                        block.raw(),
                                        succs[0].raw(),
                                        succs[1].raw(),
                                        id.raw(),
                                        prev,
                                        slot,
                                        slot_bytes,
                                        inst.next,
                                    ));
                                    break 'outer;
                                }
                                prev = id.raw();
                                i = inst.next;
                            }
                        }
                    },
                );
            }
            let Some((block, s0, s1, mut store, mut store_prev, mut slot, mut slot_bytes, mut i)) =
                candidate
            else {
                break;
            };
            let mut prev = store;
            while i != kNoId {
                let Some(&inst) = self.c.body.instructions.get(i as usize) else {
                    break;
                };
                if store != kNoId
                    && (crate::compat::cpp_try!(self.may_read_slot(&inst, slot, slot_bytes))
                        || crate::compat::cpp_try!(self.may_write_slot(&inst, slot, slot_bytes)))
                {
                    store = kNoId;
                }
                if inst.op == Opcode::Store
                    && inst.flags & IF_VOLATILE.0 == 0
                    && inst.ops[1].is(ValueKind::Slot)
                {
                    store = i;
                    store_prev = prev;
                    slot = inst.ops[1].index;
                    slot_bytes = self
                        .c
                        .body
                        .slots
                        .get(slot as usize)
                        .map_or(0, |s| storage_bytes(s.r#type));
                }
                prev = i;
                i = inst.next;
            }
            if store == kNoId {
                continue;
            }
            let Some(&store_inst) = self.c.body.instructions.get(store as usize) else {
                continue;
            };
            if !self.overwrites_slot(&store_inst, slot, slot_bytes) {
                continue;
            }
            let live = if crate::compat::cpp_try!(self.slot_dead_from(s1, slot, slot_bytes)) {
                Some(s0)
            } else if crate::compat::cpp_try!(self.slot_dead_from(s0, slot, slot_bytes)) {
                Some(s1)
            } else {
                None
            };
            let Some(live) = live else {
                continue;
            };
            if self.c.cfg.pred_count(live) != 1
                || self
                    .c
                    .cfg
                    .flags
                    .get(live as usize)
                    .is_none_or(|&f| f & BF_HANDLER != 0)
            {
                continue;
            }
            let b = &mut *self.c.body;
            let mut after = kNoId;
            let mut cur = b.blocks.get(live as usize).map_or(kNoId, |blk| blk.first);
            while let Some(inst) = b.instructions.get(cur as usize) {
                if inst.op != Opcode::Phi {
                    break;
                }
                after = cur;
                cur = inst.next;
            }
            unlink_after(b, block, store_prev, store);
            insert_after(b, live, after, store);
            increment_stores(self.c.stats);
            self.changed = true;
        }
        Ok(())
    }
    pub(super) fn diamond_join(&mut self, block: BlockId) -> Result<bool, BadAlloc> {
        // The CFG and body are only read; only the separate scratch vectors
        // and epoch are written.
        let cfg = &self.c.cfg;
        if cfg.pred_count(block) == 0 {
            return Ok(false);
        }
        if self.arm_mark.len() != self.body().blocks.len() {
            crate::compat::cpp_try!(vector::assign(
                &mut self.arm_mark,
                self.c.body.blocks.len(),
                0,
            ));
        }
        self.arm_epoch = self.arm_epoch.wrapping_add(1);
        self.arms.clear();
        let epoch = self.arm_epoch;
        let block_count = cfg.block_count as usize;
        let max_arms = if self.c.level >= 3 {
            kArmBlocks * 2
        } else {
            kArmBlocks
        };
        IndexSpace::with(block_count, |blks| -> Result<bool, BadAlloc> {
            let idom = cfg.idom.bind_dense(blks, blks);
            let preds = cfg.pred.bind(blks, blks);
            let flags = blks.slice(&cfg.flags);
            let mut marks = blks.slice_mut(&mut self.arm_mark);
            let mut arms = blks.bounded_vec(&mut self.arms);
            let mut from = blks.expect(block);
            let dom = idom[from];
            let mut walked = 0usize;
            loop {
                let row = preds.row(from);
                if row.is_empty() {
                    return Ok(false);
                }
                for &p in row {
                    if p.opt() == dom {
                        continue;
                    }
                    let mark = &mut marks[p];
                    if *mark == epoch {
                        continue;
                    }
                    if arms.len() == max_arms || flags[p] & BF_HANDLER != 0 {
                        return Ok(false);
                    }
                    *mark = epoch;
                    crate::compat::cpp_try!(arms.push(p));
                }
                let Some(&next_from) = arms.as_slice().get(walked) else {
                    return Ok(true);
                };
                from = next_from;
                walked += 1;
            }
        })
    }
}

type StoreCandidate = (BlockId, BlockId, BlockId, InstId, InstId, u32, u64, InstId);
