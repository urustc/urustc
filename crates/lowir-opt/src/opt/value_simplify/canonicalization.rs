use super::*;
impl<'a, 'ctx> Simplifier<'a, 'ctx> {
    pub(super) fn select_identity(
        &mut self,
        phi: &Instruction,
        block: BlockId,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        if phi.extra_count != 4 {
            return Ok(false);
        }
        let equal = {
            #[inline(always)]
            |body: &FunctionBody, a: Value, b: Value, r#type: Type| {
                let mut x = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                let mut y = x;
                a == b
                    || (literal_constant(body, a, &mut x)
                        && literal_constant(body, b, &mut y)
                        && same_constant(r#type, &{ x }, &{ y }))
            }
        };
        let first = phi.extra_first as usize;
        let Some(&[p0, v0, p1, v1]) = self.c.body.operands.get(first..first + 4) else {
            return Ok(false);
        };
        let pairs = [(p0.index, v0), (p1.index, v1)];
        for u in [v0, v1] {
            {
                let body = &*self.c.body;
                if u.is(ValueKind::Temp) {
                    if u.index == phi.result {
                        continue;
                    }
                    if u.index >= body.parameter_count {
                        let def = body.temps.get(u.index as usize).must().def;
                        if def != kNoId
                            && let Some(&def_block) = self.c.block_of.get(def as usize)
                            && (def_block == kNoId
                                || !self.c.cfg.dominates(def_block, block)
                                || !self.available_in(u.index, block))
                        {
                            continue;
                        }
                    }
                }
            }
            let mut all = true;
            for (pred, v) in pairs {
                if !all {
                    break;
                }
                if equal(&self.c.body, v, u, phi.r#type) {
                    continue;
                }
                let (from, to) = {
                    let body = &*self.c.body;
                    let arm = *body.blocks.get(pred as usize).must();
                    let mut from = kNoId;
                    let mut to = pred;
                    if body
                        .instructions
                        .get(arm.last as usize)
                        .is_some_and(|i| i.op == Opcode::Branch)
                    {
                        from = pred;
                        to = block;
                    } else if arm.first == arm.last
                        && body
                            .instructions
                            .get(arm.first as usize)
                            .is_some_and(|i| i.op == Opcode::Jump)
                    {
                        let preds = self.c.cfg.pred.row_slice(pred);
                        if preds.len() == 1 {
                            from = preds[0];
                        }
                    }
                    (from, to)
                };
                let mut x = Value::none();
                let mut y = Value::none();
                all = from != kNoId
                    && crate::compat::cpp_try!(self.edge_equality(from, to, &mut x, &mut y))
                    && ((equal(&self.c.body, v, x, phi.r#type)
                        && equal(&self.c.body, u, y, phi.r#type))
                        || (equal(&self.c.body, v, y, phi.r#type)
                            && equal(&self.c.body, u, x, phi.r#type)));
            }
            if all {
                *out = u;
                return Ok(true);
            }
        }
        Ok(false)
    }
    // Recognize (a > b) - (a < b), possibly narrowed to a tag.
    // Equal operands include separate literal entries of the same type.
    fn order_inputs(&self, def: &Instruction) -> Option<(Type, ComparePredicate, [Value; 2])> {
        let diff = match def.op {
            Opcode::Convert
                if ConvertOp(def.sub) == ConvertOp::Trunc && def.r#type.kind() != TypeKind::I1 =>
            {
                self.producer_view(def.ops[0])?
            }
            Opcode::Binary => def,
            _ => return None,
        };
        if diff.op != Opcode::Binary
            || diff.r#type.kind() != TypeKind::I64
            || BinaryOp(diff.sub) != BinaryOp::Sub
        {
            return None;
        }
        let strict = |v: Value| {
            let cmp = self.producer_view(v)?;
            if cmp.op != Opcode::Compare || !cmp.r#type.is_integer() {
                return None;
            }
            let [a, b, _] = cmp.ops;
            let pred = ComparePredicate(cmp.sub);
            match pred {
                ComparePredicate::Lt | ComparePredicate::Ult => Some((cmp.r#type, pred, [a, b])),
                ComparePredicate::Gt | ComparePredicate::Ugt => {
                    Some((cmp.r#type, swapped(pred), [b, a]))
                }
                _ => None,
            }
        };
        let (ty, less, [a, b]) = strict(diff.ops[1])?;
        let (other, greater, [y, x]) = strict(diff.ops[0])?;
        let same = |l, r| l == r || self.key_of(l, ty) == self.key_of(r, ty);
        (ty == other && less == greater && same(a, x) && same(b, y)).then_some((ty, less, [a, b]))
    }

    pub(super) fn compare_identity(
        &mut self,
        id: InstId,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let (inst, null) = self.normalize_pointer_test(id);
        let mut r#type = inst.r#type;
        let pred = ComparePredicate(inst.sub);
        let mut x = inst.ops[0];
        let mut y = inst.ops[1];
        if r#type.is_float() && magnitude_below_zero(&self.c.body, &inst) {
            *out = crate::compat::cpp_try!(self.literal(truth_constant(false)));
            return Ok(true);
        }
        let mut right = null;
        if (r#type.is_integer() || r#type.is_pointer())
            && self.known_nonzero(x)
            && self.constant(y, r#type, &mut right)
            && is_integer(r#type, &{ right }, 0)
            && matches!(pred, ComparePredicate::Ne | ComparePredicate::Eq)
        {
            *out =
                crate::compat::cpp_try!(self.literal(truth_constant(pred == ComparePredicate::Ne)));
            return Ok(true);
        }
        if (self.c.level >= 3 || self.c.float_selects)
            && r#type.is_integer()
            && matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne)
            && y.is(ValueKind::Integer)
            && self.constant(y, r#type, &mut right)
            && is_integer(r#type, &{ right }, 0)
            && let Some(trunc) = self.producer(x)
            && trunc.op == Opcode::Convert
            && ConvertOp(trunc.sub) == ConvertOp::Trunc
            && trunc.r#type == r#type
            && trunc.ops[0].is(ValueKind::Temp)
        {
            let orig = convert_source_type(&trunc);
            let narrow_bits = super::super::lowir_types_h::integer_bits(r#type.kind());
            let orig_bits = super::super::lowir_types_h::integer_bits(orig.kind());
            if orig.kind() == TypeKind::I128
                && let Some((count, limit)) = self.overflow_limit(&trunc)?
            {
                let slot = self.inst_mut(id);
                slot.ops = [count, limit, Value::none()];
                slot.sub = match pred {
                    ComparePredicate::Eq => ComparePredicate::Ule.0,
                    _ => ComparePredicate::Ugt.0,
                };
                self.count_reader(x, count);
                self.changed = true;
                return Ok(false);
            }
            if orig.is_integer()
                && narrow_bits > 0
                && narrow_bits < orig_bits
                && (32..=64).contains(&orig_bits)
                && (self.possible_bits(trunc.ops[0], orig, 0) >> narrow_bits) == 0
            {
                let old_x = x;
                x = trunc.ops[0];
                r#type = orig;
                {
                    let slot = self.inst_mut(id);
                    slot.r#type = orig;
                    slot.ops[0] = x;
                }
                if old_x.is(ValueKind::Temp)
                    && let Some(c) = self.uses.get_mut(old_x.index as usize)
                    && *c != kManyReaders
                    && *c != 0
                {
                    *c -= 1;
                }
                if x.is(ValueKind::Temp)
                    && let Some(c) = self.uses.get_mut(x.index as usize)
                    && *c != kManyReaders
                {
                    *c = c.wrapping_add(1);
                }
                self.changed = true;
            }
        }
        if self.unscale_comparison(id)? {
            let slot = self.inst(id);
            (x, y) = (slot.ops[0], slot.ops[1]);
        }
        if let Some(truth) = self.truth_of_walks(pred, x, y) {
            *out = self.literal(truth_constant(truth))?;
            return Ok(true);
        }
        if crate::compat::cpp_try!(self.integer_comparison_identity(r#type, pred, x, y, right, out))
        {
            return Ok(true);
        }
        if !r#type.is_float() && x == y && (x.is(ValueKind::Temp) || x.is(ValueKind::Symbol)) {
            let equal = matches!(
                pred,
                ComparePredicate::Eq
                    | ComparePredicate::Le
                    | ComparePredicate::Ge
                    | ComparePredicate::Ule
                    | ComparePredicate::Uge
            );
            *out = crate::compat::cpp_try!(self.literal(truth_constant(equal)));
            return Ok(true);
        }
        if r#type.is_float()
            && x == y
            && matches!(pred, ComparePredicate::Ne | ComparePredicate::Eq)
            && self.not_nan(x)
        {
            *out =
                crate::compat::cpp_try!(self.literal(truth_constant(pred == ComparePredicate::Eq)));
            return Ok(true);
        }
        if r#type.is_float() {
            return Ok(false);
        }
        if r#type.is_pointer()
            && matches!(
                pred,
                ComparePredicate::Eq
                    | ComparePredicate::Ne
                    | ComparePredicate::Ult
                    | ComparePredicate::Ule
                    | ComparePredicate::Ugt
                    | ComparePredicate::Uge
            )
        {
            let relative =
                self.c.level >= 3 && matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne);
            let mut a = locate_offset(&self.c.body, x, relative);
            let mut b = locate_offset(&self.c.body, y, relative);
            if relative && (!a.known || !b.known || a.root != b.root) {
                a = locate(&self.c.body, x);
                b = locate(&self.c.body, y);
            }
            if !a.known
                || !b.known
                || a.root != b.root
                || !(a.root.is(ValueKind::Temp)
                    || a.root.is(ValueKind::Slot)
                    || a.root.is(ValueKind::Symbol))
            {
                return Ok(false);
            }
            let d = if super::super::target_model_h::is_i386(self.c.program().target) {
                a.offset.wrapping_sub(b.offset) as i32 as i64
            } else {
                a.offset.wrapping_sub(b.offset)
            };
            let truth = match pred {
                ComparePredicate::Eq => d == 0,
                ComparePredicate::Ne => d != 0,
                ComparePredicate::Ult => d < 0,
                ComparePredicate::Ule => d <= 0,
                ComparePredicate::Ugt => d > 0,
                _ => d >= 0,
            };
            *out = crate::compat::cpp_try!(self.literal(truth_constant(truth)));
            return Ok(true);
        }
        self.fold_compare_operands(id, r#type, pred, x, y, out)
    }
    fn fold_compare_operands(
        &mut self,
        id: InstId,
        r#type: Type,
        pred: ComparePredicate,
        x: Value,
        y: Value,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        let mut cx = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut cy = cx;
        let lx = self.constant(x, r#type, &mut cx);
        let ly = self.constant(y, r#type, &mut cy);
        if ly
            && r#type.is_integer()
            && self.c.level >= 3
            && let Some(def) = self.producer_view(x)
        {
            if let Some((ty, less, [a, b])) = self.order_inputs(def) {
                // Evaluate the test at the tag width. Bits 0, 1 and 2 stand
                // for less, equal and greater, including unsigned tag tests.
                let mut mask = 0;
                for (bit, tag) in [(1, -1), (2, 0), (4, 1)] {
                    let value = integer_constant(r#type, integer_literal(tag));
                    let mut answer = cy;
                    if !fold_compare(pred, r#type, &value, &cy, &mut answer)? {
                        return Ok(false);
                    }
                    if answer.bits.low != 0 {
                        mask |= bit;
                    }
                }
                let test = match mask {
                    1 => less,
                    2 => ComparePredicate::Eq,
                    3 => inverted(swapped(less)),
                    4 => swapped(less),
                    5 => ComparePredicate::Ne,
                    6 => inverted(less),
                    _ => {
                        *out = self.literal(truth_constant(mask == 7))?;
                        return Ok(true);
                    }
                };
                let slot = self.inst_mut(id);
                slot.sub = test.0;
                slot.r#type = ty;
                slot.ops[0] = a;
                slot.ops[1] = b;
                self.changed = true;
                return Ok(false);
            }
            // A wrapping difference is zero exactly when the operands are equal.
            if matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne)
                && def.op == Opcode::Binary
                && matches!(BinaryOp(def.sub), BinaryOp::Sub | BinaryOp::Xor)
                && def.r#type == r#type
                && self.uses.get(def.result as usize) == Some(&1)
                && is_integer(r#type, &cy, 0)
            {
                let [a, b, _] = def.ops;
                let test = self.inst_mut(id);
                test.ops[0] = a;
                test.ops[1] = b;
                self.changed = true;
                return Ok(false);
            }
            if let Some(answer) = fold_join_compare(self.body(), def, r#type, pred, &cy)? {
                *out = self.literal(answer)?;
                return Ok(true);
            }
            if cy.kind == ValueKind::Integer
                && matches!(
                    def.op,
                    Opcode::Binary
                        | Opcode::Phi
                        | Opcode::Select
                        | Opcode::Convert
                        | Opcode::Compare
                        | Opcode::Copy
                        | Opcode::Const
                )
                && matches!(
                    pred,
                    ComparePredicate::Eq
                        | ComparePredicate::Ne
                        | ComparePredicate::Ult
                        | ComparePredicate::Ule
                        | ComparePredicate::Ugt
                        | ComparePredicate::Uge
                )
                && let Some(truth) = known_integer_compare(self.body(), x, r#type, pred, cy.bits)?
            {
                *out = self.literal(truth_constant(truth))?;
                return Ok(true);
            }
        }
        if !lx && !ly && self.fold_masked_order(r#type, pred, x, y, out)? {
            return Ok(true);
        }
        if (ly
            && is_integer(r#type, &{ cy }, 0)
            && matches!(pred, ComparePredicate::Ult | ComparePredicate::Uge))
            || (lx
                && is_integer(r#type, &{ cx }, 0)
                && matches!(pred, ComparePredicate::Ugt | ComparePredicate::Ule))
        {
            *out = crate::compat::cpp_try!(self.literal(truth_constant(matches!(
                pred,
                ComparePredicate::Uge | ComparePredicate::Ule
            ))));
            return Ok(true);
        }
        if ly
            && matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne)
            && let Some(masked) = self.producer(x)
            && masked.op == Opcode::Binary
            && masked.sub == BinaryOp::And.0
            && masked.ops[1].is(ValueKind::Integer)
        {
            let arithmetic = self.producer(masked.ops[0]);
            if arithmetic
                .is_some_and(|inst| inst.op == Opcode::Binary && inst.sub == BinaryOp::Add.0)
                && known_integer_differs(&self.c.body, x, r#type, cy.bits)?
            {
                *out = self.literal(truth_constant(pred == ComparePredicate::Ne))?;
                return Ok(true);
            }
        }
        if !ly
            || !matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne)
            || !self.boolean(x, 0)
        {
            return Ok(false);
        }
        let one = is_integer(r#type, &{ cy }, 1);
        if !one && !is_integer(r#type, &{ cy }, 0) {
            // The left operand is known to be zero or one, even across a phi.
            if self.c.level >= 3 && r#type.is_integer() && cy.kind == ValueKind::Integer {
                *out = self.literal(truth_constant(pred == ComparePredicate::Ne))?;
                return Ok(true);
            }
            return Ok(false);
        }
        if one == (pred == ComparePredicate::Eq) {
            let mut v = x;
            while let Some(def) = self.producer(v) {
                if def.op != Opcode::Convert {
                    break;
                }
                v = def.ops[0];
            }
            if v.is(ValueKind::Temp)
                && self.c.body.temps.get(v.index as usize).must().r#type
                    == Type::scalar(TypeKind::I64)
                && self.boolean(v, 0)
            {
                *out = v;
                return Ok(true);
            }
            if r#type.is_integer()
                && storage_bytes(r#type) < 8
                && x.is(ValueKind::Temp)
                && self.c.body.temps[x.index as usize].r#type == r#type
            {
                let inst = self.inst_mut(id);
                inst.op = Opcode::Convert;
                inst.sub = ConvertOp::ZExt.0;
                inst.r#type = Type::scalar(TypeKind::I64);
                set_convert_source_type(inst, r#type);
                inst.ops[0] = x;
                inst.ops[1] = Value::none();
                inst.ops[2] = Value::none();
                inst.flags = 0;
                self.changed = true;
            }
            return Ok(false);
        }
        let mut v = x;
        let def = loop {
            let Some(def) = self.producer(v) else {
                return Ok(false);
            };
            if def.op != Opcode::Convert {
                break def;
            }
            v = def.ops[0];
        };
        if def.op != Opcode::Compare {
            return Ok(false);
        }
        let tested = ComparePredicate(def.sub);
        let slot = self.inst_mut(id);
        slot.sub = if def.r#type.is_float() {
            invert_float_predicate(tested)
        } else {
            inverted(tested)
        }
        .0;
        slot.r#type = def.r#type;
        slot.ops[0] = def.ops[0];
        slot.ops[1] = def.ops[1];
        self.changed = true;
        Ok(false)
    }
    fn fold_masked_order(
        &mut self,
        r#type: Type,
        pred: ComparePredicate,
        x: Value,
        y: Value,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        if self.c.level >= 3
            && r#type.is_integer()
            && r#type.kind() != TypeKind::I128
            && matches!(
                pred,
                ComparePredicate::Ult
                    | ComparePredicate::Ule
                    | ComparePredicate::Ugt
                    | ComparePredicate::Uge
            )
        {
            let is_dec_of = |cand: Value, base: Value| -> bool {
                let Some(d) = self.producer_view(cand) else {
                    return false;
                };
                if d.op != Opcode::Binary || d.r#type != r#type || d.ops[0] != base {
                    return false;
                }
                let mut c = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                if !self.constant(d.ops[1], r#type, &mut c) {
                    return false;
                }
                (BinaryOp(d.sub) == BinaryOp::Sub && is_integer(r#type, &c, 1))
                    || (BinaryOp(d.sub) == BinaryOp::Add && is_integer(r#type, &c, -1))
            };
            let check_masked = |lhs: Value, rhs: Value, p: ComparePredicate| -> Option<bool> {
                let def = self.producer_view(lhs)?;
                if def.op != Opcode::Binary || BinaryOp(def.sub) != BinaryOp::And {
                    return None;
                }
                let [a, b, _] = def.ops;
                if a == rhs || b == rhs {
                    return match p {
                        ComparePredicate::Ule => Some(true),
                        ComparePredicate::Ugt => Some(false),
                        _ => None,
                    };
                }
                if (is_dec_of(a, rhs) || is_dec_of(b, rhs)) && self.known_nonzero(rhs) {
                    return match p {
                        ComparePredicate::Ult | ComparePredicate::Ule => Some(true),
                        ComparePredicate::Uge | ComparePredicate::Ugt => Some(false),
                        _ => None,
                    };
                }
                None
            };
            if let Some(truth) =
                check_masked(x, y, pred).or_else(|| check_masked(y, x, swapped(pred)))
            {
                *out = self.literal(truth_constant(truth))?;
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn normalize_pointer_test(&mut self, id: InstId) -> (Instruction, Constant) {
        let mut inst = *self.inst(id);
        let mut r#type = inst.r#type;
        let pred = ComparePredicate(inst.sub);
        let mut x = inst.ops[0];
        let mut y = inst.ops[1];
        let mut null = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if self.c.level >= 3
            && r#type.is_integer()
            && matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne)
            && storage_bytes(r#type) == u64::from(self.c.body.pointer_type().pointer_bytes())
            && let Some(copy_x) = self.producer(x)
            && copy_x.op == Opcode::Copy
            && copy_x.r#type == r#type
            && copy_x.flags & IF_NONNULL.0 == 0
            && copy_x.ops[0].is(ValueKind::Temp)
        {
            let ptr_x = copy_x.ops[0];
            let ptr_ty = self.c.body.temps[ptr_x.index as usize].r#type;
            if ptr_ty.is_pointer() {
                let retype_null = y.is(ValueKind::Integer)
                    && !self.known_nonzero(x)
                    && self.constant(y, r#type, &mut null)
                    && is_integer(r#type, &null, 0);
                let retype_pair = if !retype_null {
                    self.producer(y).and_then(|copy_y| {
                        (copy_y.op == Opcode::Copy
                            && copy_y.r#type == r#type
                            && copy_y.flags & IF_NONNULL.0 == 0
                            && copy_y.ops[0].is(ValueKind::Temp)
                            && self.c.body.temps[copy_y.ops[0].index as usize].r#type == ptr_ty)
                            .then_some(copy_y.ops[0])
                    })
                } else {
                    None
                };
                if retype_null || retype_pair.is_some() {
                    let old_x = x;
                    let old_y = y;
                    x = ptr_x;
                    if let Some(ptr_y) = retype_pair {
                        y = ptr_y;
                    }
                    r#type = ptr_ty;
                    {
                        let slot = self.inst_mut(id);
                        slot.r#type = ptr_ty;
                        slot.ops[0] = x;
                        slot.ops[1] = y;
                    }
                    inst.r#type = ptr_ty;
                    inst.ops[0] = x;
                    inst.ops[1] = y;
                    let dec = |uses: &mut [u32], v: Value| {
                        if v.is(ValueKind::Temp)
                            && let Some(c) = uses.get_mut(v.index as usize)
                            && *c != kManyReaders
                            && *c != 0
                        {
                            *c -= 1;
                        }
                    };
                    let inc = |uses: &mut [u32], v: Value| {
                        if v.is(ValueKind::Temp)
                            && let Some(c) = uses.get_mut(v.index as usize)
                            && *c != kManyReaders
                        {
                            *c = c.wrapping_add(1);
                        }
                    };
                    dec(&mut self.uses, old_x);
                    inc(&mut self.uses, x);
                    if retype_pair.is_some() {
                        dec(&mut self.uses, old_y);
                        inc(&mut self.uses, y);
                    }
                    self.changed = true;
                }
            }
        }
        if r#type.is_pointer()
            && matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne)
            && self.constant(y, r#type, &mut null)
            && is_integer(r#type, &null, 0)
        {
            for _depth in 0..8 {
                let Some(step) = self.producer(x) else {
                    break;
                };
                if step.op != Opcode::Index
                    || step.index_bounds() != IndexBounds::InBounds
                    || step.ops[0].is(ValueKind::Slot)
                {
                    break;
                }
                x = step.ops[0];
                self.inst_mut(id).ops[0] = x;
                inst.ops[0] = x;
                self.changed = true;
            }
        }

        (inst, null)
    }

    fn integer_comparison_identity(
        &mut self,
        r#type: Type,
        pred: ComparePredicate,
        x: Value,
        y: Value,
        mut right: Constant,
        out: &mut Value,
    ) -> Result<bool, BadAlloc> {
        if r#type.is_integer() {
            let width = super::super::lowir_types_h::integer_bits(r#type.kind());
            if width <= 64
                && matches!(pred, ComparePredicate::Lt | ComparePredicate::Ge)
                && self.constant(y, r#type, &mut right)
                && is_integer(r#type, &right, 0)
                && (self.possible_bits(x, r#type, 0) & (1u64 << (width - 1))) == 0
            {
                *out = self.literal(truth_constant(pred == ComparePredicate::Ge))?;
                return Ok(true);
            }
            let inclusive = matches!(pred, ComparePredicate::Ugt | ComparePredicate::Ule);
            let mut limit = Literal { low: 0, high: 0 };
            if r#type.kind() != TypeKind::I128
                && self.constant(y, r#type, &mut right)
                && integer_bits(r#type, &right, &mut limit)
                && limit.high == 0
                && (limit.low >> (8 * storage_bytes(r#type) - 1)) == 0
                && self.possible_bits(x, r#type, 0) < limit.low + u64::from(inclusive)
            {
                *out = crate::compat::cpp_try!(self.literal(truth_constant(matches!(
                    pred,
                    ComparePredicate::Ne
                        | ComparePredicate::Lt
                        | ComparePredicate::Le
                        | ComparePredicate::Ult
                        | ComparePredicate::Ule
                ))));
                return Ok(true);
            }
            for side in 0..2 {
                let d = if side == 0 { x } else { y };
                let base = if side == 0 { y } else { x };
                let p = if side == 0 { pred } else { swapped(pred) };
                let dec = self.producer(d);
                let mut one = right;
                if let Some(dec) = dec
                    && dec.op == Opcode::Binary
                    && BinaryOp(dec.sub) == BinaryOp::Sub
                    && dec.r#type == r#type
                    && dec.ops[0] == base
                    && self.known_nonzero(base)
                    && self.constant(dec.ops[1], r#type, &mut one)
                    && is_integer(r#type, &{ one }, 1)
                    && matches!(
                        p,
                        ComparePredicate::Uge
                            | ComparePredicate::Ugt
                            | ComparePredicate::Ult
                            | ComparePredicate::Ule
                    )
                {
                    *out = crate::compat::cpp_try!(self.literal(truth_constant(matches!(
                        p,
                        ComparePredicate::Ult | ComparePredicate::Ule
                    ),)));
                    return Ok(true);
                }
                // (v & (base - 1)) <= base - 1 < base when base != 0.
                if let Some(mask_inst) = dec
                    && mask_inst.op == Opcode::Binary
                    && BinaryOp(mask_inst.sub) == BinaryOp::And
                    && mask_inst.r#type == r#type
                    && self.known_nonzero(base)
                    && matches!(
                        p,
                        ComparePredicate::Uge
                            | ComparePredicate::Ugt
                            | ComparePredicate::Ult
                            | ComparePredicate::Ule
                    )
                {
                    let mut is_base_minus_one = false;
                    for arm in [mask_inst.ops[0], mask_inst.ops[1]] {
                        if let Some(bm1) = self.producer(arm)
                            && bm1.op == Opcode::Binary
                            && bm1.r#type == r#type
                            && bm1.ops[0] == base
                        {
                            let mut k = right;
                            if (BinaryOp(bm1.sub) == BinaryOp::Sub
                                && self.constant(bm1.ops[1], r#type, &mut k)
                                && is_integer(r#type, &k, 1))
                                || (BinaryOp(bm1.sub) == BinaryOp::Add
                                    && self.constant(bm1.ops[1], r#type, &mut k)
                                    && is_integer(r#type, &k, -1))
                            {
                                is_base_minus_one = true;
                                break;
                            }
                        }
                    }
                    if is_base_minus_one {
                        *out = crate::compat::cpp_try!(self.literal(truth_constant(matches!(
                            p,
                            ComparePredicate::Ult | ComparePredicate::Ule
                        ))));
                        return Ok(true);
                    }
                }
                // Unsigned add overflow test: (a + b) < a is always false when
                // possible_bits(a) + possible_bits(b) cannot exceed the type max.
                if width <= 64
                    && let Some(sum) = dec
                    && sum.op == Opcode::Binary
                    && BinaryOp(sum.sub) == BinaryOp::Add
                    && sum.r#type == r#type
                    && (sum.ops[0] == base || sum.ops[1] == base)
                    && matches!(p, ComparePredicate::Ult | ComparePredicate::Uge)
                {
                    let all = if width == 64 {
                        u64::MAX
                    } else {
                        (1u64 << width) - 1
                    };
                    let pa = self.possible_bits(sum.ops[0], r#type, 0);
                    let pb = self.possible_bits(sum.ops[1], r#type, 0);
                    if u128::from(pa) + u128::from(pb) <= u128::from(all) {
                        *out = crate::compat::cpp_try!(
                            self.literal(truth_constant(p == ComparePredicate::Uge))
                        );
                        return Ok(true);
                    }
                }
            }
        }

        Ok(false)
    }

    // Truncating a shifted word observes only a slice of the bits. Trace
    // that slice through the packing operations to the original scalar.
    fn packed_scalar(&self, shift: &Instruction, target: Type) -> Option<(Value, Type)> {
        use super::super::lowir_types_h::integer_bits as width_of;
        let mut ty = shift.r#type;
        if !matches!(BinaryOp(shift.sub), BinaryOp::UShr | BinaryOp::Shr)
            || !shift.ops[1].is(ValueKind::Integer)
            || !ty.is_integer()
            || !target.is_integer()
        {
            return None;
        }
        let width = width_of(ty.kind());
        let bits = width_of(target.kind());
        let mut start = self.body().literals[shift.ops[1].index as usize].low;
        if width > 64 || bits >= width || start > u64::from(width - bits) {
            return None;
        }
        let mut v = shift.ops[0];
        // A byte-packed word has up to one OR per additional byte.
        // Also allow a shift and extensions through an intermediate word.
        for _ in 0..(width / 8 + 2) {
            if !v.is(ValueKind::Temp) {
                return None;
            }
            // At bit zero a narrow source can replace the whole expression.
            // A wider source still needs truncation. In particular, equal
            // left and right shifts cannot affect any of the retained bits.
            if start == 0
                && self.body().temps[v.index as usize].r#type == ty
                && (ty == target || width_of(ty.kind()) > bits)
            {
                return Some((v, ty));
            }
            let d = self.producer_view(v)?;
            if d.r#type != ty {
                return None;
            }
            if d.op == Opcode::Convert && ConvertOp(d.sub) == ConvertOp::ZExt {
                ty = convert_source_type(d);
                if !ty.is_integer() || u64::from(width_of(ty.kind())) < start + u64::from(bits) {
                    return None;
                }
                v = d.ops[0];
            } else if d.op == Opcode::Binary && BinaryOp(d.sub) == BinaryOp::Or {
                let mask = ((1u64 << bits) - 1) << start;
                v = if self.possible_bits(d.ops[1], ty, 0) & mask == 0 {
                    d.ops[0]
                } else if self.possible_bits(d.ops[0], ty, 0) & mask == 0 {
                    d.ops[1]
                } else {
                    return None;
                };
            } else if d.op == Opcode::Binary
                && BinaryOp(d.sub) == BinaryOp::Shl
                && d.ops[1].is(ValueKind::Integer)
            {
                start = start.checked_sub(self.body().literals[d.ops[1].index as usize].low)?;
                v = d.ops[0];
            } else {
                return None;
            }
        }
        None
    }

    pub(super) fn convert_identity(&mut self, id: InstId, out: &mut Value) -> bool {
        let inst = *self.inst(id);
        let op = ConvertOp(inst.sub);
        let from = convert_source_type(&inst);
        if matches!(
            op,
            ConvertOp::SExt
                | ConvertOp::ZExt
                | ConvertOp::Trunc
                | ConvertOp::FPExt
                | ConvertOp::FPTrunc
        ) && from == inst.r#type
            && inst.ops[0].is(ValueKind::Temp)
            && self.c.body.temps[inst.ops[0].index as usize].r#type == inst.r#type
        {
            *out = inst.ops[0];
            return true;
        }
        if op == ConvertOp::SExt || op == ConvertOp::ZExt {
            let cut = self.producer(inst.ops[0]);
            let kept_bits = super::super::lowir_types_h::integer_bits(from.kind())
                .wrapping_sub(u32::from(op == ConvertOp::SExt));
            if let Some(cut) = cut
                && cut.op == Opcode::Convert
                && ConvertOp(cut.sub) == ConvertOp::Trunc
                && inst.r#type.is_integer()
                && inst.r#type.kind() != TypeKind::I128
                && from.is_integer()
                && cut.ops[0].is(ValueKind::Temp)
            {
                let orig = self.c.body.temps[cut.ops[0].index as usize].r#type;
                if orig == inst.r#type
                    && (kept_bits >= 64
                        || self.possible_bits(cut.ops[0], inst.r#type, 0) >> kept_bits == 0)
                {
                    *out = cut.ops[0];
                    return true;
                }
                if self.c.level >= 3
                    && orig.is_integer()
                    && orig.kind() != TypeKind::I128
                    && orig == convert_source_type(&cut)
                    && (kept_bits >= 64
                        || self.possible_bits(cut.ops[0], orig, 0) >> kept_bits == 0)
                {
                    let orig_bits = super::super::lowir_types_h::integer_bits(orig.kind());
                    let target_bits = super::super::lowir_types_h::integer_bits(inst.r#type.kind());
                    let slot = self.inst_mut(id);
                    slot.ops[0] = cut.ops[0];
                    slot.flags = 0;
                    if orig_bits == target_bits {
                        slot.op = Opcode::Copy;
                        slot.sub = 0;
                        slot.immediate = 0;
                    } else {
                        slot.sub = if orig_bits > target_bits {
                            ConvertOp::Trunc.0
                        } else {
                            ConvertOp::ZExt.0
                        };
                        set_convert_source_type(slot, orig);
                    }
                    self.changed = true;
                    return false;
                }
            }
        }
        let twin = if matches!(op, ConvertOp::SExt | ConvertOp::ZExt) {
            self.producer(inst.ops[0])
        } else {
            None
        };
        if let Some(twin) = twin
            && twin.op == Opcode::Copy
            && twin.r#type == from
            && twin.ops[0].is(ValueKind::Temp)
        {
            let original = self.c.body.temps[twin.ops[0].index as usize].r#type;
            if integer_twins(original, from)
                && is_unsigned(original.kind()) == (op == ConvertOp::ZExt)
            {
                let slot = self.inst_mut(id);
                slot.ops[0] = twin.ops[0];
                set_convert_source_type(slot, original);
                self.changed = true;
            }
        }
        let def = if op == ConvertOp::Trunc {
            let op0 = self.inst(id).ops[0];
            self.producer(op0)
        } else {
            None
        };
        if let Some(def) = def
            && def.op == Opcode::Binary
            && self.c.level >= 3
            && let Some((value, ty)) = self.packed_scalar(&def, inst.r#type)
        {
            if ty == inst.r#type {
                *out = value;
                return true;
            }
            let slot = self.inst_mut(id);
            slot.ops[0] = value;
            set_convert_source_type(slot, ty);
            self.changed = true;
            return false;
        }
        // The low half of a wider shift of a zero-extended value.
        if let Some(def) = def
            && def.op == Opcode::Binary
            && BinaryOp(def.sub) == BinaryOp::UShr
            && def.r#type == from
            && def.ops[1].is(ValueKind::Integer)
            && let Some(wide) = self.producer(def.ops[0])
            && wide.op == Opcode::Convert
            && ConvertOp(wide.sub) == ConvertOp::ZExt
            && convert_source_type(&wide) == inst.r#type
            && wide.ops[0].is(ValueKind::Temp)
            && self.c.body.temps[wide.ops[0].index as usize].r#type == inst.r#type
        {
            let count = self.c.body.literals[def.ops[1].index as usize];
            let bits = super::super::lowir_types_h::integer_bits(inst.r#type.kind());
            if count.high == 0 && count.low < u64::from(bits) {
                let slot = self.inst_mut(id);
                slot.op = Opcode::Binary;
                slot.sub = BinaryOp::UShr.0;
                slot.flags = 0;
                slot.immediate = 0;
                slot.ops[0] = wide.ops[0];
                slot.ops[1] = def.ops[1];
                self.changed = true;
                return false;
            }
        }
        if let Some(def) = def
            && def.op == Opcode::Convert
            && matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::SExt)
            && def.r#type == from
            && from.is_integer()
            && inst.r#type.is_integer()
            && def.ops[0].is(ValueKind::Temp)
        {
            let original = convert_source_type(&def);
            if !original.is_integer()
                || self.c.body.temps[def.ops[0].index as usize].r#type != original
            {
                return false;
            }
            if original == inst.r#type {
                *out = def.ops[0];
                return true;
            }
            let source_bits = super::super::lowir_types_h::integer_bits(original.kind());
            let target_bits = super::super::lowir_types_h::integer_bits(inst.r#type.kind());
            let slot = self.inst_mut(id);
            slot.ops[0] = def.ops[0];
            slot.flags = 0;
            if source_bits == target_bits {
                slot.op = Opcode::Copy;
                slot.sub = 0;
                slot.immediate = 0;
            } else {
                slot.sub = if source_bits > target_bits {
                    ConvertOp::Trunc.0
                } else {
                    def.sub
                };
                set_convert_source_type(slot, original);
            }
            self.changed = true;
        }
        false
    }
    pub(super) fn possible_bits(&self, v: Value, r#type: Type, depth: u32) -> u64 {
        Self::possible_bits_from(self.body(), self.c.program(), v, r#type, depth)
    }
    pub(super) fn possible_bits_from(
        body: &FunctionBody,
        program: &Program,
        v: Value,
        r#type: Type,
        depth: u32,
    ) -> u64 {
        IndexSpace::with2(body.instructions.len(), body.temps.len(), |insts, temps| {
            let query = BitsQuery {
                body,
                program,
                insts,
                temps,
                instructions: insts.slice(&body.instructions),
                temp_slice: temps.slice(&body.temps),
            };
            query.eval(v, r#type, depth)
        })
    }
    // In byte searches each class contributes (value & !word), with one
    // final mask selecting the interesting bits. An XOR that leaves every
    // selected bit alone does not change the shared complement at those bits.
    fn masked_term(&self, v: Value, mask: u64) -> Option<(Value, Value, Value)> {
        let and = self.producer(v)?;
        if and.op != Opcode::Binary || BinaryOp(and.sub) != BinaryOp::And {
            return None;
        }
        for k in 0..2 {
            let other = and.ops[k];
            let Some(inv) = self.producer(other) else {
                continue;
            };
            if inv.op != Opcode::Unary
                || inv.r#type != and.r#type
                || UnaryOp(inv.sub) != UnaryOp::BitNot
            {
                continue;
            }
            let mut base = inv.ops[0];
            if let Some(x) = self.producer(base)
                && x.op == Opcode::Binary
                && x.r#type == and.r#type
                && BinaryOp(x.sub) == BinaryOp::Xor
                && x.ops[1].is(ValueKind::Integer)
                && self.c.body.literals[x.ops[1].index as usize].low & mask == 0
            {
                base = x.ops[0];
            }
            return Some((base, other, and.ops[1 - k]));
        }
        None
    }

    pub(super) fn factor_masked_complements(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let root = *self.inst(id);
        let ty = root.r#type;
        if ty.kind() != TypeKind::I64 || !root.ops[1].is(ValueKind::Integer) {
            return Ok(false);
        }
        let mask = self.c.body.literals[root.ops[1].index as usize].low;
        let mut terms = [Value::none(); 4];
        let mut pending = [Value::none(); 4];
        pending[0] = root.ops[0];
        let (mut n, mut count) = (1, 0);
        let mut common = None;
        while n != 0 {
            n -= 1;
            let v = pending[n];
            let Some(inst) = self.producer(v) else {
                return Ok(false);
            };
            if inst.r#type != ty || self.uses.get(v.index as usize) != Some(&1) {
                return Ok(false);
            }
            if inst.op == Opcode::Binary && BinaryOp(inst.sub) == BinaryOp::Or {
                if count + n + 2 > terms.len() {
                    return Ok(false);
                }
                pending[n..n + 2].copy_from_slice(&inst.ops[..2]);
                n += 2;
                continue;
            }
            if count == 0 && n == 0 {
                return Ok(false);
            }
            let Some((base, inv, term)) = self.masked_term(v, mask) else {
                return Ok(false);
            };
            if common.get_or_insert((base, inv)).0 != base {
                return Ok(false);
            }
            terms[count] = term;
            count += 1;
        }
        let Some((_, shared)) = common else {
            return Ok(false);
        };
        // Keep the original definitions intact. Only the masked use changes.
        let mut left = terms[0];
        for (op, right) in terms[1..count]
            .iter()
            .map(|&x| (BinaryOp::Or, x))
            .chain([(BinaryOp::And, shared)])
        {
            let mut inst = make_instruction(Opcode::Binary, ty);
            inst.sub = op.0;
            inst.location = root.location;
            inst.ops[0] = left;
            inst.ops[1] = right;
            let at = append_instruction(self.body_mut(), inst)?;
            let result = append_temp(self.body_mut(), ty, at)?;
            self.inst_mut(at).result = result;
            insert_after(self.body_mut(), block, *prev, at);
            *prev = at;
            left = Value::temp(result);
        }
        self.inst_mut(id).ops[0] = left;
        self.grow_facts()?;
        for v in terms[..count].iter().chain([&shared]) {
            if v.is(ValueKind::Temp) {
                let uses = &mut self.uses[v.index as usize];
                *uses = uses.saturating_add(1);
            }
        }
        let start = self.uses.len() - count;
        self.uses[start..].fill(1);
        Ok(true)
    }

    pub(super) fn mask_or(&mut self, id: InstId) -> bool {
        let inst = *self.inst(id);
        if inst.op != Opcode::Binary
            || BinaryOp(inst.sub) != BinaryOp::And
            || !inst.r#type.is_integer()
            || inst.r#type.kind() == TypeKind::I128
        {
            return false;
        }
        let Some(packed) = self.producer(inst.ops[0]) else {
            return false;
        };
        if packed.op != Opcode::Copy && packed.op != Opcode::Binary {
            return false;
        }
        if self.is_live_rotate(&packed)
            || (packed.op == Opcode::Copy
                && self
                    .checked_producer(packed.ops[0])
                    .is_some_and(|p| self.is_live_rotate(&p)))
        {
            return false;
        }
        let mut cy = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = cy.bits;
        if !self.constant(inst.ops[1], inst.r#type, &mut cy)
            || !integer_bits(inst.r#type, &{ cy }, &mut bits)
        {
            return false;
        }
        let (ir, _, mut facts) = self.pattern_parts();
        let source = projected_or_input(ir, &mut facts, inst.ops[0], inst.r#type, bits.low);
        if source == inst.ops[0] {
            return false;
        }
        self.inst_mut(id).ops[0] = source;
        true
    }
    pub(super) fn affine_constant(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let (r#type, left, right, next, result, location) = {
            let inst = self.inst(id);
            if inst.op != Opcode::Binary
                || BinaryOp(inst.sub) != BinaryOp::Mul
                || !inst.r#type.is_integer()
            {
                return Ok(false);
            }
            (
                inst.r#type,
                inst.ops[0],
                inst.ops[1],
                inst.next,
                inst.result,
                inst.location,
            )
        };
        let mut scale = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if !self.constant(right, r#type, &mut scale) {
            return Ok(false);
        }
        let Some(sum) = self.producer(left) else {
            return Ok(false);
        };
        if sum.op != Opcode::Binary
            || sum.r#type != r#type
            || sum.result as usize >= self.uses.len()
            || self.uses[sum.result as usize] != 1
        {
            return Ok(false);
        }
        let operation = BinaryOp(sum.sub);
        if operation != BinaryOp::Add && operation != BinaryOp::Sub {
            return Ok(false);
        }
        let mut base = self.resolve(sum.ops[0]);
        let product = self.producer(base);
        let mut a = scale;
        let mut b = scale;
        let mut coefficient = scale;
        let mut offset = scale;
        let mut product_op0 = Value::none();
        let combine_product = product.is_some_and(|product| {
            let ok = product.op == Opcode::Binary
                && product.r#type == r#type
                && BinaryOp(product.sub) == BinaryOp::Mul
                && (product.result as usize) < self.uses.len()
                && self.uses[product.result as usize] == 1
                && self.constant(product.ops[1], r#type, &mut a);
            if ok {
                product_op0 = product.ops[0];
            }
            ok
        });
        if combine_product {
            if !crate::compat::cpp_try!(fold_binary(
                BinaryOp::Mul,
                r#type,
                &a,
                &scale,
                &mut coefficient,
            )) {
                return Ok(false);
            }
            base = self.resolve(product_op0);
        } else {
            if self.c.level < 3
                || super::super::target_model_h::is_wasm(self.c.program().target)
                || next == kNoId
                || result as usize >= self.uses.len()
                || self.uses[result as usize] != 1
            {
                return Ok(false);
            }
            let following = *self.inst(next);
            let mut trailing_bias = scale;
            if following.op != Opcode::Binary
                || following.r#type != r#type
                || BinaryOp(following.sub) != BinaryOp::Add
                || following.ops[0] != Value::temp(result)
                || !self.constant(following.ops[1], r#type, &mut trailing_bias)
            {
                return Ok(false);
            }
        }
        if !self.constant(sum.ops[1], r#type, &mut b)
            || !crate::compat::cpp_try!(fold_binary(BinaryOp::Mul, r#type, &b, &scale, &mut offset))
        {
            return Ok(false);
        }
        let cheap_factor = {
            #[inline(always)]
            |c: &Constant| {
                let mut bits = Literal { low: 0, high: 0 };
                if !integer_bits(r#type, c, &mut bits) {
                    return false;
                }
                let mut magnitude = if bits.high == u64::MAX {
                    0u64.wrapping_sub(bits.low)
                } else {
                    bits.low
                };
                if magnitude == 0 {
                    return true;
                }
                while magnitude & 1 == 0 {
                    magnitude >>= 1;
                }
                magnitude == 1 || magnitude == 3 || magnitude == 5 || magnitude == 9
            }
        };
        if combine_product
            && r#type.kind() != TypeKind::I128
            && cheap_factor(&a)
            && cheap_factor(&scale)
            && !cheap_factor(&coefficient)
        {
            return Ok(false);
        }
        let mut multiply = make_instruction(Opcode::Binary, r#type);
        multiply.sub = BinaryOp::Mul.0;
        multiply.ops[0] = base;
        multiply.ops[1] = crate::compat::cpp_try!(self.literal(coefficient));
        multiply.location = location;
        let bias = crate::compat::cpp_try!(self.literal(offset));
        let at = crate::compat::cpp_try!(append_instruction(&mut self.c.body, multiply));
        let temp = crate::compat::cpp_try!(append_temp(&mut self.c.body, r#type, at));
        self.inst_mut(at).result = temp;
        insert_after(&mut self.c.body, block, *prev, at);
        *prev = at;
        let slot = self.inst_mut(id);
        slot.sub = operation.0;
        slot.ops[0] = Value::temp(temp);
        slot.ops[1] = bias;
        slot.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
        self.grow_facts()?;
        Ok(true)
    }
    pub(super) fn cancel_sub(&mut self, id: InstId) -> bool {
        let inst = *self.inst(id);
        if inst.op != Opcode::Binary
            || BinaryOp(inst.sub) != BinaryOp::Sub
            || !inst.r#type.is_integer()
        {
            return false;
        }
        let (Some(lhs), Some(rhs)) = (self.producer(inst.ops[0]), self.producer(inst.ops[1]))
        else {
            return false;
        };
        if lhs.op != Opcode::Binary
            || rhs.op != Opcode::Binary
            || lhs.r#type != inst.r#type
            || rhs.r#type != inst.r#type
        {
            return false;
        }
        let replacement = match (BinaryOp(lhs.sub), BinaryOp(rhs.sub)) {
            // (a - b) - (a - c) == c - b
            (BinaryOp::Sub, BinaryOp::Sub) if lhs.ops[0] == rhs.ops[0] => {
                Some((rhs.ops[1], lhs.ops[1]))
            }
            // (a + b) - (a + c) == b - c (and commutative variants)
            (BinaryOp::Add, BinaryOp::Add) => {
                if lhs.ops[0] == rhs.ops[0] {
                    Some((lhs.ops[1], rhs.ops[1]))
                } else if lhs.ops[0] == rhs.ops[1] {
                    Some((lhs.ops[1], rhs.ops[0]))
                } else if lhs.ops[1] == rhs.ops[0] {
                    Some((lhs.ops[0], rhs.ops[1]))
                } else if lhs.ops[1] == rhs.ops[1] {
                    Some((lhs.ops[0], rhs.ops[0]))
                } else {
                    None
                }
            }
            _ => None,
        };
        let Some((new_lhs, new_rhs)) = replacement else {
            return false;
        };
        for old in [inst.ops[0], inst.ops[1]] {
            if old.is(ValueKind::Temp) && (old.index as usize) < self.uses.len() {
                self.uses[old.index as usize] = self.uses[old.index as usize].saturating_sub(1);
            }
        }
        for nv in [new_lhs, new_rhs] {
            if nv.is(ValueKind::Temp) && (nv.index as usize) < self.uses.len() {
                self.uses[nv.index as usize] = self.uses[nv.index as usize].saturating_add(1);
            }
        }
        let slot = self.inst_mut(id);
        slot.ops[0] = new_lhs;
        slot.ops[1] = new_rhs;
        slot.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
        true
    }
    pub(super) fn reassociate(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let inst = *self.inst(id);
        if inst.op != Opcode::Binary || !inst.r#type.is_integer() {
            return Ok(false);
        }
        let mut op = BinaryOp(inst.sub);
        let mut cy = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if !self.constant(inst.ops[1], inst.r#type, &mut cy) {
            return Ok(false);
        }
        let Some(def) = self.producer(inst.ops[0]) else {
            return Ok(false);
        };
        if def.op != Opcode::Binary || def.r#type != inst.r#type {
            return Ok(false);
        }
        let mut inner = BinaryOp(def.sub);
        let mut cx = cy;
        if !self.constant(def.ops[1], def.r#type, &mut cx) {
            return Ok(false);
        }
        if op == BinaryOp::UShr && inner == BinaryOp::Shl {
            let width = super::super::lowir_types_h::integer_bits(inst.r#type.kind());
            let mut left = Literal { low: 0, high: 0 };
            let mut right = left;
            if width != 0
                && width <= 64
                && integer_bits(inst.r#type, &cx, &mut left)
                && integer_bits(inst.r#type, &cy, &mut right)
                && left.high == 0
                && right.high == 0
                && left.low == right.low
                && left.low > 0
                && left.low < width as u64
            {
                let keep = (width as u64) - left.low;
                let mask = (1u64 << keep) - 1;
                let lit = crate::compat::cpp_try!(self.literal(integer_constant(
                    inst.r#type,
                    Literal { low: mask, high: 0 }
                )));
                let slot = self.inst_mut(id);
                slot.sub = BinaryOp::And.0;
                slot.ops[0] = def.ops[0];
                slot.ops[1] = lit;
                slot.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
                return Ok(true);
            }
        }
        if matches!(op, BinaryOp::Shr | BinaryOp::UShr) && inner == BinaryOp::And {
            let width = super::super::lowir_types_h::integer_bits(inst.r#type.kind());
            let mut shift = Literal { low: 0, high: 0 };
            let mut mask = shift;
            if width == 0
                || width > 64
                || !integer_bits(inst.r#type, &cy, &mut shift)
                || !integer_bits(inst.r#type, &cx, &mut mask)
                || shift.high != 0
                || shift.low >= width as u64
            {
                return Ok(false);
            }
            let all = if width == 64 {
                u64::MAX
            } else {
                (1u64 << width) - 1
            };
            let observed = (all >> shift.low) << shift.low;
            if mask.low & observed != observed {
                return Ok(false);
            }
            let slot = self.inst_mut(id);
            slot.ops[0] = def.ops[0];
            slot.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
            return Ok(true);
        }
        let (mut exact_sum, mut exact_difference) = (false, false);
        {
            let width = super::super::lowir_types_h::integer_bits(inst.r#type.kind());
            let step = |o| o == BinaryOp::Add || o == BinaryOp::Sub;
            let mut bx = Literal { low: 0, high: 0 };
            let mut by = bx;
            if step(op)
                && step(inner)
                && inst.flags & def.flags & IF_NO_WRAP.0 != 0
                && width != 0
                && width <= 32
                && integer_bits(inst.r#type, &cx, &mut bx)
                && integer_bits(inst.r#type, &cy, &mut by)
            {
                let (x, y) = (bx.low as i64, by.low as i64);
                let sum = (if inner == BinaryOp::Sub { -x } else { x })
                    + (if op == BinaryOp::Sub { -y } else { y });
                let unsigned = is_unsigned(inst.r#type.kind());
                let low = if unsigned { 0 } else { -(1i64 << (width - 1)) };
                let high = (1i64 << (if unsigned { width } else { width - 1 })) - 1;
                exact_sum = sum >= low && sum <= high;
                exact_difference = unsigned && sum < 0 && -sum <= high;
            }
        }
        let zero_c = integer_constant(inst.r#type, Literal { low: 0, high: 0 });
        let mut r = zero_c;
        if op == BinaryOp::Sub {
            if !crate::compat::cpp_try!(fold_binary(
                BinaryOp::Sub,
                inst.r#type,
                &{ zero_c },
                &{ cy },
                &mut cy
            )) {
                return Ok(false);
            }
            op = BinaryOp::Add;
        }
        if inner == BinaryOp::Sub {
            if !crate::compat::cpp_try!(fold_binary(
                BinaryOp::Sub,
                inst.r#type,
                &{ zero_c },
                &{ cx },
                &mut cx
            )) {
                return Ok(false);
            }
            inner = BinaryOp::Add;
        }
        if op != inner
            || !matches!(
                op,
                BinaryOp::Add | BinaryOp::Mul | BinaryOp::And | BinaryOp::Or | BinaryOp::Xor
            )
        {
            return Ok(false);
        }
        if !crate::compat::cpp_try!(fold_binary(op, inst.r#type, &{ cx }, &{ cy }, &mut r)) {
            return Ok(false);
        }
        {
            let slot = self.inst_mut(id);
            slot.sub = op.0;
            slot.ops[0] = def.ops[0];
        }
        let value = crate::compat::cpp_try!(self.literal(r));
        {
            let slot = self.inst_mut(id);
            slot.ops[1] = value;
            slot.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
            if exact_sum {
                slot.flags |= IF_NO_WRAP.0;
            }
        }
        if exact_difference
            && crate::compat::cpp_try!(fold_binary(
                BinaryOp::Sub,
                inst.r#type,
                &zero_c,
                &{ r },
                &mut r
            ))
        {
            self.inst_mut(id).sub = BinaryOp::Sub.0;
            let v = self.literal(r)?;
            let slot = self.inst_mut(id);
            slot.ops[1] = v;
            slot.flags |= IF_NO_WRAP.0;
        }
        Ok(true)
    }
    /// The canonical form of a Binary or Compare instruction: whether its
    /// first two operands swap, and its sub opcode afterwards. Only reads;
    /// the walk writes the slot where either differs from what it holds.
    #[inline(always)]
    pub(super) fn canonical_form(slot: &Instruction, literals: &[Literal]) -> (bool, u8) {
        let x = slot.ops[0];
        let y = slot.ops[1];
        let mut swap = false;
        if x.is_literal() && !y.is_literal() {
            swap = true;
        } else if x.is(ValueKind::Temp) && y.is(ValueKind::Temp) && x.index > y.index {
            swap = is_commutative(slot);
        }
        let mut sub = slot.sub;
        let mut swapped_operands = false;
        if swap && is_commutative(slot) {
            swapped_operands = true;
        } else if swap && slot.op == Opcode::Compare {
            swapped_operands = true;
            sub = swapped(ComparePredicate(sub)).0;
        }
        let pred = ComparePredicate(sub);
        let y = if swapped_operands { x } else { y };
        if slot.op == Opcode::Compare
            && matches!(pred, ComparePredicate::Ugt | ComparePredicate::Ule)
            && y.is(ValueKind::Integer)
            && let Some(lit) = literals.get(y.index as usize)
            && lit.low == 0
            && lit.high == 0
        {
            sub = if pred == ComparePredicate::Ugt {
                ComparePredicate::Ne.0
            } else {
                ComparePredicate::Eq.0
            };
        }
        (swapped_operands, sub)
    }
    #[inline(never)]
    pub(super) fn narrow_compare_candidate(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let inst = *self.inst(id);
        if !inst.ops[1].is(ValueKind::Integer) {
            let (Some(a), Some(b)) = (
                self.producer_view(inst.ops[0]),
                self.producer_view(inst.ops[1]),
            ) else {
                return Ok(false);
            };
            if a.op != Opcode::Convert
                || b.op != Opcode::Convert
                || a.sub != b.sub
                || !a.ops[0].is(ValueKind::Temp)
                || !b.ops[0].is(ValueKind::Temp)
                || a.r#type != inst.r#type
                || b.r#type != inst.r#type
            {
                return Ok(false);
            }
            let op = ConvertOp(a.sub);
            let narrow = convert_source_type(a);
            if !matches!(op, ConvertOp::ZExt | ConvertOp::SExt)
                || narrow != convert_source_type(b)
                || !narrow.is_integer()
                || narrow.kind() == TypeKind::I128
                || storage_bytes(narrow) >= storage_bytes(inst.r#type)
            {
                return Ok(false);
            }
            let mut pred = ComparePredicate(inst.sub);
            let equality = matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne);
            if op == ConvertOp::ZExt {
                pred = match pred {
                    ComparePredicate::Lt => ComparePredicate::Ult,
                    ComparePredicate::Le => ComparePredicate::Ule,
                    ComparePredicate::Gt => ComparePredicate::Ugt,
                    ComparePredicate::Ge => ComparePredicate::Uge,
                    _ => pred,
                };
            } else if !equality
                && !matches!(
                    pred,
                    ComparePredicate::Lt
                        | ComparePredicate::Le
                        | ComparePredicate::Gt
                        | ComparePredicate::Ge
                )
            {
                return Ok(false);
            }
            let lhs = a.ops[0];
            let rhs = b.ops[0];
            let slot = self.inst_mut(id);
            slot.ops[0] = lhs;
            slot.ops[1] = rhs;
            slot.r#type = narrow;
            slot.sub = pred.0;
            return Ok(true);
        }
        let Some(ext) = self.producer_view(inst.ops[0]) else {
            return Ok(false);
        };
        if ext.op != Opcode::Convert || !ext.ops[0].is(ValueKind::Temp) {
            return Ok(false);
        }
        let op = ConvertOp(ext.sub);
        let narrow = convert_source_type(ext);
        if !matches!(op, ConvertOp::ZExt | ConvertOp::SExt)
            || !narrow.is_integer()
            || narrow.kind() == TypeKind::I128
            || ext.r#type != inst.r#type
            || storage_bytes(narrow) >= storage_bytes(inst.r#type)
        {
            return Ok(false);
        }
        let narrowed_operand = ext.ops[0];
        let bits = if narrow.kind() == TypeKind::I1 {
            1
        } else {
            8 * storage_bytes(narrow) as u32
        };
        let wide = normalize_integer(
            inst.r#type,
            self.c.body.literals[inst.ops[1].index as usize],
        );
        let c = wide.low as i64;
        let mut pred = ComparePredicate(inst.sub);
        let equality = matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne);
        if op == ConvertOp::ZExt {
            if c < 0
                || c as u64
                    > (if bits == 64 {
                        u64::MAX
                    } else {
                        (1u64 << bits).wrapping_sub(1)
                    })
            {
                return Ok(false);
            }
            pred = match pred {
                ComparePredicate::Lt => ComparePredicate::Ult,
                ComparePredicate::Le => ComparePredicate::Ule,
                ComparePredicate::Gt => ComparePredicate::Ugt,
                ComparePredicate::Ge => ComparePredicate::Uge,
                _ => pred,
            };
        } else {
            let low = (1i64 << (bits - 1)).wrapping_neg();
            let high = (1i64 << (bits - 1)).wrapping_sub(1);
            let signed_pred = matches!(
                pred,
                ComparePredicate::Lt
                    | ComparePredicate::Le
                    | ComparePredicate::Gt
                    | ComparePredicate::Ge
            );
            if c < low || c > high || !(equality || signed_pred) {
                return Ok(false);
            }
        }
        let bits_of = Literal {
            low: c as u64,
            high: if c < 0 { u64::MAX } else { 0 },
        };
        let body = &mut *self.c.body;
        body.instructions.get_mut(id as usize).must().ops[0] = narrowed_operand;
        let value =
            crate::compat::cpp_try!(integer_value(body, normalize_integer(narrow, bits_of),));
        let slot = body.instructions.get_mut(id as usize).must();
        slot.ops[1] = value;
        slot.r#type = narrow;
        slot.sub = pred.0;
        Ok(true)
    }
    fn non_escaping_slot_apart(&self, a: Value, b: Value, call_id: InstId) -> bool {
        let body = self.body();
        let x = locate(body, a);
        let y = locate(body, b);
        let slot_id = if x.root.is(ValueKind::Slot) && !y.root.is(ValueKind::Slot) {
            x.root.index
        } else if y.root.is(ValueKind::Slot) && !x.root.is(ValueKind::Slot) {
            y.root.index
        } else {
            return false;
        };
        if body.temps.len() > 8192 {
            return false;
        }
        let program = self.c.program();
        let mut tracked = vec![0u8; body.temps.len()];
        let is_slot = |v: Value, tracked: &[u8]| -> bool {
            (v.is(ValueKind::Slot) && v.index == slot_id)
                || (v.is(ValueKind::Temp)
                    && (v.index as usize) < tracked.len()
                    && tracked[v.index as usize] != 0)
        };
        let mut changed = true;
        while changed {
            changed = false;
            for &blk in &body.layout {
                let mut i = body.blocks[blk as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    if inst.op == Opcode::FrameAddress {
                        return false;
                    }
                    let mut uses = false;
                    for k in 0..3 {
                        if is_slot(inst.ops[k], &tracked) {
                            uses = true;
                        }
                    }
                    if !uses && inst.extra_count != 0 {
                        let s = inst.extra_first as usize;
                        for &v in &body.operands[s..s + inst.extra_count as usize] {
                            if is_slot(v, &tracked) {
                                uses = true;
                                break;
                            }
                        }
                    }
                    if uses {
                        match inst.op {
                            Opcode::Addr | Opcode::Index | Opcode::Copy => {
                                if inst.op == Opcode::Index
                                    && (is_slot(inst.ops[1], &tracked)
                                        || is_slot(inst.ops[2], &tracked))
                                {
                                    return false;
                                }
                                if inst.result != kNoId && tracked[inst.result as usize] == 0 {
                                    tracked[inst.result as usize] = 1;
                                    changed = true;
                                }
                            }
                            Opcode::Select | Opcode::Phi => {
                                if inst.op == Opcode::Select && is_slot(inst.ops[0], &tracked) {
                                    return false;
                                }
                                if inst.result != kNoId && tracked[inst.result as usize] == 0 {
                                    tracked[inst.result as usize] = 1;
                                    changed = true;
                                }
                            }
                            Opcode::Load | Opcode::ZeroInit => {
                                if is_slot(inst.ops[1], &tracked) || is_slot(inst.ops[2], &tracked)
                                {
                                    return false;
                                }
                            }
                            Opcode::Store => {
                                if is_slot(inst.ops[0], &tracked) || is_slot(inst.ops[2], &tracked)
                                {
                                    return false;
                                }
                            }
                            Opcode::CopyObject => {
                                if is_slot(inst.ops[2], &tracked) {
                                    return false;
                                }
                            }
                            Opcode::Compare => {}
                            Opcode::Call => {
                                if i != call_id
                                    && !(inst.ops[0].is(ValueKind::Symbol)
                                        && (program.memcpy_function(inst.ops[0].index)
                                            || program.memmove_function(inst.ops[0].index)
                                            || program.memset_function(inst.ops[0].index)
                                            || program.memcmp_function(inst.ops[0].index)))
                                {
                                    return false;
                                }
                            }
                            _ => return false,
                        }
                    }
                    i = inst.next;
                }
            }
        }
        is_slot(a, &tracked) != is_slot(b, &tracked)
    }
    #[inline(never)]
    pub(super) fn bulk_call_candidate(&mut self, id: InstId) -> Result<bool, BadAlloc> {
        let program = self.c.program();
        let inst = *self.inst(id);
        let zero = program.memset_function(inst.ops[0].index);
        let is_move = !zero && !program.memcpy_function(inst.ops[0].index);
        if is_move && !program.memmove_function(inst.ops[0].index) {
            return Ok(false);
        }
        let args = &self.body().operands[inst.extra_first as usize..];
        let mut n = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut fill = n;
        if !self.constant(args[2], Type::scalar(TypeKind::I64), &mut n)
            || n.kind != ValueKind::Integer
        {
            return Ok(false);
        }
        let bytes = n.bits.low as i64;
        if bytes <= 0 || n.bits.high != 0 {
            return Ok(false);
        }
        if zero
            && (!self.constant(args[1], Type::scalar(TypeKind::I32), &mut fill)
                || !is_integer(Type::scalar(TypeKind::I32), &{ fill }, 0))
        {
            return Ok(false);
        }
        let to = args[0];
        let from = args[1];
        if bytes > kBulkCallBytes
            && !(self.in_slot(to, bytes) && (zero || self.in_slot(from, bytes)))
        {
            return Ok(false);
        }
        if is_move
            && !apart(self.body(), to, from, bytes)
            && !(self.c.level >= 3 && self.non_escaping_slot_apart(to, from, id))
        {
            return Ok(false);
        }
        if inst.result != kNoId {
            if self.repl.len() <= inst.result as usize {
                self.grow_facts()?;
            }
            self.replace(inst.result, to, 0)?;
        }
        let inst = self.inst_mut(id);
        inst.op = if zero {
            Opcode::ZeroInit
        } else {
            Opcode::CopyObject
        };
        inst.r#type = Type::scalar(TypeKind::Void);
        inst.result = kNoId;
        inst.ops[0] = if zero { to } else { from };
        inst.ops[1] = if zero { Value::none() } else { to };
        inst.ops[2] = Value::none();
        inst.extra_count = 0;
        inst.extra_first = 0;
        inst.immediate = bytes;
        inst.sub = 0;
        inst.flags = 0;
        Ok(true)
    }
    pub(super) fn equality_memcmp(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let call = *self.inst(id);
        if self.c.level < 2
            || call.op != Opcode::Call
            || !call.ops[0].is(ValueKind::Symbol)
            || call.extra_count != 3
            || call.result == kNoId
            || !self.c.program().memcmp_function(call.ops[0].index)
        {
            return Ok(false);
        }
        let first = call.extra_first as usize;
        let Some(&[a, b, arg2]) = self.c.body.operands.get(first..first + 3) else {
            return Ok(false);
        };
        let mut n = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if !(a.is(ValueKind::Temp) || a.is(ValueKind::Symbol))
            || !(b.is(ValueKind::Temp) || b.is(ValueKind::Symbol))
            || !self.constant(arg2, Type::scalar(TypeKind::I64), &mut n)
            || n.kind != ValueKind::Integer
            || n.bits.high != 0
            || n.bits.low == 0
            || n.bits.low > 16
        {
            return Ok(false);
        }
        let result = call.result;
        if result as usize >= self.uses.len() || self.uses[result as usize] == 0 {
            return Ok(false);
        }
        let mut compares = 0u32;
        let all_eq = {
            let body = &*self.c.body;
            IndexSpace::with2(
                body.blocks.len(),
                body.instructions.len(),
                |blks, insts| -> Result<bool, BadAlloc> {
                    let blocks = blks.slice(&body.blocks);
                    let instructions = insts.slice(&body.instructions);
                    for &b2 in &body.layout {
                        let b2_idx = blks.expect(b2);
                        let mut i = blocks[b2_idx].first;
                        while let Some(uid) = insts.next_link(i) {
                            let user = &instructions[uid];
                            let mut reads = false;
                            crate::compat::cpp_try!(for_each_operand_const(
                                body,
                                user,
                                #[inline(always)]
                                |v| {
                                    reads = reads || *v == Value::temp(result);
                                    Ok::<(), BadAlloc>(())
                                },
                            ));
                            if !reads {
                                i = user.next;
                                continue;
                            }
                            let mut zero = n;
                            if user.op != Opcode::Compare
                                || user.ops[0] != Value::temp(result)
                                || user.ops[1] == Value::temp(result)
                                || !literal_constant(body, user.ops[1], &mut zero)
                                || !is_integer(Type::scalar(TypeKind::I32), &{ zero }, 0)
                                || !matches!(
                                    ComparePredicate(user.sub),
                                    ComparePredicate::Eq | ComparePredicate::Ne
                                )
                            {
                                return Ok(false);
                            }
                            compares = compares.wrapping_add(1);
                            i = user.next;
                        }
                    }
                    Ok(true)
                },
            )?
        };
        if !all_eq || compares != self.uses[result as usize] {
            return Ok(false);
        }
        let bytes = n.bits.low;
        let chunk = if bytes >= 8 {
            8
        } else if bytes >= 4 {
            4
        } else if bytes >= 2 {
            2
        } else {
            1
        };
        let r#type = Type::scalar(if chunk == 8 {
            TypeKind::I64
        } else if chunk == 4 {
            TypeKind::U32
        } else if chunk == 2 {
            TypeKind::U16
        } else {
            TypeKind::U8
        });
        let location = call.location;
        let emit = {
            #[inline(always)]
            |body: &mut FunctionBody,
             mut inst: Instruction,
             result_type: Type,
             prev: &mut InstId|
             -> Result<Value, BadAlloc> {
                inst.location = location;
                let at = crate::compat::cpp_try!(append_instruction(body, inst));
                let temp = if !result_type.is_void() {
                    let r = crate::compat::cpp_try!(append_temp(body, result_type, at,));
                    body.instructions.get_mut(at as usize).must().result = r;
                    r
                } else {
                    body.instructions.get(at as usize).must().result
                };
                insert_after(body, block, *prev, at);
                *prev = at;
                Ok(Value::temp(temp))
            }
        };
        let load_at = {
            #[inline(always)]
            |body: &mut FunctionBody,
             mut base: Value,
             offset: u64,
             prev: &mut InstId|
             -> Result<Value, BadAlloc> {
                let mut p = base;
                if offset != 0 && base.is(ValueKind::Symbol) {
                    let ptr_ty = body.pointer_type();
                    let mut addr = make_instruction(Opcode::Addr, ptr_ty);
                    addr.ops[0] = base;
                    base = crate::compat::cpp_try!(emit(body, addr, ptr_ty, prev,));
                }
                if offset != 0 {
                    let ptr_ty = body.pointer_type();
                    let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                    index.ops[0] = base;
                    index.ops[1] = crate::compat::cpp_try!(integer_value(
                        body,
                        integer_literal(offset as i64),
                    ));
                    p = crate::compat::cpp_try!(emit(body, index, ptr_ty, prev,));
                }
                let mut load = make_instruction(Opcode::Load, r#type);
                load.ops[0] = p;
                emit(body, load, r#type, prev)
            }
        };
        let differs = {
            let body = &mut *self.c.body;
            let mut diff = Value::none();
            let offsets = [0, bytes - chunk];
            for offset_entry in offsets[..if offsets[1] != 0 { 2 } else { 1 }].iter() {
                let mut x = make_instruction(Opcode::Binary, r#type);
                x.sub = BinaryOp::Xor.0;
                x.ops[0] = crate::compat::cpp_try!(load_at(body, a, *offset_entry, prev));
                x.ops[1] = crate::compat::cpp_try!(load_at(body, b, *offset_entry, prev));
                let d = crate::compat::cpp_try!(emit(body, x, r#type, prev));
                if diff.is(ValueKind::None) {
                    diff = d;
                } else {
                    let mut o = make_instruction(Opcode::Binary, r#type);
                    o.sub = BinaryOp::Or.0;
                    o.ops[0] = diff;
                    o.ops[1] = d;
                    diff = crate::compat::cpp_try!(emit(body, o, r#type, prev));
                }
            }
            let mut ne = make_instruction(Opcode::Compare, r#type);
            ne.sub = ComparePredicate::Ne.0;
            ne.ops[0] = diff;
            ne.ops[1] = crate::compat::cpp_try!(integer_value(body, integer_literal(0)));
            crate::compat::cpp_try!(emit(body, ne, Type::scalar(TypeKind::I64), prev))
        };
        self.grow_facts()?;
        let replaced = self.inst_mut(id);
        replaced.op = Opcode::Convert;
        replaced.sub = ConvertOp::Trunc.0;
        replaced.r#type = Type::scalar(TypeKind::I32);
        set_convert_source_type(replaced, Type::scalar(TypeKind::I64));
        replaced.ops[0] = differs;
        replaced.ops[2] = Value::none();
        replaced.ops[1] = Value::none();
        replaced.extra_count = 0;
        replaced.extra_first = 0;
        replaced.flags = 0;
        Ok(true)
    }
    /// Lower small constant-length `memmove(to, from, bytes)` calls at O3 into
    /// overlap-safe load-all-then-store-all scalar moves.
    pub(super) fn small_memmove(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let call = *self.inst(id);
        if self.c.level < 3
            || call.op != Opcode::Call
            || !call.ops[0].is(ValueKind::Symbol)
            || call.extra_count != 3
            || !self.c.program().memmove_function(call.ops[0].index)
        {
            return Ok(false);
        }
        let first = call.extra_first as usize;
        let Some(&[to, from, arg2]) = self.c.body.operands.get(first..first + 3) else {
            return Ok(false);
        };
        if !(to.is(ValueKind::Temp) || to.is(ValueKind::Symbol))
            || !(from.is(ValueKind::Temp) || from.is(ValueKind::Symbol))
        {
            return Ok(false);
        }
        let mut n = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let is_64 = self.body().pointer_bytes == 8;
        let max_bytes = if is_64 { 32 } else { 8 };
        if !self.constant(arg2, Type::scalar(TypeKind::I64), &mut n)
            || n.kind != ValueKind::Integer
            || n.bits.high != 0
            || n.bits.low == 0
            || n.bits.low > max_bytes
        {
            return Ok(false);
        }
        let bytes = n.bits.low;
        let mut chunks = [(0u64, TypeKind::U8); 4];
        let count: usize = match bytes {
            1 => {
                chunks[0] = (0, TypeKind::U8);
                1
            }
            2 => {
                chunks[0] = (0, TypeKind::U16);
                1
            }
            3 => {
                chunks[0] = (0, TypeKind::U16);
                chunks[1] = (1, TypeKind::U16);
                2
            }
            4 => {
                chunks[0] = (0, TypeKind::U32);
                1
            }
            5..=7 => {
                chunks[0] = (0, TypeKind::U32);
                chunks[1] = (bytes - 4, TypeKind::U32);
                2
            }
            8 if !is_64 => {
                chunks[0] = (0, TypeKind::U32);
                chunks[1] = (4, TypeKind::U32);
                2
            }
            8 => {
                chunks[0] = (0, TypeKind::I64);
                1
            }
            9..=16 => {
                chunks[0] = (0, TypeKind::I64);
                chunks[1] = (bytes - 8, TypeKind::I64);
                2
            }
            17..=24 => {
                chunks[0] = (0, TypeKind::I64);
                chunks[1] = (8, TypeKind::I64);
                chunks[2] = (bytes - 8, TypeKind::I64);
                3
            }
            25..=32 => {
                chunks[0] = (0, TypeKind::I64);
                chunks[1] = (8, TypeKind::I64);
                chunks[2] = (16, TypeKind::I64);
                chunks[3] = (bytes - 8, TypeKind::I64);
                4
            }
            _ => return Ok(false),
        };
        let location = call.location;
        let emit = |body: &mut FunctionBody,
                    mut inst: Instruction,
                    result_type: Type,
                    prev: &mut InstId|
         -> Result<Value, BadAlloc> {
            inst.location = location;
            let at = crate::compat::cpp_try!(append_instruction(body, inst));
            let res = if !result_type.is_void() {
                let r = crate::compat::cpp_try!(append_temp(body, result_type, at));
                body.instructions.get_mut(at as usize).must().result = r;
                Value::temp(r)
            } else {
                Value::none()
            };
            insert_after(body, block, *prev, at);
            *prev = at;
            Ok(res)
        };
        let ptr_at = |body: &mut FunctionBody,
                      mut base: Value,
                      offset: u64,
                      prev: &mut InstId|
         -> Result<Value, BadAlloc> {
            if offset == 0 {
                return Ok(base);
            }
            let ptr_ty = body.pointer_type();
            if base.is(ValueKind::Symbol) {
                let mut addr = make_instruction(Opcode::Addr, ptr_ty);
                addr.ops[0] = base;
                base = crate::compat::cpp_try!(emit(body, addr, ptr_ty, prev));
            }
            let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
            index.ops[0] = base;
            index.ops[1] =
                crate::compat::cpp_try!(integer_value(body, integer_literal(offset as i64),));
            emit(body, index, ptr_ty, prev)
        };

        let mut loaded = [Value::none(); 4];
        let last_store_dst = {
            let body = &mut *self.c.body;
            for k in 0..count {
                let (offset, kind) = chunks[k];
                let ty = Type::scalar(kind);
                let src = crate::compat::cpp_try!(ptr_at(body, from, offset, prev));
                let mut ld = make_instruction(Opcode::Load, ty);
                ld.ops[0] = src;
                loaded[k] = crate::compat::cpp_try!(emit(body, ld, ty, prev));
            }
            let emit_stores = if call.result != kNoId {
                count
            } else {
                count - 1
            };
            for k in 0..emit_stores {
                let (offset, kind) = chunks[k];
                let ty = Type::scalar(kind);
                let dst = crate::compat::cpp_try!(ptr_at(body, to, offset, prev));
                let mut st = make_instruction(Opcode::Store, ty);
                st.ops[0] = loaded[k];
                st.ops[1] = dst;
                crate::compat::cpp_try!(emit(body, st, Type::scalar(TypeKind::Void), prev));
            }
            if call.result == kNoId {
                let (last_off, _) = chunks[count - 1];
                crate::compat::cpp_try!(ptr_at(body, to, last_off, prev))
            } else {
                Value::none()
            }
        };
        self.grow_facts()?;
        if from.is(ValueKind::Temp) && count > 1 {
            let u = &mut self.uses[from.index as usize];
            if *u != kManyReaders {
                *u = u.saturating_add((count - 1) as u32);
            }
        }
        let extra_to_uses = if call.result != kNoId {
            count
        } else {
            count - 1
        };
        if to.is(ValueKind::Temp) && extra_to_uses > 0 {
            let u = &mut self.uses[to.index as usize];
            if *u != kManyReaders {
                *u = u.saturating_add(extra_to_uses as u32);
            }
        }
        for &v in &loaded[..count] {
            if v.is(ValueKind::Temp) {
                self.uses[v.index as usize] = 1;
            }
        }
        let ptr_ty = self.body().pointer_type();
        let replaced = self.inst_mut(id);
        if call.result != kNoId {
            replaced.op = if to.is(ValueKind::Symbol) {
                Opcode::Addr
            } else {
                Opcode::Copy
            };
            replaced.sub = 0;
            replaced.r#type = ptr_ty;
            replaced.ops[0] = to;
            replaced.ops[1] = Value::none();
            replaced.ops[2] = Value::none();
            replaced.extra_count = 0;
            replaced.extra_first = 0;
            replaced.flags = 0;
        } else {
            let (_, last_kind) = chunks[count - 1];
            replaced.op = Opcode::Store;
            replaced.sub = 0;
            replaced.r#type = Type::scalar(last_kind);
            replaced.ops[0] = loaded[count - 1];
            replaced.ops[1] = last_store_dst;
            replaced.ops[2] = Value::none();
            replaced.extra_count = 0;
            replaced.extra_first = 0;
            replaced.flags = 0;
        }
        Ok(true)
    }
    // A masked identifier can be biased by one to encode a nonzero
    // handle. Check the only input that would wrap the addition to zero.
    fn nonzero_binary(&self, def: &Instruction) -> bool {
        if !def.ops[1].is(ValueKind::Integer) {
            return false;
        }
        let op = BinaryOp(def.sub);
        if !matches!(op, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Or) {
            return false;
        }
        let width = super::super::lowir_types_h::integer_bits(def.r#type.kind());
        if width == 0 || width > 64 {
            return false;
        }
        let bits = u64::MAX >> (64 - width);
        let literal = self.c.body.literals[def.ops[1].index as usize].low;
        if op == BinaryOp::Or {
            return literal & bits != 0;
        }
        let Some(base) = self.producer_view(def.ops[0]) else {
            return false;
        };
        if base.op != Opcode::Binary
            || !base.ops[1].is(ValueKind::Integer)
            || base.r#type != def.r#type
        {
            return false;
        }
        let mask = self.c.body.literals[base.ops[1].index as usize].low;
        let target = if op == BinaryOp::Add {
            literal.wrapping_neg()
        } else {
            literal
        };
        match BinaryOp(base.sub) {
            BinaryOp::And => target & !mask & bits != 0,
            BinaryOp::Or => !target & mask & bits != 0,
            _ => false,
        }
    }
    pub(super) fn simplify_branch(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<(), BadAlloc> {
        let cond = self.inst(id).ops[0];
        if self.known_nonzero(cond) {
            let v = integer_value(&mut self.c.body, Literal { low: 1, high: 0 })?;
            self.inst_mut(id).ops[0] = v;
            self.changed = true;
            return Ok(());
        }
        for _step in 0..4 {
            let cond = self.inst(id).ops[0];
            let Some(def) = self.producer(cond) else {
                return Ok(());
            };
            if def.op == Opcode::Binary && self.nonzero_binary(&def) {
                let v = integer_value(&mut self.c.body, Literal { low: 1, high: 0 })?;
                self.inst_mut(id).ops[0] = v;
                self.changed = true;
                return Ok(());
            }
            // Expose a counted loop's exit test without changing the subtraction.
            // Even with a single current reader its expression can be reused by
            // a later block. Dead code removal drops the unused difference.
            if def.op == Opcode::Binary
                && BinaryOp(def.sub) == BinaryOp::Sub
                && def.r#type.kind() == TypeKind::I64
                && cond.is(ValueKind::Temp)
                && self.uses.get(cond.index as usize) == Some(&1)
            {
                let mut test = make_instruction(Opcode::Compare, def.r#type);
                test.sub = ComparePredicate::Ne.0;
                test.ops[0] = def.ops[0];
                test.ops[1] = def.ops[1];
                test.location = def.location;
                let at = append_instruction(self.body_mut(), test)?;
                let result = append_temp(self.body_mut(), def.r#type, at)?;
                self.inst_mut(at).result = result;
                insert_after(self.body_mut(), block, *prev, at);
                *prev = at;
                self.inst_mut(id).ops[0] = Value::temp(result);
                self.grow_facts()?;
                self.uses[result as usize] = 1;
                for value in &def.ops[..2] {
                    if value.is(ValueKind::Temp) {
                        let count = &mut self.uses[value.index as usize];
                        *count = count.saturating_add(1);
                    }
                }
                self.changed = true;
                return Ok(());
            }
            // A logical not inverts the outgoing edges. Expose the original
            // value here so the next step can see through boolean conversions.
            if def.op == Opcode::Unary
                && UnaryOp(def.sub) == UnaryOp::Not
                && def.r#type.is_integer()
                && def.ops[0].is(ValueKind::Temp)
            {
                let branch = self.inst_mut(id);
                branch.ops[0] = def.ops[0];
                branch.ops.swap(1, 2);
                branch.sub = inverted_BranchPrediction(BranchPrediction(branch.sub)).0;
                self.changed = true;
                continue;
            }
            if def.op == Opcode::Copy
                && def.r#type.is_integer()
                && def.ops[0].is(ValueKind::Temp)
                && self.boolean(def.ops[0], 0)
            {
                self.inst_mut(id).ops[0] = def.ops[0];
                self.changed = true;
                continue;
            }
            if def.op == Opcode::Convert && self.test_overflow(block, prev, id, &def)? {
                return Ok(());
            }
            if def.op == Opcode::Convert
                && def.ops[0].is(ValueKind::Temp)
                && (ConvertOp(def.sub) == ConvertOp::ZExt
                    || (ConvertOp(def.sub) == ConvertOp::Trunc
                        && (self.boolean(def.ops[0], 0)
                            || ((self.c.level >= 3 || self.c.float_selects) && {
                                let orig = convert_source_type(&def);
                                let narrow_bits =
                                    super::super::lowir_types_h::integer_bits(def.r#type.kind());
                                let orig_bits =
                                    super::super::lowir_types_h::integer_bits(orig.kind());
                                orig.is_integer()
                                    && narrow_bits > 0
                                    && narrow_bits < orig_bits
                                    && (32..=64).contains(&orig_bits)
                                    && (self.possible_bits(def.ops[0], orig, 0) >> narrow_bits) == 0
                            }))))
            {
                let old = cond;
                let wide = def.ops[0];
                self.inst_mut(id).ops[0] = wide;
                if old.is(ValueKind::Temp)
                    && let Some(c) = self.uses.get_mut(old.index as usize)
                    && *c != kManyReaders
                    && *c != 0
                {
                    *c -= 1;
                }
                if wide.is(ValueKind::Temp)
                    && let Some(c) = self.uses.get_mut(wide.index as usize)
                    && *c != kManyReaders
                {
                    *c = c.wrapping_add(1);
                }
                self.changed = true;
                continue;
            }
            if def.op == Opcode::Compare
                && def.r#type.is_integer()
                && def.ops[0].is(ValueKind::Temp)
                && def.ops[1].is(ValueKind::Integer)
                && self.c.body.temps[def.ops[0].index as usize].r#type == def.r#type
            {
                let pred = ComparePredicate(def.sub);
                let rhs = self.c.body.literals[def.ops[1].index as usize];
                let bits = normalize_integer(def.r#type, rhs);
                let zero = bits.low == 0 && bits.high == 0;
                // For i1 both equality tests can use the bit directly. Only
                // the edge polarity depends on the literal and predicate.
                if (pred == ComparePredicate::Ne && zero)
                    || (self.c.level >= 3
                        && def.r#type.kind() == TypeKind::I1
                        && matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne))
                {
                    let branch = self.inst_mut(id);
                    branch.ops[0] = def.ops[0];
                    if (pred == ComparePredicate::Eq) == zero {
                        branch.ops.swap(1, 2);
                        branch.sub = inverted_BranchPrediction(BranchPrediction(branch.sub)).0;
                    }
                    self.changed = true;
                    continue;
                }
            }
            if def.op == Opcode::Binary
                && def.flags & IF_EXACT.0 != 0
                && def.ops[0].is(ValueKind::Temp)
                && def.ops[1].is(ValueKind::Integer)
                && (self.c.body.literals[def.ops[1].index as usize].low != 0
                    || self.c.body.literals[def.ops[1].index as usize].high != 0)
                && matches!(
                    BinaryOp(def.sub),
                    BinaryOp::Div | BinaryOp::UDiv | BinaryOp::Shr | BinaryOp::UShr
                )
            {
                let t = self
                    .c
                    .body
                    .temps
                    .get(def.ops[0].index as usize)
                    .must()
                    .r#type;
                if !(t.is_pointer() || (t.is_integer() && t.kind() != TypeKind::I128)) {
                    return Ok(());
                }
                self.inst_mut(id).ops[0] = def.ops[0];
                self.changed = true;
                continue;
            }
            return Ok(());
        }
        Ok(())
    }
    pub(super) fn process_phis(&mut self, block: BlockId) -> Result<(), BadAlloc> {
        if retype_copy_phis(&mut *self.c, block, &mut self.repl, &mut self.uses)? {
            self.grow_facts()?;
            self.changed = true;
        }
        if self.c.level >= 1
            && convert_matching_phis(&mut *self.c, block, &mut self.repl, &mut self.uses)?
        {
            self.changed = true;
        }
        if self.c.level >= 1
            && derive_matching_phis(&mut *self.c, block, &mut self.repl, &mut self.uses)?
        {
            self.grow_facts()?;
            self.changed = true;
        }
        let head = self.c.body.blocks.get(block as usize).must().first;
        let phis = IndexSpace::with(self.c.body.instructions.len(), |insts| {
            let instructions = insts.slice(&self.c.body.instructions);
            let mut phis = 0u32;
            let mut i = head;
            while let Some(id) = insts.next_link(i) {
                let inst = &instructions[id];
                if inst.op != Opcode::Phi {
                    break;
                }
                phis = phis.wrapping_add(1);
                i = inst.next;
            }
            phis
        });
        if phis > 1 {
            crate::compat::cpp_try!(self.phi_heads.clear_expected(phis as usize));
            self.phi_chain.clear();
        }
        let mut i = head;
        while let Some(&phi) = self.c.body.instructions.get(i as usize) {
            if phi.op != Opcode::Phi {
                break;
            }
            if self.has_replacements && phi.extra_count != 0 {
                let first = phi.extra_first as usize;
                let end = first + phi.extra_count as usize;
                if let Some(extra) = self.c.body.operands.get_mut(first..end) {
                    let repl = &mut self.repl;
                    let mut k = 1usize;
                    while k < extra.len() {
                        let operand = extra[k];
                        extra[k] = Self::resolve_replacements(repl, operand);
                        k += 2;
                    }
                }
            }
            if phis == 1 {
                break;
            }
            let signature = phi_signature(&self.c.body, &self.c.block_of, &phi);
            if let Some(chain) = self.phi_heads.find_mut(&signature) {
                let mut merged = false;
                let mut c = chain.first;
                while c != kNoId && !merged {
                    let (earlier_id, next_c) = self.phi_chain[c as usize];
                    let earlier = *self.c.body.instructions.get(earlier_id as usize).must();
                    if self
                        .repl
                        .get(earlier.result as usize)
                        .must()
                        .is(ValueKind::None)
                        && crate::compat::cpp_try!(
                            self.phi_comparison
                                .equal(&*self.c, &earlier, &phi, &self.repl)
                        )
                    {
                        Self::replace_parts(
                            &mut self.repl,
                            &mut self.readers,
                            &mut self.has_replacements,
                            &mut self.uses,
                            phi.result,
                            Value::temp(earlier.result),
                            0,
                        )?;
                        #[cfg(not(feature = "telemetry-off"))]
                        {
                            self.c.stats.reused = self.c.stats.reused.wrapping_add(1);
                        }
                        #[cfg(feature = "telemetry-off")]
                        {
                            self.c.stats.reused.pre_increment();
                        }
                        self.changed = true;
                        merged = true;
                    }
                    c = next_c;
                }
                let node = self.phi_chain.len() as u32;
                crate::compat::cpp_try!(vector::push(&mut self.phi_chain, (i, kNoId)));
                self.phi_chain[chain.last as usize].1 = node;
                chain.last = node;
            } else {
                let node = self.phi_chain.len() as u32;
                crate::compat::cpp_try!(vector::push(&mut self.phi_chain, (i, kNoId)));
                crate::compat::cpp_try!(self.phi_heads.insert(
                    &signature,
                    &Chain {
                        first: node,
                        last: node,
                    },
                ));
            }
            i = phi.next;
        }
        Ok(())
    }
}
