use super::*;

pub(crate) static JOIN_FIELD_TESTS: PassFunction = PassFunction {
    run: join_field_tests,
};

struct Test {
    ty: Type,
    left: Value,
    right: Value,
    mask: u64,
    equal: bool,
}

impl FieldAccess<'_, '_> {
    // Match the same projection on each side. Equal projected values
    // imply equality on every bit in the mask in the original word.
    fn field_test(&self, cmp: &Instruction) -> Option<Test> {
        let mut ty = cmp.r#type;
        if cmp.op != Opcode::Compare || !ty.is_integer() {
            return None;
        }
        if !cmp.ops[0].is(ValueKind::Temp) || !cmp.ops[1].is(ValueKind::Temp) {
            return None;
        }
        let equal = match ComparePredicate(cmp.sub) {
            ComparePredicate::Eq => true,
            ComparePredicate::Ne => false,
            _ => return None,
        };
        let mut left = cmp.ops[0];
        let mut right = cmp.ops[1];
        let mut mask = Self::ones(integer_bits(ty.kind()));
        if let Some(a) = self.producer(left)
            && a.op == Opcode::Convert
            && ConvertOp(a.sub) == ConvertOp::Trunc
        {
            let b = self.producer(right)?;
            if b.op != Opcode::Convert
                || b.sub != a.sub
                || convert_source_type(&a) != convert_source_type(&b)
            {
                return None;
            }
            ty = convert_source_type(&a);
            left = a.ops[0];
            right = b.ops[0];
        }
        let bits = Self::word_bits(ty);
        if bits == 0 {
            return None;
        }
        let mut top = 0;
        let mut rhs = 0;
        if let Some(a) = self.binary(left, BinaryOp::And, ty, &mut top) {
            let b = self.binary(right, BinaryOp::And, ty, &mut rhs)?;
            if rhs != top {
                return None;
            }
            mask &= top;
            left = a.ops[0];
            right = b.ops[0];
        }
        let mut offset = 0;
        let mut signed = false;
        if let Some(a) = self.right_shift(left, ty, &mut offset, &mut signed) {
            let b = self.binary(right, BinaryOp(a.sub), ty, &mut rhs)?;
            if rhs != offset {
                return None;
            }
            left = a.ops[0];
            right = b.ops[0];
            // An arithmetic right shift replicates the sign bit.
            // If any replicated bit is observed, compare its source too.
            if signed && mask > Self::ones(bits) >> offset {
                mask |= 1 << (bits as u64 - 1 - offset);
            }
            mask = (mask << offset) & Self::ones(bits);
        }
        if mask == 0
            || mask == Self::ones(bits)
            || !left.is(ValueKind::Temp)
            || !right.is(ValueKind::Temp)
        {
            return None;
        }
        Some(Test {
            ty,
            left,
            right,
            mask,
            equal,
        })
    }
}

fn successors(branch: &Instruction, equal: bool) -> (BlockId, BlockId) {
    if equal {
        (branch.ops[1].index, branch.ops[2].index)
    } else {
        (branch.ops[2].index, branch.ops[1].index)
    }
}

// A short-circuited arm can now run after a mismatch. Only speculate
// extractions from the words, integer tests and a final boolean cast.
fn continuation(body: &FunctionBody, block: BlockId) -> Option<(InstId, Value)> {
    let bb = &body.blocks[block as usize];
    let mut i = bb.first;
    let mut cmp = kNoId;
    let mut result = Value::none();
    while i != bb.last {
        let inst = &body.instructions[i as usize];
        if inst.flags != 0 {
            return None;
        }
        match inst.op {
            Opcode::Binary if inst.r#type.is_integer() && inst.ops[1].is(ValueKind::Integer) => {
                match BinaryOp(inst.sub) {
                    BinaryOp::And => {}
                    BinaryOp::UShr | BinaryOp::Shr
                        if body.literals[inst.ops[1].index as usize].low
                            < u64::from(integer_bits(inst.r#type.kind())) => {}
                    _ => return None,
                }
            }
            Opcode::Convert
                if ConvertOp(inst.sub) == ConvertOp::Trunc
                    && inst.r#type.is_integer()
                    && convert_source_type(inst).is_integer()
                    && cmp == kNoId => {}
            Opcode::Compare if cmp == kNoId => {
                cmp = i;
                result = Value::temp(inst.result);
            }
            Opcode::Convert
                if cmp != kNoId
                    && inst.ops[0] == result
                    && ConvertOp(inst.sub) == ConvertOp::Trunc
                    && inst.r#type.kind() == TypeKind::I1 =>
            {
                result = Value::temp(inst.result);
            }
            _ => return None,
        }
        i = inst.next;
    }
    (cmp != kNoId).then_some((cmp, result))
}

// Rust's short-circuit result may be the predicate itself, narrowed to
// bool. The taken edge fixes its value just as precisely as a literal.
fn incoming_bool(
    body: &FunctionBody,
    block: BlockId,
    exit: BlockId,
    last: BlockId,
    mut value: Value,
) -> Option<bool> {
    if value.is(ValueKind::Integer) {
        let literal = body.literals[value.index as usize];
        return (literal.high == 0 && literal.low < 2).then_some(literal.low != 0);
    }
    let t = &body.instructions[body.blocks[block as usize].last as usize];
    // With intervening tests the same SSA value on all failure
    // edges can be false on the first edge and true on the others.
    if !value.is(ValueKind::Temp) || !(t.ops[1].index == last || t.ops[2].index == last) {
        return None;
    }
    if value != t.ops[0] {
        let cast = body
            .instructions
            .get(body.temps[value.index as usize].def as usize)?;
        if cast.op != Opcode::Convert
            || ConvertOp(cast.sub) != ConvertOp::Trunc
            || cast.r#type.kind() != TypeKind::I1
        {
            return None;
        }
        value = cast.ops[0];
    }
    (value == t.ops[0]).then_some(t.ops[1].index == exit)
}

// Every earlier failure will now reach the common exit via the final
// test. The incoming values must agree, including loop-carried values.
// In a boolean chain the last arm contributes the last predicate itself.
fn same_exit(
    body: &FunctionBody,
    exit: BlockId,
    first: BlockId,
    block: BlockId,
    boolean: Option<(Value, bool)>,
) -> bool {
    let mut i = body.blocks[exit as usize].first;
    let mut matched = false;
    while let Some(phi) = body.instructions.get(i as usize) {
        if phi.op != Opcode::Phi {
            break;
        }
        let a = phi_incoming(body, phi, first);
        let b = phi_incoming(body, phi, block);
        if a.is(ValueKind::None) || b.is(ValueKind::None) {
            return false;
        }
        if let Some((v, equal)) = boolean
            && b == v
        {
            if incoming_bool(body, first, exit, block, a) != Some(!equal) {
                return false;
            }
            matched = true;
        } else if a != b {
            if !a.is(ValueKind::Integer) || !b.is(ValueKind::Integer) {
                return false;
            }
            let x = body.literals[a.index as usize];
            let y = body.literals[b.index as usize];
            if x.low != y.low || x.high != y.high {
                return false;
            }
        }
        i = phi.next;
    }
    boolean.is_none() || matched
}

// Each continuation must have exactly one entry. Stop as soon as a
// branch tests something else, performs work that must stay guarded or
// has an observable difference on the way to the common exit.
fn step(
    access: &FieldAccess<'_, '_>,
    first: BlockId,
    block: BlockId,
    exit: BlockId,
    test: &Test,
) -> Option<(InstId, u64, BlockId)> {
    let body = access.body();
    if block == exit
        || block == first
        || block == body.layout[0]
        || access.c.context().cfg.pred_count(block) != 1
    {
        return None;
    }
    let (id, result) = continuation(body, block)?;
    let part = access.field_test(&body.instructions[id as usize])?;
    if test.ty != part.ty
        || !((test.left == part.left && test.right == part.right)
            || (test.left == part.right && test.right == part.left))
        || test.mask & part.mask != 0
    {
        return None;
    }
    let t = &body.instructions[body.blocks[block as usize].last as usize];
    let next = match t.op {
        Opcode::Branch if t.ops[0] == result => {
            let (next, other) = successors(t, part.equal);
            if other != exit || next == exit || !same_exit(body, exit, first, block, None) {
                return None;
            }
            next
        }
        Opcode::Jump
            if t.ops[0].index == exit
                && same_exit(body, exit, first, block, Some((result, part.equal))) =>
        {
            exit
        }
        _ => return None,
    };
    Some((id, part.mask, next))
}

impl FieldAccess<'_, '_> {
    fn compare_word(&mut self, test: &Test, block: BlockId, id: InstId) -> Result<(), BadAlloc> {
        let mut left = test.left;
        let mut right = test.right;
        if test.mask != Self::ones(integer_bits(test.ty.kind())) {
            // A hole in the mask can be padding or a distinct field.
            // Compare exactly the selected bits of the difference.
            let mut prev = previous_in_block(self.body(), block, id);
            let mut inst = make_instruction(Opcode::Binary, test.ty);
            inst.location = self.body().instructions[id as usize].location;
            inst.sub = BinaryOp::Xor.0;
            inst.ops[0] = left;
            inst.ops[1] = right;
            let xor = self.emit(block, &mut prev, &inst)?;
            // x86-64 can test a low run wider than 32 bits with a
            // single left shift. An AND would need a full-width mask
            // in a second register. A full word was handled above.
            let shift = test.mask > u64::from(u32::MAX)
                && test.mask & (test.mask + 1) == 0
                && self.c.context().program().target == super::super::target_model_h::Target::Linux;
            inst.sub = if shift { BinaryOp::Shl } else { BinaryOp::And }.0;
            inst.ops[0] = Value::temp(self.body().instructions[xor as usize].result);
            inst.ops[1] = integer_value(
                self.body_mut(),
                normalize_integer(
                    test.ty,
                    Literal {
                        low: if shift {
                            u64::from(test.mask.leading_zeros())
                        } else {
                            test.mask
                        },
                        high: 0,
                    },
                ),
            )?;
            let projected = self.emit(block, &mut prev, &inst)?;
            left = Value::temp(self.body().instructions[projected as usize].result);
            right = integer_value(self.body_mut(), Literal { low: 0, high: 0 })?;
        }
        let cmp = &mut self.body_mut().instructions[id as usize];
        cmp.r#type = test.ty;
        cmp.ops[0] = left;
        cmp.ops[1] = right;
        Ok(())
    }
}

fn join_field_tests(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if !context.body.code_labels.is_empty() {
        return Ok(false);
    }
    let mut access = FieldAccess::new(context);
    let mut changed = false;
    for n in 0..access.body().layout.len() {
        let body = access.body();
        let first = body.layout[n];
        let last = body.blocks[first as usize].last;
        let Some(&branch) = body.instructions.get(last as usize) else {
            continue;
        };
        if branch.op != Opcode::Branch {
            continue;
        }
        let condition = branch.ops[0];
        if !condition.is(ValueKind::Temp) {
            continue;
        }
        let Some(cmp) = body
            .instructions
            .get(body.temps[condition.index as usize].def as usize)
            .copied()
        else {
            continue;
        };
        let Some(mut test) = access.field_test(&cmp) else {
            if try_join_load_word_test(&mut access, first, branch, &cmp)? {
                changed = true;
            }
            continue;
        };
        let (mut next, exit) = successors(&branch, test.equal);
        access.c.ensure_cfg_light()?;
        let mut end = first;
        let mut last_cmp = kNoId;
        // The mask gains at least one bit per step, including in loops.
        while let Some((id, mask, successor)) = step(&access, first, next, exit, &test) {
            test.mask |= mask;
            end = next;
            last_cmp = id;
            next = successor;
            if next == exit || test.mask == FieldAccess::ones(integer_bits(test.ty.kind())) {
                break;
            }
        }
        if last_cmp == kNoId {
            continue;
        }
        access.compare_word(&test, end, last_cmp)?;
        let body = access.body_mut();
        let mut block = first;
        while block != end {
            let at = body.blocks[block as usize].last as usize;
            let t = body.instructions[at];
            // Only the final comparison is widened. Leave the earlier
            // predicate definitions intact in case other code reads them.
            let take_true = t.ops[2].index == exit;
            block = if take_true {
                t.ops[1].index
            } else {
                t.ops[2].index
            };
            body.instructions[at].ops[0] = integer_value(
                body,
                Literal {
                    low: u64::from(take_true),
                    high: 0,
                },
            )?;
        }
        changed = true;
    }
    Ok(changed)
}

fn is_word32(ty: Type) -> bool {
    matches!(ty.kind(), TypeKind::I32 | TypeKind::U32)
}

fn is_word64(ty: Type) -> bool {
    ty.kind() == TypeKind::I64
}

fn match_load32_and_low_word(
    access: &FieldAccess<'_, '_>,
    cmp: &Instruction,
) -> Option<(InstId, Instruction, Value, Type, bool)> {
    if cmp.op != Opcode::Compare || !is_word32(cmp.r#type) {
        return None;
    }
    let equal = match ComparePredicate(cmp.sub) {
        ComparePredicate::Eq => true,
        ComparePredicate::Ne => false,
        _ => return None,
    };
    if !cmp.ops[0].is(ValueKind::Temp) || !cmp.ops[1].is(ValueKind::Temp) {
        return None;
    }
    let body = access.body();
    for (load_side, word_side) in [(0usize, 1usize), (1usize, 0usize)] {
        let lv = cmp.ops[load_side];
        let wv = cmp.ops[word_side];
        if lv.index < body.parameter_count || wv.index < body.parameter_count {
            continue;
        }
        let load_id = body.temps[lv.index as usize].def;
        let trunc_id = body.temps[wv.index as usize].def;
        if load_id == kNoId || trunc_id == kNoId {
            continue;
        }
        let load = body.instructions[load_id as usize];
        let trunc = body.instructions[trunc_id as usize];
        if load.op != Opcode::Load || load.flags & IF_VOLATILE.0 != 0 || load.r#type != cmp.r#type {
            continue;
        }
        if trunc.op != Opcode::Convert
            || ConvertOp(trunc.sub) != ConvertOp::Trunc
            || !is_word64(convert_source_type(&trunc))
            || !trunc.ops[0].is(ValueKind::Temp)
        {
            continue;
        }
        return Some((
            load_id,
            load,
            trunc.ops[0],
            convert_source_type(&trunc),
            equal,
        ));
    }
    None
}

fn match_high_word_trunc(
    access: &FieldAccess<'_, '_>,
    v: Value,
    word: Value,
    word_ty: Type,
) -> bool {
    let Some(trunc) = access.producer(v) else {
        return false;
    };
    if trunc.op != Opcode::Convert
        || ConvertOp(trunc.sub) != ConvertOp::Trunc
        || convert_source_type(&trunc) != word_ty
    {
        return false;
    }
    let mut shift = 0u64;
    let mut signed = false;
    let Some(sh) = access.right_shift(trunc.ops[0], word_ty, &mut shift, &mut signed) else {
        return false;
    };
    shift == 32 && sh.ops[0] == word
}

fn load_in_block_without_later_writes(
    program: &Program,
    body: &FunctionBody,
    block: BlockId,
    load_id: InstId,
) -> bool {
    let mut i = body.blocks[block as usize].first;
    let mut seen = false;
    while i != kNoId {
        let inst = &body.instructions[i as usize];
        if seen && may_write_memory(program, inst) {
            return false;
        }
        if i == load_id {
            seen = true;
        }
        i = inst.next;
    }
    seen
}

fn safe_wide_load_8(
    program: &Program,
    symbol: SymbolId,
    body: &FunctionBody,
    block: BlockId,
    ptr: Value,
    loc1: &super::super::loops_h::Located,
) -> bool {
    let full = super::super::loops_cpp::locate(body, ptr);
    if full.known && full.offset >= 0 {
        let off = full.offset as u64;
        if let Some(end) = off.checked_add(8) {
            if full.root.is(ValueKind::Slot) {
                let bytes = storage_bytes(body.slots[full.root.index as usize].r#type);
                if end <= bytes {
                    return true;
                }
            } else if full.root.is(ValueKind::Temp)
                && full.root.index < body.parameter_count
                && inside_larger_object(program, symbol, full.root.index, full.offset, 8)
            {
                return true;
            } else if full.root.is(ValueKind::Symbol) {
                let sym = &program.symbols[full.root.index as usize];
                if sym.kind == SymbolKind::GlobalDefinition {
                    let gbytes = storage_bytes(program.globals[sym.detail as usize].r#type);
                    if end <= gbytes {
                        return true;
                    }
                }
            }
        }
    }
    // An element pointer `Index(base, dyn_idx)` of object type `T` guarantees
    // `[elem + off .. elem + off + 8)` stays inside the same accessed element
    // whenever `off + 8 <= sizeof(T)`.
    if loc1.known
        && loc1.offset >= 0
        && loc1.root.is(ValueKind::Temp)
        && loc1.root.index >= body.parameter_count
    {
        let def = body.temps[loc1.root.index as usize].def;
        if def != kNoId {
            let idx = &body.instructions[def as usize];
            if idx.op == Opcode::Index
                && !idx.ops[1].is(ValueKind::Integer)
                && idx.r#type.is_object()
                && let Some(end) = (loc1.offset as u64).checked_add(8)
                && end <= storage_bytes(idx.r#type)
            {
                return true;
            }
        }
    }
    // Also safe if block `block` already unconditionally accesses an address at
    // offset >= loc1.offset + 4 from the same relative root within one page.
    let mut i = body.blocks[block as usize].first;
    while i != kNoId {
        let inst = &body.instructions[i as usize];
        let p = match inst.op {
            Opcode::Load if inst.flags & IF_VOLATILE.0 == 0 => Some(inst.ops[0]),
            Opcode::Store if inst.flags & IF_VOLATILE.0 == 0 => Some(inst.ops[1]),
            _ => None,
        };
        if let Some(other_ptr) = p {
            let loc = super::super::loops_cpp::locate_offset(body, other_ptr, true);
            if loc.known && loc.root == loc1.root {
                let delta = loc.offset.wrapping_sub(loc1.offset);
                if (4..=4096).contains(&delta) {
                    return true;
                }
            }
        }
        i = inst.next;
    }
    false
}

fn load_continuation(body: &FunctionBody, block: BlockId) -> Option<(InstId, InstId, Value)> {
    let bb = &body.blocks[block as usize];
    let mut i = bb.first;
    let mut load = kNoId;
    let mut cmp = kNoId;
    let mut result = Value::none();
    while i != bb.last {
        let inst = &body.instructions[i as usize];
        match inst.op {
            Opcode::Index => {}
            Opcode::Copy
                if inst.flags & IF_VOLATILE.0 == 0
                    && (inst.r#type.is_pointer() || inst.r#type.is_integer()) => {}
            Opcode::Load
                if load == kNoId
                    && cmp == kNoId
                    && inst.flags & IF_VOLATILE.0 == 0
                    && is_word32(inst.r#type) =>
            {
                load = i;
            }
            Opcode::Binary
                if inst.flags & IF_VOLATILE.0 == 0
                    && inst.r#type.is_integer()
                    && inst.ops[1].is(ValueKind::Integer)
                    && cmp == kNoId =>
            {
                match BinaryOp(inst.sub) {
                    BinaryOp::And => {}
                    BinaryOp::UShr | BinaryOp::Shr
                        if body.literals[inst.ops[1].index as usize].low
                            < u64::from(integer_bits(inst.r#type.kind())) => {}
                    _ => return None,
                }
            }
            Opcode::Convert
                if inst.flags & IF_VOLATILE.0 == 0
                    && ConvertOp(inst.sub) == ConvertOp::Trunc
                    && inst.r#type.is_integer()
                    && convert_source_type(inst).is_integer()
                    && cmp == kNoId => {}
            Opcode::Compare if inst.flags & IF_VOLATILE.0 == 0 && cmp == kNoId => {
                cmp = i;
                result = Value::temp(inst.result);
            }
            Opcode::Convert
                if inst.flags & IF_VOLATILE.0 == 0
                    && cmp != kNoId
                    && inst.ops[0] == result
                    && ConvertOp(inst.sub) == ConvertOp::Trunc
                    && inst.r#type.kind() == TypeKind::I1 =>
            {
                result = Value::temp(inst.result);
            }
            _ => return None,
        }
        i = inst.next;
    }
    (load != kNoId && cmp != kNoId).then_some((load, cmp, result))
}

fn try_join_load_word_test(
    access: &mut FieldAccess<'_, '_>,
    first: BlockId,
    branch: Instruction,
    cmp1: &Instruction,
) -> Result<bool, BadAlloc> {
    let Some((load1_id, load1, word, word_ty, equal1)) = match_load32_and_low_word(access, cmp1)
    else {
        return Ok(false);
    };
    let (next, exit) = successors(&branch, equal1);
    access.c.ensure_cfg_light()?;
    {
        let body = access.body();
        if next == exit
            || next == first
            || next == body.layout[0]
            || access.c.context().cfg.pred_count(next) != 1
        {
            return Ok(false);
        }
        if !load_in_block_without_later_writes(access.c.context().program(), body, first, load1_id)
        {
            return Ok(false);
        }
    }
    let Some((load2_id, cmp2_id, result)) = load_continuation(access.body(), next) else {
        return Ok(false);
    };
    {
        let body = access.body();
        let load2 = body.instructions[load2_id as usize];
        let cmp2 = body.instructions[cmp2_id as usize];
        if !is_word32(cmp2.r#type) || load2.r#type != cmp2.r#type {
            return Ok(false);
        }
        let equal2 = match ComparePredicate(cmp2.sub) {
            ComparePredicate::Eq => true,
            ComparePredicate::Ne => false,
            _ => return Ok(false),
        };
        let load2_val = Value::temp(load2.result);
        let high_ok = (cmp2.ops[0] == load2_val
            && match_high_word_trunc(access, cmp2.ops[1], word, word_ty))
            || (cmp2.ops[1] == load2_val
                && match_high_word_trunc(access, cmp2.ops[0], word, word_ty));
        if !high_ok {
            return Ok(false);
        }
        let t = &body.instructions[body.blocks[next as usize].last as usize];
        let exit_ok = match t.op {
            Opcode::Branch if t.ops[0] == result => {
                let (after, other) = successors(t, equal2);
                other == exit && after != exit && same_exit(body, exit, first, next, None)
            }
            Opcode::Jump
                if t.ops[0].index == exit
                    && same_exit(body, exit, first, next, Some((result, equal2))) =>
            {
                true
            }
            _ => false,
        };
        if !exit_ok {
            return Ok(false);
        }
        let loc1 = super::super::loops_cpp::locate_offset(body, load1.ops[0], true);
        let loc2 = super::super::loops_cpp::locate_offset(body, load2.ops[0], true);
        if !loc1.known
            || !loc2.known
            || loc1.root != loc2.root
            || loc2.offset != loc1.offset.wrapping_add(4)
        {
            return Ok(false);
        }
        if !safe_wide_load_8(
            access.c.context().program(),
            access.c.context().symbol,
            body,
            first,
            load1.ops[0],
            &loc1,
        ) {
            return Ok(false);
        }
    }
    let mut prev = previous_in_block(access.body(), next, cmp2_id);
    let mut wide_load = make_instruction(Opcode::Load, word_ty);
    wide_load.location = access.body().instructions[cmp2_id as usize].location;
    wide_load.ops[0] = load1.ops[0];
    let wide_id = access.emit(next, &mut prev, &wide_load)?;
    let wide_val = Value::temp(access.body().instructions[wide_id as usize].result);
    let body = access.body_mut();
    let cmp2 = &mut body.instructions[cmp2_id as usize];
    cmp2.r#type = word_ty;
    cmp2.ops[0] = wide_val;
    cmp2.ops[1] = word;
    let at = body.blocks[first as usize].last as usize;
    let take_true = body.instructions[at].ops[2].index == exit;
    body.instructions[at].ops[0] = integer_value(
        body,
        Literal {
            low: u64::from(take_true),
            high: 0,
        },
    )?;
    Ok(true)
}
