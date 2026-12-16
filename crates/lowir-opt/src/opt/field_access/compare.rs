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
        let Some(branch) = body.instructions.get(last as usize) else {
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
        else {
            continue;
        };
        let Some(mut test) = access.field_test(cmp) else {
            continue;
        };
        let (mut next, exit) = successors(branch, test.equal);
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
