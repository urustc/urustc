use super::*;

#[inline(always)]
fn stepped<'t>(
    tmps: IndexSpace<'t>,
    lazy_alloc: &mut LazyAlloc<'t, '_>,
    op0: Value,
    res: ValidIdx<'t>,
) {
    if let Some(alloc_d) = lazy_alloc.alloc_mut()
        && op0.is(ValueKind::Temp)
        && let Some(src_t) = tmps.get(op0.index)
    {
        let src = alloc_d[src_t];
        alloc_d[res] = src;
    }
}

#[inline(always)]
fn facts_dense<'t>(
    tmps: IndexSpace<'t>,
    address: &DenseSliceMut<'t, '_, AddressFacts>,
    temps: DenseSlice<'t, '_, Temp>,
    v: Value,
) -> AddressFacts {
    let mut f = AddressFacts::default();
    if v.is(ValueKind::Slot) || v.is(ValueKind::Symbol) {
        f.base = v.kind;
        f.index = v.index;
        return f;
    }
    if v.is(ValueKind::Temp)
        && let Some(t) = tmps.get(v.index)
    {
        let stored = address[t];
        if stored.base != ValueKind::None || !temps[t].r#type.is_pointer() {
            return stored;
        }
        f.base = ValueKind::Temp;
        f.index = v.index;
    }
    f
}
enum LazyAlloc<'t, 'a> {
    Empty(&'a mut Vec<TempId>, &'a mut Vec<u8>),
    Bound(DenseSliceMut<'t, 'a, TempId>, DenseSliceMut<'t, 'a, u8>),
    Vacant,
}
impl<'t, 'a> LazyAlloc<'t, 'a> {
    #[inline(always)]
    fn alloc_mut(&mut self) -> Option<&mut DenseSliceMut<'t, 'a, TempId>> {
        match self {
            Self::Bound(a, _) => Some(a),
            _ => None,
        }
    }
    #[inline(always)]
    fn pair_mut(&mut self) -> Option<(DenseSlice<'t, '_, TempId>, &mut DenseSliceMut<'t, 'a, u8>)> {
        match self {
            Self::Bound(a, l) => Some((a.as_ref(), l)),
            _ => None,
        }
    }
    #[cold]
    #[inline(never)]
    fn init_cold(&mut self, tmps: IndexSpace<'t>) -> Result<(), BadAlloc> {
        let Self::Empty(a, l) = mem::replace(self, Self::Vacant) else {
            unreachable!();
        };
        if let Err(e) = vector::assign(a, tmps.len(), kNoId) {
            *self = Self::Empty(a, l);
            return Err(e);
        }
        if let Err(e) = vector::assign(l, tmps.len(), 0) {
            *self = Self::Empty(a, l);
            return Err(e);
        }
        if tmps.is_empty() {
            *self = Self::Empty(a, l);
        } else {
            *self = Self::Bound(
                tmps.slice_mut(a.as_mut_slice()),
                tmps.slice_mut(l.as_mut_slice()),
            );
        }
        Ok(())
    }
    #[inline(always)]
    fn ensure_alloc_mut(
        &mut self,
        tmps: IndexSpace<'t>,
    ) -> Result<Option<&mut DenseSliceMut<'t, 'a, TempId>>, BadAlloc> {
        if matches!(self, Self::Empty(..)) {
            crate::compat::cpp_try!(self.init_cold(tmps));
        }
        Ok(self.alloc_mut())
    }
}
enum LazyPassed<'s, 'a> {
    Empty(&'a mut Vec<u8>),
    Bound(DenseSliceMut<'s, 'a, u8>),
    Vacant,
}
impl<'s, 'a> LazyPassed<'s, 'a> {
    #[cold]
    #[inline(never)]
    fn init_cold(&mut self, slots: IndexSpace<'s>) -> Result<(), BadAlloc> {
        let Self::Empty(v) = mem::replace(self, Self::Vacant) else {
            unreachable!();
        };
        if let Err(e) = vector::resize(v, slots.len(), 0) {
            *self = Self::Empty(v);
            return Err(e);
        }
        *self = Self::Bound(slots.slice_mut(v.as_mut_slice()));
        Ok(())
    }
    #[inline(always)]
    fn ensure(
        &mut self,
        slots: IndexSpace<'s>,
    ) -> Result<&mut DenseSliceMut<'s, 'a, u8>, BadAlloc> {
        if !matches!(self, Self::Bound(_)) {
            crate::compat::cpp_try!(self.init_cold(slots));
        }
        match self {
            Self::Bound(d) => Ok(d),
            _ => unreachable!(),
        }
    }
}

impl<'a, 'ctx> MemoryForwarding<'a, 'ctx> {
    pub(super) fn object_of(&mut self, f: &AddressFacts) -> Result<Value, BadAlloc> {
        if f.base == ValueKind::Slot {
            return Ok(Value::slot(f.index));
        }
        if f.base == ValueKind::Symbol {
            return Ok(Value::symbol(f.index));
        }
        let body = &*self.c.body;
        if self.object_asked.len() < body.temps.len() {
            crate::compat::cpp_try!(vector::resize(&mut self.object_asked, body.temps.len(), 0));
            crate::compat::cpp_try!(vector::resize(
                &mut self.object,
                body.temps.len(),
                Value::none(),
            ));
        }
        let idx = f.index as usize;
        if let (Some(asked), Some(obj)) = (self.object_asked.get_mut(idx), self.object.get_mut(idx))
        {
            if *asked == 0 {
                *asked = 1;
                *obj = {
                    let hoisted = address_object(body, Value::temp(f.index));
                    crate::compat::cpp_try!(hoisted)
                };
            }
            return Ok(*obj);
        }
        debug_assert!(idx < self.object_asked.len() && idx < self.object.len());
        Ok(Value::none())
    }
    #[inline(always)]
    pub(super) fn noalias_write_apart(
        &self,
        written: &AddressFacts,
        other: &AddressFacts,
        both_written: bool,
    ) -> bool {
        self.noalias_params.any()
            && written.base != ValueKind::None
            && other.base != ValueKind::None
            && noalias_parameter_apart_fast(
                self.c.program(),
                self.c.symbol,
                &self.c.body,
                self.noalias_params,
                Value::make(written.base, written.index),
                Value::make(other.base, other.index),
                both_written,
            )
    }
    #[inline(always)]
    pub(super) fn result_apart(
        &self,
        result: AddressFacts,
        bytes: u64,
        other: AddressFacts,
    ) -> bool {
        exclusive_result_apart(
            self.result_bytes,
            Value::make(result.base, result.index),
            result.offset,
            bytes,
            Value::make(other.base, other.index),
            self.c.body.parameter_count,
        )
    }
    #[inline(always)]
    fn same_base_overlap(a: &AddressFacts, a_bytes: u64, b: &AddressFacts, b_bytes: u64) -> bool {
        a.offset < b.offset.wrapping_add(b_bytes as i64)
            && b.offset < a.offset.wrapping_add(a_bytes as i64)
    }
    #[inline(always)]
    pub(super) fn may_alias(
        &mut self,
        a: &AddressFacts,
        a_bytes: u64,
        b: &AddressFacts,
        b_bytes: u64,
    ) -> Result<bool, BadAlloc> {
        let ka = a.base != ValueKind::None;
        let kb = b.base != ValueKind::None;
        if ka && kb {
            if a.base == b.base && a.index == b.index {
                return Ok(Self::same_base_overlap(a, a_bytes, b, b_bytes));
            }
            return Ok((a.base == ValueKind::Temp || b.base == ValueKind::Temp)
                && crate::compat::cpp_try!(self.pointer_may_alias(a, a_bytes, b, b_bytes)));
        }
        if ka
            && ((a.base == ValueKind::Slot
                && self.escaped.get(a.index as usize).copied() == Some(0))
                || self.private_allocation(*a))
        {
            return Ok(false);
        }
        if kb
            && ((b.base == ValueKind::Slot
                && self.escaped.get(b.index as usize).copied() == Some(0))
                || self.private_allocation(*b))
        {
            return Ok(false);
        }
        Ok(true)
    }
    #[inline(never)]
    pub(super) fn pointer_may_alias(
        &mut self,
        a: &AddressFacts,
        a_bytes: u64,
        b: &AddressFacts,
        b_bytes: u64,
    ) -> Result<bool, BadAlloc> {
        if (a.base == ValueKind::Slot && self.escaped.get(a.index as usize).copied() == Some(0))
            || (b.base == ValueKind::Slot && self.escaped.get(b.index as usize).copied() == Some(0))
        {
            return Ok(false);
        }
        if self.indexed_apart(a, b) || self.indexed_apart(b, a) {
            return Ok(false);
        }
        if (b.base == ValueKind::Temp
            && Self::sealed_global(self.c.sealed().map(Vec::as_slice), &self.opened, *a))
            || (a.base == ValueKind::Temp
                && Self::sealed_global(self.c.sealed().map(Vec::as_slice), &self.opened, *b))
        {
            return Ok(false);
        }
        let in_a = crate::compat::cpp_try!(self.object_of(a));
        if !in_a.is(ValueKind::None) {
            let in_b = crate::compat::cpp_try!(self.object_of(b));
            if !in_b.is(ValueKind::None) && in_a != in_b {
                return Ok(false);
            }
        }
        let parameters = self.c.body.parameter_count;
        if (a.base == ValueKind::Slot && b.base == ValueKind::Temp && b.index < parameters)
            || (b.base == ValueKind::Slot && a.base == ValueKind::Temp && a.index < parameters)
        {
            return Ok(false);
        }
        if self.result_apart(*a, a_bytes, *b) || self.result_apart(*b, b_bytes, *a) {
            return Ok(false);
        }
        if a.base == ValueKind::Temp
            && b.base == ValueKind::Temp
            && crate::compat::cpp_try!(self.fields_apart(a, a_bytes, b, b_bytes))
        {
            return Ok(false);
        }
        let fa = self.allocation_of(*a);
        let fb = self.allocation_of(*b);
        if fa == fb {
            return Ok(true);
        }
        if fa != kNoId && fb != kNoId {
            return Ok(false);
        }
        let fresh = if fa != kNoId { fa } else { fb };
        let other = if fa != kNoId { b } else { a };
        Ok(other.base == ValueKind::Temp
            && other.index >= parameters
            && self
                .allocation_left
                .get(fresh as usize)
                .copied()
                .unwrap_or(0)
                != 0)
    }
    // A slot that is only indexed by values is reached through its own
    // address and the pointers those indexes made, never through a pointer
    // that came from anywhere else. A temp made after the facts were gathered
    // has no entry and is not told apart.
    #[inline(always)]
    fn indexed_apart(&self, slot: &AddressFacts, other: &AddressFacts) -> bool {
        slot.base == ValueKind::Slot
            && other.base == ValueKind::Temp
            && self.escaped.get(slot.index as usize).copied() == Some(kIndexed)
            && self
                .inside
                .get(other.index as usize)
                .is_some_and(|&within| within != slot.index + 1)
    }
    // The slot (id + 1) v points into when it is a temp that a value index of
    // a slot made, or one stepped from such a temp by a copy or a literal
    // index; 0 otherwise.
    #[inline(always)]
    fn made_inside<'t>(
        inside: &[u32],
        address: &DenseSliceMut<'t, '_, AddressFacts>,
        tmps: IndexSpace<'t>,
        v: Value,
    ) -> u32 {
        if !v.is(ValueKind::Temp) {
            return 0;
        }
        let Some(t) = tmps.get(v.index) else {
            return 0;
        };
        let stored = address[t];
        let root = match stored.base {
            ValueKind::None => v.index,
            ValueKind::Temp => stored.index,
            _ => return 0,
        };
        inside.get(root as usize).copied().unwrap_or(0)
    }
    // sealed is the context's sealed table (None where it is null) and opened
    // the pass's opened list, passed apart so escapes can ask while it holds
    // the body.
    pub(super) fn sealed_global(
        sealed: Option<&[u8]>,
        opened: &[SymbolId],
        f: AddressFacts,
    ) -> bool {
        f.base == ValueKind::Symbol
            && sealed.is_some_and(|sealed| sealed.get(f.index as usize).copied().unwrap_or(0) != 0)
            && !opened.contains(&f.index)
    }
    pub(super) fn open_global(
        opened: &mut Vec<SymbolId>,
        sealed: Option<&[u8]>,
        f: AddressFacts,
    ) -> Result<(), BadAlloc> {
        if f.base == ValueKind::Symbol
            && let Some(sealed) = sealed
        {
            return Self::open_operand(opened, sealed, f.index);
        }
        Ok(())
    }
    #[cold]
    #[inline(never)]
    pub(super) fn push_opened(opened: &mut Vec<SymbolId>, s: SymbolId) -> Result<(), BadAlloc> {
        if !opened.contains(&s) {
            crate::compat::cpp_try!(vector::push(opened, s));
        }
        Ok(())
    }
    // sealed is the context's sealed table, which escapes, the only caller,
    // found present before it asks; opened is the pass's opened list.
    #[inline(always)]
    pub(super) fn open_operand(
        opened: &mut Vec<SymbolId>,
        sealed: &[u8],
        s: SymbolId,
    ) -> Result<(), BadAlloc> {
        if sealed.get(s as usize).is_some_and(|&v| v != 0) {
            return Self::push_opened(opened, s);
        }
        Ok(())
    }
    pub(super) fn names_errno_in(
        program: &Program,
        errno_name: NameId,
        darwin_errno_name: NameId,
        address: AddressFacts,
    ) -> bool {
        if address.base != ValueKind::Symbol || (errno_name == 0 && darwin_errno_name == 0) {
            return false;
        }
        let Some(symbol) = program.symbols.get(address.index as usize) else {
            return false;
        };
        let name = if symbol.metadata.object != 0 {
            symbol.metadata.object
        } else {
            symbol.name
        };
        symbol.metadata.facts.binding != SBM_INTERNAL
            && (name == errno_name || name == darwin_errno_name)
    }
    #[inline(never)]
    pub(super) fn forget_errno(&mut self) -> Result<(), BadAlloc> {
        if self.store.is_live_empty() && self.zeros.is_empty() {
            return Ok(());
        }
        if self.errno_name == kNoId {
            let program = self.c.program();
            self.errno_name = program.names().find_bytes(b"errno");
            if is_darwin(program.target) {
                self.darwin_errno_name = program.names().find_bytes(b"_errno");
            }
        }
        let program = self.c.program();
        let symbol = self.c.symbol;
        let parameter_count = self.c.body.parameter_count;
        let errno_name = self.errno_name;
        let darwin_errno_name = self.darwin_errno_name;
        let allocation = &self.allocation;
        let generation = self.generation;
        let store = &mut self.store;
        let mut kept = 0;
        let count = store.live_len();
        for k in 0..count {
            let (found_at, found_bytes, found_typed, found_type) = {
                let found = &store.live_entry(k).known;
                if found.generation != generation {
                    continue;
                }
                (found.at, found.bytes, found.typed, found.r#type)
            };
            let may_point_to_errno = found_at.base == ValueKind::Temp
                && found_bytes <= 4
                && (!found_typed || matches!(found_type.kind(), TypeKind::I32 | TypeKind::U32))
                && Self::allocation_of_in(allocation, found_at) == kNoId
                && !(found_at.index < parameter_count
                    && inside_larger_object(
                        program,
                        symbol,
                        found_at.index,
                        found_at.offset,
                        found_bytes,
                    ));
            if may_point_to_errno
                || Self::names_errno_in(program, errno_name, darwin_errno_name, found_at)
            {
                crate::compat::cpp_try!(store.drop_live_entry_with(
                    k,
                    |f| f.known,
                    |f| f.known.generation = 0,
                ));
                continue;
            }
            store.keep_live_at(kept, k);
            kept += 1;
        }
        store.truncate_live(kept);
        self.zeros.retain(|&r| {
            !((r.base.base == ValueKind::Temp
                && Self::allocation_of_in(allocation, r.base) == kNoId)
                || Self::names_errno_in(program, errno_name, darwin_errno_name, r.base))
        });
        Ok(())
    }
    pub(super) fn packed_literal(
        &mut self,
        load: &Instruction,
        at: AddressFacts,
    ) -> Result<Value, BadAlloc> {
        let width = storage_bytes(load.r#type);
        if !(2..=8).contains(&width)
            || !load.r#type.is_integer()
            || self.store.is_live_empty()
            || self.store.live_len() > 24
        {
            return Ok(Value::none());
        }
        if at.base != ValueKind::Slot
            || self.escaped.get(at.index as usize).copied() != Some(0)
            || !(0..=16).contains(&at.offset)
        {
            return Ok(Value::none());
        }
        // Slot types and literals are copied before integer_value may grow the
        // literal table.
        {
            let b = &mut *self.c.body;
            let Some(slot) = b.slots.get(at.index as usize) else {
                return Ok(Value::none());
            };
            let size = storage_bytes(slot.r#type);
            if size > 16 || at.offset as u64 + width > size {
                return Ok(Value::none());
            }
            let mut covered = 0u32;
            let mut bits = 0u64;
            for entry in self.store.live_values() {
                let part = entry.known;
                if part.generation != self.generation
                    || part.at.base != at.base
                    || part.at.index != at.index
                    || !part.value.is(ValueKind::Integer)
                    || !part.r#type.is_integer()
                    || part.bytes > 8
                    || u64::from(integer_bits(part.r#type.kind())) != 8 * part.bytes
                    || !(0..=16).contains(&part.at.offset)
                {
                    continue;
                }
                let Some(&literal) = b.literals.get(part.value.index as usize) else {
                    continue;
                };
                let first = at.offset.max(part.at.offset);
                let end = (at.offset + width as i64).min(part.at.offset + part.bytes as i64);
                for pos in first..end {
                    let dest = pos - at.offset;
                    bits |= ((literal.low >> (8 * (pos - part.at.offset))) & 255) << (8 * dest);
                    covered |= 1u32 << dest;
                }
            }
            if covered == (1u32 << width) - 1 {
                integer_value(
                    b,
                    normalize_integer(load.r#type, Literal { low: bits, high: 0 }),
                )
            } else {
                Ok(Value::none())
            }
        }
    }
    #[inline(never)]
    pub(super) fn float_bits(
        &mut self,
        load: &Instruction,
        at: AddressFacts,
    ) -> Result<Value, BadAlloc> {
        let wide = load.r#type.kind() == TypeKind::F64;
        // Literal copies precede interning; no reference survives a vector growth.
        {
            if self.known_zero_at(at, if wide { 8 } else { 4 }) {
                return literal_value(
                    self.body_mut(),
                    ValueKind::Float,
                    load.r#type.kind(),
                    Literal { low: 0, high: 0 },
                );
            }
            let twins = [
                if wide { TypeKind::I64 } else { TypeKind::I32 },
                if wide { TypeKind::I64 } else { TypeKind::U32 },
            ];
            for twin in twins {
                let other = self.find(Self::key_of_facts(at, load.ops[0], Type::scalar(twin)));
                if let Some(other) = other
                    .filter(|o| o.generation == self.generation && o.value.is(ValueKind::Integer))
                    && let Some(&orig_bits) = self.body().literals.get(other.value.index as usize)
                {
                    let mut bits = orig_bits;
                    bits.low &= if wide { u64::MAX } else { 0xffffffff };
                    bits.high = 0;
                    return literal_value(
                        self.body_mut(),
                        ValueKind::Float,
                        load.r#type.kind(),
                        bits,
                    );
                }
            }
        }
        Ok(Value::none())
    }
    #[inline(never)]
    pub(super) fn copy_facts(&mut self, copy: &Instruction) -> Result<(), BadAlloc> {
        let bytes = copy.immediate;
        let src = self.facts_of(copy.ops[0]);
        let dst = self.facts_of(copy.ops[1]);
        if copy.flags & IF_VOLATILE.0 != 0
            || bytes <= 0
            || src.base == ValueKind::None
            || dst.base == ValueKind::None
            || (src.base == dst.base && src.index == dst.index)
        {
            return Ok(());
        }
        let count = self.store.live_len();
        let mut k = 0;
        while k < count && self.store.live_len() + 1 < kMaxFacts {
            let (at, f_type, f_value, f_typed, f_written) = {
                let f = &self.store.live_entry(k).known;
                let delta = f.at.offset.wrapping_sub(src.offset);
                if f.generation != self.generation
                    || f.value.is(ValueKind::None)
                    || f.at.base != src.base
                    || f.at.index != src.index
                    || delta < 0
                    || delta.wrapping_add(f.bytes as i64) > bytes
                {
                    k += 1;
                    continue;
                }
                let mut at = dst;
                at.offset = at.offset.wrapping_add(delta);
                (at, f.r#type, f.value, f.typed, f.written)
            };
            crate::compat::cpp_try!(self.remember_at(
                at,
                Self::key_of_facts(at, Value::none(), f_type),
                f_type,
                f_value,
                f_typed,
                f_written,
            ));
            k += 1;
        }
        let ranges = self.zeros.len();
        for k in 0..ranges {
            let Some(&r) = self.zeros.get(k) else {
                break;
            };
            let start = r.start.max(src.offset);
            let end = r.end.min(src.offset.wrapping_add(bytes));
            if r.base.base != src.base || r.base.index != src.index || start >= end {
                continue;
            }
            if self.zeros.len() >= kMaxZeroRanges {
                break;
            }
            let mut base = dst;
            base.offset = 0;
            crate::compat::cpp_try!(vector::push(
                &mut self.zeros,
                ZeroRange {
                    base,
                    start: dst.offset.wrapping_add(start.wrapping_sub(src.offset)),
                    end: dst.offset.wrapping_add(end.wrapping_sub(src.offset)),
                },
            ));
        }
        Ok(())
    }
    #[cold]
    #[inline(never)]
    pub(super) fn drop_self_pointers(&mut self) -> Result<(), BadAlloc> {
        // Every graph read is a Copy snapshot; no element borrow spans unlink
        // or growth.
        {
            let b = &*self.c.body;
            let address = &self.address;
            let passed = &self.passed;
            let any_passed = self.any_passed;
            let escaped = &mut self.escaped;
            let self_stores = &mut self.self_stores;
            crate::compat::cpp_try!(IndexSpace::with3(
                b.blocks.len(),
                b.instructions.len(),
                b.slots.len(),
                |blks, insts, slots| -> Result<(), BadAlloc> {
                    let blocks = blks.slice(&b.blocks);
                    let instructions = insts.slice(&b.instructions);
                    let mut escaped_d = slots.slice_mut(escaped.as_mut_slice());
                    for &(_, s_raw) in self_stores.iter() {
                        let s_id = insts.expect(s_raw);
                        let inst = &instructions[s_id];
                        let slot = slots.expect(Self::facts_in(address, b, inst.ops[1]).index);
                        if inst.flags & IF_VOLATILE.0 != 0
                            || escaped_d[slot] != 0
                            || (any_passed && passed.get(slot.usize()).copied().unwrap_or(0) != 0)
                        {
                            escaped_d[slot] = 1;
                        }
                    }
                    self_stores.retain(|&(_, s_raw)| {
                        let s_id = insts.expect(s_raw);
                        let slot = slots
                            .expect(Self::facts_in(address, b, instructions[s_id].ops[1]).index);
                        escaped_d[slot] == 0
                    });
                    if self_stores.is_empty() {
                        return Ok(());
                    }
                    let mut holds = Vec::new();
                    crate::compat::cpp_try!(vector::assign(&mut holds, slots.len(), 0u8));
                    let mut holds_d = slots.slice_mut(holds.as_mut_slice());
                    for &(_, s_raw) in self_stores.iter() {
                        let s_id = insts.expect(s_raw);
                        let slot = slots
                            .expect(Self::facts_in(address, b, instructions[s_id].ops[1]).index);
                        holds_d[slot] = 1;
                    }
                    let layout = blks.validate_slice(&b.layout);
                    for &block in layout {
                        let mut i = blocks[block].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &instructions[id];
                            if inst.op == Opcode::Load || inst.op == Opcode::CopyObject {
                                let f = Self::facts_in(address, b, inst.ops[0]);
                                if f.base == ValueKind::Slot
                                    && let Some(slot) = slots.get(f.index)
                                    && holds_d[slot] != 0
                                    && escaped_d[slot] == 0
                                {
                                    let bytes = if inst.op == Opcode::Load {
                                        storage_bytes(inst.r#type)
                                    } else {
                                        inst.immediate as u64
                                    };
                                    let mut overlaps = false;
                                    for &(_, s_raw) in self_stores.iter() {
                                        let store = &instructions[insts.expect(s_raw)];
                                        let to = Self::facts_in(address, b, store.ops[1]);
                                        if to.index == f.index
                                            && to.offset < f.offset.wrapping_add(bytes as i64)
                                            && f.offset
                                                < to.offset
                                                    .wrapping_add(storage_bytes(store.r#type) as i64)
                                        {
                                            overlaps = true;
                                            break;
                                        }
                                    }
                                    if overlaps {
                                        escaped_d[slot] = 1;
                                    }
                                }
                            }
                            i = inst.next;
                        }
                    }
                    Ok(())
                },
            ));
        }
        if self.self_stores.is_empty() {
            return Ok(());
        }
        {
            let b = &mut *self.c.body;
            let address = &self.address;
            let escaped = &self.escaped;
            let stats = &mut self.c.stats;
            let changed = &mut self.changed;
            let self_stores = &self.self_stores;
            IndexSpace::with2(b.blocks.len(), b.instructions.len(), |blks, insts| {
                let temps = &b.temps;
                let mut blocks_d = blks.slice_mut(&mut b.blocks);
                let mut insts_d = insts.slice_mut(&mut b.instructions);
                for &(blk_raw, s_raw) in self_stores {
                    let s_id = insts.expect(s_raw);
                    let slot = Self::facts_in_temps(address, temps, insts_d[s_id].ops[1]).index;
                    if escaped.get(slot as usize).copied().unwrap_or(0) != 0 {
                        continue;
                    }
                    let blk = blks.expect(blk_raw);
                    let mut prev = OptIdx::NONE;
                    let mut i = blocks_d[blk].first;
                    while let Some(id) = insts.next_link(i) {
                        if id == s_id {
                            break;
                        }
                        prev = id.opt();
                        i = insts_d[id].next;
                    }
                    unlink_after_dense(&mut blocks_d, &mut insts_d, blk, prev, s_id);
                    increment_stores(stats);
                    *changed = true;
                }
            });
        }
        self.self_stores.clear();
        Ok(())
    }
    #[inline(never)]
    pub(super) fn drop_overwritten_stores(&mut self) -> Result<(), BadAlloc> {
        // Pending and instruction records are copied; no reference spans
        // edits.
        if self.store_blocks.is_empty() {
            return Ok(());
        }
        #[repr(C)]
        #[derive(Clone, Copy)]
        struct Pending {
            store: InstId,
            at: AddressFacts,
            address: Value,
            r#type: Type,
            bytes: u64,
            covered: u64,
            bulk: bool,
        }
        let mut pending: Vec<Pending> = Vec::new();
        let mut dead = Vec::new();
        let result = (|| {
            let mut at_block = 0;
            while let Some(&block) = self.store_blocks.get(at_block) {
                at_block += 1;
                pending.clear();
                let mut found = false;
                let mut copy_src_flushed = false;
                let mut i = self
                    .c
                    .body
                    .blocks
                    .get(block as usize)
                    .map_or(kNoId, |blk| blk.first);
                while i != kNoId {
                    let mut load_info: Option<(AddressFacts, u64, InstId, bool)> = None;
                    {
                        let b = &*self.c.body;
                        let address = &self.address;
                        let instructions = InstructionWindow::new(b);
                        while let Some(inst) = instructions.link(i) {
                            let bulk_ok = self.c.level >= 3;
                            let is_store =
                                inst.op == Opcode::Store && inst.flags & IF_VOLATILE.0 == 0;
                            let is_zero = bulk_ok
                                && inst.op == Opcode::ZeroInit
                                && inst.flags & IF_VOLATILE.0 == 0
                                && inst.immediate > 0;
                            let is_copy = bulk_ok
                                && inst.op == Opcode::CopyObject
                                && inst.flags & IF_VOLATILE.0 == 0
                                && inst.immediate > 0;
                            if is_copy && !copy_src_flushed && !pending.is_empty() {
                                load_info = Some((
                                    Self::facts_in(address, b, inst.ops[0]),
                                    inst.immediate as u64,
                                    i,
                                    true,
                                ));
                                break;
                            }
                            copy_src_flushed = false;
                            if is_store || is_zero || is_copy {
                                let (addr, bytes, bulk) = if is_store {
                                    (inst.ops[1], storage_bytes(inst.r#type), false)
                                } else if is_zero {
                                    (inst.ops[0], inst.immediate as u64, true)
                                } else {
                                    (inst.ops[1], inst.immediate as u64, true)
                                };
                                let at = Self::facts_in(address, b, addr);
                                let known = at.base != ValueKind::None;
                                if (is_store
                                    && (inst.r#type.is_object()
                                        || inst.r#type.kind() == TypeKind::F80
                                        || (!known && bytes > 8)))
                                    || (bulk && !known)
                                {
                                    pending.clear();
                                    i = inst.next;
                                    continue;
                                }
                                let mut k = 0;
                                while let Some(&p) = pending.get(k) {
                                    let equal = !bulk
                                        && !p.bulk
                                        && (p.address == addr
                                            || (p.address.is(ValueKind::Integer)
                                                && addr.is(ValueKind::Integer)
                                                && b.literals
                                                    .get(p.address.index as usize)
                                                    .zip(b.literals.get(addr.index as usize))
                                                    .is_some_and(|(a, b)| a.low == b.low)));
                                    let same = equal && p.r#type == inst.r#type;
                                    let offset =
                                        (p.at.offset as u64).wrapping_sub(at.offset as u64);
                                    let mut covered = known
                                        && p.at.base == at.base
                                        && p.at.index == at.index
                                        && offset <= bytes
                                        && p.bytes <= bytes - offset;
                                    if bulk_ok
                                        && !same
                                        && !covered
                                        && known
                                        && p.at.base == at.base
                                        && p.at.index == at.index
                                        && p.bytes > 0
                                        && p.bytes <= 64
                                        && bytes > 0
                                    {
                                        let p0 = i128::from(p.at.offset);
                                        let p1 = p0 + i128::from(p.bytes);
                                        let w0 = i128::from(at.offset);
                                        let w1 = w0 + i128::from(bytes);
                                        let lo = w0.max(p0);
                                        let hi = w1.min(p1);
                                        if lo < hi {
                                            let start = (lo - p0) as u32;
                                            let len = (hi - lo) as u32;
                                            let bits = if len >= 64 {
                                                u64::MAX
                                            } else {
                                                ((1u64 << len) - 1) << start
                                            };
                                            let next_cov = p.covered | bits;
                                            let full = if p.bytes == 64 {
                                                u64::MAX
                                            } else {
                                                (1u64 << p.bytes) - 1
                                            };
                                            if next_cov == full {
                                                covered = true;
                                            } else if let Some(slot) = pending.get_mut(k) {
                                                slot.covered = next_cov;
                                            }
                                        }
                                    }
                                    if !same && !covered {
                                        k += 1;
                                        continue;
                                    }
                                    if dead.len() != b.instructions.len() {
                                        crate::compat::cpp_try!(vector::resize(
                                            &mut dead,
                                            b.instructions.len(),
                                            0u8,
                                        ));
                                    }
                                    if let Some(slot) = dead.get_mut(p.store as usize) {
                                        *slot = 1;
                                    }
                                    found = true;
                                    pending.remove(k);
                                }
                                if pending.len() < kPendingStores {
                                    crate::compat::cpp_try!(vector::push(
                                        &mut pending,
                                        Pending {
                                            store: i,
                                            at,
                                            address: addr,
                                            r#type: inst.r#type,
                                            bytes,
                                            covered: 0,
                                            bulk,
                                        },
                                    ));
                                }
                            } else if pending.is_empty() || is_pure(inst) {
                            } else if inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0 {
                                load_info = Some((
                                    Self::facts_in(address, b, inst.ops[0]),
                                    storage_bytes(inst.r#type),
                                    inst.next,
                                    false,
                                ));
                                break;
                            } else {
                                pending.clear();
                            }
                            i = inst.next;
                        }
                    }
                    let Some((read, bytes, next, reenter)) = load_info else {
                        break;
                    };
                    let mut kept = 0usize;
                    let mut k = 0usize;
                    while let Some(&p) = pending.get(k) {
                        k += 1;
                        if self.noalias_write_apart(&p.at, &read, false)
                            || !crate::compat::cpp_try!(
                                self.may_alias(&read, bytes, &p.at, p.bytes)
                            )
                        {
                            if kept != k - 1
                                && let Some(dst) = pending.get_mut(kept)
                            {
                                *dst = p;
                            }
                            kept += 1;
                        }
                    }
                    pending.truncate(kept);
                    copy_src_flushed = reenter;
                    i = next;
                }
                if !found {
                    continue;
                }
                let b = &mut *self.c.body;
                IndexSpace::with2(b.blocks.len(), b.instructions.len(), |blks, insts| {
                    let block_idx = blks.expect(block);
                    let mut blocks_d = blks.slice_mut(&mut b.blocks);
                    let mut insts_d = insts.slice_mut(&mut b.instructions);
                    let dead_d = insts.slice(&dead);
                    let mut prev = OptIdx::NONE;
                    let mut i = blocks_d[block_idx].first;
                    while let Some(id) = insts.next_link(i) {
                        let next = insts_d[id].next;
                        if dead_d[id] != 0 {
                            unlink_after_dense(&mut blocks_d, &mut insts_d, block_idx, prev, id);
                            increment_stores(self.c.stats);
                            self.changed = true;
                        } else {
                            prev = id.opt();
                        }
                        i = next;
                    }
                });
            }
            Ok(())
        })();
        drop(dead);
        drop(pending);
        result
    }
    pub(super) fn invalidate(
        &mut self,
        address: Value,
        bytes: u64,
        writer: Option<&Instruction>,
    ) -> Result<(), BadAlloc> {
        if self.store.is_live_empty() && self.zeros.is_empty() {
            return Ok(());
        }
        let w = self.facts_of(address);
        let typed = writer
            .filter(|i| i.flags & IF_TYPED.0 != 0)
            .map(|i| i.r#type);
        let generation = self.generation;
        let mut kept = 0;
        let count = self.store.live_len();
        let object = |base: ValueKind| matches!(base, ValueKind::Slot | ValueKind::Symbol);
        let known = w.base != ValueKind::None;
        let local =
            w.base == ValueKind::Slot && self.escaped.get(w.index as usize).copied() == Some(0);
        let noalias = known && self.noalias_params.any();
        for k in 0..count {
            let found = &self.store.live_entry(k).known;
            if found.generation != generation {
                continue;
            }
            let f = found.at;
            let found_bytes = found.bytes;
            // For a known common base neither types nor noalias can
            // distinguish the accesses. A nonescaping slot can only
            // overlap an access whose base is that very slot.
            let kill = if known && w.index == f.index && w.base == f.base {
                Self::same_base_overlap(&w, bytes, &f, found_bytes)
            } else if local || (object(w.base) && object(f.base)) {
                false
            } else {
                !typed.is_some_and(|t| typed_apart(true, t, found.typed, found.r#type))
                    && !(noalias && self.noalias_write_apart(&w, &f, false))
                    && if known && f.base != ValueKind::None {
                        self.pointer_may_alias(&w, bytes, &f, found_bytes)?
                    } else {
                        self.may_alias(&w, bytes, &f, found_bytes)?
                    }
            };
            if kill {
                crate::compat::cpp_try!(self.store.drop_live_entry_with(
                    k,
                    |entry| entry.known,
                    |entry| entry.known.generation = 0,
                ));
                continue;
            }
            self.store.keep_live_at(kept, k);
            kept += 1;
        }
        self.store.truncate_live(kept);
        if self.zeros.is_empty() {
            return Ok(());
        }
        self.zeros_scratch.clear();
        let mut k = 0;
        while let Some(&r) = self.zeros.get(k) {
            k += 1;
            let mut rf = r.base;
            rf.offset = r.start;
            if self.noalias_write_apart(&w, &rf, true)
                || !crate::compat::cpp_try!(self.may_alias(
                    &w,
                    bytes,
                    &rf,
                    r.end.wrapping_sub(r.start) as u64,
                ))
            {
                crate::compat::cpp_try!(vector::push(&mut self.zeros_scratch, r));
            } else if w.base == r.base.base && w.index == r.base.index && bytes < 1u64 << 32 {
                let end = w.offset.wrapping_add(bytes as i64);
                if r.start < w.offset {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.zeros_scratch,
                        ZeroRange {
                            base: r.base,
                            start: r.start,
                            end: w.offset,
                        },
                    ));
                }
                if end < r.end {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.zeros_scratch,
                        ZeroRange {
                            base: r.base,
                            start: end,
                            end: r.end,
                        },
                    ));
                }
            }
        }
        mem::swap(&mut self.zeros, &mut self.zeros_scratch);
        Ok(())
    }
    pub(super) fn known_zero(&self, address: Value, bytes: u64) -> bool {
        !self.zeros.is_empty() && self.known_zero_at(self.facts_of(address), bytes)
    }
    pub(super) fn known_zero_at(&self, f: AddressFacts, bytes: u64) -> bool {
        if f.base == ValueKind::None {
            return false;
        }
        for r in &self.zeros {
            if r.base.base == f.base
                && r.base.index == f.index
                && r.start <= f.offset
                && f.offset.wrapping_add(bytes as i64) <= r.end
            {
                return true;
            }
        }
        false
    }
    pub(super) fn note_zero(
        &mut self,
        address: Value,
        bytes: u64,
        offset: u32,
    ) -> Result<(), BadAlloc> {
        let mut f = self.facts_of(address);
        if f.base == ValueKind::None || bytes == 0 || bytes >= 1u64 << 32 {
            return Ok(());
        }
        if self.zeros.len() >= kMaxZeroRanges {
            self.zeros.remove(0);
        }
        let start = f.offset.wrapping_add(i64::from(offset));
        f.offset = 0;
        vector::push(
            &mut self.zeros,
            ZeroRange {
                base: f,
                start,
                end: start.wrapping_add(bytes as i64),
            },
        )
    }
    pub(super) fn remember(
        &mut self,
        address: Value,
        t: Type,
        value: Value,
        typed: bool,
    ) -> Result<(), BadAlloc> {
        let f = self.facts_of(address);
        self.remember_at(f, Self::key_of_facts(f, address, t), t, value, typed, true)
    }
    #[inline(never)]
    pub(super) fn remember_extension(&mut self, store: &Instruction) -> Result<(), BadAlloc> {
        if !store.r#type.is_integer() || !store.ops[0].is(ValueKind::Temp) {
            return Ok(());
        }
        // Scoped reads of the body: only scratch facts are changed after the
        // instruction and operand type are copied.
        {
            let b = self.body();
            let Some(temp) = b.temps.get(store.ops[0].index as usize) else {
                return Ok(());
            };
            let Some(&cv) = b.instructions.get(temp.def as usize) else {
                return Ok(());
            };
            if cv.op != Opcode::Convert
                || (cv.sub != ConvertOp::ZExt.0 && cv.sub != ConvertOp::SExt.0)
            {
                return Ok(());
            }
            let from = convert_source_type(&cv);
            let bytes = storage_bytes(from);
            let wide = storage_bytes(store.r#type);
            if !from.is_integer()
                || from.kind() == TypeKind::I1
                || bytes >= wide
                || wide > 8
                || !cv.ops[0].is(ValueKind::Temp)
                || b.temps
                    .get(cv.ops[0].index as usize)
                    .is_none_or(|t| t.r#type != from)
            {
                return Ok(());
            }
            crate::compat::cpp_try!(self.remember(store.ops[1], from, cv.ops[0], false));
            if cv.sub == ConvertOp::ZExt.0 {
                crate::compat::cpp_try!(self.note_zero(store.ops[1], wide - bytes, bytes as u32));
            }
        }
        Ok(())
    }
    pub(super) fn remember_at(
        &mut self,
        f: AddressFacts,
        key: Key,
        t: Type,
        value: Value,
        typed: bool,
        written: bool,
    ) -> Result<(), BadAlloc> {
        let mut state = (&mut self.clock, &mut self.generation, &mut self.zeros);
        self.store.upsert_live(
            &key,
            &mut state,
            |entry, s| entry.known.generation == *s.1,
            (kMaxFacts, |s| {
                *s.0 = s.0.wrapping_add(1);
                *s.1 = *s.0;
                s.2.clear();
            }),
            |s| Fact {
                key,
                known: Known {
                    value,
                    generation: *s.1,
                    typed,
                    written,
                    r#type: t,
                    at: f,
                    bytes: storage_bytes(t),
                },
            },
            (
                |entry| entry.known,
                || Known {
                    value: Value::none(),
                    generation: 0,
                    typed: false,
                    written: false,
                    r#type: t,
                    at: AddressFacts::default(),
                    bytes: 0,
                },
            ),
        )
    }
    #[inline(always)]
    fn reset_escape_facts(&mut self) -> Result<(), BadAlloc> {
        let b = &*self.c.body;
        crate::compat::cpp_try!(vector::assign(&mut self.escaped, b.slots.len(), 0));
        self.opened.clear();
        self.passed.clear();
        self.any_passed = false;
        self.self_stores.clear();
        self.inside.clear();
        crate::compat::cpp_try!(vector::assign(
            &mut self.address,
            b.temps.len(),
            AddressFacts::default(),
        ));
        self.allocation.clear();
        self.allocation_left.clear();
        Ok(())
    }

    // Only a nonconstant index needs a separate record of the originating
    // slot. A further index inherits the slot of the pointer it steps from.
    #[inline(always)]
    fn record_indexed_slot<'s>(
        facts: AddressFacts,
        result: ValidIdx<'_>,
        temp_count: usize,
        inside: &mut Vec<u32>,
        slots: IndexSpace<'s>,
        escaped: &mut DenseSliceMut<'s, '_, u8>,
    ) -> Result<(), BadAlloc> {
        let within = if facts.base == ValueKind::Slot {
            escaped[slots.expect(facts.index)] |= kIndexed;
            facts.index + 1
        } else if facts.base == ValueKind::Temp {
            inside.get(facts.index as usize).copied().unwrap_or(0)
        } else {
            0
        };
        if within != 0 {
            if inside.is_empty() {
                vector::assign(inside, temp_count, 0)?;
            }
            inside[result.usize()] = within;
        }
        Ok(())
    }

    #[inline(never)]
    pub(super) fn escapes(&mut self) -> Result<(), BadAlloc> {
        self.reset_escape_facts()?;
        // The body is only read here; the scratch tables are separate fields,
        // reached field by field so the body stays borrowed beside them.
        // address and allocation have one entry per temp and escaped one per
        // slot, assigned here or left empty and tested; a result indexes them
        // only when it is not kNoId.
        let b = &*self.c.body;
        let program = self.c.program();
        let watched = self
            .c
            .sealed()
            .map(Vec::as_slice)
            .filter(|sealed| !sealed.is_empty());
        let escaped = &mut self.escaped;
        let inside = &mut self.inside;
        let address = &mut self.address;
        let opened = &mut self.opened;
        let passed = &mut self.passed;
        let any_passed = &mut self.any_passed;
        let self_stores = &mut self.self_stores;
        let allocation = &mut self.allocation;
        let allocation_left = &mut self.allocation_left;
        crate::compat::cpp_try!(IndexSpace::with4(
            b.blocks.len(),
            b.instructions.len(),
            b.temps.len(),
            b.slots.len(),
            |blks, insts, tmps, slots| -> Result<(), BadAlloc> {
                let blocks = blks.slice(&b.blocks);
                let instructions = insts.slice(&b.instructions);
                let temps = tmps.slice(&b.temps);
                let layout = blks.validate_slice(&b.layout);
                let mut escaped_d = slots.slice_mut(escaped.as_mut_slice());
                let mut address_d = tmps.slice_mut(address.as_mut_slice());
                let mut lazy_alloc = LazyAlloc::Empty(allocation, allocation_left);
                let mut lazy_passed = LazyPassed::Empty(passed);
                for &block in layout {
                    let mut i = blocks[block].first;
                    while let Some(id) = insts.next_link(i) {
                        let inst = &instructions[id];
                        if inst.op == Opcode::Addr
                            && let Some(res) = tmps.next_link(inst.result)
                        {
                            let f = facts_dense(tmps, &address_d, temps, inst.ops[0]);
                            address_d[res] = f;
                            i = inst.next;
                            continue;
                        }
                        if inst.op == Opcode::Copy
                            && inst.r#type.is_pointer()
                            && let Some(res) = tmps.next_link(inst.result)
                        {
                            stepped(tmps, &mut lazy_alloc, inst.ops[0], res);
                            let f = facts_dense(tmps, &address_d, temps, inst.ops[0]);
                            address_d[res] = f;
                            i = inst.next;
                            continue;
                        }
                        if inst.op == Opcode::Index
                            && let Some(res) = tmps.next_link(inst.result)
                        {
                            stepped(tmps, &mut lazy_alloc, inst.ops[0], res);
                            let mut f = facts_dense(tmps, &address_d, temps, inst.ops[0]);
                            if f.base != ValueKind::None
                                && inst.ops[1].is(ValueKind::Integer)
                                && let Some(&lit) = b.literals.get(inst.ops[1].index as usize)
                            {
                                f.offset = f.offset.wrapping_add(
                                    (lit.low as i64)
                                        .wrapping_mul(storage_bytes(inst.r#type) as i64),
                                );
                                address_d[res] = f;
                                i = inst.next;
                                continue;
                            }
                            Self::record_indexed_slot(
                                f,
                                res,
                                b.temps.len(),
                                inside,
                                slots,
                                &mut escaped_d,
                            )?;
                            crate::compat::cpp_try!(Self::open_global(opened, watched, f));
                            i = inst.next;
                            continue;
                        }
                        if inst.op == Opcode::Phi
                            || inst.op == Opcode::CopyObject
                            || inst.op == Opcode::ZeroInit
                        {
                            if inst.op != Opcode::Phi && !inside.is_empty() {
                                for v in [inst.ops[0], inst.ops[1]] {
                                    let s = Self::made_inside(inside, &address_d, tmps, v);
                                    if s != 0 {
                                        escaped_d[slots.expect(s - 1)] = 1;
                                    }
                                }
                            }
                            i = inst.next;
                            continue;
                        }
                        let mut position = 0u32;
                        let mut alloc_pair = lazy_alloc.pair_mut();
                        let release = inst.op == Opcode::Call
                            && alloc_pair.is_some()
                            && releasing_call(program, inst);
                        {
                            let tried = for_each_operand_const(
                                b,
                                inst,
                                #[inline(always)]
                                |v| {
                                    let at = position;
                                    position = position.wrapping_add(1);
                                    if v.kind.0.wrapping_sub(1) >= 3 {
                                        return Ok::<(), BadAlloc>(());
                                    }
                                    if !inside.is_empty()
                                        && !((inst.op == Opcode::Load && at == 0)
                                            || (inst.op == Opcode::Store && at == 1))
                                    {
                                        let s = Self::made_inside(inside, &address_d, tmps, *v);
                                        if s != 0 {
                                            escaped_d[slots.expect(s - 1)] = 1;
                                        }
                                    }
                                    if (inst.op == Opcode::Load && at == 0)
                                        || (inst.op == Opcode::Store && at == 1)
                                        || (release && at == 3)
                                    {
                                        return Ok(());
                                    }
                                    let (slot_idx, alloc) = if v.is(ValueKind::Temp) {
                                        let Some(t) = tmps.get(v.index) else {
                                            return Ok(());
                                        };
                                        let a = address_d[t];
                                        if a.base.0 < 2 || a.base == ValueKind::Symbol {
                                            Self::open_global(opened, watched, a)?;
                                            if let Some((alloc_r, alloc_left_d)) =
                                                alloc_pair.as_mut()
                                                && inst.op != Opcode::Compare
                                                && let Some(al) = tmps.get(alloc_r[t])
                                            {
                                                alloc_left_d[al] = 1;
                                            }
                                            return Ok(());
                                        }
                                        let alloc = if let Some((alloc_r, _)) = &alloc_pair {
                                            alloc_r[t]
                                        } else {
                                            kNoId
                                        };
                                        let s = if a.base == ValueKind::Slot {
                                            Some(slots.expect(a.index))
                                        } else {
                                            None
                                        };
                                        (s, alloc)
                                    } else if v.is(ValueKind::Slot) {
                                        (Some(slots.expect(v.index)), kNoId)
                                    } else {
                                        if let Some(sealed) = watched {
                                            crate::compat::cpp_try!(Self::open_operand(
                                                opened, sealed, v.index
                                            ));
                                        }
                                        return Ok(());
                                    };
                                    if let Some(s) = slot_idx {
                                        if inst.op == Opcode::Store {
                                            let to_slot = if inst.ops[1].is(ValueKind::Slot) {
                                                Some(inst.ops[1].index)
                                            } else if inst.ops[1].is(ValueKind::Temp)
                                                && let Some(t1) = tmps.get(inst.ops[1].index)
                                                && address_d[t1].base == ValueKind::Slot
                                            {
                                                Some(address_d[t1].index)
                                            } else {
                                                None
                                            };
                                            if to_slot == Some(s.raw()) {
                                                crate::compat::cpp_try!(vector::push(
                                                    self_stores,
                                                    (block.raw(), i),
                                                ));
                                                return Ok(());
                                            }
                                        }
                                        if at >= 3 && unkept_argument(program, inst, at - 3) {
                                            let passed_d =
                                                crate::compat::cpp_try!(lazy_passed.ensure(slots));
                                            passed_d[s] = 1;
                                            *any_passed = true;
                                            return Ok(());
                                        }
                                        if v.is(ValueKind::Temp) || inst.op != Opcode::Load {
                                            escaped_d[s] = 1;
                                        }
                                    }
                                    if inst.op != Opcode::Compare
                                        && let Some(al) = tmps.get(alloc)
                                        && let Some((_, alloc_left_d)) = alloc_pair.as_mut()
                                    {
                                        alloc_left_d[al] = 1;
                                    }
                                    Ok(())
                                },
                            );
                            crate::compat::cpp_try!(tried)
                        };
                        if inst.op == Opcode::Call && fresh_result_call(program, inst) {
                            let alloc_d =
                                crate::compat::cpp_try!(lazy_alloc.ensure_alloc_mut(tmps));
                            if let Some(res) = tmps.next_link(inst.result)
                                && let Some(alloc_d) = alloc_d
                            {
                                alloc_d[res] = res.raw();
                            }
                        }
                        i = inst.next;
                    }
                }
                Self::mark_escaping_phi_operands(
                    b,
                    (layout, blocks),
                    (insts, instructions),
                    (tmps, address_d, &mut lazy_alloc),
                    (slots, escaped_d),
                    watched,
                    (opened, inside),
                )
            },
        ));
        if !self.self_stores.is_empty() {
            return self.drop_self_pointers();
        }
        Ok(())
    }

    fn mark_escaping_phi_operands<'b, 'i, 't, 's>(
        b: &FunctionBody,
        (layout, blocks): (&[ValidIdx<'b>], DenseSlice<'b, '_, Block>),
        (insts, instructions): (IndexSpace<'i>, DenseSlice<'i, '_, Instruction>),
        (tmps, address_d, lazy_alloc): (
            IndexSpace<'t>,
            DenseSliceMut<'t, '_, AddressFacts>,
            &mut LazyAlloc<'t, '_>,
        ),
        (slots, mut escaped_d): (IndexSpace<'s>, DenseSliceMut<'s, '_, u8>),
        watched: Option<&[u8]>,
        (opened, inside): (&mut Vec<u32>, &[u32]),
    ) -> Result<(), BadAlloc> {
        if !inside.is_empty() {
            for &block in layout {
                let mut i = blocks[block].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &instructions[id];
                    if inst.op != Opcode::Phi {
                        break;
                    }
                    let tried = for_each_operand_const(b, inst, |v| {
                        let s = Self::made_inside(inside, &address_d, tmps, *v);
                        if s != 0 {
                            escaped_d[slots.expect(s - 1)] = 1;
                        }
                        Ok::<(), BadAlloc>(())
                    });
                    crate::compat::cpp_try!(tried);
                    i = inst.next;
                }
            }
        }
        let address_r = address_d.into_shared();
        let mut alloc_pair = lazy_alloc.pair_mut();
        for &block in layout {
            let mut i = blocks[block].first;
            while let Some(id) = insts.next_link(i) {
                let inst = &instructions[id];
                if inst.op != Opcode::Phi {
                    break;
                }
                {
                    let tried = for_each_operand_const(
                        b,
                        inst,
                        #[inline(always)]
                        |v| {
                            if v.kind.0.wrapping_sub(1) >= 3 {
                                return Ok::<(), BadAlloc>(());
                            }
                            if v.is(ValueKind::Temp) {
                                let Some(t) = tmps.get(v.index) else {
                                    return Ok(());
                                };
                                let a = address_r[t];
                                if a.base.0 >= 2 {
                                    if a.base == ValueKind::Symbol {
                                        if let Some(sealed) = watched {
                                            crate::compat::cpp_try!(Self::open_operand(
                                                opened, sealed, a.index
                                            ));
                                        }
                                    } else if a.base == ValueKind::Slot {
                                        escaped_d[slots.expect(a.index)] = 1;
                                    }
                                }
                                if let Some((alloc_r, alloc_left_d)) = alloc_pair.as_mut()
                                    && let Some(al) = tmps.get(alloc_r[t])
                                {
                                    alloc_left_d[al] = 1;
                                }
                            } else if v.is(ValueKind::Slot) {
                                escaped_d[slots.expect(v.index)] = 1;
                            } else if let Some(sealed) = watched {
                                crate::compat::cpp_try!(Self::open_operand(
                                    opened, sealed, v.index
                                ));
                            }
                            Ok(())
                        },
                    );
                    crate::compat::cpp_try!(tried)
                };
                i = inst.next;
            }
        }
        Ok(())
    }

    pub(super) fn passes_slot(&self, call: &Instruction, slot: u32) -> bool {
        if !self.any_passed
            || call.op != Opcode::Call
            || self.passed.get(slot as usize).copied().unwrap_or(0) == 0
            || self.escaped.get(slot as usize).copied() != Some(0)
        {
            return false;
        }
        let body = self.body();
        let first = call.extra_first as usize;
        let end = first.wrapping_add(call.extra_count as usize);
        if let Some(extra) = body.operands.get(first..end) {
            for &operand in extra {
                let f = self.facts_of(operand);
                if f.base == ValueKind::Slot && f.index == slot {
                    return true;
                }
            }
        }
        false
    }
    #[inline(never)]
    pub(super) fn forget_passed(&mut self, call: &Instruction) -> Result<(), BadAlloc> {
        if !self.any_passed
            || call.op != Opcode::Call
            || (self.store.is_live_empty() && self.zeros.is_empty())
        {
            return Ok(());
        }
        // Each operand is copied before the invalidation query, which writes
        // pass scratch only.
        {
            for k in 0..call.extra_count {
                let Some(&operand) = self
                    .body()
                    .operands
                    .get(call.extra_first.wrapping_add(k) as usize)
                else {
                    break;
                };
                let f = self.facts_of(operand);
                if f.base == ValueKind::Slot
                    && self.passed.get(f.index as usize).copied().unwrap_or(0) != 0
                    && self.escaped.get(f.index as usize).copied() == Some(0)
                {
                    crate::compat::cpp_try!(self.invalidate(
                        Value::slot(f.index),
                        u64::MAX >> 1,
                        None
                    ));
                    if self.store.is_live_empty() && self.zeros.is_empty() {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
    #[inline(always)]
    pub(super) fn reuse_call(&mut self, call: &Instruction) -> bool {
        let program = self.c.program();
        let Some(boundary) = program.call_signature(call) else {
            self.call_count = 0;
            self.call_next = 0;
            return false;
        };
        if !boundary.boundary.repeatable {
            self.call_count = 0;
            self.call_next = 0;
            return false;
        }
        // call_signature returns an element of signatures; its index is the
        // source's pointer difference.
        let signature = (std::ptr::from_ref(boundary)
            .addr()
            .wrapping_sub(program.signatures.as_ptr().addr())
            / mem::size_of::<Signature>()) as SignatureId;
        self.reuse_repeatable_call(call, signature)
    }
    #[inline(never)]
    pub(super) fn reuse_repeatable_call(
        &mut self,
        call: &Instruction,
        signature: SignatureId,
    ) -> bool {
        // Entries copy all keys before any later mutation; no program
        // reference is held across one.
        {
            let program = self.c.program();
            let Some(boundary) = program.signatures.get(signature as usize) else {
                return false;
            };
            if call.result == kNoId
                || call.r#type.is_void()
                || call.r#type.is_object()
                || call.r#type.is_vector()
                || call.extra_count > 4
                || boundary.boundary.arity != CAM_FIXED
                || boundary.parameter_count != call.extra_count
                || boundary.boundary.returns == CRM_NORETURN
            {
                return false;
            }
            for parameter in program.parameter_list(boundary) {
                if parameter.metadata.pass != PPM_DIRECT || parameter.r#type.is_object() {
                    return false;
                }
            }
            let mut entry = RepeatedCall {
                signature,
                r#type: call.r#type,
                arguments: call.extra_count,
                epoch: if boundary.boundary.effects == CFXM_READNONE {
                    0
                } else {
                    self.call_epoch
                },
                hash: 0,
                operands: [Value::none(); 5],
                result: kNoId,
            };
            self.call_has_reads = self.call_has_reads || entry.epoch != 0;
            let argc = call.extra_count as usize;
            entry.operands[0] = call.ops[0];
            if argc != 0 {
                let first = call.extra_first as usize;
                if let Some(src) = self.body().operands.get(first..first + argc) {
                    for (dst, &v) in entry.operands[1..].iter_mut().zip(src) {
                        *dst = v;
                    }
                }
            }
            entry.hash = type_key(call.r#type) ^ ((entry.signature as u64) << 32) ^ entry.epoch;
            let entry_ops = &entry.operands[..=argc];
            for &value in entry_ops {
                entry.hash = (entry.hash
                    ^ value.index as u64
                    ^ ((value.kind.0 as u64) << 32)
                    ^ ((value.float_kind.0 as u64) << 40))
                    .wrapping_mul(0x100000001b3);
            }
            let count = self.call_count.min(self.calls.len());
            for known in &self.calls[..count] {
                if entry.hash != known.hash
                    || entry.signature != known.signature
                    || entry.epoch != known.epoch
                    || entry.r#type != known.r#type
                    || entry.arguments != known.arguments
                {
                    continue;
                }
                if entry_ops == &known.operands[..=argc] {
                    if let Some(slot) = self.repl.get_mut(call.result as usize) {
                        *slot = Value::temp(known.result);
                    }
                    self.replaced = true;
                    self.changed = true;
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.c.stats.reused = self.c.stats.reused.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    {
                        self.c.stats.reused.pre_increment();
                    }
                    return true;
                }
            }
            entry.result = call.result;
            if self.call_count < 16 {
                self.calls[self.call_count] = entry;
                self.call_count += 1;
            } else {
                self.calls[self.call_next & 15] = entry;
                self.call_next = (self.call_next + 1) & 15;
            }
            false
        }
    }
    #[inline(never)]
    pub(super) fn note_call_write(
        &mut self,
        destination: Value,
        bytes: u64,
    ) -> Result<(), BadAlloc> {
        if self.call_count == 0 || !self.call_has_reads {
            return Ok(());
        }
        let at = self.facts_of(destination);
        if self.result_bytes != 0
            && at.base == ValueKind::Temp
            && at.index == 0
            && at.offset >= 0
            && (at.offset as u64) <= self.result_bytes
            && bytes <= self.result_bytes - at.offset as u64
        {
            if !self.result_escape_checked {
                self.result_escaped = crate::compat::cpp_try!(exclusive_result_escapes(
                    self.c.program(),
                    self.body()
                ));
                self.result_escape_checked = true;
            }
            if !self.result_escaped {
                return Ok(());
            }
        }
        self.call_epoch = self.call_epoch.wrapping_add(1);
        Ok(())
    }
}
