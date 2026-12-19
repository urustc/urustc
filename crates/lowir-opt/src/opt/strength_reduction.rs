use super::function_ir_h::*;
use super::loops_cpp::{find_loops, in_loop, make_loop_preheader, rare_float_path};
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, vector};

const kCountersPerLoop: usize = 8;
const kCarried: usize = 16;
const kShiftedTerms: usize = 4;

#[repr(C)]
#[derive(Clone, Copy)]
struct Counter {
    phi: TempId,
    next: TempId,
    step: InstId,
    start: Value,
    by: i64,
    stride: Value,
    no_wrap: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Scaled {
    counter: u32,
    factor: Value,
    offset: Value,
    r#type: Type,
    extended: bool,
    phi: TempId,
    next: TempId,
    by: Value,
}
struct StrengthReduction<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    // cfg_ is reprojected from c.cfg at each demand, without an interior borrow.
    forest: LoopForest,
    counters: Vec<Counter>,
    scaled: Vec<Scaled>,
    carried: Vec<TempId>,
    uses: Vec<u32>,
    first_reader: Vec<InstId>,
    reader: Vec<InstId>,
    handler_reader: Vec<BlockId>,
    changed: bool,
}
impl<'a, 'ctx> StrengthReduction<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            counters: Vec::new(),
            scaled: Vec::new(),
            carried: Vec::new(),
            uses: Vec::new(),
            first_reader: Vec::new(),
            reader: Vec::new(),
            handler_reader: Vec::new(),
            changed: false,
        }
    }
}
fn cheap_factor(factor: i64) -> bool {
    let size = if factor < 0 {
        0u64.wrapping_sub(factor as u64)
    } else {
        factor as u64
    };
    size == 3 || size == 5 || size == 9 || size == 1 || size == 2 || size == 4 || size == 8
}
struct HeaderStep {
    loop_id: u32,
    header: BlockId,
    step_block: BlockId,
    phi: TempId,
    next: TempId,
    step: InstId,
    bad: bool,
    iv_other_uses: u32,
    iv_outside_step: bool,
    has_exit_target: bool,
    uses_trampoline: bool,
    used_latches: [BlockId; 8],
    used_latch_count: u8,
}
struct StepLatches {
    loop_tramp: Vec<BlockId>,
    loop_eff: Vec<([BlockId; 8], u8)>,
    loop_edge_lat: Vec<[BlockId; 8]>,
}
fn step_insert_prev(
    body: &FunctionBody,
    lat: BlockId,
    target_temp: TempId,
    iv_temp: TempId,
) -> InstId {
    let mut prev = kNoId;
    let mut cur = body.blocks[lat as usize].first;
    let last = body.blocks[lat as usize].last;
    while cur != kNoId && cur != last {
        let inst = &body.instructions[cur as usize];
        if inst.op != Opcode::Phi {
            let mut reads_target = false;
            for_each_operand_const(body, inst, |v| {
                if *v == Value::temp(target_temp) {
                    reads_target = true;
                }
                Ok::<_, BadAlloc>(())
            })
            .expect("read-only operand walk cannot fail");
            if reads_target {
                return prev;
            }
        }
        prev = cur;
        cur = inst.next;
    }
    // Keep a trailing (add/sub? + cmp + branch) sequence contiguous
    // so x86 flag-setting arithmetic macro-fuses with the branch.
    if prev != kNoId && last != kNoId {
        let term = &body.instructions[last as usize];
        let cmp = &body.instructions[prev as usize];
        if term.op == Opcode::Branch
            && cmp.op == Opcode::Compare
            && term.ops[0] == Value::temp(cmp.result)
            && cmp.ops[0] != Value::temp(iv_temp)
            && cmp.ops[1] != Value::temp(iv_temp)
        {
            let before_cmp = previous_in_block(body, lat, prev);
            if before_cmp != kNoId {
                let prod = &body.instructions[before_cmp as usize];
                if prod.op == Opcode::Binary
                    && (prod.sub == BinaryOp::Add.0 || prod.sub == BinaryOp::Sub.0)
                    && (cmp.ops[0] == Value::temp(prod.result)
                        || cmp.ops[1] == Value::temp(prod.result))
                    && prod.ops[0] != Value::temp(iv_temp)
                    && prod.ops[1] != Value::temp(iv_temp)
                {
                    return previous_in_block(body, lat, before_cmp);
                }
            }
            return before_cmp;
        }
    }
    prev
}
impl StrengthReduction<'_, '_> {
    fn read_counters(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        {
            let body = &*self.c.body;
            let l = &self.forest.loops[loop_id as usize];
            self.counters.clear();
            let mut i = body.blocks[l.header as usize].first;
            while i != kNoId {
                let phi = body.instructions[i as usize];
                if phi.op != Opcode::Phi {
                    break;
                }
                if phi.extra_count == 4
                    && (phi.r#type.kind() == TypeKind::I32 || phi.r#type.kind() == TypeKind::I64)
                {
                    let start = phi_incoming(body, &phi, l.preheader);
                    let latch = if body.operands[phi.extra_first as usize].index == l.preheader {
                        body.operands[phi.extra_first.wrapping_add(2) as usize].index
                    } else {
                        body.operands[phi.extra_first as usize].index
                    };
                    let next = phi_incoming(body, &phi, latch);
                    if next.kind == ValueKind::Temp
                        && next.index >= body.parameter_count
                        && in_loop(
                            &self.forest,
                            loop_id,
                            self.c.block_of[body.temps[next.index as usize].def as usize],
                        )
                    {
                        let step = body.temps[next.index as usize].def;
                        let add = body.instructions[step as usize];
                        if add.op == Opcode::Binary
                            && (add.sub == BinaryOp::Add.0 || add.sub == BinaryOp::Sub.0)
                        {
                            let mut by = 0;
                            let mut stride = Value::none();
                            let own = Value::temp(phi.result);
                            let eligible =
                                if add.ops[0] == own && add.ops[1].kind == ValueKind::Integer {
                                    by = body.literals[add.ops[1].index as usize].low as i64;
                                    if add.sub != BinaryOp::Add.0 {
                                        by = by.wrapping_neg();
                                    }
                                    true
                                } else if add.sub == BinaryOp::Add.0
                                    && (add.ops[0] == own || add.ops[1] == own)
                                {
                                    stride = add.ops[if add.ops[0] == own { 1 } else { 0 }];
                                    stride.kind == ValueKind::Temp && self.outside(loop_id, stride)
                                } else {
                                    false
                                };
                            if eligible {
                                crate::compat::cpp_try!(vector::push(
                                    &mut self.counters,
                                    Counter {
                                        phi: phi.result,
                                        next: next.index,
                                        step,
                                        start,
                                        by,
                                        stride,
                                        no_wrap: (add.flags & IF_NO_WRAP.0) != 0
                                            || phi.r#type.kind() == TypeKind::I64,
                                    },
                                ));
                            }
                        }
                    }
                }
                i = body.instructions[i as usize].next;
            }
        }
        Ok(())
    }
    fn counter_of(&self, v: Value, extended: &mut bool) -> i32 {
        *extended = false;
        if v.kind != ValueKind::Temp {
            return -1;
        }
        {
            let body = &*self.c.body;
            let mut temp = v.index;
            let def = if temp >= body.parameter_count {
                body.temps[temp as usize].def
            } else {
                kNoId
            };
            if def != kNoId
                && body.instructions[def as usize].op == Opcode::Convert
                && body.instructions[def as usize].sub == ConvertOp::SExt.0
                && body.instructions[def as usize].ops[0].kind == ValueKind::Temp
            {
                *extended = true;
                temp = body.instructions[def as usize].ops[0].index;
            }
            for k in 0..self.counters.len() {
                if self.counters[k].phi == temp
                    && (!*extended
                        || (self.counters[k].no_wrap
                            && self.counters[k].stride.kind == ValueKind::None))
                {
                    return k as i32;
                }
            }
        }
        -1
    }
    fn offset_counter_of(&self, loop_id: u32, v: Value, offset: &mut Value) -> i32 {
        {
            let body = &*self.c.body;
            if v.kind != ValueKind::Temp
                || v.index < body.parameter_count
                || body.temps[v.index as usize].def == kNoId
            {
                return -1;
            }
            let add = body.instructions[body.temps[v.index as usize].def as usize];
            if add.op != Opcode::Binary || add.sub != BinaryOp::Add.0 {
                return -1;
            }
            for k in 0..2 {
                let mut extended = false;
                let counter = self.counter_of(add.ops[k], &mut extended);
                if counter >= 0
                    && !extended
                    && self.outside(loop_id, add.ops[1 - k])
                    && body.temps[self.counters[counter as usize].phi as usize]
                        .r#type
                        .kind()
                        == add.r#type.kind()
                {
                    *offset = add.ops[1 - k];
                    return counter;
                }
            }
        }
        -1
    }
    fn outside(&self, loop_id: u32, v: Value) -> bool {
        {
            let body = &*self.c.body;
            if v.kind != ValueKind::Temp || v.index < body.parameter_count {
                return true;
            }
            let def = body.temps[v.index as usize].def;
            def != kNoId
                && self.c.block_of[def as usize] != kNoId
                && !in_loop(&self.forest, loop_id, self.c.block_of[def as usize])
        }
    }
    fn same_factor(&self, a: Value, b: Value) -> bool {
        let body_ref = &*self.c.body;
        if a.kind == ValueKind::Integer && b.kind == ValueKind::Integer {
            return (&body_ref.literals)[a.index as usize].low
                == (&body_ref.literals)[b.index as usize].low;
        }
        a == b
    }
    fn multiply(
        &mut self,
        mut a: Value,
        mut b: Value,
        r#type: Type,
        block: BlockId,
        at: &mut InstId,
    ) -> Result<Value, BadAlloc> {
        let body_ref = &mut *self.c.body;
        if a.kind == ValueKind::Integer && b.kind == ValueKind::Integer {
            let bits = (&body_ref.literals)[a.index as usize]
                .low
                .wrapping_mul((&body_ref.literals)[b.index as usize].low);
            return integer_value(&mut *body_ref, integer_literal(bits as i64));
        }
        if a.kind == ValueKind::Integer {
            std::mem::swap(&mut a, &mut b);
        }
        if b.kind == ValueKind::Integer && (&body_ref.literals)[b.index as usize].low == 1 {
            return Ok(a);
        }
        if b.kind == ValueKind::Integer && (&body_ref.literals)[b.index as usize].low == 0 {
            return Ok(b);
        }
        let mut mul = make_instruction(Opcode::Binary, r#type);
        mul.sub = BinaryOp::Mul.0;
        mul.ops[0] = a;
        mul.ops[1] = b;
        self.c.emit_after(block, at, mul, r#type)
    }
    fn product(
        &mut self,
        start: Value,
        factor: Value,
        r#type: Type,
        extended: bool,
        block: BlockId,
        at: &mut InstId,
    ) -> Result<Value, BadAlloc> {
        let body_ref = &mut *self.c.body;
        let mut from = start;
        if extended && start.kind == ValueKind::Integer {
            {
                let bits = (&body_ref.literals)[start.index as usize].low as i32;
                from = crate::compat::cpp_try!(integer_value(
                    &mut *body_ref,
                    integer_literal(i64::from(bits)),
                ));
            }
        } else if extended {
            let mut widen = make_instruction(Opcode::Convert, r#type);
            widen.sub = ConvertOp::SExt.0;
            set_convert_source_type(&mut widen, Type::scalar(TypeKind::I32));
            widen.ops[0] = start;
            from = crate::compat::cpp_try!(self.c.emit_after(block, at, widen, r#type));
        }
        self.multiply(from, factor, r#type, block, at)
    }
    fn add_counter(&mut self, loop_id: u32, s: usize, no_wrap: bool) -> Result<(), BadAlloc> {
        let preheader = self.forest.loops[loop_id as usize].preheader;
        let header = self.forest.loops[loop_id as usize].header;
        let counter = self.counters[self.scaled[s].counter as usize];
        {
            let mut at = previous_in_block(
                &self.c.body,
                preheader,
                (&self.c.body.blocks)[preheader as usize].last,
            );
            let mut first = counter.start;
            let zero = first.kind == ValueKind::Integer
                && (&self.c.body.literals)[first.index as usize].low == 0;
            if zero && self.scaled[s].offset.kind != ValueKind::None {
                first = self.scaled[s].offset;
            } else if self.scaled[s].offset.kind != ValueKind::None {
                let mut sum = make_instruction(Opcode::Binary, self.scaled[s].r#type);
                sum.sub = BinaryOp::Add.0;
                sum.ops[0] = counter.start;
                sum.ops[1] = self.scaled[s].offset;
                first = crate::compat::cpp_try!(self.c.emit_after(
                    preheader,
                    &mut at,
                    sum,
                    self.scaled[s].r#type,
                ));
            }
            let start = crate::compat::cpp_try!(self.product(
                first,
                self.scaled[s].factor,
                self.scaled[s].r#type,
                self.scaled[s].extended,
                preheader,
                &mut at,
            ));
            let stepping = self.c.block_of[counter.step as usize];
            let mut add = make_instruction(Opcode::Binary, self.scaled[s].r#type);
            add.sub = BinaryOp::Add.0;
            add.flags = if no_wrap { IF_NO_WRAP.0 } else { 0 };
            self.scaled[s].by = Value::none();
            for other in 0..self.scaled.len() {
                if other != s
                    && self.scaled[other].counter == self.scaled[s].counter
                    && self.same_factor(self.scaled[other].factor, self.scaled[s].factor)
                    && self.scaled[other].r#type.kind() == self.scaled[s].r#type.kind()
                    && self.scaled[other].extended == self.scaled[s].extended
                {
                    self.scaled[s].by = self.scaled[other].by;
                }
            }
            if self.scaled[s].by.kind == ValueKind::None {
                let stride = if counter.stride.kind == ValueKind::None {
                    crate::compat::cpp_try!(integer_value(
                        &mut self.c.body,
                        integer_literal(counter.by),
                    ))
                } else {
                    counter.stride
                };
                self.scaled[s].by = crate::compat::cpp_try!(self.multiply(
                    stride,
                    self.scaled[s].factor,
                    self.scaled[s].r#type,
                    preheader,
                    &mut at,
                ));
            }
            add.ops[1] = self.scaled[s].by;
            let after = counter.step;

            let called = append_instruction(&mut self.c.body, add);
            let step = crate::compat::cpp_try!(called);
            self.scaled[s].next =
                crate::compat::cpp_try!(
                    append_temp(&mut self.c.body, self.scaled[s].r#type, step,)
                );
            (&mut self.c.body.instructions)[step as usize].result = self.scaled[s].next;
            insert_after(&mut self.c.body, stepping, after, step);
            crate::compat::cpp_try!(vector::resize(
                &mut self.c.block_of,
                self.c.body.instructions.len(),
                kNoId,
            ));
            self.c.block_of[step as usize] = stepping;
            let old = (&self.c.body.instructions)
                [(&self.c.body.temps)[counter.phi as usize].def as usize];
            let mut latch = (&self.c.body.operands)[old.extra_first as usize].index;
            if latch == preheader {
                latch = (&self.c.body.operands)[old.extra_first.wrapping_add(2) as usize].index;
            }
            let pairs = [
                Value::block(preheader),
                start,
                Value::block(latch),
                Value::temp(self.scaled[s].next),
            ];
            let mut phi = make_instruction(Opcode::Phi, self.scaled[s].r#type);
            let called = append_operands(&mut self.c.body, &pairs, 4);
            phi.extra_first = crate::compat::cpp_try!(called);
            phi.extra_count = 4;
            let mut front = kNoId;
            self.scaled[s].phi = crate::compat::cpp_try!(self.c.emit_after(
                header,
                &mut front,
                phi,
                self.scaled[s].r#type,
            ))
            .index;
            (&mut self.c.body.instructions)[step as usize].ops[0] = Value::temp(self.scaled[s].phi);
        }
        Ok(())
    }
    fn reduce(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        crate::compat::cpp_try!(self.read_counters(loop_id));
        if self.counters.is_empty() {
            return Ok(());
        }
        self.scaled.clear();
        let body_ref = &*self.c.body;
        for &b in &self.forest.loops[loop_id as usize].blocks {
            let mut i = (&body_ref.blocks)[b as usize].first;
            while i != kNoId {
                if (&body_ref.instructions)[i as usize].op == Opcode::Call
                    && !rare_float_path(body_ref, &self.c.cfg, b)
                {
                    return Ok(());
                }
                i = (&body_ref.instructions)[i as usize].next;
            }
        }
        for bi in 0..self.forest.loops[loop_id as usize].blocks.len() {
            let b = self.forest.loops[loop_id as usize].blocks[bi];
            let mut i = (&self.c.body.blocks)[b as usize].first;
            while i != kNoId {
                let inst = (&self.c.body.instructions)[i as usize];
                if inst.op == Opcode::Binary
                    && inst.sub == BinaryOp::Mul.0
                    && (inst.r#type.kind() == TypeKind::I32 || inst.r#type.kind() == TypeKind::I64)
                {
                    let mut extended = false;
                    let mut offset = Value::none();
                    let mut counter = -1;
                    let mut factor = Value::none();
                    for side in 0..2 {
                        if counter >= 0 {
                            break;
                        }
                        factor = inst.ops[1 - side];
                        counter = self.counter_of(inst.ops[side], &mut extended);
                        if counter < 0 {
                            counter = self.offset_counter_of(loop_id, inst.ops[side], &mut offset);
                        }
                    }
                    let mut eligible = counter >= 0 && self.outside(loop_id, factor);
                    if eligible && factor.kind == ValueKind::Integer {
                        let literal = (&self.c.body.literals)[factor.index as usize].low as i64;
                        if cheap_factor(literal) || literal != i64::from(literal as i32) {
                            eligible = false;
                        }
                    }
                    if eligible {
                        let start_type = (&self.c.body.temps)
                            [self.counters[counter as usize].phi as usize]
                            .r#type;
                        if !extended && start_type.kind() != inst.r#type.kind() {
                            eligible = false;
                        }
                    }
                    if eligible {
                        let mut k = 0;
                        while k < self.scaled.len() {
                            let s = self.scaled[k];
                            if s.counter == counter as u32
                                && self.same_factor(s.factor, factor)
                                && s.r#type.kind() == inst.r#type.kind()
                                && s.extended == extended
                                && (if s.offset.kind == ValueKind::None {
                                    offset.kind == ValueKind::None
                                } else {
                                    offset.kind != ValueKind::None
                                        && self.same_factor(s.offset, offset)
                                })
                            {
                                break;
                            }
                            k += 1;
                        }
                        if k != self.scaled.len() || self.scaled.len() != kCountersPerLoop {
                            if k == self.scaled.len() {
                                crate::compat::cpp_try!(vector::push(
                                    &mut self.scaled,
                                    Scaled {
                                        counter: counter as u32,
                                        factor,
                                        offset,
                                        r#type: inst.r#type,
                                        extended,
                                        phi: 0,
                                        next: 0,
                                        by: Value::none(),
                                    },
                                ));
                                crate::compat::cpp_try!(self.add_counter(
                                    loop_id,
                                    k,
                                    (inst.flags & IF_NO_WRAP.0) != 0
                                        && self.counters[counter as usize].no_wrap
                                        && offset.kind == ValueKind::None,
                                ));
                            }
                            let mul = &mut (&mut self.c.body.instructions)[i as usize];
                            mul.op = Opcode::Copy;
                            mul.sub = 0;
                            mul.flags = 0;
                            mul.ops[0] = Value::temp(self.scaled[k].phi);
                            mul.ops[1] = Value::none();
                            #[cfg(not(feature = "telemetry-off"))]
                            {
                                self.c.stats.multiplies_reduced =
                                    self.c.stats.multiplies_reduced.wrapping_add(1);
                            }
                            #[cfg(feature = "telemetry-off")]
                            self.c.stats.multiplies_reduced.pre_increment();
                            self.changed = true;
                        }
                    }
                }
                i = (&self.c.body.instructions)[i as usize].next;
            }
        }
        Ok(())
    }
    fn wants_preheader(&self, loop_id: u32) -> bool {
        let l = &self.forest.loops[loop_id as usize];
        if l.preheader != kNoId {
            return false;
        }
        {
            let body = &*self.c.body;
            let header_phi = |v: Value| {
                if v.kind != ValueKind::Temp || v.index < body.parameter_count {
                    return false;
                }
                let mut def = body.temps[v.index as usize].def;
                if def != kNoId
                    && body.instructions[def as usize].op == Opcode::Convert
                    && body.instructions[def as usize].ops[0].kind == ValueKind::Temp
                    && body.instructions[def as usize].ops[0].index >= body.parameter_count
                {
                    def = body.temps[body.instructions[def as usize].ops[0].index as usize].def;
                }
                def != kNoId
                    && body.instructions[def as usize].op == Opcode::Phi
                    && self.c.block_of[def as usize] == l.header
            };
            for &b in &l.blocks {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = body.instructions[i as usize];
                    if inst.op == Opcode::Call && !rare_float_path(body, &self.c.cfg, b) {
                        return false;
                    }
                    if inst.op == Opcode::Binary
                        && inst.sub == BinaryOp::Mul.0
                        && (header_phi(inst.ops[0]) || header_phi(inst.ops[1]))
                    {
                        return true;
                    }
                    i = body.instructions[i as usize].next;
                }
            }
        }
        false
    }
    fn read_uses(&mut self) -> Result<(), BadAlloc> {
        let body = &*self.c.body;
        crate::compat::cpp_try!(vector::assign(&mut self.uses, body.temps.len(), 0));
        crate::compat::cpp_try!(vector::assign(
            &mut self.first_reader,
            body.temps.len(),
            kNoId,
        ));
        crate::compat::cpp_try!(vector::assign(&mut self.reader, body.temps.len(), kNoId,));
        for &b in &body.layout {
            let mut i = body.blocks[b as usize].first;
            while i != kNoId {
                // The fact updates below do not edit the lent body. Keep the
                // current instruction through the already checked next-link read.
                let inst = &body.instructions[i as usize];
                crate::compat::cpp_try!(for_each_operand_const(body, inst, |v| {
                    if v.kind != ValueKind::Temp {
                        return Ok::<_, BadAlloc>(());
                    }
                    let old = self.uses[v.index as usize];
                    self.uses[v.index as usize] = old.wrapping_add(1);
                    if old == 0 {
                        self.first_reader[v.index as usize] = i;
                    }
                    self.reader[v.index as usize] = i;
                    Ok(())
                }));
                i = inst.next;
            }
        }
        Ok(())
    }
    // Replace a zero-based induction variable whose only other use
    // adds an invariant base or multiplies by a constant stride.
    fn shift_unit_counter(
        &mut self,
        loop_id: u32,
        id: InstId,
        next: Value,
        start: usize,
    ) -> Result<(), BadAlloc> {
        let lp = &self.forest.loops[loop_id as usize];
        let header = lp.header;
        let entry = lp.preheader;
        let &[latch] = lp.latches.as_slice() else {
            return Ok(());
        };
        let body = &*self.c.body;
        let phi = body.instructions[id as usize];
        let own = Value::temp(phi.result);
        let zero = body.operands[start];
        let literal = |x: Value, n: u64| {
            x.kind == ValueKind::Integer && body.literals[x.index as usize].low == n
        };
        if !literal(zero, 0) {
            return Ok(());
        }
        let step = body.temps[next.index as usize].def;
        let Some(add) = body.instructions.get(step as usize) else {
            return Ok(());
        };
        if add.op != Opcode::Binary
            || add.sub != BinaryOp::Add.0
            || add.ops[0] != own
            || !literal(add.ops[1], 1)
            || add.r#type != phi.r#type
            || self.c.block_of[step as usize] != latch
        {
            return Ok(());
        }
        let sum_id = if self.first_reader[phi.result as usize] == step {
            self.reader[phi.result as usize]
        } else {
            self.first_reader[phi.result as usize]
        };
        let sum = body.instructions[sum_id as usize];
        if sum.op != Opcode::Binary
            || (sum.sub != BinaryOp::Add.0 && sum.sub != BinaryOp::Mul.0)
            || sum.r#type != phi.r#type
            || (sum.ops[0] != own && sum.ops[1] != own)
            || self.c.block_of[sum_id as usize] != header
        {
            return Ok(());
        }
        let base = if sum.ops[0] == own {
            sum.ops[1]
        } else {
            sum.ops[0]
        };
        let end = body.instructions[body.blocks[latch as usize].last as usize];
        if end.op != Opcode::Branch
            || end.ops[1] != Value::block(header)
            || !end.ops[0].is(ValueKind::Temp)
            || self.uses[end.ops[0].index as usize] != 1
        {
            return Ok(());
        }
        let test_id = body.temps[end.ops[0].index as usize].def;
        let Some(test) = body.instructions.get(test_id as usize) else {
            return Ok(());
        };
        if test.op != Opcode::Compare
            || test.ops[0] != next
            || test.r#type != phi.r#type
            || test.sub != ComparePredicate::Ult.0
        {
            return Ok(());
        }
        let n = test.ops[1];
        if sum.sub == BinaryOp::Mul.0 {
            if !base.is(ValueKind::Integer) || !n.is(ValueKind::Integer) {
                return Ok(());
            }
            let stride = body.literals[base.index as usize].low;
            let limit = body.literals[n.index as usize].low;
            // Leave x86 addressing scales alone. Keep the last increment
            // in signed 32-bit range for both the no-wrap proof and the
            // immediate compare, even for a 64-bit counter.
            if stride <= 8 || limit == 0 || stride > i32::MAX as u64 / limit {
                return Ok(());
            }
            let body = &mut *self.c.body;
            let bound = integer_value(body, integer_literal((limit * stride) as i64))?;
            body.instructions[step as usize].ops[1] = base;
            body.instructions[test_id as usize].ops[1] = bound;
            let product = &mut body.instructions[sum_id as usize];
            product.op = Opcode::Copy;
            product.sub = 0;
            product.flags = 0;
            product.ops = [own, Value::none(), Value::none()];
            self.record_shift();
            return Ok(());
        }
        // Carry the running sum and count down to zero so the exit
        // still works when base + i wraps.
        if !base.is(ValueKind::Temp)
            || !self.outside(loop_id, base)
            || !n.is(ValueKind::Temp)
            || !self.outside(loop_id, n)
        {
            return Ok(());
        }
        // For a do-while entered with zero, ++i < n is false on the
        // first test. Decrementing zero would instead run a full cycle.
        let &[from] = self.c.cfg.pred.row_slice(entry) else {
            return Ok(());
        };
        let guard = body.instructions[body.blocks[from as usize].last as usize];
        if body.layout.first() == Some(&entry)
            || self.c.cfg.flags[entry as usize] & (BF_HANDLER | BF_EH) != 0
            || guard.op != Opcode::Branch
            || guard.ops[1] != Value::block(entry)
            || guard.ops[2] == guard.ops[1]
            || guard.ops[0] != n
        {
            return Ok(());
        }
        // The sum becomes the value phi. Its original users see the same
        // value and only the back edge needs to compute the next one.
        let one = add.ops[1];
        let prior = previous_in_block(body, header, sum_id);
        let mut inc = make_instruction(Opcode::Binary, phi.r#type);
        inc.location = sum.location;
        inc.sub = BinaryOp::Add.0;
        inc.ops[0] = Value::temp(sum.result);
        inc.ops[1] = one;
        let mut at = previous_in_block(body, latch, step);
        let advanced = self.c.emit_after(latch, &mut at, inc, phi.r#type)?;
        let body = &mut *self.c.body;
        let mut carried = make_instruction(Opcode::Phi, phi.r#type);
        carried.location = sum.location;
        carried.result = sum.result;
        carried.extra_count = 4;
        carried.extra_first = append_operands(
            body,
            &[Value::block(entry), base, Value::block(latch), advanced],
            4,
        )?;
        unlink_after(body, header, prior, sum_id);
        body.instructions[sum_id as usize] = carried;
        insert_after(body, header, id, sum_id);
        body.operands[start] = n;
        body.instructions[step as usize].sub = BinaryOp::Sub.0;
        body.instructions[step as usize].flags = 0;
        body.instructions[test_id as usize].sub = ComparePredicate::Ne.0;
        body.instructions[test_id as usize].ops[1] = zero;
        self.record_shift();
        Ok(())
    }

    fn record_shift(&mut self) {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.counters_shifted = self.c.stats.counters_shifted.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        self.c.stats.counters_shifted.pre_increment();
        self.changed = true;
    }

    fn shift_counter(
        &mut self,
        loop_id: u32,
        phi_id: InstId,
        at: &mut InstId,
    ) -> Result<(), BadAlloc> {
        let preheader = self.forest.loops[loop_id as usize].preheader;
        let header = self.forest.loops[loop_id as usize].header;
        {
            let phi = self.c.body.instructions[phi_id as usize];
            let entry = if self.c.body.operands[phi.extra_first as usize].index == preheader {
                0
            } else {
                2
            };
            if self.c.body.operands[phi.extra_first.wrapping_add(entry) as usize].index != preheader
            {
                return Ok(());
            }
            let next = self.c.body.operands
                [phi.extra_first.wrapping_add(2 - entry).wrapping_add(1) as usize];
            let own = Value::temp(phi.result);
            if next.kind != ValueKind::Temp
                || next.index < self.c.body.parameter_count
                || self.uses[phi.result as usize] != 2
            {
                return Ok(());
            }
            // An earlier rewrite can have added another phi. Its step
            // did not exist when we recorded readers.
            let Some(&next_uses) = self.uses.get(next.index as usize) else {
                return Ok(());
            };
            if next_uses == 2 {
                return self.shift_unit_counter(
                    loop_id,
                    phi_id,
                    next,
                    (phi.extra_first + entry + 1) as usize,
                );
            }
            if next_uses != 1 || phi.r#type.kind() == TypeKind::U32 {
                return Ok(());
            }
            let step = self.c.body.temps[next.index as usize].def;
            let add = self.c.body.instructions[step as usize];
            if step == kNoId
                || add.op != Opcode::Binary
                || add.sub != BinaryOp::Add.0
                || !in_loop(&self.forest, loop_id, self.c.block_of[step as usize])
            {
                return Ok(());
            }
            let first = add.ops[0] == own;
            if (!first && add.ops[1] != own)
                || !self.outside(loop_id, add.ops[if first { 1 } else { 0 }])
            {
                return Ok(());
            }
            let mut read = if self.first_reader[phi.result as usize] == step {
                self.reader[phi.result as usize]
            } else {
                self.first_reader[phi.result as usize]
            };
            let mut value = own;
            let mut terms = [Value::none(); kShiftedTerms];
            let mut count = 0;
            let mut last_add = kNoId;
            let mut no_wrap = true;
            for _depth in 0..kShiftedTerms * 2 {
                if read == kNoId {
                    break;
                }
                let inst = self.c.body.instructions[read as usize];
                if !in_loop(&self.forest, loop_id, self.c.block_of[read as usize])
                    || inst.r#type.kind() != phi.r#type.kind()
                {
                    break;
                }
                if inst.op == Opcode::Binary && inst.sub == BinaryOp::Add.0 && count < kShiftedTerms
                {
                    let other = if inst.ops[0] == value {
                        inst.ops[1]
                    } else {
                        inst.ops[0]
                    };
                    if !self.outside(loop_id, other) {
                        break;
                    }
                    terms[count] = other;
                    count += 1;
                    last_add = read;
                    no_wrap = no_wrap
                        && (inst.flags & IF_NO_WRAP.0) != 0
                        && self.c.block_of[read as usize] == header;
                } else if inst.op != Opcode::Copy {
                    break;
                }
                value = Value::temp(inst.result);
                read = if self.uses[inst.result as usize] == 1 {
                    self.reader[inst.result as usize]
                } else {
                    kNoId
                };
            }
            if last_add == kNoId {
                return Ok(());
            }
            let mut start =
                self.c.body.operands[phi.extra_first.wrapping_add(entry).wrapping_add(1) as usize];
            for &term in &terms[..count] {
                let zero = start.kind == ValueKind::Integer
                    && self.c.body.literals[start.index as usize].low == 0
                    && self.c.body.literals[start.index as usize].high == 0;
                if zero {
                    start = term;
                    continue;
                }
                let mut sum = make_instruction(Opcode::Binary, phi.r#type);
                sum.sub = BinaryOp::Add.0;
                sum.ops[0] = start;
                sum.ops[1] = term;
                start = crate::compat::cpp_try!(self.c.emit_after(preheader, at, sum, phi.r#type));
            }
            let placed = self.c.body.instructions[phi_id as usize];
            self.c.body.operands[placed.extra_first.wrapping_add(entry).wrapping_add(1) as usize] =
                start;
            let shifted = Value::temp(self.c.body.instructions[last_add as usize].result);
            let mut copy = make_instruction(Opcode::Copy, phi.r#type);
            copy.result = shifted.index;
            copy.ops[0] = own;
            copy.next = self.c.body.instructions[last_add as usize].next;
            copy.location = self.c.body.instructions[last_add as usize].location;
            self.c.body.instructions[last_add as usize] = copy;
            for &b in &self.forest.loops[loop_id as usize].blocks {
                let mut i = self.c.body.blocks[b as usize].first;
                while i != kNoId {
                    if i != last_add {
                        let body = &mut *self.c.body;
                        let called = for_each_operand_mut(
                            &mut body.operands,
                            &mut body.instructions[i as usize],
                            |v| {
                                if *v == shifted {
                                    *v = own;
                                }
                                Ok::<_, BadAlloc>(())
                            },
                        );
                        crate::compat::cpp_try!(called);
                    }
                    i = self.c.body.instructions[i as usize].next;
                }
            }
            if !no_wrap {
                self.c.body.instructions[step as usize].flags &= !IF_NO_WRAP.0;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.counters_shifted = self.c.stats.counters_shifted.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            self.c.stats.counters_shifted.pre_increment();
            self.changed = true;
        }
        Ok(())
    }
    fn shift_counters(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        let preheader = self.forest.loops[loop_id as usize].preheader;
        let header = self.forest.loops[loop_id as usize].header;
        {
            let mut at = previous_in_block(
                &self.c.body,
                preheader,
                (&self.c.body.blocks)[preheader as usize].last,
            );
            let mut i = (&self.c.body.blocks)[header as usize].first;
            while i != kNoId {
                let phi = (&self.c.body.instructions)[i as usize];
                if phi.op != Opcode::Phi {
                    break;
                }
                if phi.extra_count == 4
                    && matches!(
                        phi.r#type.kind(),
                        TypeKind::I32 | TypeKind::U32 | TypeKind::I64
                    )
                {
                    crate::compat::cpp_try!(self.shift_counter(loop_id, i, &mut at));
                }
                i = (&self.c.body.instructions)[i as usize].next;
            }
        }
        Ok(())
    }
    fn sink_steps(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        let l = &self.forest.loops[loop_id as usize];
        let header = l.header;
        let b = if l.latches.len() == 1 {
            l.latches[0]
        } else {
            kNoId
        };
        if b == kNoId {
            return Ok(());
        }
        {
            let term = self.c.body.blocks[b as usize].last;
            let exit = first_handler_exit(self.c.program(), &self.c.body, &self.c.cfg, b);
            if exit != kNoId && self.handler_reader.is_empty() {
                let mut reached = Vec::new();
                crate::compat::cpp_try!(find_handler_reached(&self.c.cfg, &mut reached));
                crate::compat::cpp_try!(find_handler_readers(
                    &self.c.body,
                    &self.c.cfg,
                    &reached,
                    &mut self.handler_reader,
                ));
            }
            let body = &mut *self.c.body;
            let stays = |t: TempId| {
                exit != kNoId
                    && self.handler_reader[t as usize] != kNoId
                    && self.handler_reader[t as usize] != b
            };
            let mut order = Vec::new();
            // The source lambdas capture the body by reference; they take the
            // same body explicitly so that the link edits below can borrow it.
            let read_order =
                |body: &FunctionBody, order: &mut Vec<InstId>| -> Result<(), BadAlloc> {
                    order.clear();
                    let mut i = body.blocks[b as usize].first;
                    while i != kNoId && (b == header || order.len() <= 64) {
                        crate::compat::cpp_try!(vector::push(order, i));
                        i = body.instructions[i as usize].next;
                    }
                    Ok(())
                };
            let reads = |body: &FunctionBody, i: InstId, t: TempId| {
                let mut found = false;
                for_each_operand_const(body, &body.instructions[i as usize], |v| {
                    found = found || *v == Value::temp(t);
                    Ok::<_, BadAlloc>(())
                })
                .expect("read-only operand walk cannot fail");
                found
            };
            crate::compat::cpp_try!(read_order(body, &mut order));
            if b != header && order.len() > 64 {
                return Ok(());
            }
            let phis = order
                .iter()
                .position(|&i| body.instructions[i as usize].op != Opcode::Phi)
                .unwrap_or(order.len());
            // A live header-phi walk retains the source continue semantics.
            let mut p = body.blocks[header as usize].first;
            while p != kNoId && body.instructions[p as usize].op == Opcode::Phi {
                let phi = body.instructions[p as usize];
                'candidate: {
                    let next = phi_incoming(body, &phi, b);
                    if next.kind != ValueKind::Temp || next.index < body.parameter_count {
                        break 'candidate;
                    }
                    let step = body.temps[next.index as usize].def;
                    let at = order[phis..]
                        .iter()
                        .position(|&i| i == step)
                        .map_or(order.len(), |k| phis + k);
                    if at == order.len()
                        || !is_pure(&body.instructions[step as usize])
                        || !reads(body, step, phi.result)
                    {
                        break 'candidate;
                    }
                    if b != header {
                        let update = body.instructions[step as usize];
                        let scalar = update.r#type.is_pointer()
                            || (update.r#type.is_integer() && storage_bytes(update.r#type) <= 8);
                        let arithmetic = update.op == Opcode::Binary
                            && (update.sub == BinaryOp::Add.0 || update.sub == BinaryOp::Sub.0);
                        if !scalar
                            || !(update.op == Opcode::Index || arithmetic)
                            || update.ops[0] != Value::temp(phi.result)
                            || !update.ops[1].is(ValueKind::Integer)
                        {
                            break 'candidate;
                        }
                    }
                    let mut last = at;
                    crate::compat::cpp_try!(vector::assign(&mut self.carried, 1, phi.result));
                    for (k, ordered_id) in order.iter().enumerate().skip(phis) {
                        if k == at {
                            continue;
                        }
                        let inst = body.instructions[*ordered_id as usize];
                        let mut read = false;
                        for &t in &self.carried {
                            read = read || reads(body, *ordered_id, t);
                        }
                        if !read {
                            continue;
                        }
                        last = last.max(k);
                        if (inst.op == Opcode::Index || inst.op == Opcode::Copy)
                            && inst.result != kNoId
                            && self.carried.len() < kCarried
                        {
                            crate::compat::cpp_try!(vector::push(&mut self.carried, inst.result,));
                        }
                    }
                    if last == at || order[last] == term {
                        break 'candidate;
                    }
                    let mut compare = kNoId;
                    let mut narrow = kNoId;
                    let mut blocked = false;
                    for k in at + 1..=last {
                        if blocked {
                            break;
                        }
                        if !reads(body, order[k], next.index)
                            && (narrow == kNoId
                                || !reads(
                                    body,
                                    order[k],
                                    body.instructions[narrow as usize].result,
                                ))
                        {
                            continue;
                        }
                        let reader = body.instructions[order[k] as usize];
                        if narrow == kNoId
                            && reader.op == Opcode::Convert
                            && (reader.flags & IF_EXACT.0) != 0
                            && reads(body, order[k], next.index)
                        {
                            narrow = order[k];
                            continue;
                        }
                        let tested = if body.instructions[term as usize].op == Opcode::Branch {
                            body.instructions[term as usize].ops[0]
                        } else {
                            Value::none()
                        };
                        blocked = compare != kNoId
                            || reader.op != Opcode::Compare
                            || tested != Value::temp(reader.result);
                        let mut j = k + 1;
                        while j + 1 < order.len() && !blocked {
                            blocked = reads(body, order[j], reader.result);
                            j += 1;
                        }
                        compare = order[k];
                    }
                    if blocked {
                        break 'candidate;
                    }
                    let mut crosses = false;
                    let mut k = at + 1;
                    while k <= last && !crosses {
                        crosses = order[k] == exit;
                        k += 1;
                    }
                    if crosses
                        && (stays(next.index)
                            || (narrow != kNoId
                                && stays(body.instructions[narrow as usize].result)))
                    {
                        break 'candidate;
                    }
                    let tail = order[last];
                    let prev = previous_in_block(body, b, step);
                    unlink_after(body, b, prev, step);
                    insert_after(body, b, tail, step);
                    let mut placed = step;
                    if narrow != kNoId {
                        let prev = previous_in_block(body, b, narrow);
                        unlink_after(body, b, prev, narrow);
                        insert_after(body, b, placed, narrow);
                        placed = narrow;
                    }
                    if compare != kNoId {
                        let prev = previous_in_block(body, b, compare);
                        unlink_after(body, b, prev, compare);
                        insert_after(body, b, placed, compare);
                    }
                    self.changed = true;
                    crate::compat::cpp_try!(read_order(body, &mut order));
                }
                p = body.instructions[p as usize].next;
            }
        }
        Ok(())
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest,));
            if self.forest.loops.is_empty() {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&REDUCE_STRENGTH), true));
            for _round in 0..16 {
                let mut one = false;
                for loop_id in 0..self.forest.loops.len() as u32 {
                    one = (self.wants_preheader(loop_id)
                        && crate::compat::cpp_try!(make_loop_preheader(
                            &mut self.c.body,
                            &self.c.cfg,
                            &self.forest,
                            loop_id,
                        )))
                        || one;
                }
                if !one {
                    break;
                }
                self.changed = true;
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest,));
                crate::compat::cpp_try!(
                    map_instruction_blocks(&self.c.body, &mut self.c.block_of,)
                );
                self.c.invalidate_block_of();
                crate::compat::cpp_try!(self.c.entry_block_of(Some(&REDUCE_STRENGTH), true));
            }
        }
        for loop_id in (0..self.forest.loops.len() as u32).rev() {
            if self.forest.loops[loop_id as usize].preheader != kNoId {
                crate::compat::cpp_try!(self.reduce(loop_id));
            }
        }
        crate::compat::cpp_try!(self.read_uses());
        for loop_id in (0..self.forest.loops.len() as u32).rev() {
            if self.forest.loops[loop_id as usize].preheader != kNoId {
                crate::compat::cpp_try!(self.shift_counters(loop_id));
            }
        }
        if self.changed {
            self.c.invalidate_block_of();
        }
        Ok(self.changed)
    }
    fn header_steps(&self, latches: &StepLatches) -> Result<Vec<HeaderStep>, BadAlloc> {
        let StepLatches {
            loop_tramp,
            loop_eff,
            loop_edge_lat,
        } = latches;
        let mut candidates: Vec<HeaderStep> = Vec::new();
        let mut cand_of_next: Vec<u32> = Vec::new();
        let mut cand_of_iv: Vec<u32> = Vec::new();
        let mut iv_next_cand: Vec<u32> = Vec::new();
        {
            let body = &*self.c.body;
            let n_temps = body.temps.len();
            crate::compat::cpp_try!(vector::assign(&mut cand_of_next, n_temps, kNoId));
            crate::compat::cpp_try!(vector::assign(&mut cand_of_iv, n_temps, kNoId));
            for (loop_idx, l) in self.forest.loops.iter().enumerate() {
                if loop_eff[loop_idx].1 == 0 {
                    continue;
                }
                let header = l.header;
                let mut p = body.blocks[header as usize].first;
                while p != kNoId && body.instructions[p as usize].op == Opcode::Phi {
                    let phi = body.instructions[p as usize];
                    for &lat in &l.latches {
                        let next = phi_incoming(body, &phi, lat);
                        if !next.is(ValueKind::Temp)
                            || next.index < body.parameter_count
                            || next.index == phi.result
                            || cand_of_next[next.index as usize] != kNoId
                        {
                            continue;
                        }
                        if !self.handler_reader.is_empty()
                            && self.handler_reader[next.index as usize] != kNoId
                        {
                            continue;
                        }
                        let step = body.temps[next.index as usize].def;
                        if step == kNoId {
                            continue;
                        }
                        let step_block = self.c.block_of[step as usize];
                        let (eff, eff_len) = loop_eff[loop_idx];
                        if step_block == kNoId
                            || !in_loop(&self.forest, loop_idx as u32, step_block)
                            || step_block == loop_tramp[loop_idx]
                            || eff[..eff_len as usize].contains(&step_block)
                        {
                            continue;
                        }
                        let update = body.instructions[step as usize];
                        if !is_pure(&update) || (update.flags & IF_VOLATILE.0) != 0 {
                            continue;
                        }
                        let scalar = update.r#type.is_pointer()
                            || (update.r#type.is_integer() && storage_bytes(update.r#type) <= 8);
                        let arithmetic = update.op == Opcode::Binary
                            && (update.sub == BinaryOp::Add.0 || update.sub == BinaryOp::Sub.0);
                        if !(update.op == Opcode::Index || (arithmetic && scalar))
                            || update.ops[0] != Value::temp(phi.result)
                            || !update.ops[1].is(ValueKind::Integer)
                        {
                            continue;
                        }
                        let idx = candidates.len() as u32;
                        crate::compat::cpp_try!(vector::push(
                            &mut candidates,
                            HeaderStep {
                                loop_id: loop_idx as u32,
                                header,
                                step_block,
                                phi: phi.result,
                                next: next.index,
                                step,
                                bad: false,
                                iv_other_uses: 0,
                                iv_outside_step: false,
                                has_exit_target: false,
                                uses_trampoline: false,
                                used_latches: [kNoId; 8],
                                used_latch_count: 0,
                            },
                        ));
                        cand_of_next[next.index as usize] = idx;
                        let prev_head = cand_of_iv[phi.result as usize];
                        crate::compat::cpp_try!(vector::push(&mut iv_next_cand, prev_head));
                        cand_of_iv[phi.result as usize] = idx;
                    }
                    p = body.instructions[p as usize].next;
                }
            }
        }
        if candidates.is_empty() {
            return Ok(candidates);
        }
        // Single O(N) pass over all instructions to classify every use of each candidate `next`
        // and confirm the loop induction variable `phi` has at least one other use.
        {
            let body = &*self.c.body;
            let note_next_use = |cand: &mut HeaderStep, mut use_block: BlockId, _is_phi: bool| {
                if cand.bad {
                    return;
                }
                let li = cand.loop_id as usize;
                let tramp = loop_tramp[li];
                if tramp != kNoId && use_block == tramp {
                    cand.uses_trampoline = true;
                    return;
                }
                let (eff, eff_len) = loop_eff[li];
                let edge_lat = loop_edge_lat[li];
                for k in 0..eff_len as usize {
                    if edge_lat[k] == use_block {
                        use_block = eff[k];
                        break;
                    }
                }
                if !eff[..eff_len as usize].contains(&use_block) {
                    let can_exit = !in_loop(&self.forest, cand.loop_id, use_block)
                        && (use_block as usize) < self.forest.innermost.len()
                        && self.forest.innermost.dropped[use_block as usize] == 0
                        && self.forest.innermost[use_block as usize]
                            == self.forest.loops[li].parent
                        && self.c.cfg.dominates(cand.step_block, use_block);
                    if !can_exit {
                        cand.bad = true;
                        return;
                    }
                    cand.has_exit_target = true;
                }
                for k in 0..cand.used_latch_count as usize {
                    if cand.used_latches[k] == use_block {
                        return;
                    }
                }
                if (cand.used_latch_count as usize) < 8 {
                    cand.used_latches[cand.used_latch_count as usize] = use_block;
                    cand.used_latch_count += 1;
                } else {
                    cand.bad = true;
                }
            };
            let note_iv_use = |candidates: &mut [HeaderStep],
                               iv_temp: TempId,
                               inst_id: InstId,
                               use_block: BlockId| {
                let mut c = cand_of_iv[iv_temp as usize];
                while c != kNoId {
                    let cand = &mut candidates[c as usize];
                    if cand.step != inst_id {
                        cand.iv_other_uses = cand.iv_other_uses.saturating_add(1);
                        if use_block != cand.step_block
                            && !self.c.cfg.dominates(use_block, cand.step_block)
                        {
                            cand.iv_outside_step = true;
                        }
                    }
                    c = iv_next_cand[c as usize];
                }
            };
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    if inst.op == Opcode::Phi {
                        let mut k = 0u32;
                        while k + 1 < inst.extra_count {
                            let from = body.operands[(inst.extra_first + k) as usize].index;
                            let val = body.operands[(inst.extra_first + k + 1) as usize];
                            if val.is(ValueKind::Temp) {
                                let ci = cand_of_next[val.index as usize];
                                if ci != kNoId {
                                    note_next_use(&mut candidates[ci as usize], from, true);
                                }
                                if cand_of_iv[val.index as usize] != kNoId {
                                    note_iv_use(&mut candidates, val.index, i, b);
                                }
                            }
                            k += 2;
                        }
                    } else {
                        for_each_operand_const(body, inst, |v| {
                            if v.is(ValueKind::Temp) {
                                let ci = cand_of_next[v.index as usize];
                                if ci != kNoId {
                                    note_next_use(&mut candidates[ci as usize], b, false);
                                }
                                if cand_of_iv[v.index as usize] != kNoId {
                                    note_iv_use(&mut candidates, v.index, i, b);
                                }
                            }
                            Ok::<_, BadAlloc>(())
                        })
                        .expect("read-only operand walk cannot fail");
                    }
                    i = inst.next;
                }
            }
        }

        Ok(candidates)
    }
    fn move_header_step(
        &mut self,
        cand: &HeaderStep,
        latches: &StepLatches,
        targets: &[BlockId],
        tramp: BlockId,
    ) -> Result<(), BadAlloc> {
        let li = cand.loop_id as usize;
        let StepLatches {
            loop_eff,
            loop_edge_lat,
            ..
        } = latches;
        if targets.len() == 1 && tramp == kNoId {
            let lat = targets[0];
            let insert_prev = step_insert_prev(&self.c.body, lat, cand.next, cand.phi);
            let old_prev = previous_in_block(&self.c.body, cand.step_block, cand.step);
            unlink_after(&mut self.c.body, cand.step_block, old_prev, cand.step);
            insert_after(&mut self.c.body, lat, insert_prev, cand.step);
        } else {
            let proto = self.c.body.instructions[cand.step as usize];
            let temp_ty = self.c.body.temps[cand.next as usize].r#type;
            let mut cloned_temps = [kNoId; 8];
            for (ti, &lat) in targets.iter().enumerate() {
                let insert_prev = step_insert_prev(&self.c.body, lat, cand.next, cand.phi);
                let mut clone = proto;
                clone.next = kNoId;
                let new_id = crate::compat::cpp_try!(append_instruction(&mut self.c.body, clone));
                let new_temp =
                    crate::compat::cpp_try!(append_temp(&mut self.c.body, temp_ty, new_id));
                self.c.body.instructions[new_id as usize].result = new_temp;
                insert_after(&mut self.c.body, lat, insert_prev, new_id);
                cloned_temps[ti] = new_temp;
                let old_val = Value::temp(cand.next);
                let new_val = Value::temp(new_temp);
                // Rewrite non-Phi uses of `cand.next` inside `lat`.
                let mut cur = self.c.body.blocks[lat as usize].first;
                while cur != kNoId {
                    let next_cur = self.c.body.instructions[cur as usize].next;
                    if self.c.body.instructions[cur as usize].op != Opcode::Phi {
                        let inst = &mut self.c.body.instructions[cur as usize];
                        for slot in &mut inst.ops {
                            if *slot == old_val {
                                *slot = new_val;
                            }
                        }
                        if inst.extra_count != 0 {
                            let first = inst.extra_first as usize;
                            let count = inst.extra_count as usize;
                            for slot in &mut self.c.body.operands[first..first + count] {
                                if *slot == old_val {
                                    *slot = new_val;
                                }
                            }
                        }
                    }
                    cur = next_cur;
                }
                // Rewrite Phi incoming `(lat, old_val)` in every successor of `lat`,
                // and if `lat` was unwrapped from an empty edge-split latch `edge_b`,
                // also rewrite Phi incoming `(edge_b, old_val)` in every successor of `edge_b`.
                let edge_b = {
                    let (eff, eff_len) = loop_eff[li];
                    let mut found = kNoId;
                    for k in 0..eff_len as usize {
                        if eff[k] == lat && loop_edge_lat[li][k] != kNoId {
                            found = loop_edge_lat[li][k];
                            break;
                        }
                    }
                    found
                };
                for origin in [lat, edge_b] {
                    if origin == kNoId {
                        continue;
                    }
                    let succs = self.c.cfg.succ.row_slice(origin);
                    for &succ in succs {
                        let mut phi_id = self.c.body.blocks[succ as usize].first;
                        while phi_id != kNoId {
                            let phi = self.c.body.instructions[phi_id as usize];
                            if phi.op != Opcode::Phi {
                                break;
                            }
                            let mut k = 0u32;
                            while k + 1 < phi.extra_count {
                                let from =
                                    self.c.body.operands[(phi.extra_first + k) as usize].index;
                                if from == origin {
                                    let slot = &mut self.c.body.operands
                                        [(phi.extra_first + k + 1) as usize];
                                    if *slot == old_val {
                                        *slot = new_val;
                                    }
                                }
                                k += 2;
                            }
                            phi_id = phi.next;
                        }
                    }
                }
            }
            if tramp != kNoId {
                let mut merge_phi = make_instruction(Opcode::Phi, temp_ty);
                merge_phi.location = proto.location;
                merge_phi.extra_first = self.c.body.operands.len() as u32;
                for (ti, &lat) in targets.iter().enumerate() {
                    crate::compat::cpp_try!(vector::push(
                        &mut self.c.body.operands,
                        Value::block(lat)
                    ));
                    crate::compat::cpp_try!(vector::push(
                        &mut self.c.body.operands,
                        Value::temp(cloned_temps[ti])
                    ));
                }
                merge_phi.extra_count = (targets.len() * 2) as u32;
                let merge_id =
                    crate::compat::cpp_try!(append_instruction(&mut self.c.body, merge_phi));
                let merge_temp =
                    crate::compat::cpp_try!(append_temp(&mut self.c.body, temp_ty, merge_id));
                self.c.body.instructions[merge_id as usize].result = merge_temp;
                insert_after(&mut self.c.body, tramp, kNoId, merge_id);
                let old_val = Value::temp(cand.next);
                let merge_val = Value::temp(merge_temp);
                // Rewrite non-Phi uses of `cand.next` inside `tramp`.
                let mut cur = self.c.body.blocks[tramp as usize].first;
                while cur != kNoId {
                    let next_cur = self.c.body.instructions[cur as usize].next;
                    if self.c.body.instructions[cur as usize].op != Opcode::Phi {
                        let inst = &mut self.c.body.instructions[cur as usize];
                        for slot in &mut inst.ops {
                            if *slot == old_val {
                                *slot = merge_val;
                            }
                        }
                        if inst.extra_count != 0 {
                            let first = inst.extra_first as usize;
                            let count = inst.extra_count as usize;
                            for slot in &mut self.c.body.operands[first..first + count] {
                                if *slot == old_val {
                                    *slot = merge_val;
                                }
                            }
                        }
                    }
                    cur = next_cur;
                }
                // Rewrite Phi incoming `(tramp, old_val)` in every successor of `tramp`.
                let tramp_succs = self.c.cfg.succ.row_slice(tramp);
                for &succ in tramp_succs {
                    let mut phi_id = self.c.body.blocks[succ as usize].first;
                    while phi_id != kNoId {
                        let phi = self.c.body.instructions[phi_id as usize];
                        if phi.op != Opcode::Phi {
                            break;
                        }
                        let mut k = 0u32;
                        while k + 1 < phi.extra_count {
                            let from = self.c.body.operands[(phi.extra_first + k) as usize].index;
                            if from == tramp {
                                let slot =
                                    &mut self.c.body.operands[(phi.extra_first + k + 1) as usize];
                                if *slot == old_val {
                                    *slot = merge_val;
                                }
                            }
                            k += 2;
                        }
                        phi_id = phi.next;
                    }
                }
            }
            let old_prev = previous_in_block(&self.c.body, cand.step_block, cand.step);
            unlink_after(&mut self.c.body, cand.step_block, old_prev, cand.step);
        }

        Ok(())
    }
    fn step_latches(&self) -> Result<Option<StepLatches>, BadAlloc> {
        let mut eligible_any = false;
        // For each loop, compute (trampoline, eff_latches[..count]).
        // MERGE_LOOP_LATCHES often creates an empty `jump ^header` trampoline latch
        // whose predecessors are the real multi-latch continuation blocks.
        let mut loop_tramp: Vec<BlockId> = Vec::new();
        let mut loop_eff: Vec<([BlockId; 8], u8)> = Vec::new();
        let mut loop_edge_lat: Vec<[BlockId; 8]> = Vec::new();
        crate::compat::cpp_try!(vector::assign(
            &mut loop_tramp,
            self.forest.loops.len(),
            kNoId
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut loop_eff,
            self.forest.loops.len(),
            ([kNoId; 8], 0u8)
        ));
        crate::compat::cpp_try!(vector::assign(
            &mut loop_edge_lat,
            self.forest.loops.len(),
            [kNoId; 8]
        ));
        for (li, l) in self.forest.loops.iter().enumerate() {
            if l.blocks.len() <= 1 || l.latches.is_empty() || l.latches.contains(&l.header) {
                continue;
            }
            if l.latches.len() == 1 {
                let lat = l.latches[0];
                let preds = self.c.cfg.pred.row_slice(lat);
                let unique = preds
                    .iter()
                    .enumerate()
                    .all(|(i, p)| !preds[i + 1..].contains(p));
                if (2..=8).contains(&preds.len())
                    && unique
                    && preds
                        .iter()
                        .all(|&p| p != l.header && p != lat && in_loop(&self.forest, li as u32, p))
                {
                    let mut eff = [kNoId; 8];
                    for (k, &p) in preds.iter().enumerate() {
                        eff[k] = p;
                    }
                    loop_tramp[li] = lat;
                    loop_eff[li] = (eff, preds.len() as u8);
                    eligible_any = true;
                    continue;
                }
            }
            if l.latches.len() <= 8 {
                let mut eff = [kNoId; 8];
                let mut edge_lat = [kNoId; 8];
                for (k, &lat) in l.latches.iter().enumerate() {
                    let bb = self.c.body.blocks[lat as usize];
                    let is_empty_jump = bb.first != kNoId
                        && bb.first == bb.last
                        && self.c.body.instructions[bb.first as usize].op == Opcode::Jump
                        && self.c.body.instructions[bb.first as usize].ops[0].index == l.header;
                    let preds = self.c.cfg.pred.row_slice(lat);
                    if is_empty_jump
                        && preds.len() == 1
                        && preds[0] != l.header
                        && preds[0] != lat
                        && in_loop(&self.forest, li as u32, preds[0])
                        && !eff[..k].contains(&preds[0])
                        && !l.latches.contains(&preds[0])
                    {
                        eff[k] = preds[0];
                        edge_lat[k] = lat;
                    } else {
                        eff[k] = lat;
                    }
                }
                loop_eff[li] = (eff, l.latches.len() as u8);
                loop_edge_lat[li] = edge_lat;
                eligible_any = true;
            }
        }
        // A step sunk into a latch runs as often as the latch does.  A latch
        // that lies in an inner loop (the inner loop's way out is the outer
        // loop's way back) runs once for each pass of the inner loop, so a
        // step of the outer loop stays where it is.
        if eligible_any {
            for inner in 0..self.forest.loops.len() {
                let outer = self.forest.loops[inner].parent;
                if outer == kNoId {
                    continue;
                }
                let (eff, count) = loop_eff[outer as usize];
                if eff[..count as usize]
                    .iter()
                    .any(|&lat| in_loop(&self.forest, inner as u32, lat))
                {
                    loop_eff[outer as usize].1 = 0;
                }
            }
            eligible_any = loop_eff.iter().any(|e| e.1 != 0);
        }
        if !eligible_any {
            return Ok(None);
        }

        Ok(Some(StepLatches {
            loop_tramp,
            loop_eff,
            loop_edge_lat,
        }))
    }
    fn sink_header_steps_to_latches(&mut self) -> Result<(), BadAlloc> {
        if self.forest.loops.is_empty() {
            return Ok(());
        }
        let Some(latches) = self.step_latches()? else {
            return Ok(());
        };
        let StepLatches {
            loop_tramp,
            loop_eff,
            ..
        } = &latches;
        crate::compat::cpp_try!(self.c.entry_block_of(Some(&SINK_COUNTER_STEPS), true));
        if !self.c.cfg.handler.targets().is_empty() && self.handler_reader.is_empty() {
            let mut reached = Vec::new();
            crate::compat::cpp_try!(find_handler_reached(&self.c.cfg, &mut reached));
            crate::compat::cpp_try!(find_handler_readers(
                &self.c.body,
                &self.c.cfg,
                &reached,
                &mut self.handler_reader,
            ));
        }
        let candidates = self.header_steps(&latches)?;
        let has_eh = !self.c.cfg.handler.targets().is_empty();
        let mut sunk_any = false;
        for cand in &candidates {
            if cand.bad || (cand.has_exit_target && cand.uses_trampoline) {
                continue;
            }
            let li = cand.loop_id as usize;
            let sink_direct_tramp =
                cand.uses_trampoline && cand.used_latch_count == 0 && loop_tramp[li] != kNoId;
            let tramp = if !sink_direct_tramp && cand.uses_trampoline {
                loop_tramp[li]
            } else {
                kNoId
            };
            let (target_buf, target_len) = if sink_direct_tramp {
                let mut one = [kNoId; 8];
                one[0] = loop_tramp[li];
                (one, 1u8)
            } else if tramp != kNoId {
                loop_eff[li]
            } else {
                (cand.used_latches, cand.used_latch_count)
            };
            if target_len == 0 {
                continue;
            }
            let single_move = target_len == 1 && tramp == kNoId && !cand.has_exit_target;
            if cand.iv_other_uses == 0 && !single_move {
                continue;
            }
            let targets = &target_buf[..target_len as usize];
            if targets.len() > 1 && !cand.iv_outside_step {
                let succs = self.c.cfg.succ.row_slice(cand.step_block);
                if !succs.is_empty() && succs.iter().all(|s| targets.contains(s)) {
                    continue;
                }
            }
            let mut safe = true;
            for (ai, &lat) in targets.iter().enumerate() {
                if !self.c.cfg.dominates(cand.step_block, lat) {
                    safe = false;
                    break;
                }
                if targets
                    .iter()
                    .enumerate()
                    .any(|(bi, &other)| bi != ai && self.c.cfg.dominates(lat, other))
                {
                    safe = false;
                    break;
                }
                if has_eh
                    && first_handler_exit(self.c.program(), &self.c.body, &self.c.cfg, lat) != kNoId
                {
                    safe = false;
                    break;
                }
            }
            if !safe {
                continue;
            }
            self.move_header_step(cand, &latches, targets, tramp)?;
            sunk_any = true;
        }
        if sunk_any {
            self.changed = true;
            self.c.invalidate_block_of();
            crate::compat::cpp_try!(super::cfg_cleanup_cpp::restore_definition_order(self.c));
        }
        Ok(())
    }

    fn sink(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.c.ensure_cfg());
        crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest,));
        for loop_id in (0..self.forest.loops.len() as u32).rev() {
            crate::compat::cpp_try!(self.sink_steps(loop_id));
        }
        Ok(self.changed)
    }
    fn sink_late(&mut self) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(self.c.ensure_cfg());
        crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest,));
        crate::compat::cpp_try!(self.sink_header_steps_to_latches());
        Ok(self.changed)
    }
}
impl Drop for StrengthReduction<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.handler_reader));
        drop(std::mem::take(&mut self.reader));
        drop(std::mem::take(&mut self.first_reader));
        drop(std::mem::take(&mut self.uses));
        drop(std::mem::take(&mut self.carried));
        drop(std::mem::take(&mut self.scaled));
        drop(std::mem::take(&mut self.counters));
        drop(std::mem::take(&mut self.forest));
    }
}
pub static REDUCE_STRENGTH: PassFunction = PassFunction {
    run: reduce_strength,
};
pub static SINK_COUNTER_STEPS: PassFunction = PassFunction {
    run: sink_counter_steps,
};
pub static SINK_HEADER_STEPS: PassFunction = PassFunction {
    run: sink_header_steps,
};
pub static LOWER_WIDE_INDEXES: PassFunction = PassFunction {
    run: lower_wide_indexes,
};
pub fn reduce_strength(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = StrengthReduction::new(context);
    pass.run()
}
pub fn sink_counter_steps(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = StrengthReduction::new(context);
    pass.sink()
}
pub fn sink_header_steps(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = StrengthReduction::new(context);
    pass.sink_late()
}
// Lower non-constant wide-object `index obj<S x A> base, idx` (S > 8) into
// `mul i64 idx, S` + `index u8 base, off` after `join_field_tests` has already
// consumed the element extent. This unlocks loop strength reduction, shift/CSE
// folding in `simplify_values`, and x86-64 scaled addressing (`find_scaled_offsets`).
pub fn lower_wide_indexes(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if context.body.pointer_type().pointer_bytes() != 8 {
        return Ok(false);
    }
    let mut changed = false;
    let layout_len = context.body.layout.len();
    for bi in 0..layout_len {
        let block = context.body.layout[bi];
        let mut prev = kNoId;
        let mut i = context.body.blocks[block as usize].first;
        while i != kNoId {
            let inst = context.body.instructions[i as usize];
            let next = inst.next;
            if inst.op == Opcode::Index
                && !inst.ops[1].is(ValueKind::Integer)
                && inst.ops[1].is(ValueKind::Temp)
                && inst.r#type.is_object()
            {
                let stride = storage_bytes(inst.r#type);
                let idx_ty = context.body.temps[inst.ops[1].index as usize].r#type;
                if stride > 8
                    && stride != 16
                    && idx_ty.is_integer()
                    && storage_bytes(idx_ty) == 8
                    && stride <= i64::MAX as u64
                {
                    let scale = crate::compat::cpp_try!(integer_value(
                        &mut context.body,
                        integer_literal(stride as i64),
                    ));
                    let mut mul = make_instruction(Opcode::Binary, Type::scalar(TypeKind::I64));
                    mul.sub = BinaryOp::Mul.0;
                    mul.location = inst.location;
                    mul.ops[0] = inst.ops[1];
                    mul.ops[1] = scale;
                    if inst.index_bounds() == IndexBounds::InBounds {
                        mul.flags = IF_NO_WRAP.0;
                    }
                    let mul_id =
                        crate::compat::cpp_try!(append_instruction(&mut context.body, mul));
                    let mul_temp = crate::compat::cpp_try!(append_temp(
                        &mut context.body,
                        Type::scalar(TypeKind::I64),
                        mul_id,
                    ));
                    context.body.instructions[mul_id as usize].result = mul_temp;
                    insert_after(&mut context.body, block, prev, mul_id);
                    let slot = &mut context.body.instructions[i as usize];
                    slot.r#type = Type::scalar(TypeKind::U8);
                    slot.ops[1] = Value::temp(mul_temp);
                    prev = i;
                    i = next;
                    changed = true;
                    continue;
                }
            }
            prev = i;
            i = next;
        }
    }
    if changed {
        context.invalidate_block_of();
        context.invalidate_uses();
    }
    Ok(changed)
}
