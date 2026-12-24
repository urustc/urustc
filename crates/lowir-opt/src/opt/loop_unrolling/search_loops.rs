use super::*;
impl ShortLoopUnrolling<'_, '_> {
    pub(super) fn search_shape(&self, at: u32) -> Option<Search> {
        let body = self.body();
        let lp = &self.forest.loops[at as usize];
        // This qualification only reads the body, forest and target.
        {
            if target_model_h::is_wasm(self.c.program().target)
                || lp.blocks.len() != 3
                || lp.latches.len() != 1
                || !body.code_labels.is_empty()
            {
                return None;
            }
            let h = lp.header;
            let latch = lp.latches[0];
            if h == latch || r!(body, blocks, h).kind == BlockKind::UnrolledGroup {
                return None;
            }
            let hp = r!(body, blocks, h).first;
            let phi = r!(body, instructions, hp);
            let hb = r!(body, instructions, r!(body, blocks, h).last);
            if phi.op != Opcode::Phi
                || phi.extra_count != 4
                || super::super::lowir_types_h::integer_bits(phi.r#type.kind()) != 32
                || hb.op != Opcode::Branch
                || hb.ops[2].index != latch
            {
                return None;
            }
            let guard = hb.ops[1].index;
            if guard == h || guard == latch || !in_loop(&self.forest, at, guard) {
                return None;
            }
            let gb = r!(body, instructions, r!(body, blocks, guard).last);
            if gb.op != Opcode::Branch {
                return None;
            }
            let early = gb.ops[if gb.ops[1].index == latch { 2 } else { 1 }].index;
            if (gb.ops[1].index != latch && gb.ops[2].index != latch)
                || in_loop(&self.forest, at, early)
                || r!(body, instructions, r!(body, blocks, early).first).op == Opcode::Phi
            {
                return None;
            }
            let step = r!(body, instructions, r!(body, blocks, latch).first);
            if step.op != Opcode::Binary
                || step.sub != BinaryOp::Add.0
                || step.r#type != phi.r#type
                || step.ops[0] != Value::temp(phi.result)
                || !step.ops[1].is(ValueKind::Integer)
                || r!(body, literals, step.ops[1].index).low != 1
                || step.next == kNoId
            {
                return None;
            }
            let cmp = r!(body, instructions, step.next);
            let lb = r!(body, instructions, r!(body, blocks, latch).last);
            let pred = ComparePredicate(cmp.sub);
            if cmp.op != Opcode::Compare
                || cmp.next != r!(body, blocks, latch).last
                || cmp.r#type != step.r#type
                || cmp.ops[0] != Value::temp(step.result)
                || self.r#in(at, cmp.ops[1])
                || lb.op != Opcode::Branch
                || lb.ops[0] != Value::temp(cmp.result)
                || lb.ops[1].index != h
                || phi_incoming(body, &phi, latch) != Value::temp(step.result)
                || !matches!(
                    pred,
                    ComparePredicate::Lt
                        | ComparePredicate::Le
                        | ComparePredicate::Ult
                        | ComparePredicate::Ule
                )
            {
                return None;
            }
            for &b in &lp.blocks {
                if self.forest.innermost[b as usize] != at
                    || r!(body, blocks, b).kind == BlockKind::UnrolledGroup
                    || !self.search_body(b, hp, latch)
                {
                    return None;
                }
            }
            Some(Search {
                header: h,
                latch,
                guard,
                early,
                phi: hp,
            })
        }
    }
    pub(super) fn search_body(&self, b: BlockId, hp: InstId, latch: BlockId) -> bool {
        // All accesses are shared for this predicate.
        let body = self.body();
        {
            let mut loads = 0u32;
            let mut size = 0u32;
            let end = r!(body, blocks, b).last;
            let mut id = r!(body, blocks, b).first;
            while id != end {
                let inst = r!(body, instructions, id);
                if inst.result == kNoId
                    || inst.result as usize >= self.escapes.len()
                    || self.escapes[inst.result as usize] != 0
                {
                    return false;
                }
                if b != latch && id != hp {
                    if inst.op == Opcode::Load && inst.flags & IF_VOLATILE.0 == 0 {
                        loads += 1;
                    } else if !matches!(
                        inst.op,
                        Opcode::Index
                            | Opcode::Binary
                            | Opcode::Convert
                            | Opcode::Copy
                            | Opcode::Compare
                            | Opcode::Addr
                    ) {
                        return false;
                    }
                    if inst.extra_count != 0 {
                        return false;
                    }
                    size += 1;
                    if size > 7 {
                        return false;
                    }
                }
                id = inst.next;
            }
            if b != latch {
                let test = r!(body, instructions, end).ops[0];
                if loads != 1
                    || !test.is(ValueKind::Temp)
                    || r!(body, temps, test.index).def as usize >= self.block_of.len()
                    || self.block_of[r!(body, temps, test.index).def as usize] != b
                {
                    return false;
                }
            }
            true
        }
    }
    pub(super) fn search_branch(
        &mut self,
        b: BlockId,
        id: &mut InstId,
        v: Value,
        yes: BlockId,
        no: BlockId,
    ) -> Result<(), BadAlloc> {
        let none = Type::scalar(TypeKind::Void);
        let mut branch = make_instruction(Opcode::Branch, none);
        branch.ops[0] = v;
        branch.ops[1] = Value::block(yes);
        branch.ops[2] = Value::block(no);
        crate::compat::cpp_try!(self.emit(b, id, branch, none, false));
        Ok(())
    }
    pub(super) fn copy_search_tests(
        &mut self,
        s: &Search,
        scalar: BlockId,
        blocks: &[BlockId],
        step: &Instruction,
        hb: &Instruction,
        gb: &Instruction,
    ) -> Result<(), BadAlloc> {
        // All source instructions are copied before appending to the body.
        // The names vector is independently owned.
        {
            let phi = r!(self.body(), instructions, s.phi);
            let mut names = Vec::new();
            crate::compat::cpp_try!(vector::assign(
                &mut names,
                self.body().temps.len(),
                Value::none()
            ));
            let add = |this: &mut Self, b, pos: &mut InstId, delta: usize| {
                let mut plus = *step;
                plus.ops[1] = crate::compat::cpp_try!(integer_value(
                    this.body_mut(),
                    integer_literal(delta as i64)
                ));
                plus.flags = 0;
                this.emit(b, pos, plus, phi.r#type, false)
            };
            for k in 0..kSearchPasses {
                let mut pos = kNoId;
                names[phi.result as usize] = if k != 0 {
                    crate::compat::cpp_try!(add(self, blocks[2 * k], &mut pos, k))
                } else {
                    Value::temp(phi.result)
                };
                for side in 0..2 {
                    let old = if side != 0 { s.guard } else { scalar };
                    let b = blocks[2 * k + side];
                    let mut i = r!(self.body(), blocks, old).first;
                    while i != r!(self.body(), blocks, old).last {
                        let mut original = r!(self.body(), instructions, i);
                        for v in &mut original.ops {
                            if v.is(ValueKind::Temp)
                                && (v.index as usize) < names.len()
                                && !names[v.index as usize].is(ValueKind::None)
                            {
                                *v = names[v.index as usize];
                            }
                        }
                        let ty = r!(self.body(), temps, original.result).r#type;
                        names[original.result as usize] =
                            crate::compat::cpp_try!(self.emit(b, &mut pos, original, ty, true));
                        i = r!(self.body(), instructions, i).next;
                    }
                    let cond = if side != 0 { gb } else { hb };
                    if side != 0 {
                        crate::compat::cpp_try!(self.search_branch(
                            b,
                            &mut pos,
                            names[cond.ops[0].index as usize],
                            if gb.ops[1].index == s.latch {
                                blocks[2 * k + 2]
                            } else {
                                s.early
                            },
                            if gb.ops[2].index == s.latch {
                                blocks[2 * k + 2]
                            } else {
                                s.early
                            },
                        ));
                    } else {
                        crate::compat::cpp_try!(self.search_branch(
                            b,
                            &mut pos,
                            names[cond.ops[0].index as usize],
                            blocks[2 * k + 1],
                            blocks[2 * k + 2],
                        ));
                    }
                    pos = kNoId;
                }
            }
            Ok(())
        }
    }
    pub(super) fn rewrite_search(&mut self, s: &Search) -> Result<(), BadAlloc> {
        // All source records crossing graph growth are copied. Local
        // pairs/blocks are independent; the incoming and layout range copies
        // release their temporary references before other graph accesses.
        let body = &*self.c.body;
        {
            let h = s.header;
            let latch = s.latch;
            let hp = s.phi;
            let phi = r!(body, instructions, hp);
            let hb = r!(body, instructions, r!(body, blocks, h).last);
            let gb = r!(body, instructions, r!(body, blocks, s.guard).last);
            let step = r!(body, instructions, r!(body, blocks, latch).first);
            let cmp = r!(body, instructions, step.next);
            let pred = ComparePredicate(cmp.sub);
            let word = Type::scalar(TypeKind::I64);
            let none = Type::scalar(TypeKind::Void);
            let convert = |value: Value| {
                let mut inst = make_instruction(Opcode::Convert, word);
                inst.sub = if pred == ComparePredicate::Le || pred == ComparePredicate::Lt {
                    ConvertOp::SExt.0
                } else {
                    ConvertOp::ZExt.0
                };
                inst.ops[0] = value;
                set_convert_source_type(&mut inst, phi.r#type);
                inst
            };
            self.location = hb.location;
            let lanes = kSearchPasses;
            let first_pred = r!(body, operands, phi.extra_first).index;
            let pre = if first_pred == latch {
                r!(body, operands, phi.extra_first + 2).index
            } else {
                first_pred
            };
            let mut before = previous_in_block(body, pre, r!(body, blocks, pre).last);
            let bound = crate::compat::cpp_try!(self.emit(
                pre,
                &mut before,
                convert(cmp.ops[1]),
                word,
                false
            ));
            let mut sub = make_instruction(Opcode::Binary, word);
            sub.sub = BinaryOp::Sub.0;
            sub.ops[0] = bound;
            sub.ops[1] = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                integer_literal(
                    lanes as i64
                        + i64::from(pred == ComparePredicate::Lt || pred == ComparePredicate::Ult)
                )
            ));
            let limit = crate::compat::cpp_try!(self.emit(pre, &mut before, sub, word, false));
            let body = self.body_mut();
            let scalar = crate::compat::cpp_try!(append_block(body, BlockKind::UnrolledGroup));
            w!(body, blocks, scalar).first = phi.next;
            w!(body, blocks, scalar).last = r!(body, blocks, h).last;
            w!(body, blocks, h).last = hp;
            w!(body, instructions, hp).next = kNoId;
            let mut blocks = Vec::new();
            for _ in 0..2 * lanes + 1 {
                let b = crate::compat::cpp_try!(append_block(body, BlockKind::UnrolledGroup));
                crate::compat::cpp_try!(vector::push(&mut blocks, b));
            }
            let mut end = hp;
            let wide = crate::compat::cpp_try!(self.emit(
                h,
                &mut end,
                convert(Value::temp(phi.result)),
                word,
                false
            ));
            let mut check = make_instruction(Opcode::Compare, word);
            check.sub = ComparePredicate::Le.0;
            check.ops[0] = wide;
            check.ops[1] = limit;
            let full = crate::compat::cpp_try!(self.emit(h, &mut end, check, word, false));
            crate::compat::cpp_try!(self.search_branch(h, &mut end, full, blocks[0], scalar));
            crate::compat::cpp_try!(self.copy_search_tests(s, scalar, &blocks, &step, &hb, &gb));
            let back = blocks[blocks.len() - 1];
            let mut k = kNoId;
            let mut advance = step;
            advance.ops[1] = crate::compat::cpp_try!(integer_value(
                self.body_mut(),
                integer_literal(lanes as i64)
            ));
            advance.flags = 0;
            let advanced =
                crate::compat::cpp_try!(self.emit(back, &mut k, advance, phi.r#type, false));
            let mut jump = make_instruction(Opcode::Jump, none);
            jump.ops[0] = Value::block(h);
            crate::compat::cpp_try!(self.emit(back, &mut k, jump, none, false));
            let body = self.body_mut();
            let first = phi.extra_first as usize;
            let mut incoming =
                crate::compat::cpp_try!(sequence::copy(&body.operands[first..first + 4]));
            crate::compat::cpp_try!(vector::push(&mut incoming, Value::block(back)));
            crate::compat::cpp_try!(vector::push(&mut incoming, advanced));
            let appended = append_operands(body, &incoming, incoming.len() as u32);
            let extra = crate::compat::cpp_try!(appended);
            w!(body, instructions, hp).extra_first = extra;
            w!(body, instructions, hp).extra_count = incoming.len() as u32;
            crate::compat::cpp_try!(vector::push(&mut blocks, scalar));
            let found = body
                .layout
                .iter()
                .position(|&b| b == h)
                .expect("loop header in layout");
            crate::compat::cpp_try!(sequence::insert(&mut body.layout, &blocks));
            body.layout[found + 1..].rotate_right(blocks.len());
            Ok(())
        }
    }
    pub(super) fn run(&mut self) -> Result<bool, BadAlloc> {
        // Context demands run with no live body or CFG borrow, and every graph
        // borrow ends before rewriting.
        {
            let mut changed = false;
            for round in 0..2 {
                crate::compat::cpp_try!(self.c.ensure_cfg());
                crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
                if self.forest.loops.is_empty() {
                    return Ok(false);
                }
                crate::compat::cpp_try!(map_instruction_blocks(&self.c.body, &mut self.block_of));
                crate::compat::cpp_try!(count_uses(&self.c.body, &mut self.uses));
                let mut made = false;
                let mut lp = 0;
                while round == 0 && (lp as usize) < self.forest.loops.len() {
                    made = (crate::compat::cpp_try!(self.wanted(lp))
                        && crate::compat::cpp_try!(make_loop_preheader(
                            &mut self.c.body,
                            &self.c.cfg,
                            &self.forest,
                            lp
                        )))
                        || made;
                    lp += 1;
                }
                if !made {
                    break;
                }
                changed = true;
                self.c.invalidate_cfg();
                self.c.invalidate_block_of();
                self.c.invalidate_uses();
            }
            crate::compat::cpp_try!(vector::assign(
                &mut self.escapes,
                self.c.body.temps.len(),
                0u8
            ));
            let body = &*self.c.body;
            let mut read = {
                #[inline(always)]
                |v: Value, at: BlockId| {
                    if !v.is(ValueKind::Temp)
                        || v.index < body.parameter_count
                        || r!(body, temps, v.index).def == kNoId
                    {
                        return;
                    }
                    let lp = self.forest.innermost
                        [self.block_of[r!(body, temps, v.index).def as usize] as usize];
                    if lp != kNoId && !in_loop(&self.forest, lp, at) {
                        self.escapes[v.index as usize] = 1;
                    }
                }
            };
            for &b in &body.layout {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    for k in 0..3 {
                        read(inst.ops[k], b);
                    }
                    for k in 0..inst.extra_count {
                        if inst.op != Opcode::Phi {
                            read(r!(body, operands, inst.extra_first + k), b);
                        } else if k % 2 == 1 {
                            read(
                                r!(body, operands, inst.extra_first + k),
                                r!(body, operands, inst.extra_first + k - 1).index,
                            );
                        }
                    }
                    i = inst.next;
                }
            }
            let loops = self.forest.loops.len();
            let mut escaped = None;
            for lp in 0..loops as u32 {
                if let Some(search) = self.search_shape(lp) {
                    crate::compat::cpp_try!(self.rewrite_search(&search));
                    changed = true;
                    continue;
                }
                let mut s = Shape::default();
                if !crate::compat::cpp_try!(self.chain(lp, &mut s)) {
                    continue;
                }
                if crate::compat::cpp_try!(self.fold_byte_copy(&s, &mut escaped)) {
                    changed = true;
                    continue;
                }

                // Other loops still need the usual trip-count and size checks.
                if !crate::compat::cpp_try!(self.tested(lp, &mut s)) || !self.sized(&mut s) {
                    continue;
                }
                crate::compat::cpp_try!(self.rewrite(&s));
                changed = true;
            }
            if !changed {
                return Ok(false);
            }
            self.c.invalidate_cfg();
            self.c.invalidate_block_of();
            self.c.invalidate_uses();
            Ok(true)
        }
    }
}
pub(super) fn fold_instruction(
    inst: &Instruction,
    a: &Constant,
    b: &Constant,
    out: &mut Constant,
) -> Result<bool, BadAlloc> {
    Ok(match inst.op {
        Opcode::Compare => crate::compat::cpp_try!(fold_compare(
            ComparePredicate(inst.sub),
            inst.r#type,
            a,
            b,
            out
        )),
        Opcode::Binary => {
            crate::compat::cpp_try!(fold_binary(BinaryOp(inst.sub), inst.r#type, a, b, out))
        }
        Opcode::Unary => fold_unary(UnaryOp(inst.sub), inst.r#type, a, out),
        Opcode::Convert => crate::compat::cpp_try!(fold_convert(
            ConvertOp(inst.sub),
            inst.r#type,
            convert_source_type(inst),
            a,
            out,
        )),
        _ => fold_copy(inst.r#type, a, out),
    })
}
pub(super) fn induction_constant(
    c: &FunctionContext,
    member: &[u8],
    iv: TempId,
    at: &Constant,
    v: Value,
    depth: u32,
    out: &mut Constant,
) -> Result<bool, BadAlloc> {
    {
        let body = &*c.body;
        if literal_constant(body, v, out) {
            return Ok(true);
        }
        if !v.is(ValueKind::Temp) || depth == 0 {
            return Ok(false);
        }
        if v.index == iv {
            *out = *at;
            return Ok(true);
        }
        let def = if v.index >= body.parameter_count {
            body.temps[v.index as usize].def
        } else {
            kNoId
        };
        if def == kNoId
            || (def as usize) >= c.block_of.len()
            || c.block_of[def as usize] == kNoId
            || member[c.block_of[def as usize] as usize] == 0
        {
            return Ok(false);
        }
        let inst = &body.instructions[def as usize];
        let unary =
            inst.op == Opcode::Unary || inst.op == Opcode::Convert || inst.op == Opcode::Copy;
        let mut a = EMPTY_CONSTANT;
        let mut b = EMPTY_CONSTANT;
        Ok(
            (unary || inst.op == Opcode::Compare || inst.op == Opcode::Binary)
                && crate::compat::cpp_try!(induction_constant(
                    c,
                    member,
                    iv,
                    at,
                    inst.ops[0],
                    depth - 1,
                    &mut a
                ))
                && (unary
                    || crate::compat::cpp_try!(induction_constant(
                        c,
                        member,
                        iv,
                        at,
                        inst.ops[1],
                        depth - 1,
                        &mut b
                    )))
                && crate::compat::cpp_try!(fold_instruction(inst, &a, &b, out)),
        )
    }
}
/// The bound of an innermost loop whose exit test follows from one counter
/// that starts at a constant, whatever constant arithmetic makes its next
/// value: the bits of an exponent are shifted out, a size is halved. The
/// counter is followed through at most `most` passes. Also the counter, and
/// whether the test is neither in the loop's header nor in its latch.
pub fn recurrence_bound(
    c: &FunctionContext,
    forest: &LoopForest,
    lp: u32,
    most: i64,
) -> Result<Option<(i64, TempId, bool)>, BadAlloc> {
    let body = &*c.body;
    let l = &forest.loops[lp as usize];
    let latch = l.latches[0];
    let mut member = Vec::new();
    for &b in &l.blocks {
        // Most loops with an unknown bound have no counter from a constant, or
        // test something else: they are done after a few looks.
        let term = r!(body, instructions, r!(body, blocks, b).last);
        if term.op != Opcode::Branch
            || !term.ops[0].is(ValueKind::Temp)
            || in_loop(forest, lp, term.ops[1].index) == in_loop(forest, lp, term.ops[2].index)
            || !c.cfg.dominates(b, latch)
        {
            continue;
        }
        let on_true = in_loop(forest, lp, term.ops[1].index);
        let mut i = r!(body, blocks, l.header).first;
        while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
            let phi = r!(body, instructions, i);
            i = phi.next;
            let first = phi.extra_first;
            let entry = first + 2 * u32::from(r!(body, operands, first).index == latch);
            let mut at = EMPTY_CONSTANT;
            if phi.extra_count != 4
                || !phi.r#type.is_integer()
                || !literal_constant(body, r!(body, operands, entry + 1), &mut at)
            {
                continue;
            }
            if member.is_empty() {
                vector::assign(&mut member, body.blocks.len(), 0u8)?;
                for &b in &l.blocks {
                    member[b as usize] = u8::from(forest.innermost[b as usize] == lp);
                }
            }
            let next = phi_incoming(body, &phi, latch);
            let iv = phi.result;
            let follows = |v| from_induction(body, &c.block_of, &member, iv, v, kFoldDepth);
            if !follows(term.ops[0]) || !follows(next) {
                continue;
            }
            for pass in 0..=most {
                let mut stays = EMPTY_CONSTANT;
                let mut then = EMPTY_CONSTANT;
                let depth = kFoldDepth;
                if !induction_constant(c, &member, iv, &at, term.ops[0], depth, &mut stays)? {
                    break;
                }
                if ((stays.bits.low | stays.bits.high) != 0) != on_true {
                    let inside = b != l.header;
                    return Ok(Some((pass + i64::from(inside), iv, inside && b != latch)));
                }
                if !induction_constant(c, &member, iv, &at, next, depth, &mut then)? {
                    break;
                }
                at = then;
            }
        }
    }
    Ok(None)
}

pub fn from_induction(
    body: &FunctionBody,
    block_of: &[BlockId],
    member: &[u8],
    iv: TempId,
    v: Value,
    depth: u32,
) -> bool {
    if v.is_literal() {
        return true;
    }
    if !v.is(ValueKind::Temp) || depth == 0 {
        return false;
    }
    if v.index == iv {
        return true;
    }
    let def = if v.index >= body.parameter_count {
        body.temps[v.index as usize].def
    } else {
        kNoId
    };
    if def == kNoId
        || def as usize >= block_of.len()
        || block_of[def as usize] == kNoId
        || member[block_of[def as usize] as usize] == 0
    {
        return false;
    }
    let d = body.instructions[def as usize];
    if !(d.op == Opcode::Compare
        || d.op == Opcode::Binary
        || d.op == Opcode::Unary
        || d.op == Opcode::Convert
        || d.op == Opcode::Copy)
    {
        return false;
    }
    for o in d.ops {
        if !o.is(ValueKind::None) && !from_induction(body, block_of, member, iv, o, depth - 1) {
            return false;
        }
    }
    true
}
pub fn unrolled_size(
    c: &FunctionContext,
    cfg: &Cfg,
    l: &Loop,
    member: &[u8],
    owned: &[u8],
    iv: TempId,
    trips: i64,
) -> Result<u64, BadAlloc> {
    {
        let body = &*c.body;
        let unknown = u64::MAX;
        let def = if iv != kNoId && iv >= body.parameter_count {
            body.temps[iv as usize].def
        } else {
            kNoId
        };
        if def == kNoId
            || body.instructions[def as usize].op != Opcode::Phi
            || body.instructions[def as usize].extra_count != 4
        {
            return Ok(unknown);
        }
        let phi = &body.instructions[def as usize];
        let mut at = EMPTY_CONSTANT;
        let mut back = Value::none();
        for k in (0..4).step_by(2) {
            if body.operands[(phi.extra_first + k) as usize].index == l.latches[0] {
                back = body.operands[(phi.extra_first + k + 1) as usize];
            } else if !literal_constant(
                body,
                body.operands[(phi.extra_first + k + 1) as usize],
                &mut at,
            ) {
                return Ok(unknown);
            }
        }
        if back.is(ValueKind::None) {
            return Ok(unknown);
        }
        let mut size = 0u64;
        let mut seen = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut seen, body.blocks.len(), -1i64));
        let mut stack = Vec::new();
        for pass in 0..=trips {
            crate::compat::cpp_try!(vector::assign(&mut stack, 1, l.header));
            seen[l.header as usize] = pass;
            while let Some(b) = stack.pop() {
                let mut value = EMPTY_CONSTANT;
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    if inst.op != Opcode::Phi && !is_terminator(inst.op) {
                        size = size.wrapping_add(
                            if inst.result != kNoId
                                && member[b as usize] != 0
                                && crate::compat::cpp_try!(induction_constant(
                                    c,
                                    member,
                                    iv,
                                    &at,
                                    Value::temp(inst.result),
                                    kFoldDepth,
                                    &mut value,
                                ))
                            {
                                0
                            } else {
                                1
                            },
                        );
                    }
                    i = inst.next;
                }
                if pass == trips {
                    continue;
                }
                let term = &body.instructions[body.blocks[b as usize].last as usize];
                let known = term.op == Opcode::Branch
                    && member[b as usize] != 0
                    && crate::compat::cpp_try!(induction_constant(
                        c,
                        member,
                        iv,
                        &at,
                        term.ops[0],
                        kFoldDepth,
                        &mut value
                    ))
                    && value.kind == ValueKind::Integer;
                let taken = if known {
                    term.ops[if (value.bits.low | value.bits.high) != 0 {
                        1
                    } else {
                        2
                    }]
                    .index
                } else {
                    kNoId
                };
                for k in cfg.succ.offsets()[b as usize]..cfg.succ.offsets()[b as usize + 1] {
                    let t = cfg.succ.targets()[k as usize];
                    if (known && t != taken)
                        || t == l.header
                        || !(member[t as usize] != 0 || owned[t as usize] != 0)
                        || seen[t as usize] == pass
                    {
                        continue;
                    }
                    seen[t as usize] = pass;
                    crate::compat::cpp_try!(vector::push(&mut stack, t));
                }
            }
            let mut next = EMPTY_CONSTANT;
            if pass == trips {
                break;
            }
            if !crate::compat::cpp_try!(induction_constant(
                c, member, iv, &at, back, kFoldDepth, &mut next
            )) {
                return Ok(unknown);
            }
            at = next;
        }
        Ok(size)
    }
}
pub fn unroll_short_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    ShortLoopUnrolling::new(context).run()
}
