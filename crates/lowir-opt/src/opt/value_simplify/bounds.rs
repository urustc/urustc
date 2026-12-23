//! Tests of an integer against constants: what an edge proves an integer at
//! most, a test of a product as a test of its factor, and a test that the next
//! one makes needless.
use super::*;

/// The unsigned integers of `bits` bits for which `value pred limit` holds,
/// where they are one range.
fn range_of(pred: ComparePredicate, limit: u64, bits: u32) -> Option<(u64, u64)> {
    let most = u64::MAX >> (64 - bits);
    let limit = limit & most;
    match pred {
        ComparePredicate::Eq => Some((limit, limit)),
        ComparePredicate::Ne if limit == 0 => Some((1, most)),
        ComparePredicate::Ne if limit == most => Some((0, most - 1)),
        ComparePredicate::Ult if limit > 0 => Some((0, limit - 1)),
        ComparePredicate::Ule => Some((0, limit)),
        ComparePredicate::Ugt if limit < most => Some((limit + 1, most)),
        ComparePredicate::Uge => Some((limit, most)),
        _ => None,
    }
}

/// The answer of a test of `a` against `n` where `a` is less than `n`,
/// unsigned.
pub(super) fn truth_below(pred: ComparePredicate) -> Option<bool> {
    match pred {
        ComparePredicate::Ult | ComparePredicate::Ule | ComparePredicate::Ne => Some(true),
        ComparePredicate::Uge | ComparePredicate::Ugt | ComparePredicate::Eq => Some(false),
        _ => None,
    }
}

impl Simplifier<'_, '_> {
    /// Records what the edge into the current block says `value` is at most.
    pub(super) fn bound_at_edge(
        &mut self,
        ty: Type,
        pred: ComparePredicate,
        value: Value,
        limit: u64,
    ) -> Result<(), BadAlloc> {
        if ty.kind() != TypeKind::I64 || !value.is(ValueKind::Temp) {
            return Ok(());
        }
        let most = match pred {
            ComparePredicate::Ule => limit,
            ComparePredicate::Ult if limit > 0 => limit - 1,
            _ => return Ok(()),
        };
        vector::push(&mut self.bounds, (value.index, most))
    }
    /// The most `v` can be in the current block.
    fn upper_bound(&self, v: Value, r#type: Type) -> u64 {
        let tested = self.bounds.iter().rev().take(kBounds);
        tested
            .filter(|bound| v.is(ValueKind::Temp) && bound.0 == v.index)
            .fold(self.possible_bits(v, r#type, 0), |most, bound| {
                most.min(bound.1)
            })
    }
    /// Whether `v * factor` is less than 2^64 in the current block.
    fn product_fits(&self, v: Value, r#type: Type, factor: u64) -> bool {
        self.upper_bound(v, r#type) <= u64::MAX / factor
    }
    /// `n * c / d` is `n * (c / d)` where the product does not wrap and `d`
    /// divides `c`; so is a shift.
    pub(super) fn undo_scaling(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let divide = self.inst(id);
        let (ty, op) = (divide.r#type, BinaryOp(divide.sub));
        // The distance of two pointers is a pointer's bits.
        let distance = |def: &&Instruction| {
            def.op == Opcode::Copy && def.r#type.is_pointer() && ty.kind() == TypeKind::I64
        };
        let mut scaled = self.producer_view(divide.ops[0]);
        if let Some(copied) = scaled.filter(distance) {
            scaled = self.producer_view(copied.ops[0]);
        }
        let Some(product) = scaled else {
            return Ok(false);
        };
        if product.op != Opcode::Binary
            || BinaryOp(product.sub) != BinaryOp::Mul
            || product.r#type != ty
            || ty.kind() == TypeKind::I128
            || !product.ops[0].is(ValueKind::Temp)
            || !product.ops[1].is(ValueKind::Integer)
        {
            return Ok(false);
        }
        let (divide, product) = (*divide, *product);
        let bits = super::super::lowir_types_h::integer_bits(ty.kind());
        let literal = |v: Value| self.body().literals[v.index as usize].low;
        let (by, factor) = (literal(divide.ops[1]), literal(product.ops[1]));
        let shifts = matches!(op, BinaryOp::Shr | BinaryOp::UShr);
        let by = match shifts {
            true if by < u64::from(bits) - 1 => 1u64 << by,
            true => return Ok(false),
            false => by,
        };
        // Both are positive at either signedness of the type.
        if by == 0 || factor == 0 || (by | factor) >> (bits - 1) != 0 || factor % by != 0 {
            return Ok(false);
        }
        let unsigned = matches!(op, BinaryOp::UDiv | BinaryOp::UShr);
        let fits = product.flags & IF_NO_WRAP.0 != 0 && unsigned == is_unsigned(ty.kind());
        let within =
            unsigned && ty.kind() == TypeKind::I64 && self.product_fits(product.ops[0], ty, factor);
        if !(fits || within) {
            return Ok(false);
        }
        let less = Literal {
            low: factor / by,
            high: 0,
        };
        let less = self.literal(integer_constant(ty, less))?;
        let slot = self.inst_mut(id);
        slot.ops[0] = product.ops[0];
        slot.flags = if fits { IF_NO_WRAP.0 } else { 0 };
        if factor == by {
            slot.op = Opcode::Copy;
            slot.sub = 0;
            slot.flags = 0;
            slot.ops[1] = Value::none();
        } else {
            slot.sub = BinaryOp::Mul.0;
            slot.ops[1] = less;
        }
        self.count_reader(divide.ops[0], product.ops[0]);
        Ok(true)
    }
    /// A test of `n * c`, which does not wrap here, is a test of `n`.
    pub(super) fn unscale_comparison(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let test = self.inst(id);
        let ty = test.r#type;
        if ty.kind() != TypeKind::I64 || !test.ops[1].is(ValueKind::Integer) {
            return Ok(false);
        }
        let Some(product) = self.producer_view(test.ops[0]) else {
            return Ok(false);
        };
        if product.op != Opcode::Binary || BinaryOp(product.sub) != BinaryOp::Mul {
            return Ok(false);
        }
        let (test, product) = (*test, *product);
        if product.r#type != ty
            || !product.ops[0].is(ValueKind::Temp)
            || !product.ops[1].is(ValueKind::Integer)
        {
            return Ok(false);
        }
        let literal = |v: Value| self.body().literals[v.index as usize].low;
        let (limit, factor) = (literal(test.ops[1]), literal(product.ops[1]));
        // A signed product that fits is in order with `n` as far as a limit
        // that is not negative.
        let signed = product.flags & IF_NO_WRAP.0 != 0 && (factor | limit) >> 63 == 0;
        if factor == 0 || !(signed || self.product_fits(product.ops[0], ty, factor)) {
            return Ok(false);
        }
        let limit = match ComparePredicate(test.sub) {
            ComparePredicate::Ule | ComparePredicate::Ugt => limit / factor,
            ComparePredicate::Ult | ComparePredicate::Uge => limit.div_ceil(factor),
            ComparePredicate::Le | ComparePredicate::Gt if signed => limit / factor,
            ComparePredicate::Lt | ComparePredicate::Ge if signed => limit.div_ceil(factor),
            ComparePredicate::Eq | ComparePredicate::Ne if limit.is_multiple_of(factor) => {
                limit / factor
            }
            _ => return Ok(false),
        };
        let bits = normalize_integer(
            ty,
            Literal {
                low: limit,
                high: 0,
            },
        );
        let limit = self.literal(integer_constant(ty, bits))?;
        let slot = self.inst_mut(id);
        slot.ops[0] = product.ops[0];
        slot.ops[1] = limit;
        self.count_reader(test.ops[0], product.ops[0]);
        self.changed = true;
        Ok(true)
    }
    /// A reader of `old` reads `new` instead.
    pub(super) fn count_reader(&mut self, old: Value, new: Value) {
        for (v, more) in [(old, false), (new, true)] {
            if v.is(ValueKind::Temp)
                && let Some(count) = self.uses.get_mut(v.index as usize)
                && *count != kManyReaders
            {
                *count = match more {
                    true => count.wrapping_add(1),
                    false => count.saturating_sub(1),
                };
            }
        }
    }
    /// The high half of `n * c` is not zero just when `n` exceeds how often `c`
    /// goes into the low half. The result is `n` and that limit when `cut`
    /// takes such a high half.
    pub(super) fn overflow_limit(
        &mut self,
        cut: &Instruction,
    ) -> Result<Option<(Value, Value)>, BadAlloc> {
        let word = Type::scalar(TypeKind::I64);
        if cut.r#type != word || convert_source_type(cut).kind() != TypeKind::I128 {
            return Ok(None);
        }
        let step = |v: Value, op: BinaryOp| {
            let def = self.producer_view(v)?;
            let known = def.ops[1].is(ValueKind::Integer);
            (def.op == Opcode::Binary && def.sub == op.0 && known)
                .then(|| (def.ops[0], self.body().literals[def.ops[1].index as usize]))
        };
        let product = step(cut.ops[0], BinaryOp::UShr)
            .filter(|(_, by)| by.low == 64 && by.high == 0)
            .and_then(|(shifted, _)| step(shifted, BinaryOp::Mul))
            .filter(|(_, factor)| factor.low != 0 && factor.high == 0);
        let Some((wide, factor)) = product else {
            return Ok(None);
        };
        let Some(wide) = self.producer(wide).filter(|wide| {
            wide.op == Opcode::Convert
                && ConvertOp(wide.sub) == ConvertOp::ZExt
                && convert_source_type(wide).kind() == TypeKind::I64
        }) else {
            return Ok(None);
        };
        let limit = Literal {
            low: u64::MAX / factor.low,
            high: 0,
        };
        let limit = self.literal(integer_constant(word, normalize_integer(word, limit)))?;
        Ok(Some((wide.ops[0], limit)))
    }
    /// The branch `id` on such a high half becomes one on `n`.
    pub(super) fn test_overflow(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        cut: &Instruction,
    ) -> Result<bool, BadAlloc> {
        let Some((count, limit)) = self.overflow_limit(cut)? else {
            return Ok(false);
        };
        let mut test = make_instruction(Opcode::Compare, cut.r#type);
        test.sub = ComparePredicate::Ugt.0;
        test.ops = [count, limit, Value::none()];
        test.location = cut.location;
        let at = append_instruction(self.body_mut(), test)?;
        let temp = append_temp(self.body_mut(), cut.r#type, at)?;
        self.inst_mut(at).result = temp;
        insert_after(self.body_mut(), block, *prev, at);
        *prev = at;
        self.inst_mut(id).ops[0] = Value::temp(temp);
        self.grow_facts()?;
        self.count_reader(Value::temp(cut.result), count);
        self.uses[temp as usize] = 1;
        self.changed = true;
        Ok(true)
    }
    /// The value a branch tests against a constant, and the range of it that
    /// leaves through the successor `side`.
    fn leaving_range(&self, branch: &Instruction, side: usize) -> Option<(Value, (u64, u64))> {
        let test = self.producer_view(branch.ops[0])?;
        if test.op != Opcode::Compare
            || !test.r#type.is_integer()
            || !test.ops[0].is(ValueKind::Temp)
            || !test.ops[1].is(ValueKind::Integer)
        {
            return None;
        }
        let bits = super::super::lowir_types_h::integer_bits(test.r#type.kind());
        if !(1..=64).contains(&bits) {
            return None;
        }
        let pred = ComparePredicate(test.sub);
        let pred = if side == 1 { pred } else { inverted(pred) };
        let limit = self.body().literals[test.ops[1].index as usize].low;
        Some((test.ops[0], range_of(pred, limit, bits)?))
    }
    /// `if x > 9 { exit } if x > 5 { exit }` needs only the second test. The
    /// branch that ends `block` always goes on to `next` when all that `next`
    /// does is to send at least the same values to the same place.
    pub(super) fn drop_covered_test(
        &mut self,
        block: BlockId,
        next: BlockId,
        taken: bool,
    ) -> Result<bool, BadAlloc> {
        let body = self.body();
        let after = &body.blocks[next as usize];
        let test = &body.instructions[after.first as usize];
        if test.next != after.last || test.next == kNoId || test.op != Opcode::Compare {
            return Ok(false);
        }
        let id = body.blocks[block as usize].last;
        let (first, second) = (
            &body.instructions[id as usize],
            &body.instructions[after.last as usize],
        );
        let side = if taken { 2 } else { 1 };
        let exit = first.ops[side].index;
        if second.op != Opcode::Branch || second.ops[0] != Value::temp(test.result) {
            return Ok(false);
        }
        let other = match exit {
            _ if second.ops[1].index == second.ops[2].index => return Ok(false),
            _ if second.ops[1].index == exit => 1,
            _ if second.ops[2].index == exit => 2,
            _ => return Ok(false),
        };
        let covered = self
            .leaving_range(first, side)
            .zip(self.leaving_range(second, other))
            .is_some_and(|((x, few), (y, more))| x == y && more.0 <= few.0 && few.1 <= more.1);
        if !covered || !phi_same_for_succ(body, exit, block, next) {
            return Ok(false);
        }
        let (old, taken) = (first.ops[0], u64::from(taken));
        let always = integer_value(
            &mut self.c.body,
            Literal {
                low: taken,
                high: 0,
            },
        )?;
        self.inst_mut(id).ops[0] = always;
        self.count_reader(old, always);
        self.changed = true;
        Ok(true)
    }
    /// Whether `a` counts up from zero while another value of the loop counts
    /// down from `n` and is not zero here. The two add up to `n` in every
    /// round, so `a` is less than `n`.
    pub(super) fn counts_below(&self, a: Value, n: Value) -> bool {
        let body = self.body();
        let phi_of = |v: Value| {
            let phi = self.producer_view(v)?;
            (phi.op == Opcode::Phi && phi.extra_count == 4).then_some(phi)
        };
        // The inputs of a phi from outside the loop and from its last block.
        let inputs = |phi: &Instruction| {
            let at = phi.extra_first as usize;
            let row = &body.operands[at..at + 4];
            [(row[0].index, row[1]), (row[2].index, row[3])]
        };
        let same = |x: Value, y: Value| {
            let literal = |v: Value| {
                v.is(ValueKind::Integer)
                    .then(|| body.literals[v.index as usize].low)
            };
            x == y || (literal(x).is_some() && literal(x) == literal(y))
        };
        // Whether `next` is `v` plus one, or minus one when `down`.
        let steps = |next: Value, v: Value, down: bool| {
            let Some(step) = self.producer_view(next) else {
                return false;
            };
            if step.op != Opcode::Binary || step.ops[0] != v || !step.ops[1].is(ValueKind::Integer)
            {
                return false;
            }
            let by = body.literals[step.ops[1].index as usize].low;
            match BinaryOp(step.sub) {
                BinaryOp::Add => by == if down { u64::MAX } else { 1 },
                BinaryOp::Sub => by == if down { 1 } else { u64::MAX },
                _ => false,
            }
        };
        let Some(up) = phi_of(a).filter(|up| up.r#type.kind() == TypeKind::I64) else {
            return false;
        };
        let rows = inputs(up);
        let Some(last) = [0, 1].into_iter().find(|&k| {
            let first = rows[1 - k].1;
            steps(rows[k].1, a, false)
                && first.is(ValueKind::Integer)
                && body.literals[first.index as usize].low == 0
        }) else {
            return false;
        };
        let def = body.temps[a.index as usize].def as usize;
        let Some(header) = (self.c.block_of.get(def)).and_then(|&b| body.blocks.get(b as usize))
        else {
            return false;
        };
        let end = &body.instructions[header.last as usize];
        let mut id = header.first;
        for _ in 0..kCounters {
            let phi = &body.instructions[id as usize];
            if phi.op != Opcode::Phi {
                break;
            }
            id = phi.next;
            let down = Value::temp(phi.result);
            if phi.extra_count != 4 || phi.r#type != up.r#type || !self.known_nonzero(down) {
                continue;
            }
            let from = inputs(phi);
            let Some(k) = [0, 1].into_iter().find(|&k| from[k].0 == rows[last].0) else {
                continue;
            };
            if steps(from[k].1, down, true)
                && same(from[1 - k].1, n)
                && self
                    .leaves_at_zero(end, down)
                    .is_some_and(|goes_on| self.c.cfg.dominates(goes_on, rows[last].0))
            {
                return true;
            }
        }
        false
    }
    /// Where the branch `end` goes only when `v` is not zero.
    fn leaves_at_zero(&self, end: &Instruction, v: Value) -> Option<BlockId> {
        if end.op != Opcode::Branch || end.ops[1].index == end.ops[2].index {
            return None;
        }
        // A test for not zero is a branch on the value itself by now.
        let side = if end.ops[0] == v {
            1
        } else {
            let test = self.producer_view(end.ops[0])?;
            let zero = test.ops[1].is(ValueKind::Integer)
                && self.body().literals[test.ops[1].index as usize].low == 0;
            let equal = test.op == Opcode::Compare
                && ComparePredicate(test.sub) == ComparePredicate::Eq
                && test.ops[0] == v;
            if !(equal && zero) {
                return None;
            }
            2
        };
        let goes_on = end.ops[side].index;
        (self.c.cfg.pred_count(goes_on) == 1).then_some(goes_on)
    }
}
