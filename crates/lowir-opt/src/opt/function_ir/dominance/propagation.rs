use super::*;
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub(super) fn count_propagation_users<'b, 'i, 't>(
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    layout: &[ValidIdx<'b>],
    blocks: DenseSlice<'b, '_, Block>,
    instructions: DenseSlice<'i, '_, Instruction>,
    operands: &[Value],
    counts_d: &mut DenseSliceMut<'t, '_, u32>,
) {
    for &b in layout {
        let mut i = blocks[b].first;
        while let Some(id) = insts.next_link(i) {
            let inst = &instructions[id];
            for v in &inst.ops {
                if v.is(ValueKind::Temp) {
                    let count = &mut counts_d[tmps.expect(v.index)];
                    *count = count.wrapping_add(1);
                }
            }
            if inst.extra_count > 0 {
                let start = inst.extra_first as usize;
                let end = start + inst.extra_count as usize;
                for v in &operands[start..end] {
                    if v.is(ValueKind::Temp) {
                        let count = &mut counts_d[tmps.expect(v.index)];
                        *count = count.wrapping_add(1);
                    }
                }
            }
            i = inst.next;
        }
    }
}
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub(super) fn fill_propagation_users<'b, 'i, 't, 'e, const PHIS: bool>(
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    layout: &[ValidIdx<'b>],
    blocks: DenseSlice<'b, '_, Block>,
    instructions: DenseSlice<'i, '_, Instruction>,
    operands: &[Value],
    writer: &mut CountingCsrWriter<'t, 'e, 'i, '_>,
    mut uo_d: Option<DenseSliceMut<'e, '_, u32>>,
) {
    for &b in layout {
        let mut i = blocks[b].first;
        while let Some(id) = insts.next_link(i) {
            let inst = &instructions[id];
            for v in &inst.ops {
                if v.is(ValueKind::Temp) {
                    writer.put(tmps.expect(v.index), id);
                }
            }
            if inst.extra_count > 0 {
                let start = inst.extra_first as usize;
                let end = start + inst.extra_count as usize;
                let extra = &operands[start..end];
                if PHIS && inst.op == Opcode::Phi {
                    if let Some(uo) = uo_d.as_mut() {
                        for (k, v) in extra.iter().enumerate() {
                            if !v.is(ValueKind::Temp) {
                                continue;
                            }
                            let pos = writer.put(tmps.expect(v.index), id);
                            uo[pos] = inst.extra_first.wrapping_add(k as u32);
                        }
                    }
                } else {
                    for v in extra {
                        if !v.is(ValueKind::Temp) {
                            continue;
                        }
                        writer.put(tmps.expect(v.index), id);
                    }
                }
            }
            i = inst.next;
        }
    }
}
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn fill_propagation_users_grow_uo<'b, 'i, 't, R>(
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    layout: &[ValidIdx<'b>],
    blocks: DenseSlice<'b, '_, Block>,
    instructions: DenseSlice<'i, '_, Instruction>,
    operands: &[Value],
    user_first: &mut [u32],
    users: &mut Vec<InstId>,
    user_operands: &mut Vec<u32>,
    f: impl for<'s, 'e> FnOnce(
        IndexSpace<'e>,
        VerifiedCsr<'t, 'e, 'i, 's>,
        &'s [u32],
        Vec<u32>,
    ) -> Result<R, BadAlloc>,
) -> Result<R, BadAlloc> {
    let temps = tmps.len();
    let (head, counts) = user_first.split_first_mut().expect("user offset sentinel");
    let mut first = *head;
    for count in &mut counts[..temps] {
        first = first.wrapping_add(*count);
        *count = first;
    }
    let size = user_first[temps] as usize;
    crate::compat::cpp_try!(vector::assign(users, size, 0));
    crate::compat::cpp_try!(vector::assign(user_operands, size, kNoId));
    let mut fill = crate::compat::cpp_try!(sequence::copy(&user_first[..temps]));
    IndexSpace::with(size, |edges| {
        let mut fill_d = tmps.slice_mut(&mut fill[..temps]);
        let mut users_d = edges.slice_mut(&mut users[..size]);
        let mut uo_d = edges.slice_mut(&mut user_operands[..size]);
        for &b in layout {
            let mut i = blocks[b].first;
            while let Some(id) = insts.next_link(i) {
                let inst = &instructions[id];
                for v in &inst.ops {
                    if v.is(ValueKind::Temp) {
                        let at = &mut fill_d[tmps.expect(v.index)];
                        let pos = edges.expect(*at);
                        users_d[pos] = i;
                        *at = at.wrapping_add(1);
                    }
                }
                if inst.extra_count > 0 {
                    let start = inst.extra_first as usize;
                    let end = start + inst.extra_count as usize;
                    let extra = &operands[start..end];
                    if inst.op == Opcode::Phi {
                        for (k, v) in extra.iter().enumerate() {
                            if !v.is(ValueKind::Temp) {
                                continue;
                            }
                            let at = &mut fill_d[tmps.expect(v.index)];
                            let pos = edges.expect(*at);
                            users_d[pos] = i;
                            uo_d[pos] = inst.extra_first.wrapping_add(k as u32);
                            *at = at.wrapping_add(1);
                        }
                    } else {
                        for v in extra {
                            if !v.is(ValueKind::Temp) {
                                continue;
                            }
                            let at = &mut fill_d[tmps.expect(v.index)];
                            let pos = edges.expect(*at);
                            users_d[pos] = i;
                            *at = at.wrapping_add(1);
                        }
                    }
                }
                i = inst.next;
            }
        }
    });
    VerifiedCsr::validate(tmps, insts, user_first, users.as_slice(), |edges, csr| {
        f(edges, csr, user_operands.as_slice(), fill)
    })
}
/// Builds the same two user-index walks as constant propagation and passes the
/// verified user CSR directly to `f` without a post-build validation scan on the
/// hot path.
#[allow(clippy::too_many_arguments)]
#[inline(never)]
pub(in super::super) fn with_propagation_users<'b, 'i, 't, R>(
    blks: IndexSpace<'b>,
    insts: IndexSpace<'i>,
    tmps: IndexSpace<'t>,
    body: &FunctionBody,
    user_first: &mut [u32],
    users: &mut Vec<InstId>,
    user_operands: &mut Vec<u32>,
    phis_present: bool,
    f: impl for<'s, 'e> FnOnce(
        IndexSpace<'e>,
        VerifiedCsr<'t, 'e, 'i, 's>,
        &'s [u32],
        Vec<u32>,
    ) -> Result<R, BadAlloc>,
) -> Result<R, BadAlloc> {
    let temps = tmps.len();
    let blocks = blks.slice(&body.blocks);
    let instructions = insts.slice(&body.instructions);
    let operands = &body.operands;
    let layout = blks.validate_slice(&body.layout);
    {
        let (_head, counts) = user_first.split_first_mut().expect("user offset sentinel");
        let mut counts_d = tmps.slice_mut(&mut counts[..temps]);
        count_propagation_users(
            insts,
            tmps,
            layout,
            blocks,
            instructions,
            operands,
            &mut counts_d,
        );
    }
    if phis_present {
        let mut total = user_first[0];
        for &c in &user_first[1..=temps] {
            total = total.wrapping_add(c);
        }
        if (total as usize) > user_operands.capacity() {
            return fill_propagation_users_grow_uo(
                insts,
                tmps,
                layout,
                blocks,
                instructions,
                operands,
                user_first,
                users,
                user_operands,
                f,
            );
        }
    }
    build_counted_csr(tmps, insts, user_first, users, |edges, mut writer| {
        if phis_present {
            crate::compat::cpp_try!(vector::assign(user_operands, edges.len(), kNoId));
            let uo_d = edges.slice_mut(&mut user_operands[..edges.len()]);
            fill_propagation_users::<true>(
                insts,
                tmps,
                layout,
                blocks,
                instructions,
                operands,
                &mut writer,
                Some(uo_d),
            );
        } else {
            fill_propagation_users::<false>(
                insts,
                tmps,
                layout,
                blocks,
                instructions,
                operands,
                &mut writer,
                None,
            );
        }
        writer.finish_with(|csr, fill| f(edges, csr, user_operands.as_slice(), fill))
    })
}
/// Builds the same two user-index walks as constant propagation.
#[inline(never)]
#[cfg(test)]
pub(super) fn propagation_users(
    body: &FunctionBody,
    user_first: &mut [u32],
    users: &mut Vec<InstId>,
    user_operands: &mut Vec<u32>,
    phis_present: bool,
) -> Result<Vec<u32>, BadAlloc> {
    IndexSpace::with3(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        |blks, insts, tmps| {
            with_propagation_users(
                blks,
                insts,
                tmps,
                body,
                user_first,
                users,
                user_operands,
                phis_present,
                |_edges, _csr, _uo, fill| Ok(fill),
            )
        },
    )
}
#[cold]
#[inline(never)]
pub(super) fn count_uses_partial(operands: &[Value], first: u32, count: u32, counts: &mut [u32]) {
    for offset in 0..count {
        let v = &operands[first.wrapping_add(offset) as usize];
        if v.is(ValueKind::Temp) {
            let entry = &mut counts[v.index as usize];
            *entry = entry.wrapping_add(1);
        }
    }
}
pub fn count_uses(body: &FunctionBody, uses: &mut Vec<u32>) -> Result<(), BadAlloc> {
    count_uses_with(body, uses, |_, _| {})
}

// Some passes need both tables on entry. Fill them in one walk of the
// linked instructions, leaving detached instructions unmapped.
pub(crate) fn count_uses_and_map(
    body: &FunctionBody,
    uses: &mut Vec<u32>,
    block_of: &mut Vec<BlockId>,
) -> Result<(), BadAlloc> {
    vector::assign(block_of, body.instructions.len(), kNoId)?;
    count_uses_with(body, uses, |id, b| block_of[id as usize] = b)
}

fn count_uses_with(
    body: &FunctionBody,
    uses: &mut Vec<u32>,
    mut visit: impl FnMut(InstId, BlockId),
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(vector::assign(uses, body.temps.len(), 0));
    let counts = uses.as_mut_slice();
    let operands = &body.operands;
    IndexSpace::with2(body.blocks.len(), body.instructions.len(), |blks, insts| {
        let blocks = blks.slice(&body.blocks);
        let instructions = insts.slice(&body.instructions);
        let layout = blks.validate_slice(&body.layout);
        for &b in layout {
            let mut i = blocks[b].first;
            while let Some(id) = insts.next_link(i) {
                let inst = &instructions[id];
                visit(id.raw(), b.raw());
                for v in &inst.ops {
                    if v.is(ValueKind::Temp) {
                        let count = &mut counts[v.index as usize];
                        *count = count.wrapping_add(1);
                    }
                }
                if inst.extra_count != 0 {
                    let start = inst.extra_first as usize;
                    let end = inst.extra_first.wrapping_add(inst.extra_count) as usize;
                    if let Some(extra) = operands.get(start..end) {
                        for v in extra {
                            if v.is(ValueKind::Temp) {
                                let count = &mut counts[v.index as usize];
                                *count = count.wrapping_add(1);
                            }
                        }
                    } else {
                        count_uses_partial(operands, inst.extra_first, inst.extra_count, counts);
                    }
                }
                i = inst.next;
            }
        }
    });
    Ok(())
}
// The source copies the instruction before the destination grows; here the
// caller hands the copy over by value, so it is apart from the body.
pub fn append_instruction(body: &mut FunctionBody, inst: Instruction) -> Result<InstId, BadAlloc> {
    crate::compat::cpp_try!(vector::push(&mut body.instructions, inst));
    body.instructions.last_mut().unwrap().next = kNoId;
    Ok(body.instructions.len().wrapping_sub(1) as InstId)
}
pub(in super::super) fn copy_argument_facts(
    body: &mut FunctionBody,
    from: ArgumentFactsSource<'_>,
    source: InstId,
    copy: InstId,
) -> Result<(), BadAlloc> {
    let table = from.table(body);
    let (mut first, mut len) = (0, table.len());
    while len > 0 {
        let half = len / 2;
        let middle = first + half;
        if table[middle].call < source {
            first = middle + 1;
            len -= half + 1;
        } else {
            len = half;
        }
    }
    let mut k = first;
    loop {
        // Inspect the current owner after every push in the self-copy case.
        // No element borrow spans an append or reserves a whole copied row.
        let table = from.table(body);
        if k >= table.len() || table[k].call != source {
            break;
        }
        let mut entry = table[k];
        entry.call = copy;
        crate::compat::cpp_try!(vector::push(&mut body.argument_facts, entry));
        k += 1;
    }
    Ok(())
}
pub fn append_temp(body: &mut FunctionBody, r#type: Type, def: InstId) -> Result<TempId, BadAlloc> {
    let temp = Temp {
        name: 0,
        r#type,
        def,
        kind: TempKind::Plain,
    };
    crate::compat::cpp_try!(vector::push(&mut body.temps, temp));
    Ok(body.temps.len().wrapping_sub(1) as TempId)
}
pub fn integer_value(body: &mut FunctionBody, bits: Literal) -> Result<Value, BadAlloc> {
    literal_value(body, ValueKind::Integer, TypeKind::Void, bits)
}
pub fn literal_value(
    body: &mut FunctionBody,
    kind: ValueKind,
    float_kind: TypeKind,
    bits: Literal,
) -> Result<Value, BadAlloc> {
    literal_value_in(&mut body.literals, kind, float_kind, bits)
}
pub fn literal_value_in(
    literals: &mut Vec<Literal>,
    kind: ValueKind,
    float_kind: TypeKind,
    bits: Literal,
) -> Result<Value, BadAlloc> {
    crate::compat::cpp_try!(vector::push(literals, bits));
    let mut value = Value::make(kind, literals.len().wrapping_sub(1) as u32);
    value.float_kind = if kind == ValueKind::Float {
        float_kind
    } else {
        TypeKind::Void
    };
    Ok(value)
}
pub fn append_block(body: &mut FunctionBody, kind: BlockKind) -> Result<BlockId, BadAlloc> {
    let block = Block {
        name: 0,
        first: kNoId,
        last: kNoId,
        kind,
    };
    crate::compat::cpp_try!(vector::push(&mut body.blocks, block));
    Ok(body.blocks.len().wrapping_sub(1) as BlockId)
}
/// Append the requested prefix from a separate, borrowed operand buffer.
pub fn append_operands(
    body: &mut FunctionBody,
    values: &[Value],
    count: u32,
) -> Result<u32, BadAlloc> {
    let first = body.operands.len() as u32;
    for &value in &values[..count as usize] {
        crate::compat::cpp_try!(vector::push(&mut body.operands, value));
    }
    Ok(first)
}
#[inline(never)]
pub fn insert_after(body: &mut FunctionBody, block: BlockId, after: InstId, inst: InstId) {
    let b = &mut body.blocks[block as usize];
    if after == kNoId {
        body.instructions[inst as usize].next = b.first;
        b.first = inst;
        if b.last == kNoId {
            b.last = inst;
        }
    } else {
        let after_next = {
            let a = &mut body.instructions[after as usize];
            let n = a.next;
            a.next = inst;
            n
        };
        body.instructions[inst as usize].next = after_next;
        if b.last == after {
            b.last = inst;
        }
    }
}
pub fn materialize_call_target(
    body: &mut FunctionBody,
    block: BlockId,
    previous: InstId,
    id: InstId,
    address: Value,
) -> Result<(), BadAlloc> {
    let call = body.instructions[id as usize];
    let pointer = body.temps[call.ops[0].index as usize].r#type;
    let mut constant = make_instruction(Opcode::Const, pointer);
    constant.ops[0] = address;
    constant.location = call.location;
    let definition = append_instruction(body, constant)?;
    let target = append_temp(body, pointer, definition)?;
    body.instructions[definition as usize].result = target;
    insert_after(body, block, previous, definition);
    body.instructions[id as usize].ops[0] = Value::temp(target);
    Ok(())
}
#[inline(never)]
pub fn unlink_after(body: &mut FunctionBody, block: BlockId, prev: InstId, inst: InstId) {
    let next = {
        let i = &mut body.instructions[inst as usize];
        let n = i.next;
        i.next = kNoId;
        n
    };
    let b = &mut body.blocks[block as usize];
    if prev == kNoId {
        b.first = next;
    } else {
        body.instructions[prev as usize].next = next;
    }
    if b.last == inst {
        b.last = prev;
    }
}
pub fn previous_in_block(body: &FunctionBody, block: BlockId, inst: InstId) -> InstId {
    let instructions = InstructionWindow::new(body);
    let mut prev = kNoId;
    let mut i = body.blocks[block as usize].first;
    while i != inst {
        let Some(cur) = instructions.link(i) else {
            break;
        };
        prev = i;
        i = cur.next;
    }
    prev
}
pub fn phi_input(body: &mut FunctionBody, r#type: Type, value: Value) -> Result<Value, BadAlloc> {
    if !r#type.is_float() || !value.is(ValueKind::Integer) {
        return Ok(value);
    }
    let bits = body.literals[value.index as usize];
    let v = ((bits.high as u128) << 64 | bits.low as u128) as i128;
    literal_value(
        body,
        ValueKind::Float,
        r#type.kind(),
        crate::compat::cpp_try!(float_literal(
            r#type.kind(),
            crate::compat::long_double::LongDouble::from_signed128(v),
        )),
    )
}
#[inline(never)]
pub fn remove_phi_incoming(body: &mut FunctionBody, block: BlockId, pred: BlockId) {
    let mut i = body.blocks[block as usize].first;
    while i != kNoId {
        let phi = &mut body.instructions[i as usize];
        if phi.op != Opcode::Phi {
            break;
        }
        let count = phi.extra_count as usize;
        let first = phi.extra_first as usize;
        if count > 0 {
            let row = &mut body.operands[first..first + count];
            let mut k = 0usize;
            while k < count {
                if row[k].index != pred {
                    k += 2;
                    continue;
                }
                row.copy_within(k + 2..count, k);
                phi.extra_count = phi.extra_count.wrapping_sub(2);
                break;
            }
        }
        i = phi.next;
    }
}
pub fn rename_phi_incoming(body: &mut FunctionBody, block: BlockId, from: BlockId, to: BlockId) {
    rename_phi_incoming_in(
        &body.blocks,
        &body.instructions,
        &mut body.operands,
        block,
        from,
        to,
    );
}
#[inline]
pub(super) fn rename_phi_incoming_in(
    blocks: &[Block],
    instructions: &[Instruction],
    operands: &mut [Value],
    block: BlockId,
    from: BlockId,
    to: BlockId,
) {
    let instructions = InstructionWindow::from_slice(instructions);
    let mut i = blocks[block as usize].first;
    while let Some(phi) = instructions.link(i) {
        if phi.op != Opcode::Phi {
            break;
        }
        let Ok(()) = for_each_strided_target_mut::<2, std::convert::Infallible>(
            operands,
            phi.extra_first,
            phi.extra_count,
            0,
            |pred| {
                if *pred == from {
                    *pred = to;
                }
                Ok(())
            },
        );
        i = phi.next;
    }
}
/// Copy one successor at a time before changing its incoming PHI edges.
/// The terminator lives in the read-only instruction table. In a switch or
/// indirect jump the next target is only read after the preceding rename.
#[inline]
pub fn rename_phi_successors(body: &mut FunctionBody, id: InstId, from: BlockId, to: BlockId) {
    let term = &body.instructions[id as usize];
    let rename = |operands: &mut [Value], successor| {
        rename_phi_incoming_in(
            &body.blocks,
            &body.instructions,
            operands,
            successor,
            from,
            to,
        );
    };
    if term.op == Opcode::Jump {
        rename(&mut body.operands, term.ops[0].index);
    } else if term.op == Opcode::Branch {
        rename(&mut body.operands, term.ops[1].index);
        rename(&mut body.operands, term.ops[2].index);
    } else if term.op == Opcode::Switch {
        rename(&mut body.operands, term.ops[1].index);
        let mut k = 1u32;
        while k < term.extra_count {
            let successor = body.operands[term.extra_first.wrapping_add(k) as usize].index;
            rename(&mut body.operands, successor);
            k = k.wrapping_add(2);
        }
    } else if term.op == Opcode::IndirectJump {
        let mut k = 0u32;
        while k < term.extra_count {
            let successor = body.operands[term.extra_first.wrapping_add(k) as usize].index;
            rename(&mut body.operands, successor);
            k = k.wrapping_add(1);
        }
    }
}
pub fn phi_incoming(body: &FunctionBody, phi: &Instruction, pred: BlockId) -> Value {
    let count = (phi.extra_count & !1) as usize;
    if count == 0 {
        return Value::none();
    }
    let first = phi.extra_first as usize;
    let row = &body.operands[first..first + count];
    for pair in row.as_chunks::<2>().0 {
        if pair[0].index == pred {
            return pair[1];
        }
    }
    Value::none()
}
#[inline(always)]
pub fn accessed_pointer(body: &FunctionBody, mut address: Value) -> Value {
    let params = body.parameter_count;
    let non_param_temps = if (params as usize) <= body.temps.len() {
        &body.temps[params as usize..]
    } else {
        &[]
    };
    let instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
    for _depth in 0..kAccessIndexDepth {
        if !address.is(ValueKind::Temp) {
            break;
        }
        let Some(temp) = non_param_temps.get(address.index.wrapping_sub(params) as usize) else {
            break;
        };
        let Some(def) = instructions.get(temp.def as usize) else {
            break;
        };
        if def.op != Opcode::Index
            || (def.index_bounds() != IndexBounds::InBounds && !def.ops[1].is(ValueKind::Integer))
        {
            break;
        }
        address = def.ops[0];
    }
    address
}
#[inline(never)]
pub fn replace_all_uses(body: &mut FunctionBody, from: TempId, to: Value) {
    let extent = body.instructions.len().min(kNoId as usize);
    let instructions = &mut body.instructions[..extent];
    for &block in &body.layout {
        let mut id = body.blocks[block as usize].first;
        while let Some(inst) = instructions.get_mut(id as usize) {
            let Ok(()) = for_each_operand_mut(
                &mut body.operands,
                inst,
                #[inline(always)]
                |value| {
                    if value.is(ValueKind::Temp) && value.index == from {
                        *value = to;
                    }
                    Ok::<(), std::convert::Infallible>(())
                },
            );
            id = inst.next;
        }
        debug_assert!(id == kNoId, "invalid instruction link");
    }
}
pub(super) fn explicit_name_temp(temp: &Temp) -> bool {
    temp.name != 0 && temp.kind == TempKind::Plain
}
pub(super) fn explicit_name_slot(slot: &Slot) -> bool {
    slot.name != 0 && slot.kind == SlotKind::Plain
}
pub(super) fn explicit_name_block(block: &Block) -> bool {
    block.name != 0 && block.kind == BlockKind::Plain
}
pub(super) fn unique_names<Entity: Named>(
    entities: &mut [Entity],
    fixed: u32,
    marks: &mut FlatMap<NameId, u8, NameHash>,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(marks.clear());
    for (i, entitie_entry) in entities.iter_mut().enumerate() {
        if !entitie_entry.explicit() {
            continue;
        }
        if marks.find(&entitie_entry.name()).is_null() {
            crate::compat::cpp_try!(marks.insert(&entitie_entry.name(), &1));
        } else if i >= fixed as usize {
            entitie_entry.clear_name();
        }
    }
    Ok(())
}
// program is unused in C++; a raw identity permits the source call with a body
// owned by that program, without manufacturing overlapping Rust references.
pub(super) fn remap_debug_slots(
    debug: &mut super::super::lowir_debug_info_h::DebugFunction,
    slot_map: &[u32],
) {
    let mut out = 0;
    for index in 0..debug.locals.len() {
        let mut local = debug.locals[index];
        local.slot = slot_map[local.slot as usize];
        if local.slot != kNoId {
            debug.locals[out] = local;
            out += 1;
        }
    }
    debug.locals.truncate(out);
}
#[inline(never)]
pub fn compact_body(
    debug: Option<&mut super::super::lowir_debug_info_h::DebugInfo>,
    symbol: SymbolId,
    body: &mut FunctionBody,
) -> Result<(), BadAlloc> {
    let parameters = body.parameter_count;
    let mut inst_numbers = Vec::new();
    crate::compat::cpp_try!(vector::assign(
        &mut inst_numbers,
        body.instructions.len(),
        kNoId
    ));
    let mut temp_map = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut temp_map, body.temps.len(), kNoId));
    let mut slot_map = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut slot_map, body.slots.len(), kNoId));
    let mut block_map = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut block_map, body.blocks.len(), kNoId));
    let mut literal_map = Vec::new();
    crate::compat::cpp_try!(vector::assign(&mut literal_map, body.literals.len(), kNoId));
    let mut out = FunctionBody::default();
    out.parameter_count = parameters;
    for (t, (entry, &temp)) in temp_map[..parameters as usize]
        .iter_mut()
        .zip(&body.temps[..parameters as usize])
        .enumerate()
    {
        *entry = t as u32;
        crate::compat::cpp_try!(vector::push(&mut out.temps, temp));
    }
    crate::compat::cpp_try!(IndexSpace::with5(
        body.blocks.len(),
        body.instructions.len(),
        body.temps.len(),
        body.slots.len(),
        body.literals.len(),
        |blks, insts, tmps, slots, lits| -> Result<(), BadAlloc> {
            let old_blocks = blks.slice(&body.blocks);
            let old_insts = insts.slice(&body.instructions);
            let old_temps = tmps.slice(&body.temps);
            let old_slots = slots.slice(&body.slots);
            let old_literals = lits.slice(&body.literals);
            let mut inst_map_d = insts.slice_mut(&mut inst_numbers);
            let mut temp_map_d = tmps.slice_mut(&mut temp_map);
            let mut slot_map_d = slots.slice_mut(&mut slot_map);
            let mut block_map_d = blks.slice_mut(&mut block_map);
            let mut literal_map_d = lits.slice_mut(&mut literal_map);
            let layout = blks.validate_slice(&body.layout);
            for &b in layout {
                let new_b = out.blocks.len() as u32;
                block_map_d[b] = new_b;
                let mut block = old_blocks[b];
                block.first = kNoId;
                block.last = kNoId;
                crate::compat::cpp_try!(vector::push(&mut out.blocks, block));
                crate::compat::cpp_try!(vector::push(&mut out.layout, new_b));
            }
            let (mut instructions, mut temps, mut operands) = (0u32, parameters, 0u32);
            for &b in layout {
                let mut i = old_blocks[b].first;
                while let Some(id) = insts.next_link(i) {
                    let inst = &old_insts[id];
                    inst_map_d[id] = instructions;
                    instructions = instructions.wrapping_add(1);
                    if let Some(res) = tmps.next_link(inst.result) {
                        temp_map_d[res] = temps;
                        temps = temps.wrapping_add(1);
                    }
                    operands = operands.wrapping_add(inst.extra_count);
                    i = inst.next;
                }
            }
            crate::compat::cpp_try!(reserve_exact(&mut out.instructions, instructions as usize));
            crate::compat::cpp_try!(reserve_exact(&mut out.temps, temps as usize));
            crate::compat::cpp_try!(reserve_exact(&mut out.operands, operands as usize));
            let mut inst_writer =
                vector::ExactSpareWriter::new(&mut out.instructions, instructions as usize);
            let mut temp_writer =
                vector::ExactSpareWriter::new(&mut out.temps, (temps - parameters) as usize);
            let mut op_writer = vector::ExactSpareWriter::new(&mut out.operands, operands as usize);
            let block_map_r = block_map_d.into_shared();
            let temp_map_r = temp_map_d.into_shared();
            #[inline(always)]
            fn map_slot<'s>(
                index: ValidIdx<'s>,
                slot_map: &mut DenseSliceMut<'s, '_, u32>,
                old_slots: DenseSlice<'s, '_, Slot>,
                out_slots: &mut Vec<Slot>,
            ) -> Result<u32, BadAlloc> {
                let entry = &mut slot_map[index];
                if *entry == kNoId {
                    *entry = out_slots.len() as u32;
                    crate::compat::cpp_try!(vector::push(out_slots, old_slots[index]));
                }
                Ok(*entry)
            }
            #[inline(always)]
            fn map_literal<'l>(
                index: ValidIdx<'l>,
                literal_map: &mut DenseSliceMut<'l, '_, u32>,
                old_literals: DenseSlice<'l, '_, Literal>,
                out_literals: &mut Vec<Literal>,
            ) -> Result<u32, BadAlloc> {
                let entry = &mut literal_map[index];
                if *entry == kNoId {
                    *entry = out_literals.len() as u32;
                    crate::compat::cpp_try!(vector::push(out_literals, old_literals[index]));
                }
                Ok(*entry)
            }
            for (block, &b) in out.blocks.iter_mut().zip(layout) {
                let mut i = old_blocks[b].first;
                if i == kNoId {
                    continue;
                }
                block.first = inst_writer.written() as u32;
                while let Some(id) = insts.next_link(i) {
                    let source = &old_insts[id];
                    let mapped = inst_writer.written() as u32;
                    let inst = inst_writer.push_mut(*source);
                    if let Some(res) = tmps.next_link(inst.result) {
                        let mut temp = old_temps[res];
                        temp.def = mapped;
                        let new_t = (parameters as usize + temp_writer.written()) as u32;
                        temp_writer.push(temp);
                        inst.result = new_t;
                    }
                    for v in &mut inst.ops {
                        match v.kind {
                            ValueKind::Temp => v.index = temp_map_r[tmps.expect(v.index)],
                            ValueKind::Block => v.index = block_map_r[blks.expect(v.index)],
                            ValueKind::Slot => {
                                v.index = crate::compat::cpp_try!(map_slot(
                                    slots.expect(v.index),
                                    &mut slot_map_d,
                                    old_slots,
                                    &mut out.slots,
                                ));
                            }
                            ValueKind::Integer | ValueKind::Float => {
                                v.index = crate::compat::cpp_try!(map_literal(
                                    lits.expect(v.index),
                                    &mut literal_map_d,
                                    old_literals,
                                    &mut out.literals,
                                ));
                            }
                            _ => {}
                        }
                    }
                    let first = op_writer.written() as u32;
                    if inst.extra_count != 0 {
                        let start = inst.extra_first as usize;
                        let end = inst.extra_first.wrapping_add(inst.extra_count) as usize;
                        for &(mut op) in &body.operands[start..end] {
                            match op.kind {
                                ValueKind::Temp => op.index = temp_map_r[tmps.expect(op.index)],
                                ValueKind::Block => op.index = block_map_r[blks.expect(op.index)],
                                ValueKind::Slot => {
                                    op.index = crate::compat::cpp_try!(map_slot(
                                        slots.expect(op.index),
                                        &mut slot_map_d,
                                        old_slots,
                                        &mut out.slots,
                                    ));
                                }
                                ValueKind::Integer | ValueKind::Float => {
                                    op.index = crate::compat::cpp_try!(map_literal(
                                        lits.expect(op.index),
                                        &mut literal_map_d,
                                        old_literals,
                                        &mut out.literals,
                                    ));
                                }
                                _ => {}
                            }
                            op_writer.push(op);
                        }
                    }
                    inst.extra_first = if inst.extra_count != 0 { first } else { 0 };
                    let next = source.next;
                    inst.next = if next != kNoId {
                        mapped.wrapping_add(1)
                    } else {
                        kNoId
                    };
                    block.last = mapped;
                    i = next;
                }
            }
            inst_writer.finish();
            temp_writer.finish();
            op_writer.finish();
            Ok(())
        },
    ));
    for label in &mut body.code_labels {
        label.block = block_map[label.block as usize];
    }
    std::mem::swap(&mut out.locations, &mut body.locations);
    std::mem::swap(&mut out.argument_facts, &mut body.argument_facts);
    for classes in &mut out.argument_facts {
        classes.call = inst_numbers
            .get(classes.call as usize)
            .copied()
            .unwrap_or(kNoId);
    }
    let mut kept = Vec::new();
    for classes in &out.argument_facts {
        if classes.call != kNoId {
            crate::compat::cpp_try!(vector::push(&mut kept, *classes));
        }
    }
    crate::compat::stable_sort::stable_sort(&mut kept, |a, b| a.call < b.call);
    std::mem::swap(&mut out.argument_facts, &mut kept);
    if let Some(debug) = debug
        && (symbol as usize) < debug.functions.len()
    {
        remap_debug_slots(&mut debug.functions[symbol as usize], &slot_map);
    }
    let mut marks = FlatMap::new();
    crate::compat::cpp_try!(unique_names(&mut out.temps, parameters, &mut marks));
    crate::compat::cpp_try!(unique_names(&mut out.slots, 0, &mut marks));
    crate::compat::cpp_try!(unique_names(&mut out.blocks, 0, &mut marks));
    std::mem::swap(&mut body.temps, &mut out.temps);
    std::mem::swap(&mut body.slots, &mut out.slots);
    std::mem::swap(&mut body.blocks, &mut out.blocks);
    std::mem::swap(&mut body.layout, &mut out.layout);
    std::mem::swap(&mut body.instructions, &mut out.instructions);
    std::mem::swap(&mut body.operands, &mut out.operands);
    std::mem::swap(&mut body.literals, &mut out.literals);
    std::mem::swap(&mut body.locations, &mut out.locations);
    std::mem::swap(&mut body.argument_facts, &mut out.argument_facts);
    Ok(())
}
pub fn constant_contents(program: &Program, symbol: SymbolId, unwritten: Option<&[u8]>) -> bool {
    let s = &program.symbols[symbol as usize];
    s.kind == SymbolKind::GlobalDefinition
        && (s.metadata.facts.flags & SF_REPLACEABLE.0) == 0
        && (s.metadata.facts.storage == GSM_READONLY
            || unwritten
                .and_then(|u| u.get(symbol as usize))
                .is_some_and(|&v| v != 0))
}
