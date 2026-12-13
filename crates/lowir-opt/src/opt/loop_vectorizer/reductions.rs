use super::*;
impl LoopVectorizer<'_, '_> {
    pub(super) fn narrowed_outside(&mut self, v: Value, r#type: Type) -> Result<Value, BadAlloc> {
        let p = &mut *self.c.body;
        // Definitions are copied and IDs taken before appends; no reference into a
        // body vector spans growth or insertion.
        {
            let from = r!(p, temps, v.index).r#type;
            if from.kind() == r#type.kind() {
                return Ok(v);
            }
            let def = r!(p, temps, v.index).def;
            let parameter = v.index < p.parameter_count || def == kNoId;
            if !parameter {
                let extension = r!(p, instructions, def);
                if extension.op == Opcode::Convert
                    && (ConvertOp(extension.sub) == ConvertOp::SExt
                        || ConvertOp(extension.sub) == ConvertOp::ZExt)
                    && extension.ops[0].is(ValueKind::Temp)
                    && r!(p, temps, extension.ops[0].index).r#type.kind() == r#type.kind()
                {
                    return Ok(extension.ops[0]);
                }
            }
            let block = if parameter {
                self.c.cfg.rpo[0]
            } else {
                self.c.block_of[def as usize]
            };
            let mut after = if parameter { kNoId } else { def };
            while r!(
                p,
                instructions,
                if after == kNoId {
                    r!(p, blocks, block).first
                } else {
                    after
                }
            )
            .op == Opcode::Phi
            {
                let next = if after == kNoId {
                    r!(p, blocks, block).first
                } else {
                    r!(p, instructions, after).next
                };
                if after != kNoId && r!(p, instructions, next).op != Opcode::Phi {
                    break;
                }
                after = next;
            }
            let mut trunc = make_instruction(Opcode::Convert, r#type);
            trunc.sub = ConvertOp::Trunc.0;
            set_convert_source_type(&mut trunc, from);
            trunc.ops[0] = v;
            let id = crate::compat::cpp_try!(append_instruction(&mut *p, trunc));
            let result = crate::compat::cpp_try!(append_temp(&mut *p, r#type, id));
            w!(p, instructions, id).result = result;
            insert_after(&mut *p, block, after, id);
            crate::compat::cpp_try!(vector::resize(
                &mut self.c.block_of,
                p.instructions.len(),
                kNoId,
            ));
            self.c.block_of[id as usize] = block;
            Ok(Value::temp(result))
        }
    }
    pub(super) fn narrowed(
        &mut self,
        v: Value,
        r#type: Type,
        tail: &mut InstId,
    ) -> Result<Value, BadAlloc> {
        // Copied definitions and literals outlive short borrows; appends receive
        // only local instruction copies. Each body borrow ends at the next call.
        {
            if v.is(ValueKind::Integer) {
                let bits = normalize_integer(r#type, r!(self.body(), literals, v.index));
                return integer_value(self.body_mut(), bits);
            }
            if !self.in_body(v) {
                return self.narrowed_outside(v, r#type);
            }
            let p = self.body();
            let def = r!(p, instructions, r!(p, temps, v.index).def);
            let add = |this: &mut Self,
                       inst: Instruction,
                       tail: &mut InstId|
             -> Result<Value, BadAlloc> {
                let p = &mut *this.c.body;
                let id = crate::compat::cpp_try!(append_instruction(&mut *p, inst));
                let result = crate::compat::cpp_try!(append_temp(&mut *p, r#type, id));
                w!(p, instructions, id).result = result;
                insert_after(&mut *p, this.b, *tail, id);
                crate::compat::cpp_try!(vector::resize(
                    &mut this.c.block_of,
                    p.instructions.len(),
                    kNoId,
                ));
                this.c.block_of[id as usize] = this.b;
                *tail = id;
                Ok(Value::temp(result))
            };
            if def.op == Opcode::Convert {
                if lane_bytes(def.r#type) != lane_bytes(r#type)
                    && lane_bytes(convert_source_type(&def)) != lane_bytes(r#type)
                {
                    return self.narrowed(def.ops[0], r#type, tail);
                }
                if ConvertOp(def.sub) == ConvertOp::Trunc
                    && lane_bytes(def.r#type) != lane_bytes(r#type)
                {
                    return self.narrowed(def.ops[0], r#type, tail);
                }
                let source = if ConvertOp(def.sub) == ConvertOp::Trunc {
                    v
                } else {
                    def.ops[0]
                };
                if r!(p, temps, source.index).r#type.kind() == r#type.kind() {
                    return Ok(source);
                }
                let mut copy = make_instruction(Opcode::Copy, r#type);
                copy.ops[0] = source;
                return add(self, copy, tail);
            }
            let mut op = make_instruction(Opcode::Binary, r#type);
            op.sub = def.sub;
            op.location = def.location;
            op.ops[0] = crate::compat::cpp_try!(self.narrowed(def.ops[0], r#type, tail));
            op.ops[1] = crate::compat::cpp_try!(self.narrowed(def.ops[1], r#type, tail));
            add(self, op, tail)
        }
    }
    pub(super) fn narrow_arithmetic(&mut self) -> Result<(), BadAlloc> {
        // Linked lists and copied instructions are used across edits. The shared
        // view of the body is renewed after narrowing, which appends; no reference
        // spans recursive narrowing, allocation, or unlinking.
        {
            let mut changed = false;
            let mut prev = kNoId;
            let mut p = self.body();
            let mut i = r!(p, blocks, self.b).first;
            while i != kNoId {
                let inst = r!(p, instructions, i);
                if inst.op == Opcode::Call {
                    return Ok(());
                }
                if inst.op == Opcode::Convert
                    && ConvertOp(inst.sub) == ConvertOp::Trunc
                    && lane_bytes(inst.r#type) != 0
                    && lane_bytes(inst.r#type) <= 2
                    && self.in_body(inst.ops[0])
                    && r!(p, instructions, r!(p, temps, inst.ops[0].index).def).op == Opcode::Binary
                    && self.narrow_fits(inst.ops[0], inst.r#type, kNarrowDepth)
                {
                    let mut tail = prev;
                    let value =
                        crate::compat::cpp_try!(
                            self.narrowed(inst.ops[0], inst.r#type, &mut tail,)
                        );
                    let q = &mut *self.c.body;
                    {
                        let copy = &mut w!(q, instructions, i);
                        copy.op = Opcode::Copy;
                        copy.sub = 0;
                        copy.ops[0] = value;
                    }
                    prev = tail;
                    let own = Value::temp(inst.result);
                    let mut k = r!(q, instructions, i).next;
                    while k != kNoId {
                        for operand in &mut w!(q, instructions, k).ops {
                            if *operand == own {
                                *operand = value;
                            }
                        }
                        k = r!(q, instructions, k).next;
                    }
                    let mut k = r!(q, blocks, self.b).first;
                    while r!(q, instructions, k).op == Opcode::Phi {
                        let phi = r!(q, instructions, k);
                        for e in (1..phi.extra_count).step_by(2) {
                            if r!(q, operands, phi.extra_first + e - 1).index == self.b
                                && r!(q, operands, phi.extra_first + e) == own
                            {
                                w!(q, operands, phi.extra_first + e) = value;
                            }
                        }
                        k = r!(q, instructions, k).next;
                    }
                    changed = true;
                    p = self.body();
                }
                // The source for-loop overwrites prev even after assigning tail above.
                let _ = prev;
                prev = i;
                i = r!(p, instructions, i).next;
            }
            if !changed {
                return Ok(());
            }
            let p = &mut *self.c.body;
            let mut uses = Vec::new();
            crate::compat::cpp_try!(count_uses(&*p, &mut uses));
            let mut order = Vec::new();
            let mut i = r!(p, blocks, self.b).first;
            while i != kNoId {
                crate::compat::cpp_try!(vector::push(&mut order, i));
                i = r!(p, instructions, i).next;
            }
            for k in (0..order.len()).rev() {
                let inst = r!(p, instructions, order[k]);
                if inst.op == Opcode::Phi
                    || inst.result == kNoId
                    || !is_pure(&inst)
                    || uses[inst.result as usize] != 0
                {
                    continue;
                }
                let prev = previous_in_block(&*p, self.b, order[k]);
                unlink_after(&mut *p, self.b, prev, order[k]);
                crate::compat::cpp_try!(for_each_operand_const(&*p, &inst, |v| {
                    if v.is(ValueKind::Temp) {
                        uses[v.index as usize] -= 1;
                    }
                    Ok::<(), BadAlloc>(())
                }));
            }
            Ok(())
        }
    }
    pub(super) fn add_reduction(
        &mut self,
        read: TempId,
        step: &Instruction,
        start: Value,
        r#type: Type,
    ) -> Result<bool, BadAlloc> {
        let own = Value::temp(read);
        let mut update = *step;
        if step.op == Opcode::Select {
            if !r#type.is_integer() {
                return Ok(false);
            }
            let left = step.ops[1] == own;
            let right = step.ops[2] == own;
            if left == right || !self.in_body(step.ops[if left { 2 } else { 1 }]) {
                return Ok(false);
            }
            let p = self.body();
            update = r!(
                p,
                instructions,
                r!(p, temps, step.ops[if left { 2 } else { 1 }].index).def
            );
        }
        if update.op != Opcode::Binary || update.r#type != r#type {
            return Ok(false);
        }
        let op = BinaryOp(update.sub);
        let left = update.ops[0] == own;
        let right = update.ops[1] == own;
        let ordered = r#type.is_float();
        let commutes = op == BinaryOp::Add
            || (ordered && op == BinaryOp::Mul)
            || (!ordered && (op == BinaryOp::And || op == BinaryOp::Or || op == BinaryOp::Xor));
        if left == right
            || (right && !commutes)
            || (!commutes && op != BinaryOp::Sub)
            || lane_bytes(r#type) == 0
        {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::push(
            &mut self.reductions,
            Reduction {
                phi: read,
                next: step.result,
                start,
                operand: update.ops[if left { 1 } else { 0 }],
                op,
                r#type,
                ordered,
                next_sum: Value::none(),
                cell: Value::none(),
                store: kNoId,
                load: kNoId,
                conditional: step.op == Opcode::Select,
            },
        ));
        Ok(true)
    }
    pub(super) fn extends_counter(
        &self,
        step: &Instruction,
        start: Value,
        r#type: Type,
        by: &mut i64,
    ) -> bool {
        let p = self.body();
        {
            if ConvertOp(step.sub) != ConvertOp::SExt
                || r#type.kind() != TypeKind::I64
                || !self.in_body(step.ops[0])
            {
                return false;
            }
            let add = r!(p, instructions, r!(p, temps, step.ops[0].index).def);
            if add.op != Opcode::Binary
                || BinaryOp(add.sub) != BinaryOp::Add
                || add.r#type.kind() != TypeKind::I32
                || add.flags & IF_NO_WRAP.0 == 0
                || !add.ops[1].is(ValueKind::Integer)
                || !self.in_body(add.ops[0])
            {
                return false;
            }
            let counter = r!(p, instructions, r!(p, temps, add.ops[0].index).def);
            if counter.op != Opcode::Phi
                || counter.extra_count != 4
                || phi_incoming(p, &counter, self.b) != step.ops[0]
            {
                return false;
            }
            let entry = if r!(p, operands, counter.extra_first).index == self.b {
                3
            } else {
                1
            };
            let from = r!(p, operands, counter.extra_first + entry);
            *by = r!(p, literals, add.ops[1].index).low as i32 as i64;
            if start.is(ValueKind::Integer) && from.is(ValueKind::Integer) {
                return r!(p, literals, start.index).low as i64
                    == r!(p, literals, from.index).low as i32 as i64;
            }
            if !start.is(ValueKind::Temp)
                || start.index < p.parameter_count
                || r!(p, temps, start.index).def == kNoId
            {
                return false;
            }
            let wider = r!(p, instructions, r!(p, temps, start.index).def);
            wider.op == Opcode::Convert
                && ConvertOp(wider.sub) == ConvertOp::SExt
                && wider.ops[0] == from
        }
    }
    pub(super) fn read_phis(&mut self) -> Result<bool, BadAlloc> {
        self.inductions.clear();
        self.reductions.clear();
        {
            let mut i = r!(self.body(), blocks, self.b).first;
            while i != kNoId {
                let phi = r!(self.body(), instructions, i);
                if phi.op != Opcode::Phi {
                    break;
                }
                if phi.extra_count != 4 {
                    return Ok(false);
                }
                let entry = if r!(self.body(), operands, phi.extra_first).index == self.b {
                    r!(self.body(), operands, phi.extra_first + 2).index
                } else {
                    r!(self.body(), operands, phi.extra_first).index
                };
                let start = phi_incoming(self.body(), &phi, entry);
                let next = phi_incoming(self.body(), &phi, self.b);
                if !next.is(ValueKind::Temp) || !self.in_body(next) {
                    return Ok(false);
                }
                let step = r!(
                    self.c.body,
                    instructions,
                    r!(self.body(), temps, next.index).def
                );
                let own = Value::temp(phi.result);
                if step.op == Opcode::Index
                    && step.ops[0] == own
                    && step.ops[1].is(ValueKind::Integer)
                {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.inductions,
                        Induction {
                            phi: phi.result,
                            next: next.index,
                            start,
                            step: (r!(self.c.body, literals, step.ops[1].index).low as i64)
                                .wrapping_mul(storage_bytes(step.r#type) as i64),
                            r#type: phi.r#type,
                            no_wrap: true,
                        },
                    ));
                    i = r!(self.body(), instructions, i).next;
                    continue;
                }
                let mut by = 0;
                if step.op == Opcode::Convert
                    && self.extends_counter(&step, start, phi.r#type, &mut by)
                {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.inductions,
                        Induction {
                            phi: phi.result,
                            next: next.index,
                            start,
                            step: by,
                            r#type: phi.r#type,
                            no_wrap: true,
                        },
                    ));
                    i = r!(self.body(), instructions, i).next;
                    continue;
                }
                if step.op == Opcode::Select {
                    if !self.add_reduction(phi.result, &step, start, phi.r#type)? {
                        return Ok(false);
                    }
                    i = r!(self.body(), instructions, i).next;
                    continue;
                }
                if step.op != Opcode::Binary {
                    return Ok(false);
                }
                let op = BinaryOp(step.sub);
                let left = step.ops[0] == own;
                let right = step.ops[1] == own;
                if left
                    && !right
                    && (op == BinaryOp::Add || op == BinaryOp::Sub)
                    && step.ops[1].is(ValueKind::Integer)
                    && matches!(
                        phi.r#type.kind(),
                        TypeKind::I32 | TypeKind::U32 | TypeKind::I64
                    )
                {
                    let by = r!(self.body(), literals, step.ops[1].index).low as i64;
                    crate::compat::cpp_try!(vector::push(
                        &mut self.inductions,
                        Induction {
                            phi: phi.result,
                            next: next.index,
                            start,
                            step: if op == BinaryOp::Add {
                                by
                            } else {
                                by.wrapping_neg()
                            },
                            r#type: phi.r#type,
                            no_wrap: step.flags & IF_NO_WRAP.0 != 0
                                || phi.r#type.kind() == TypeKind::I64,
                        },
                    ));
                } else if !crate::compat::cpp_try!(
                    self.add_reduction(phi.result, &step, start, phi.r#type)
                ) {
                    return Ok(false);
                }
                i = r!(self.body(), instructions, i).next;
            }
            Ok(!self.inductions.is_empty())
        }
    }
    pub(super) fn read_exit(&mut self) -> Result<bool, BadAlloc> {
        {
            let term = r!(
                self.c.body,
                instructions,
                r!(self.body(), blocks, self.b).last
            );
            if term.op != Opcode::Branch {
                return Ok(false);
            }
            let stays_on_true = term.ops[1].index == self.b;
            if stays_on_true == (term.ops[2].index == self.b) {
                return Ok(false);
            }
            let mut tested = term.ops[0];
            let mut bound = crate::compat::cpp_try!(self.literal(0));
            let mut predicate = ComparePredicate::Ne;
            if self.in_body(tested) {
                let def = r!(
                    self.c.body,
                    instructions,
                    r!(self.body(), temps, tested.index).def
                );
                if def.op == Opcode::Compare {
                    predicate = ComparePredicate(def.sub);
                    tested = def.ops[0];
                    bound = def.ops[1];
                }
            }
            if !stays_on_true {
                predicate = negated(predicate);
            }
            let counter = |v: Value, index: &mut u32, next: &mut bool| {
                for (k, iv) in self.inductions.iter().enumerate() {
                    if v.is(ValueKind::Temp) && (v.index == iv.phi || v.index == iv.next) {
                        *index = k as u32;
                        *next = v.index == iv.next;
                        return true;
                    }
                }
                false
            };
            let mut next = false;
            if !counter(tested, &mut self.counter, &mut next) {
                std::mem::swap(&mut tested, &mut bound);
                predicate = swapped_operands(predicate);
                if !counter(tested, &mut self.counter, &mut next) {
                    return Ok(false);
                }
            }
            if self.in_body(bound) {
                return Ok(false);
            }
            let iv = self.inductions[self.counter as usize];
            let d = iv.step;
            if d == 0 {
                return Ok(false);
            }
            let up = d > 0;
            let mut add = if next { 0 } else { d };
            match predicate {
                ComparePredicate::Lt | ComparePredicate::Ult => {
                    if !up {
                        return Ok(false);
                    }
                }
                ComparePredicate::Gt | ComparePredicate::Ugt => {
                    if up {
                        return Ok(false);
                    }
                }
                ComparePredicate::Le | ComparePredicate::Ule => {
                    if !up {
                        return Ok(false);
                    }
                    add = add.wrapping_add(1);
                }
                ComparePredicate::Ge | ComparePredicate::Uge => {
                    if up {
                        return Ok(false);
                    }
                    add = add.wrapping_sub(1);
                }
                ComparePredicate::Ne => {
                    if !iv.r#type.is_pointer() && d != 1 && d != -1 {
                        return Ok(false);
                    }
                }
                _ => return Ok(false),
            }
            self.bound = bound;
            self.bound_add = add;
            self.unsigned_counter = iv.r#type.is_pointer()
                || matches!(
                    predicate,
                    ComparePredicate::Ult
                        | ComparePredicate::Ule
                        | ComparePredicate::Ugt
                        | ComparePredicate::Uge
                );
            Ok(true)
        }
    }
    pub(super) fn read_code(&mut self) -> Result<bool, BadAlloc> {
        self.code.clear();
        let p = &*self.c.body;
        {
            let last = r!(p, blocks, self.b).last;
            let mut i = r!(p, blocks, self.b).first;
            while i != kNoId && i != last {
                let inst = r!(p, instructions, i);
                if inst.op != Opcode::Phi {
                    if self.code.len() == kExpandedBodyInstructions
                        || inst.r#type.is_vector()
                        || inst.r#type.is_object()
                    {
                        return Ok(false);
                    }
                    if self.code.len() == kBodyInstructions {
                        let mut distance = 0;
                        if !is_aarch64(self.c.program().target)
                            || self.inductions[self.counter as usize].step != 1
                            || !self.literal_distance(&mut distance)
                            || !(16..=64).contains(&distance)
                        {
                            return Ok(false);
                        }
                    }
                    match inst.op {
                        Opcode::Load | Opcode::Store => {
                            if inst.flags & IF_VOLATILE.0 != 0 {
                                return Ok(false);
                            }
                        }
                        Opcode::Binary
                        | Opcode::Unary
                        | Opcode::Compare
                        | Opcode::Select
                        | Opcode::Convert
                        | Opcode::Copy
                        | Opcode::Index => {}
                        _ => return Ok(false),
                    }
                    crate::compat::cpp_try!(vector::push(&mut self.code, i));
                }
                i = r!(p, instructions, i).next;
            }
            Ok(!self.code.is_empty())
        }
    }
    pub(super) fn fixed_address(&self, v: Value) -> bool {
        if !self.in_body(v) {
            return true;
        }
        let p = self.body();
        {
            let field = r!(p, instructions, r!(p, temps, v.index).def);
            field.op == Opcode::Index
                && !self.in_body(field.ops[0])
                && field.ops[1].is(ValueKind::Integer)
        }
    }
    pub(super) fn word_product(
        &self,
        v: Value,
        loads: &mut [InstId; 2],
        inner: &mut [InstId; 3],
    ) -> bool {
        if !self.in_body(v) {
            return false;
        }
        let p = self.body();
        {
            inner[0] = r!(p, temps, v.index).def;
            let product = r!(p, instructions, inner[0]);
            if product.op != Opcode::Binary
                || BinaryOp(product.sub) != BinaryOp::Mul
                || !product.r#type.is_integer()
                || lane_bytes(product.r#type) != 4
            {
                return false;
            }
            for k in 0..2 {
                if !self.in_body(product.ops[k]) {
                    return false;
                }
                inner[1 + k] = r!(p, temps, product.ops[k].index).def;
                let extension = r!(p, instructions, inner[1 + k]);
                if extension.op != Opcode::Convert
                    || ConvertOp(extension.sub) != ConvertOp::SExt
                    || convert_source_type(&extension).kind() != TypeKind::I16
                    || lane_bytes(extension.r#type) != 4
                    || !self.in_body(extension.ops[0])
                {
                    return false;
                }
                loads[k] = r!(p, temps, extension.ops[0].index).def;
                let load = r!(p, instructions, loads[k]);
                if load.op != Opcode::Load || load.r#type.kind() != TypeKind::I16 {
                    return false;
                }
            }
            true
        }
    }
    pub(super) fn next_word(&self, low: InstId, high: InstId) -> bool {
        let (mut a, mut b) = (Linear::default(), Linear::default());
        let (mut a_base, mut b_base, mut a_object, mut b_object) =
            (Value::none(), Value::none(), Value::none(), Value::none());
        let p = self.body();
        {
            self.address(
                r!(p, instructions, low).ops[0],
                &mut a,
                &mut a_base,
                &mut a_object,
            ) && self.address(
                r!(p, instructions, high).ops[0],
                &mut b,
                &mut b_base,
                &mut b_object,
            ) && a_base == b_base
                && a.term == b.term
                && a.term_scale == b.term_scale
                && a.scale == 4
                && b.scale == 4
                && b.offset == a.offset + 2
        }
    }
    pub(super) fn read_pair_sums(&mut self) -> Result<(), BadAlloc> {
        self.pair_sums.clear();
        let p = &*self.c.body;
        {
            for k in 0..self.code.len() {
                let id = self.code[k];
                let add = r!(p, instructions, id);
                let mut loads = [[kNoId; 2]; 2];
                let mut inner = [[kNoId; 3]; 2];
                if add.op != Opcode::Binary
                    || BinaryOp(add.sub) != BinaryOp::Add
                    || !add.r#type.is_integer()
                    || lane_bytes(add.r#type) != 4
                    || !self.word_product(add.ops[0], &mut loads[0], &mut inner[0])
                    || !self.word_product(add.ops[1], &mut loads[1], &mut inner[1])
                {
                    continue;
                }
                let mut sum = PairSum {
                    add: id,
                    first: [kNoId; 2],
                    second: [kNoId; 2],
                    live: false,
                };
                for low in 0..2 {
                    if sum.first[0] != kNoId {
                        break;
                    }
                    for crossed in 0..2 {
                        if sum.first[0] != kNoId {
                            break;
                        }
                        let a = loads[low];
                        let b = loads[1 - low];
                        if self.next_word(a[0], b[crossed]) && self.next_word(a[1], b[1 - crossed])
                        {
                            sum = PairSum {
                                add: id,
                                first: [a[0], a[1]],
                                second: [b[crossed], b[1 - crossed]],
                                live: false,
                            };
                        }
                    }
                }
                if sum.first[0] == kNoId {
                    continue;
                }
                let mut own = true;
                let mut i = r!(p, blocks, self.b).first;
                while i != kNoId && own {
                    let reader = r!(p, instructions, i);
                    let part = i == id
                        || i == inner[0][0]
                        || i == inner[0][1]
                        || i == inner[0][2]
                        || i == inner[1][0]
                        || i == inner[1][1]
                        || i == inner[1][2];
                    for_each_operand_const(p, &reader, |v| -> Result<(), BadAlloc> {
                        if part || !self.in_body(*v) {
                            return Ok(());
                        }
                        let def = r!(p, temps, v.index).def;
                        for k in 0..2 {
                            own = own
                                && def != inner[k][0]
                                && def != inner[k][1]
                                && def != inner[k][2]
                                && def != loads[k][0]
                                && def != loads[k][1];
                        }
                        Ok(())
                    })?;
                    i = r!(p, instructions, i).next;
                }
                if own {
                    vector::push(&mut self.pair_sums, sum)?;
                }
            }
        }
        Ok(())
    }
    pub(super) fn pair_sum(&self, id: InstId, role: &mut u32) -> Option<PairSum> {
        for sum in &self.pair_sums {
            if !sum.live {
                continue;
            }
            *role = if id == sum.add {
                0
            } else if id == sum.first[0] || id == sum.first[1] {
                1
            } else {
                2
            };
            if *role != 2 || id == sum.second[0] || id == sum.second[1] {
                return Some(*sum);
            }
        }
        None
    }
    pub(super) fn read_cells(&mut self) -> Result<(), BadAlloc> {
        {
            let mut i = 0;
            while i < self.code.len() {
                let write = r!(self.body(), instructions, self.code[i]);
                let mut removed = false;
                if write.op == Opcode::Store && self.fixed_address(write.ops[1]) {
                    for r in &mut self.reductions {
                        if r.store == kNoId && write.ops[0] == Value::temp(r.next) {
                            r.cell = write.ops[1];
                            r.store = self.code[i];
                            self.code.remove(i);
                            removed = true;
                            break;
                        }
                    }
                }
                if !removed {
                    i += 1;
                }
            }
            let mut i = 0;
            while i < self.code.len() {
                let read = r!(self.body(), instructions, self.code[i]);
                if read.op != Opcode::Load
                    || lane_bytes(read.r#type) == 0
                    || !self.fixed_address(read.ops[0])
                {
                    i += 1;
                    continue;
                }
                let cell = read.ops[0];
                let mut removed = false;
                for j in i + 1..self.code.len() {
                    let write = r!(self.body(), instructions, self.code[j]);
                    if write.op != Opcode::Store || write.ops[1] != cell {
                        continue;
                    }
                    if write.r#type.kind() != read.r#type.kind() || !self.in_body(write.ops[0]) {
                        break;
                    }
                    let step = r!(
                        self.c.body,
                        instructions,
                        r!(self.body(), temps, write.ops[0].index).def
                    );
                    if step.op != Opcode::Binary
                        || !crate::compat::cpp_try!(self.add_reduction(
                            read.result,
                            &step,
                            Value::none(),
                            read.r#type,
                        ))
                    {
                        break;
                    }
                    let r = self.reductions.last_mut().unwrap();
                    r.cell = cell;
                    r.store = self.code[j];
                    r.load = self.code[i];
                    self.code.remove(j);
                    self.code.remove(i);
                    removed = true;
                    break;
                }
                if !removed {
                    i += 1;
                }
            }
            Ok(())
        }
    }
    pub(super) fn count_modulo(&self, mut v: Value, modulus: &mut i64, first: &mut i64) -> bool {
        let p = self.body();
        {
            for _depth in 0..4 {
                if !self.in_body(v) {
                    break;
                }
                let def = r!(p, instructions, r!(p, temps, v.index).def);
                if !def.r#type.is_integer() {
                    return false;
                }
                let conversion = ConvertOp(def.sub);
                if def.op == Opcode::Copy
                    || (def.op == Opcode::Convert
                        && matches!(
                            conversion,
                            ConvertOp::ZExt | ConvertOp::SExt | ConvertOp::Trunc
                        ))
                {
                    v = def.ops[0];
                    continue;
                }
                if def.op != Opcode::Binary || !def.ops[1].is(ValueKind::Integer) {
                    return false;
                }
                let op = BinaryOp(def.sub);
                let k = r!(p, literals, def.ops[1].index).low as i64;
                if op == BinaryOp::And && k > 0 && (k & k.wrapping_add(1)) == 0 {
                    *modulus = k.wrapping_add(1);
                } else if (op == BinaryOp::UMod || op == BinaryOp::Mod) && k > 1 {
                    *modulus = k;
                } else {
                    return false;
                }
                let mut count = Linear::default();
                if *modulus > kCellModulus
                    || !self.integer_term(def.ops[0], &mut count, 1, 8)
                    || count.scale != 1
                    || count.term_scale != 0
                    || count.offset < 0
                {
                    return false;
                }
                *first = count.offset % *modulus;
                return true;
            }
        }
        false
    }
    pub(super) fn read_lane_cells(&mut self) -> Result<(), BadAlloc> {
        self.lane_cells.clear();
        let p = &*self.c.body;
        {
            let mut i = 0;
            while i < self.code.len() {
                let read = r!(p, instructions, self.code[i]);
                if read.op != Opcode::Load
                    || lane_bytes(read.r#type) == 0
                    || !self.in_body(read.ops[0])
                {
                    i += 1;
                    continue;
                }
                let at = read.ops[0];
                let element = r!(p, instructions, r!(p, temps, at.index).def);
                let (mut modulus, mut first) = (0, 0);
                if element.op != Opcode::Index
                    || self.in_body(element.ops[0])
                    || storage_bytes(element.r#type) != lane_bytes(read.r#type) as u64
                    || !self.count_modulo(element.ops[1], &mut modulus, &mut first)
                {
                    i += 1;
                    continue;
                }
                let mut removed = false;
                for j in i + 1..self.code.len() {
                    let write = r!(p, instructions, self.code[j]);
                    if write.op != Opcode::Store || write.ops[1] != at {
                        continue;
                    }
                    if write.r#type.kind() == read.r#type.kind() && self.in_body(write.ops[0]) {
                        vector::push(
                            &mut self.lane_cells,
                            LaneCell {
                                load: self.code[i],
                                store: self.code[j],
                                value: read.result,
                                next: write.ops[0].index,
                                base: element.ops[0],
                                r#type: read.r#type,
                                modulus,
                                first,
                            },
                        )?;
                        self.code.remove(j);
                        self.code.remove(i);
                        removed = true;
                    }
                    break;
                }
                if !removed {
                    i += 1;
                }
            }
        }
        Ok(())
    }
    pub(super) fn lane_cells_apart(&mut self) -> Result<bool, BadAlloc> {
        if self.lane_cells.is_empty() {
            return Ok(true);
        }
        if self.backward {
            return Ok(false);
        }
        let p = self.body();
        {
            let escaped = escaped_slots(p, true)?;
            for k in 0..self.lane_cells.len() {
                let cell = self.lane_cells[k];
                let object = locate(p, cell.base).root;
                if !object.is(ValueKind::Slot)
                    || escaped[object.index as usize] != 0
                    || self.in_scalar[cell.value as usize] != 0
                    || self.in_scalar[cell.next as usize] != 0
                {
                    return Ok(false);
                }
                for a in &self.accesses {
                    if a.object == object {
                        return Ok(false);
                    }
                }
                for j in 0..k {
                    if locate(p, self.lane_cells[j].base).root == object {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }
    pub(super) fn lane_cells_fit(&mut self) -> bool {
        let lanes = self.lanes as i64;
        self.copies = 1;
        for cell in &self.lane_cells {
            if cell.modulus % lanes != 0
                || cell.first % lanes != 0
                || cell.modulus / lanes > kCellGroups
            {
                return false;
            }
            self.copies = self.copies.max(cell.modulus / lanes);
        }
        for cell in &self.lane_cells {
            if self.copies % (cell.modulus / lanes) != 0 {
                return false;
            }
        }
        true
    }
    // Rust selects the disjoint member instead of borrowing a member through self.
    pub(super) fn mark(&mut self, v: Value, wide: bool) {
        if self.in_body(v) {
            let marks = if wide {
                &mut self.in_wide
            } else {
                &mut self.in_scalar
            };
            marks[v.index as usize] = 1;
        }
    }
    pub(super) fn limit(&self, v: Value, out: &mut Limit) -> bool {
        if !self.in_body(v) {
            return false;
        }
        let p = self.body();
        {
            let pick = r!(p, instructions, r!(p, temps, v.index).def);
            if pick.op != Opcode::Select || !self.in_body(pick.ops[0]) {
                return false;
            }
            let test = r!(p, instructions, r!(p, temps, pick.ops[0].index).def);
            let word = |ty: Type| ty.kind() == TypeKind::I32 || ty.kind() == TypeKind::I16;
            let value = |literal: Value, ty: Type| {
                let bits = r!(p, literals, literal.index).low;
                if ty.kind() == TypeKind::I16 {
                    bits as i16 as i64
                } else {
                    bits as i32 as i64
                }
            };
            if test.op != Opcode::Compare
                || !test.ops[1].is(ValueKind::Integer)
                || !word(test.r#type)
                || !word(pick.r#type)
            {
                return false;
            }
            let literal_taken = pick.ops[1].is(ValueKind::Integer);
            let literal = pick.ops[if literal_taken { 1 } else { 2 }];
            out.kept = pick.ops[if literal_taken { 2 } else { 1 }];
            out.tested = test.ops[0];
            if !literal.is(ValueKind::Integer)
                || !out.kept.is(ValueKind::Temp)
                || value(literal, pick.r#type) != value(test.ops[1], test.r#type)
            {
                return false;
            }
            match ComparePredicate(test.sub) {
                ComparePredicate::Lt | ComparePredicate::Le => out.upper = !literal_taken,
                ComparePredicate::Gt | ComparePredicate::Ge => out.upper = literal_taken,
                _ => return false,
            }
            out.bound = value(literal, pick.r#type);
            true
        }
    }
    pub(super) fn tests(&self, tested: Value, kept: Value) -> bool {
        if tested == kept {
            return true;
        }
        if !self.in_body(kept) {
            return false;
        }
        let p = self.body();
        {
            let def = r!(p, instructions, r!(p, temps, kept.index).def);
            def.op == Opcode::Convert
                && ConvertOp(def.sub) == ConvertOp::SExt
                && convert_source_type(&def).kind() == TypeKind::I16
                && def.ops[0] == tested
        }
    }
    pub(super) fn packed_source(
        &self,
        inst: &Instruction,
        from: &mut u32,
        to_unsigned: &mut bool,
    ) -> Value {
        if inst.op != Opcode::Convert || ConvertOp(inst.sub) != ConvertOp::Trunc {
            return Value::none();
        }
        *from = lane_bytes(convert_source_type(inst));
        let to = lane_bytes(inst.r#type);
        let (mut outer, mut inner) = (Limit::default(), Limit::default());
        if (*from != 4 && *from != 2)
            || to == 0
            || to >= *from
            || !self.limit(inst.ops[0], &mut outer)
            || !self.limit(outer.kept, &mut inner)
            || outer.upper == inner.upper
            || !self.tests(inner.tested, inner.kept)
            || (!self.tests(outer.tested, outer.kept) && !self.tests(outer.tested, inner.kept))
        {
            return Value::none();
        }
        let p = self.body();
        {
            if lane_bytes(r!(p, temps, inst.ops[0].index).r#type) != *from
                || lane_bytes(r!(p, temps, outer.kept.index).r#type) != *from
                || lane_bytes(r!(p, temps, inner.kept.index).r#type) != *from
            {
                return Value::none();
            }
            let low = if outer.upper {
                inner.bound
            } else {
                outer.bound
            };
            let high = if outer.upper {
                outer.bound
            } else {
                inner.bound
            };
            *to_unsigned = to == 1 && low == 0 && high == 255;
            let to_signed = if to == 1 {
                low == -128 && high == 127
            } else {
                low == -32768 && high == 32767
            };
            if !*to_unsigned && !to_signed {
                return Value::none();
            }
            if *from == 4 && to == 1 && self.in_body(inner.kept) {
                let def = r!(p, instructions, r!(p, temps, inner.kept.index).def);
                if def.op == Opcode::Convert
                    && ConvertOp(def.sub) == ConvertOp::SExt
                    && convert_source_type(&def).kind() == TypeKind::I16
                    && def.ops[0].is(ValueKind::Temp)
                {
                    *from = 2;
                    return def.ops[0];
                }
            }
        }
        inner.kept
    }
    pub(super) fn mark_uses(&mut self) -> Result<(), BadAlloc> {
        {
            crate::compat::cpp_try!(vector::assign(
                &mut self.in_scalar,
                self.c.body.temps.len(),
                0,
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut self.in_wide,
                self.c.body.temps.len(),
                0,
            ));
            for k in 0..self.reductions.len() {
                let r = self.reductions[k];
                self.in_wide[r.next as usize] = 1;
                if r.store != kNoId {
                    self.mark(r.cell, false);
                }
            }
            for cell in &self.lane_cells {
                self.in_wide[cell.next as usize] = 1;
            }
            for at in (0..self.code.len()).rev() {
                let inst = r!(self.body(), instructions, self.code[at]);
                if inst.op == Opcode::Store {
                    self.mark(inst.ops[0], true);
                    self.mark(inst.ops[1], false);
                    continue;
                }
                if inst.op == Opcode::Load {
                    let mut role = 0;
                    if self.pair_sum(self.code[at], &mut role).is_none()
                        || role == 1
                        || self.in_scalar[inst.result as usize] != 0
                    {
                        self.mark(inst.ops[0], false);
                    }
                    continue;
                }
                if inst.result == kNoId {
                    continue;
                }
                let mut pairs = false;
                for sum in &mut self.pair_sums {
                    if sum.add == self.code[at] {
                        sum.live = self.in_wide[inst.result as usize] != 0
                            && self.in_scalar[inst.result as usize] == 0;
                        pairs = sum.live;
                    }
                }
                let (mut to_unsigned, mut from) = (false, 0);
                let packed = if self.in_wide[inst.result as usize] != 0 {
                    self.packed_source(&inst, &mut from, &mut to_unsigned)
                } else {
                    Value::none()
                };
                if !packed.is(ValueKind::None) {
                    self.mark(packed, true);
                }
                for v in inst.ops {
                    if self.in_wide[inst.result as usize] != 0
                        && packed.is(ValueKind::None)
                        && !pairs
                    {
                        self.mark(v, true);
                    }
                    if self.in_scalar[inst.result as usize] != 0 {
                        self.mark(v, false);
                    }
                }
            }
            Ok(())
        }
    }
    pub(super) fn integer_term(&self, v: Value, out: &mut Linear, factor: i64, depth: u32) -> bool {
        if depth == 0 {
            return false;
        }
        let p = self.body();
        {
            if v.is(ValueKind::Integer) {
                out.offset = out
                    .offset
                    .wrapping_add((r!(p, literals, v.index).low as i64).wrapping_mul(factor));
                return true;
            }
            if !self.in_body(v) {
                if out.term.is(ValueKind::None) {
                    out.term = v;
                } else if out.term != v {
                    return false;
                }
                out.term_scale = out.term_scale.wrapping_add(factor);
                return true;
            }
            let def = r!(p, instructions, r!(p, temps, v.index).def);
            let no_wrap = def.flags & IF_NO_WRAP.0 != 0 || lane_bytes(def.r#type) == 8;
            match def.op {
                Opcode::Phi => {
                    for (k, iv) in self.inductions.iter().enumerate() {
                        if iv.phi == v.index
                            && !iv.r#type.is_pointer()
                            && (iv.no_wrap || k == self.counter as usize)
                        {
                            out.scale = out.scale.wrapping_add(iv.step.wrapping_mul(factor));
                            return self.integer_term(iv.start, out, factor, depth - 1);
                        }
                    }
                    false
                }
                Opcode::Binary => {
                    let op = BinaryOp(def.sub);
                    if !no_wrap {
                        return false;
                    }
                    if op == BinaryOp::Add {
                        return self.integer_term(def.ops[0], out, factor, depth - 1)
                            && self.integer_term(def.ops[1], out, factor, depth - 1);
                    }
                    if op == BinaryOp::Sub {
                        return self.integer_term(def.ops[0], out, factor, depth - 1)
                            && self.integer_term(
                                def.ops[1],
                                out,
                                factor.wrapping_neg(),
                                depth - 1,
                            );
                    }
                    if op == BinaryOp::Mul && def.ops[1].is(ValueKind::Integer) {
                        return self.integer_term(
                            def.ops[0],
                            out,
                            factor.wrapping_mul(r!(p, literals, def.ops[1].index).low as i64),
                            depth - 1,
                        );
                    }
                    if op == BinaryOp::Shl && def.ops[1].is(ValueKind::Integer) {
                        return self.integer_term(
                            def.ops[0],
                            out,
                            factor.wrapping_shl(r!(p, literals, def.ops[1].index).low as u32),
                            depth - 1,
                        );
                    }
                    false
                }
                Opcode::Convert => {
                    let op = ConvertOp(def.sub);
                    let from = convert_source_type(&def).kind();
                    if op == ConvertOp::SExt
                        || (op == ConvertOp::ZExt
                            && (from == TypeKind::U32 || from == TypeKind::U16))
                    {
                        return self.integer_term(def.ops[0], out, factor, depth - 1);
                    }
                    false
                }
                Opcode::Copy => {
                    def.r#type.is_integer() && self.integer_term(def.ops[0], out, factor, depth - 1)
                }
                _ => false,
            }
        }
    }
    pub(super) fn address(
        &self,
        mut v: Value,
        out: &mut Linear,
        base: &mut Value,
        object: &mut Value,
    ) -> bool {
        let p = self.body();
        {
            'steps: for _ in 0..8 {
                if !self.in_body(v) {
                    let located = locate(p, v);
                    *object = located.root;
                    *base = if located.known { located.root } else { v };
                    if located.known {
                        out.offset = out.offset.wrapping_add(located.offset);
                    }
                    return true;
                }
                let def = r!(p, instructions, r!(p, temps, v.index).def);
                if def.op == Opcode::Phi {
                    for iv in &self.inductions {
                        if iv.phi == v.index && iv.r#type.is_pointer() {
                            out.scale = out.scale.wrapping_add(iv.step);
                            v = iv.start;
                            continue 'steps;
                        }
                    }
                    return false;
                }
                if def.op == Opcode::Copy && def.r#type.is_pointer() {
                    v = def.ops[0];
                } else if def.op == Opcode::Index {
                    if !self.integer_term(def.ops[1], out, storage_bytes(def.r#type) as i64, 8) {
                        return false;
                    }
                    v = def.ops[0];
                } else {
                    return false;
                }
            }
            false
        }
    }
    pub(super) fn read_accesses(&mut self) -> Result<bool, BadAlloc> {
        self.accesses.clear();
        self.fixed_reads.clear();
        self.backward = false;
        let p = &*self.c.body;
        {
            for k in 0..self.code.len() {
                let id = self.code[k];
                let inst = r!(p, instructions, id);
                if inst.op != Opcode::Load && inst.op != Opcode::Store {
                    continue;
                }
                let mut role = 0;
                let mut a = Access {
                    inst: id,
                    r#type: inst.r#type,
                    store: inst.op == Opcode::Store,
                    typed: inst.flags & IF_TYPED.0 != 0,
                    at: Linear::default(),
                    base: Value::none(),
                    object: Value::none(),
                    group: 0,
                    pair: self.pair_sum(id, &mut role).is_some(),
                };
                if !self.address(
                    inst.ops[usize::from(a.store)],
                    &mut a.at,
                    &mut a.base,
                    &mut a.object,
                ) {
                    return Ok(false);
                }
                if a.pair {
                    if !self.accesses.is_empty() && self.backward {
                        return Ok(false);
                    }
                    vector::push(&mut self.accesses, a)?;
                    continue;
                }
                let bytes = lane_bytes(inst.r#type) as i64;
                if !a.store && bytes != 0 && a.at.scale == 0 && self.fixed_address(inst.ops[0]) {
                    vector::push(&mut self.fixed_reads, self.accesses.len() as u32)?;
                    vector::push(&mut self.accesses, a)?;
                    continue;
                }
                if bytes == 0
                    || (a.at.scale != bytes && a.at.scale != -bytes)
                    || (!self.accesses.is_empty() && (a.at.scale < 0) != self.backward)
                {
                    return Ok(false);
                }
                self.backward = a.at.scale < 0;
                a.at.scale = bytes;
                crate::compat::cpp_try!(vector::push(&mut self.accesses, a));
            }
            for k in 0..self.reductions.len() {
                let r = self.reductions[k];
                if r.store != kNoId {
                    let flags = r!(p, instructions, r.store).flags
                        & if r.load != kNoId {
                            r!(p, instructions, r.load).flags
                        } else {
                            IF_TYPED.0
                        };
                    let mut a = Access {
                        inst: r.store,
                        r#type: r.r#type,
                        store: true,
                        typed: flags & IF_TYPED.0 != 0,
                        at: Linear::default(),
                        base: Value::none(),
                        object: Value::none(),
                        group: 0,
                        pair: false,
                    };
                    if !self.address(r.cell, &mut a.at, &mut a.base, &mut a.object) {
                        return Ok(false);
                    }
                    a.at = Linear::default();
                    a.base = r.cell;
                    crate::compat::cpp_try!(vector::push(&mut self.accesses, a));
                }
                let mut reads = 0u32;
                let mut update_reads = 0u32;
                let mut update = Value::none();
                if r.conditional {
                    let select = r!(p, instructions, r!(p, temps, r.next).def);
                    update = select.ops[if select.ops[1] == Value::temp(r.phi) {
                        2
                    } else {
                        1
                    }];
                }
                for &id in &self.code {
                    let inst = r!(p, instructions, id);
                    if inst.op == Opcode::Copy
                        && self.in_wide[inst.result as usize] == 0
                        && self.in_scalar[inst.result as usize] == 0
                    {
                        continue;
                    }
                    for v in inst.ops {
                        reads += u32::from(
                            v.is(ValueKind::Temp) && (v.index == r.phi || v.index == r.next),
                        );
                        update_reads += u32::from(r.conditional && v == update);
                    }
                }
                if reads != if r.conditional { 2 } else { 1 }
                    || (r.conditional && update_reads != 1)
                    || r!(p, instructions, r!(p, blocks, self.b).last).ops[0] == Value::temp(r.next)
                {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    }
    pub(super) fn halves(&self, inst: &Instruction, shift: &mut u32) -> bool {
        if inst.op != Opcode::Binary
            || BinaryOp(inst.sub) != BinaryOp::Div
            || inst.r#type.kind() != TypeKind::I32
            || !inst.ops[1].is(ValueKind::Integer)
        {
            return false;
        }
        let p = self.body();
        {
            let divisor = r!(p, literals, inst.ops[1].index).low;
            if !(2..=1 << 30).contains(&divisor) || divisor & (divisor - 1) != 0 {
                return false;
            }
            *shift = 0;
            while 1u64 << *shift != divisor {
                *shift += 1;
            }
            true
        }
    }
    pub(super) fn supported(&self, inst: &Instruction) -> bool {
        let mut op = VectorOp::Pzero;
        let p = self.body();
        {
            match inst.op {
                Opcode::Load | Opcode::Store => true,
                Opcode::Copy => {
                    lane_bytes(inst.r#type) != 0
                        && self.in_body(inst.ops[0])
                        && lane_bytes(r!(p, temps, inst.ops[0].index).r#type)
                            == lane_bytes(inst.r#type)
                }
                Opcode::Binary => {
                    let operation = BinaryOp(inst.sub);
                    if lane_shift(operation, inst.r#type, &mut op) {
                        return if inst.ops[1].is(ValueKind::Integer) {
                            r!(p, literals, inst.ops[1].index).low
                                < (lane_bytes(inst.r#type) * 8) as u64
                        } else {
                            lane_bytes(inst.r#type) == 4
                        };
                    }
                    if operation == BinaryOp::Mul
                        && !inst.r#type.is_float()
                        && lane_bytes(inst.r#type) == 4
                    {
                        return true;
                    }
                    let mut shift = 0;
                    if self.halves(inst, &mut shift) {
                        return true;
                    }
                    lane_operation(operation, inst.r#type, &mut op)
                }
                Opcode::Unary => {
                    let operation = UnaryOp(inst.sub);
                    operation == UnaryOp::Neg
                        || operation == UnaryOp::BitNot
                        || (operation == UnaryOp::Sqrt && inst.r#type.is_float())
                }
                Opcode::Convert => {
                    let source = convert_source_type(inst);
                    let from = source.kind();
                    let to = inst.r#type.kind();
                    match ConvertOp(inst.sub) {
                        ConvertOp::SExt | ConvertOp::ZExt | ConvertOp::Trunc => {
                            lane_bytes(source) != 0 && !source.is_float() && !inst.r#type.is_float()
                        }
                        ConvertOp::SIToFP => {
                            from == TypeKind::I32 || (from == TypeKind::I64 && to == TypeKind::F64)
                        }
                        ConvertOp::UIToFP => {
                            lane_bytes(source) == 8 && source.is_integer() && to == TypeKind::F64
                        }
                        ConvertOp::FPToSI => to == TypeKind::I32,
                        ConvertOp::FPExt | ConvertOp::FPTrunc => {
                            from != TypeKind::F80 && to != TypeKind::F80
                        }
                        _ => false,
                    }
                }
                Opcode::Select => {
                    if !self.in_body(inst.ops[0]) {
                        return false;
                    }
                    let test = r!(p, instructions, r!(p, temps, inst.ops[0].index).def);
                    if test.op != Opcode::Compare
                        || lane_bytes(test.r#type) != lane_bytes(inst.r#type)
                    {
                        return false;
                    }
                    let pred = ComparePredicate(test.sub);
                    if test.r#type.is_float() {
                        return matches!(
                            pred,
                            ComparePredicate::Eq
                                | ComparePredicate::Ne
                                | ComparePredicate::Lt
                                | ComparePredicate::Le
                                | ComparePredicate::Gt
                                | ComparePredicate::Ge
                        );
                    }
                    lane_bytes(test.r#type) != 8
                        && matches!(
                            pred,
                            ComparePredicate::Eq
                                | ComparePredicate::Ne
                                | ComparePredicate::Lt
                                | ComparePredicate::Le
                                | ComparePredicate::Gt
                                | ComparePredicate::Ge
                                | ComparePredicate::Ult
                                | ComparePredicate::Ule
                                | ComparePredicate::Ugt
                                | ComparePredicate::Uge
                        )
                }
                Opcode::Compare => {
                    let own = Value::temp(inst.result);
                    for &id in &self.code {
                        let user = r!(p, instructions, id);
                        for k in if user.op == Opcode::Select { 1 } else { 0 }..3 {
                            if user.ops[k] == own {
                                return false;
                            }
                        }
                    }
                    true
                }
                _ => false,
            }
        }
    }
}
