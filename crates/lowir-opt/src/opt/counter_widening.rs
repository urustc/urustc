//! Translation of dev/src/opt/counter_widening.cpp.
use super::function_ir_h::*;
use super::loops_cpp::{find_loops, in_loop, make_loop_preheader};
use super::loops_h::{Loop, LoopForest};
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_cpp::normalize_integer;
use crate::compat::{BadAlloc, vector};

const kSumTerms: usize = 2;
const kSumDepth: u32 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
struct Counter {
    phi_id: InstId,
    step: InstId,
    phi: TempId,
    next: TempId,
    start: Value,
    by: Value,
    is_signed: bool,
    down: bool,
    wanted: bool,
    wide: Value,
    wide_next: Value,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Sum {
    counter: u32,
    stepped: bool,
    offset: i64,
    terms: [Value; kSumTerms],
    count: u32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Read {
    id: InstId,
    previous: InstId,
    sum: Sum,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Rebased {
    base: Value,
    term: Value,
    result: Value,
    r#type: Type,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Extended {
    value: Value,
    result: Value,
}
struct CounterWidening<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    // cfg_ is the same context-owned cfg, reprojected at each demand.
    forest: LoopForest,
    counters: Vec<Counter>,
    reads: Vec<Read>,
    rebased: Vec<Rebased>,
    extended: Vec<Extended>,
    role: Vec<i32>,
    preheader_end: InstId,
    current: u32,
    changed: bool,
}
impl<'a, 'ctx> CounterWidening<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            counters: Vec::new(),
            reads: Vec::new(),
            rebased: Vec::new(),
            extended: Vec::new(),
            role: Vec::new(),
            preheader_end: kNoId,
            current: 0,
            changed: false,
        }
    }
}
impl CounterWidening<'_, '_> {
    fn outside(&self, loop_id: u32, v: Value) -> bool {
        let body_ref = &*self.c.body;
        {
            if v.kind != ValueKind::Temp || v.index < body_ref.parameter_count {
                return true;
            }
            let def = (&body_ref.temps)[v.index as usize].def;
            def != kNoId
                && self.c.block_of[def as usize] != kNoId
                && !in_loop(&self.forest, loop_id, self.c.block_of[def as usize])
        }
    }
    fn literal_of(&self, v: Value, is_signed: bool) -> i64 {
        let bits = (&self.c.body.literals)[v.index as usize].low as u32;
        if is_signed {
            bits as i32 as i64
        } else {
            bits as i64
        }
    }
    fn read_counters(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        {
            let body = &*self.c.body;
            let l = &self.forest.loops[loop_id as usize];
            self.counters.clear();
            if l.latches.len() != 1 {
                return Ok(());
            }
            let mut i = body.blocks[l.header as usize].first;
            while i != kNoId {
                let phi = body.instructions[i as usize];
                if phi.op != Opcode::Phi {
                    break;
                }
                let kind = phi.r#type.kind();
                // A labelled block retains C++ continue's increment point.
                'candidate: {
                    if phi.extra_count != 4 || (kind != TypeKind::I32 && kind != TypeKind::U32) {
                        break 'candidate;
                    }
                    let back = if body.operands[phi.extra_first as usize].index == l.latches[0] {
                        0
                    } else {
                        2
                    };
                    if body.operands[phi.extra_first.wrapping_add(back) as usize].index
                        != l.latches[0]
                    {
                        break 'candidate;
                    }
                    let next =
                        body.operands[phi.extra_first.wrapping_add(back).wrapping_add(1) as usize];
                    if next.kind != ValueKind::Temp
                        || next.index < body.parameter_count
                        || body.temps[next.index as usize].def == kNoId
                    {
                        break 'candidate;
                    }
                    let step = body.temps[next.index as usize].def;
                    let add = body.instructions[step as usize];
                    if add.op != Opcode::Binary
                        || (add.flags & IF_NO_WRAP.0) == 0
                        || add.r#type.kind() != kind
                        || !in_loop(&self.forest, loop_id, self.c.block_of[step as usize])
                    {
                        break 'candidate;
                    }
                    let op = BinaryOp(add.sub);
                    let own = Value::temp(phi.result);
                    let by = if op == BinaryOp::Add && add.ops[0] == own {
                        add.ops[1]
                    } else if op == BinaryOp::Add && add.ops[1] == own {
                        add.ops[0]
                    } else if op == BinaryOp::Sub
                        && add.ops[0] == own
                        && add.ops[1].kind == ValueKind::Integer
                    {
                        add.ops[1]
                    } else {
                        break 'candidate;
                    };
                    if !self.outside(loop_id, by)
                        || !(by.kind == ValueKind::Integer || by.kind == ValueKind::Temp)
                        || (by.kind == ValueKind::Temp
                            && body.temps[by.index as usize].r#type.kind() != kind)
                    {
                        break 'candidate;
                    }
                    let start = body.operands
                        [phi.extra_first.wrapping_add(2 - back).wrapping_add(1) as usize];
                    if start.kind == ValueKind::Temp
                        && body.temps[start.index as usize].r#type.kind() != kind
                    {
                        break 'candidate;
                    }
                    self.role[phi.result as usize] = self.counters.len().wrapping_mul(2) as i32;
                    self.role[next.index as usize] =
                        self.counters.len().wrapping_mul(2).wrapping_add(1) as i32;
                    crate::compat::cpp_try!(vector::push(
                        &mut self.counters,
                        Counter {
                            phi_id: i,
                            step,
                            phi: phi.result,
                            next: next.index,
                            start,
                            by,
                            is_signed: kind == TypeKind::I32,
                            down: op == BinaryOp::Sub,
                            wanted: false,
                            wide: Value::none(),
                            wide_next: Value::none(),
                        },
                    ));
                }
                i = body.instructions[i as usize].next;
            }
        }
        Ok(())
    }
    fn forget_counters(&mut self) {
        for counter in &self.counters {
            self.role[counter.next as usize] = -1;
            self.role[counter.phi as usize] = -1;
        }
    }
    fn add_term(&self, v: Value, is_signed: bool, sum: &mut Sum) -> bool {
        if v.kind == ValueKind::Integer {
            sum.offset = sum.offset.wrapping_add(self.literal_of(v, is_signed));
            return true;
        }
        if v.kind != ValueKind::Temp
            || sum.count as usize == kSumTerms
            || (&self.c.body.temps)[v.index as usize].r#type.kind()
                != if is_signed {
                    TypeKind::I32
                } else {
                    TypeKind::U32
                }
        {
            return false;
        }
        sum.terms[sum.count as usize] = v;
        sum.count += 1;
        true
    }
    fn sum_of(&self, loop_id: u32, v: Value, sum: &mut Sum, depth: u32) -> bool {
        let body_ref = &*self.c.body;
        {
            if v.kind != ValueKind::Temp
                || v.index as usize >= self.role.len()
                || v.index < body_ref.parameter_count
            {
                return false;
            }
            let role = self.role[v.index as usize];
            if role >= 0 {
                sum.counter = role as u32 / 2;
                sum.stepped = (role & 1) != 0;
                return true;
            }
            let def = (&body_ref.temps)[v.index as usize].def;
            if def == kNoId || depth == 0 {
                return false;
            }
            let inst = (&body_ref.instructions)[def as usize];
            if inst.op != Opcode::Binary
                || (inst.flags & IF_NO_WRAP.0) == 0
                || !in_loop(&self.forest, loop_id, self.c.block_of[def as usize])
            {
                return false;
            }
            let op = BinaryOp(inst.sub);
            let kind = inst.r#type.kind();
            if kind != TypeKind::I32 && kind != TypeKind::U32 {
                return false;
            }
            let is_signed = kind == TypeKind::I32;
            if op == BinaryOp::Sub && inst.ops[1].kind == ValueKind::Integer {
                if !self.sum_of(loop_id, inst.ops[0], sum, depth - 1)
                    || self.counters[sum.counter as usize].is_signed != is_signed
                {
                    return false;
                }
                sum.offset = sum
                    .offset
                    .wrapping_sub(self.literal_of(inst.ops[1], is_signed));
                return true;
            }
            if op != BinaryOp::Add {
                return false;
            }
            let first = self.outside(loop_id, inst.ops[1]);
            if !first && !self.outside(loop_id, inst.ops[0]) {
                return false;
            }
            if !self.sum_of(loop_id, inst.ops[if first { 0 } else { 1 }], sum, depth - 1)
                || self.counters[sum.counter as usize].is_signed != is_signed
            {
                return false;
            }
            self.add_term(inst.ops[if first { 1 } else { 0 }], is_signed, sum)
        }
    }
    fn read_loop(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        {
            let body = &*self.c.body;
            let l = &self.forest.loops[loop_id as usize];
            self.reads.clear();
            for &b in &l.blocks {
                let mut previous = kNoId;
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = body.instructions[i as usize];
                    let mut read = Read {
                        id: i,
                        previous,
                        sum: Sum {
                            counter: 0,
                            stepped: false,
                            offset: 0,
                            terms: [Value::none(); kSumTerms],
                            count: 0,
                        },
                    };
                    let v = if inst.op == Opcode::Index {
                        inst.ops[1]
                    } else if inst.op == Opcode::Convert
                        && inst.r#type.kind() == TypeKind::I64
                        && (inst.sub == ConvertOp::SExt.0 || inst.sub == ConvertOp::ZExt.0)
                    {
                        inst.ops[0]
                    } else {
                        Value::none()
                    };
                    if v.kind != ValueKind::None
                        && self.sum_of(loop_id, v, &mut read.sum, kSumDepth)
                    {
                        let counter = &mut self.counters[read.sum.counter as usize];
                        if !(inst.op == Opcode::Convert
                            && (convert_source_type(&inst).kind()
                                != if counter.is_signed {
                                    TypeKind::I32
                                } else {
                                    TypeKind::U32
                                }
                                || (inst.sub == ConvertOp::SExt.0) != counter.is_signed))
                            && !(inst.op == Opcode::Index
                                && body.temps[v.index as usize].r#type.kind()
                                    != body.temps[counter.phi as usize].r#type.kind())
                        {
                            counter.wanted = true;
                            crate::compat::cpp_try!(vector::push(&mut self.reads, read));
                        }
                    }
                    previous = i;
                    i = body.instructions[i as usize].next;
                }
            }
        }
        Ok(())
    }
    fn wanted(&mut self, loop_id: u32) -> Result<bool, BadAlloc> {
        if self.forest.loops[loop_id as usize].preheader != kNoId {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.read_counters(loop_id));
        let mut any = false;
        if !self.counters.is_empty() {
            crate::compat::cpp_try!(self.read_loop(loop_id));
            for counter in &self.counters {
                any = any || counter.wanted;
            }
        }
        self.forget_counters();
        Ok(any)
    }
    fn extended(&mut self, loop_id: u32, v: Value, is_signed: bool) -> Result<Value, BadAlloc> {
        if v.kind == ValueKind::Integer {
            let literal = integer_literal(self.literal_of(v, is_signed));
            return integer_value(&mut self.c.body, literal);
        }
        for known in &self.extended {
            if known.value == v {
                return Ok(known.result);
            }
        }
        let mut widen = make_instruction(Opcode::Convert, Type::scalar(TypeKind::I64));
        widen.sub = if is_signed {
            ConvertOp::SExt.0
        } else {
            ConvertOp::ZExt.0
        };
        set_convert_source_type(
            &mut widen,
            Type::scalar(if is_signed {
                TypeKind::I32
            } else {
                TypeKind::U32
            }),
        );
        widen.ops[0] = v;
        // A local cursor is copied back even on failure; emit_after only
        // publishes it after every fallible body/map operation succeeds.
        let mut at = self.preheader_end;
        let emitted = self.c.emit_after(
            self.forest.loops[loop_id as usize].preheader,
            &mut at,
            widen,
            Type::scalar(TypeKind::I64),
        );
        self.preheader_end = at;
        let result = crate::compat::cpp_try!(emitted);
        crate::compat::cpp_try!(vector::push(
            &mut self.extended,
            Extended { value: v, result },
        ));
        Ok(result)
    }
    fn rebased(
        &mut self,
        loop_id: u32,
        base: Value,
        r#type: Type,
        term: Value,
    ) -> Result<Value, BadAlloc> {
        for known in &self.rebased {
            if known.base == base && known.term == term && known.r#type == r#type {
                return Ok(known.result);
            }
        }
        let mut index = make_instruction(Opcode::Index, r#type);
        index.ops[0] = base;
        index.ops[1] = term;
        let mut at = self.preheader_end;
        let pointer = self.c.body.pointer_type();
        let emitted = self.c.emit_after(
            self.forest.loops[loop_id as usize].preheader,
            &mut at,
            index,
            pointer,
        );
        self.preheader_end = at;
        let result = crate::compat::cpp_try!(emitted);
        crate::compat::cpp_try!(vector::push(
            &mut self.rebased,
            Rebased {
                base,
                term,
                result,
                r#type,
            },
        ));
        Ok(result)
    }
    // counter is an index into counters, which nothing here grows.
    fn widen_counter(&mut self, loop_id: u32, counter: usize) -> Result<(), BadAlloc> {
        let i64 = Type::scalar(TypeKind::I64);
        let narrow = self.c.body.temps[self.counters[counter].phi as usize].r#type;
        self.counters[counter].wide = Value::temp(crate::compat::cpp_try!(append_temp(
            &mut self.c.body,
            i64,
            self.counters[counter].phi_id,
        )));
        self.counters[counter].wide_next = Value::temp(crate::compat::cpp_try!(append_temp(
            &mut self.c.body,
            i64,
            self.counters[counter].step,
        )));
        // Nothing below writes the counter.
        let counter = self.counters[counter];
        let start =
            crate::compat::cpp_try!(self.extended(loop_id, counter.start, counter.is_signed));
        let by = crate::compat::cpp_try!(self.extended(loop_id, counter.by, counter.is_signed));
        let narrowed = |this: &mut Self,
                        wide: Value,
                        result: TempId,
                        block: BlockId,
                        after: InstId|
         -> Result<(), BadAlloc> {
            let mut trunc = make_instruction(Opcode::Convert, narrow);
            trunc.sub = ConvertOp::Trunc.0;
            trunc.flags = IF_EXACT.0;
            set_convert_source_type(&mut trunc, i64);
            trunc.ops[0] = wide;
            trunc.result = result;
            let id = crate::compat::cpp_try!(append_instruction(&mut this.c.body, trunc));
            this.c.body.temps[result as usize].def = id;
            insert_after(&mut this.c.body, block, after, id);
            crate::compat::cpp_try!(vector::resize(
                &mut this.c.block_of,
                this.c.body.instructions.len(),
                kNoId,
            ));
            this.c.block_of[id as usize] = block;
            Ok(())
        };
        {
            let step = &mut self.c.body.instructions[counter.step as usize];
            let op = BinaryOp(step.sub);
            step.r#type = i64;
            step.flags = IF_NO_WRAP.0;
            step.ops[0] = counter.wide;
            step.ops[1] = by;
            step.sub = op.0;
            step.result = counter.wide_next.index;
        }
        let step_block = self.c.block_of[counter.step as usize];
        crate::compat::cpp_try!(narrowed(
            self,
            counter.wide_next,
            counter.next,
            step_block,
            counter.step,
        ));
        {
            let body = &mut *self.c.body;
            let phi = &mut body.instructions[counter.phi_id as usize];
            phi.r#type = i64;
            phi.result = counter.wide.index;
            for k in (0..4).step_by(2) {
                let edge = body.operands[phi.extra_first.wrapping_add(k) as usize].index;
                body.operands[phi.extra_first.wrapping_add(k).wrapping_add(1) as usize] =
                    if edge == self.forest.loops[loop_id as usize].latches[0] {
                        counter.wide_next
                    } else {
                        start
                    };
            }
        }
        let mut last_phi = counter.phi_id;
        let mut i = self.c.body.instructions[last_phi as usize].next;
        while i != kNoId && self.c.body.instructions[i as usize].op == Opcode::Phi {
            last_phi = i;
            i = self.c.body.instructions[i as usize].next;
        }
        let header = self.forest.loops[loop_id as usize].header;
        crate::compat::cpp_try!(narrowed(self, counter.wide, counter.phi, header, last_phi));
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.counters_widened = self.c.stats.counters_widened.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        self.c.stats.counters_widened.pre_increment();
        Ok(())
    }
    // read is an index into reads, which nothing here writes.
    fn full_sum(
        &mut self,
        read: usize,
        block: BlockId,
        at: &mut InstId,
    ) -> Result<Value, BadAlloc> {
        let read = self.reads[read];
        let counter = self.counters[read.sum.counter as usize];
        let loop_id = self.current;
        let i64 = Type::scalar(TypeKind::I64);
        let mut sum = if read.sum.stepped {
            counter.wide_next
        } else {
            counter.wide
        };
        let mut add = |this: &mut Self, term: Value| -> Result<(), BadAlloc> {
            let mut inst = make_instruction(Opcode::Binary, i64);
            inst.sub = BinaryOp::Add.0;
            inst.ops[0] = sum;
            inst.ops[1] = term;
            sum = crate::compat::cpp_try!(this.c.emit_after(block, at, inst, i64));
            Ok(())
        };
        for k in 0..read.sum.count {
            let term = crate::compat::cpp_try!(self.extended(
                loop_id,
                read.sum.terms[k as usize],
                counter.is_signed,
            ));
            crate::compat::cpp_try!(add(self, term));
        }
        if read.sum.offset != 0 {
            let term = crate::compat::cpp_try!(integer_value(
                &mut self.c.body,
                integer_literal(read.sum.offset),
            ));
            crate::compat::cpp_try!(add(self, term));
        }
        Ok(sum)
    }
    // read is an index into reads; its sum is written in place, as in C++.
    fn rewrite(&mut self, loop_id: u32, read: usize) -> Result<(), BadAlloc> {
        let counter = self.counters[self.reads[read].sum.counter as usize];
        if !counter.wanted {
            return Ok(());
        }
        let id = self.reads[read].id as usize;
        let block = self.c.block_of[id];
        let mut at = self.reads[read].previous;
        let i64 = Type::scalar(TypeKind::I64);
        let op = self.c.body.instructions[id].op;
        if op == Opcode::Convert {
            let sum = crate::compat::cpp_try!(self.full_sum(read, block, &mut at));
            let inst = &mut self.c.body.instructions[id];
            let mut copy = make_instruction(Opcode::Copy, i64);
            copy.ops[0] = sum;
            copy.result = inst.result;
            copy.next = inst.next;
            copy.location = inst.location;
            *inst = copy;
            return Ok(());
        }
        let mut base = self.c.body.instructions[id].ops[0];
        let r#type = self.c.body.instructions[id].r#type;
        if self.reads[read].sum.stepped && counter.by.kind == ValueKind::Integer {
            let by = self.literal_of(counter.by, counter.is_signed);
            let sum = &mut self.reads[read].sum;
            sum.offset = sum
                .offset
                .wrapping_add(if counter.down { by.wrapping_neg() } else { by });
            sum.stepped = false;
        }
        let mut offset = if self.reads[read].sum.stepped {
            counter.wide_next
        } else {
            counter.wide
        };
        let rising = counter.by.is(ValueKind::Integer)
            && (if counter.down {
                self.literal_of(counter.by, counter.is_signed)
                    .wrapping_neg()
            } else {
                self.literal_of(counter.by, counter.is_signed)
            }) >= 0;
        let nonnegative = !counter.is_signed
            || (counter.start.is(ValueKind::Integer)
                && self.literal_of(counter.start, true) >= 0
                && rising);
        let ordered_steps = nonnegative
            && (!counter.is_signed || self.reads[read].sum.count == 0)
            && self.reads[read].sum.offset >= 0;
        let mut changed_base = false;
        if self.outside(loop_id, base) && self.reads[read].sum.count != 0 {
            for k in 0..self.reads[read].sum.count {
                base = crate::compat::cpp_try!(self.rebased(
                    loop_id,
                    base,
                    r#type,
                    self.reads[read].sum.terms[k as usize],
                ));
            }
            self.reads[read].sum.count = 0;
            changed_base = true;
        } else if self.reads[read].sum.count != 0 {
            let literal = self.reads[read].sum.offset;
            self.reads[read].sum.offset = 0;
            offset = crate::compat::cpp_try!(self.full_sum(read, block, &mut at));
            self.reads[read].sum.offset = literal;
        }
        if changed_base && !ordered_steps {
            self.c.body.instructions[id].set_index_bounds(IndexBounds::None);
        }
        if self.reads[read].sum.offset == 0 {
            let inst = &mut self.c.body.instructions[id];
            inst.ops[0] = base;
            inst.ops[1] = offset;
            return Ok(());
        }
        let mut scaled = self.c.body.instructions[id];
        if !ordered_steps {
            scaled.set_index_bounds(IndexBounds::None);
        }
        scaled.ops[0] = base;
        scaled.ops[1] = offset;
        let pointer = self.c.body.pointer_type();
        let advanced = crate::compat::cpp_try!(self.c.emit_after(block, &mut at, scaled, pointer));
        if !ordered_steps {
            self.c.body.instructions[id].set_index_bounds(IndexBounds::None);
        }
        self.c.body.instructions[id].ops[0] = advanced;
        let literal = crate::compat::cpp_try!(integer_value(
            &mut self.c.body,
            integer_literal(self.reads[read].sum.offset),
        ));
        self.c.body.instructions[id].ops[1] = literal;
        Ok(())
    }
    fn widen(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        if self.forest.loops[loop_id as usize].preheader == kNoId {
            return Ok(());
        }
        crate::compat::cpp_try!(self.read_counters(loop_id));
        if self.counters.is_empty() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.read_loop(loop_id));
        let mut any = false;
        for counter in &self.counters {
            any = any || counter.wanted;
        }
        if any {
            self.extended.clear();
            self.rebased.clear();
            let preheader = self.forest.loops[loop_id as usize].preheader;
            self.preheader_end = previous_in_block(
                &self.c.body,
                preheader,
                self.c.body.blocks[preheader as usize].last,
            );
            self.current = loop_id;
            for k in 0..self.counters.len() {
                if self.counters[k].wanted {
                    crate::compat::cpp_try!(self.widen_counter(loop_id, k));
                }
            }
            for k in 0..self.reads.len() {
                crate::compat::cpp_try!(self.rewrite(loop_id, k));
            }
            self.changed = true;
        }
        self.forget_counters();
        Ok(())
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest,));
            if self.forest.loops.is_empty() {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&WIDEN_COUNTERS), true));
            crate::compat::cpp_try!(vector::assign(&mut self.role, self.c.body.temps.len(), -1,));
            for _round in 0..16 {
                let mut one = false;
                for loop_id in 0..self.forest.loops.len() as u32 {
                    one = (crate::compat::cpp_try!(self.wanted(loop_id))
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
                crate::compat::cpp_try!(self.c.entry_block_of(Some(&WIDEN_COUNTERS), true));
            }
        }
        for loop_id in (0..self.forest.loops.len() as u32).rev() {
            crate::compat::cpp_try!(self.widen(loop_id));
        }
        if self.changed {
            self.c.invalidate_block_of();
        }
        Ok(self.changed)
    }
}
impl Drop for CounterWidening<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.role));
        drop(std::mem::take(&mut self.extended));
        drop(std::mem::take(&mut self.rebased));
        drop(std::mem::take(&mut self.reads));
        drop(std::mem::take(&mut self.counters));
        drop(std::mem::take(&mut self.forest));
    }
}
// The most instructions one widened recurrence takes.
const kWebMembers: usize = 64;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Outside,
    Narrow,
    Wide,
    Trunc,
    Extend,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Exit {
    user: InstId,
    member: TempId,
}

#[repr(C)]
struct Made {
    from: Value,
    block: BlockId,
    result: Value,
}

struct AccumulatorWidening<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    // cfg_ is the context's CFG, reborrowed where demanded.
    forest: LoopForest,
    first: Vec<u32>,
    users: Vec<InstId>,
    role: Vec<Role>,
    touched: Vec<u8>,
    members: Vec<InstId>,
    exits: Vec<Exit>,
    extended: Vec<Made>,
    defined: Vec<Made>,
    truncated: Vec<Made>,
    narrow: Type,
    wide: Type,
    has_wide: bool,
}

impl<'a, 'ctx> AccumulatorWidening<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            first: Vec::new(),
            users: Vec::new(),
            role: Vec::new(),
            touched: Vec::new(),
            members: Vec::new(),
            exits: Vec::new(),
            extended: Vec::new(),
            defined: Vec::new(),
            truncated: Vec::new(),
            narrow: Type::scalar(TypeKind::Void),
            wide: Type::scalar(TypeKind::Void),
            has_wide: false,
        }
    }
}

impl AccumulatorWidening<'_, '_> {
    fn role_of(&self, v: Value) -> Role {
        let body = &*self.c.body;
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            return Role::Outside;
        }
        let def = body.temps[v.index as usize].def;
        self.role
            .get(def as usize)
            .copied()
            .unwrap_or(Role::Outside)
    }

    fn narrow_valued(&self, v: Value) -> bool {
        let role = self.role_of(v);
        role == Role::Narrow || role == Role::Trunc
    }

    fn low_bits_step(&self, inst: &Instruction) -> bool {
        if inst.op == Opcode::Unary {
            return UnaryOp(inst.sub) == UnaryOp::Neg || UnaryOp(inst.sub) == UnaryOp::BitNot;
        }
        if inst.op != Opcode::Binary {
            return false;
        }
        match BinaryOp(inst.sub) {
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::And
            | BinaryOp::Or
            | BinaryOp::Xor => true,
            BinaryOp::Shl => {
                inst.ops[1].is(ValueKind::Integer)
                    && (&self.c.body.literals)[inst.ops[1].index as usize].low
                        < u64::from(integer_bits(self.narrow.kind()))
            }
            _ => false,
        }
    }

    fn fits_wide(&mut self, ty: Type) -> bool {
        if self.has_wide {
            return ty == self.wide;
        }
        let kind = ty.kind();
        if kind != TypeKind::I32 && kind != TypeKind::U32 && kind != TypeKind::I64 {
            return false;
        }
        self.wide = ty;
        self.has_wide = true;
        true
    }

    fn truncated_source(&self, v: Value) -> Value {
        let body = &*self.c.body;
        if !v.is(ValueKind::Temp)
            || v.index < body.parameter_count
            || body.temps[v.index as usize].def == kNoId
        {
            return Value::none();
        }
        let def = &body.instructions[body.temps[v.index as usize].def as usize];
        if def.op != Opcode::Convert
            || ConvertOp(def.sub) != ConvertOp::Trunc
            || !def.ops[0].is(ValueKind::Temp)
            || body.temps[def.ops[0].index as usize].r#type != self.wide
        {
            return Value::none();
        }
        def.ops[0]
    }

    fn join(&mut self, loop_id: u32, user: InstId, from: TempId) -> Result<bool, BadAlloc> {
        if self.role[user as usize] != Role::Outside {
            return Ok(true);
        }
        let block = self.c.block_of[user as usize];
        if block == kNoId {
            return Ok(false);
        }
        let inst = (&self.c.body.instructions)[user as usize];
        let narrow = self.narrow_valued(Value::temp(from));
        if !in_loop(&self.forest, loop_id, block) {
            if !narrow {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::push(&mut self.exits, Exit { user, member: from }));
            return Ok(true);
        }
        if self.touched[user as usize] != 0 {
            return Ok(false);
        }
        let convert = inst.op == Opcode::Convert;
        let op = ConvertOp(inst.sub);
        let role = if narrow
            && inst.r#type == self.narrow
            && (inst.op == Opcode::Phi || self.low_bits_step(&inst))
        {
            Role::Narrow
        } else if narrow
            && convert
            && (op == ConvertOp::SExt || op == ConvertOp::ZExt)
            && self.fits_wide(inst.r#type)
        {
            Role::Extend
        } else if !narrow && convert && op == ConvertOp::Trunc && inst.r#type == self.narrow {
            Role::Trunc
        } else if !narrow && inst.r#type == self.wide && self.low_bits_step(&inst) {
            Role::Wide
        } else {
            Role::Outside
        };
        if role == Role::Outside || self.members.len() == kWebMembers {
            return Ok(false);
        }
        self.role[user as usize] = role;
        crate::compat::cpp_try!(vector::push(&mut self.members, user));
        Ok(true)
    }

    fn collect(&mut self, loop_id: u32, phi: InstId) -> Result<bool, BadAlloc> {
        crate::compat::cpp_try!(vector::assign(&mut self.members, 1, phi));
        self.exits.clear();
        self.narrow = self.c.body.instructions[phi as usize].r#type;
        self.has_wide = false;
        self.role[phi as usize] = Role::Narrow;
        let mut n = 0;
        while n < self.members.len() {
            let t = self.c.body.instructions[self.members[n] as usize].result as usize;
            for u in self.first[t]..self.first[t + 1] {
                if !crate::compat::cpp_try!(self.join(loop_id, self.users[u as usize], t as TempId))
                {
                    return Ok(false);
                }
            }
            n += 1;
        }
        Ok(true)
    }

    fn narrow_operand(&mut self, loop_id: u32, v: Value, from: BlockId, gain: &mut i32) -> bool {
        if self.narrow_valued(v) || v.is(ValueKind::Integer) {
            return true;
        }
        if !v.is(ValueKind::Temp) {
            return false;
        }
        if !self.has_wide
            && v.index >= self.c.body.parameter_count
            && self.c.body.temps[v.index as usize].def != kNoId
        {
            let body = &*self.c.body;
            let def = &body.instructions[body.temps[v.index as usize].def as usize];
            if def.op == Opcode::Convert
                && ConvertOp(def.sub) == ConvertOp::Trunc
                && def.ops[0].is(ValueKind::Temp)
            {
                let wide = body.temps[def.ops[0].index as usize].r#type;
                self.fits_wide(wide);
            }
        }
        if !self.truncated_source(v).is(ValueKind::None) {
            *gain += 1;
            return true;
        }
        if from != kNoId {
            return !in_loop(&self.forest, loop_id, from);
        }
        let body = &*self.c.body;
        let def = if v.index < body.parameter_count {
            kNoId
        } else {
            body.temps[v.index as usize].def
        };
        if def != kNoId && def as usize >= self.touched.len() {
            return false;
        }
        def == kNoId
            || (self.c.block_of[def as usize] != kNoId
                && !in_loop(&self.forest, loop_id, self.c.block_of[def as usize]))
    }

    fn worth(&mut self, loop_id: u32) -> bool {
        let mut gain = 0;
        for n in 0..self.members.len() {
            let id = self.members[n] as usize;
            // narrow_operand writes only the pass-local wide type.
            let inst = self.c.body.instructions[id];
            let role = self.role[id];
            gain += i32::from(role != Role::Wide && inst.op != Opcode::Phi);
            if role != Role::Narrow {
                continue;
            }
            if inst.op == Opcode::Phi {
                for k in (0..inst.extra_count as usize).step_by(2) {
                    let at = inst.extra_first as usize + k;
                    if !self.narrow_operand(
                        loop_id,
                        self.c.body.operands[at + 1],
                        self.c.body.operands[at].index,
                        &mut gain,
                    ) {
                        return false;
                    }
                }
                continue;
            }
            for k in 0..if inst.op == Opcode::Unary { 1 } else { 2 } {
                if !self.narrow_operand(loop_id, inst.ops[k], kNoId, &mut gain) {
                    return false;
                }
            }
        }
        if !self.has_wide {
            self.fits_wide(Type::scalar(
                if matches!(self.narrow.kind(), TypeKind::I8 | TypeKind::I16) {
                    TypeKind::I32
                } else {
                    TypeKind::U32
                },
            ));
        }
        let body = &*self.c.body;
        for exit in &self.exits {
            let user = &body.instructions[exit.user as usize];
            let mut k = 0;
            while user.op == Opcode::Phi && k < user.extra_count as usize {
                let at = user.extra_first as usize + k;
                if body.operands[at + 1] == Value::temp(exit.member)
                    && in_loop(&self.forest, loop_id, body.operands[at].index)
                {
                    gain -= 1;
                }
                k += 2;
            }
        }
        gain > 0
    }

    fn resolve(&self, mut v: Value) -> Value {
        let body = &*self.c.body;
        let mut role = self.role_of(v);
        while role == Role::Trunc || role == Role::Extend {
            v = body.instructions[body.temps[v.index as usize].def as usize].ops[0];
            role = self.role_of(v);
        }
        v
    }

    fn convert(
        body: &mut FunctionBody,
        source: Type,
        op: ConvertOp,
        ty: Type,
        v: Value,
        block: BlockId,
        after: InstId,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Convert, ty);
        inst.sub = op.0;
        set_convert_source_type(&mut inst, source);
        inst.ops[0] = v;
        let id = append_instruction(body, inst)?;
        let result = crate::compat::cpp_try!(append_temp(body, ty, id));
        body.instructions[id as usize].result = result;
        insert_after(body, block, after, id);
        Ok(Value::temp(result))
    }

    fn at_block_end(
        body: &mut FunctionBody,
        made: &mut Vec<Made>,
        source: Type,
        op: ConvertOp,
        ty: Type,
        v: Value,
        block: BlockId,
    ) -> Result<Value, BadAlloc> {
        for m in &*made {
            if m.from == v && m.block == block {
                return Ok(m.result);
            }
        }
        let after = previous_in_block(body, block, body.blocks[block as usize].last);
        let result = crate::compat::cpp_try!(Self::convert(body, source, op, ty, v, block, after));
        crate::compat::cpp_try!(vector::push(
            made,
            Made {
                from: v,
                block,
                result
            }
        ));
        Ok(result)
    }

    fn wide_operand(&mut self, loop_id: u32, v: Value, from: BlockId) -> Result<Value, BadAlloc> {
        {
            if v.is(ValueKind::Integer) {
                let literal = (&self.c.body.literals)[v.index as usize];
                let literal = normalize_integer(self.wide, normalize_integer(self.narrow, literal));
                return integer_value(&mut self.c.body, literal);
            }
            let source = self.truncated_source(v);
            if !source.is(ValueKind::None) {
                return Ok(source);
            }
            let sign = self.narrow.kind() == TypeKind::I8 || self.narrow.kind() == TypeKind::I16;
            let op = if sign {
                ConvertOp::SExt
            } else {
                ConvertOp::ZExt
            };
            let def = if v.index < self.c.body.parameter_count {
                kNoId
            } else {
                (&self.c.body.temps)[v.index as usize].def
            };
            if def != kNoId {
                self.touched[def as usize] = 1;
            }
            let preheader = self.forest.loops[loop_id as usize].preheader;
            if from != kNoId || preheader != kNoId {
                return Self::at_block_end(
                    &mut self.c.body,
                    &mut self.extended,
                    self.narrow,
                    op,
                    self.wide,
                    v,
                    if from != kNoId { from } else { preheader },
                );
            }
            let block = if def == kNoId {
                (&self.c.body.layout)[0]
            } else {
                self.c.block_of[def as usize]
            };
            for m in &self.defined {
                if m.from == v {
                    return Ok(m.result);
                }
            }
            let mut after = def;
            if def == kNoId || (&self.c.body.instructions)[def as usize].op == Opcode::Phi {
                after = kNoId;
                let mut i = (&self.c.body.blocks)[block as usize].first;
                let body_ref = &*self.c.body;
                while i != kNoId && (&body_ref.instructions)[i as usize].op == Opcode::Phi {
                    after = i;
                    i = (&body_ref.instructions)[i as usize].next;
                }
            }
            let result = crate::compat::cpp_try!(Self::convert(
                &mut self.c.body,
                self.narrow,
                op,
                self.wide,
                v,
                block,
                after
            ));
            crate::compat::cpp_try!(vector::push(
                &mut self.defined,
                Made {
                    from: v,
                    block,
                    result
                }
            ));
            Ok(result)
        }
    }

    fn rewrite(&mut self, loop_id: u32) -> Result<(), BadAlloc> {
        self.extended.clear();
        self.defined.clear();
        self.truncated.clear();
        for n in 0..self.members.len() {
            let id = self.members[n] as usize;
            let role = self.role[id];
            self.touched[id] = 1;
            if role == Role::Trunc || role == Role::Extend {
                continue;
            }
            let narrow = role == Role::Narrow;
            let inst = (&self.c.body.instructions)[id];
            if inst.op == Opcode::Phi {
                for k in (0..inst.extra_count as usize).step_by(2) {
                    let at = inst.extra_first as usize + k;
                    let v = (&self.c.body.operands)[at + 1];
                    let wide = if self.role_of(v) != Role::Outside {
                        self.resolve(v)
                    } else {
                        let from = (&self.c.body.operands)[at].index;
                        crate::compat::cpp_try!(self.wide_operand(loop_id, v, from))
                    };
                    (&mut self.c.body.operands)[at + 1] = wide;
                }
            } else {
                for k in 0..if inst.op == Opcode::Unary { 1 } else { 2 } {
                    let v = (&self.c.body.instructions)[id].ops[k];
                    let wide = if self.role_of(v) != Role::Outside {
                        self.resolve(v)
                    } else if narrow {
                        crate::compat::cpp_try!(self.wide_operand(loop_id, v, kNoId))
                    } else {
                        v
                    };
                    (&mut self.c.body.instructions)[id].ops[k] = wide;
                }
            }
            let body = &mut *self.c.body;
            let changed = &mut body.instructions[id];
            changed.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
            if narrow {
                changed.r#type = self.wide;
                body.temps[changed.result as usize].r#type = self.wide;
            }
        }
        for exit in &self.exits {
            let user = exit.user as usize;
            self.touched[user] = 1;
            let member = Value::temp(exit.member);
            let wide = self.resolve(member);
            let inst = (&self.c.body.instructions)[user];
            if inst.op == Opcode::Phi {
                for k in (0..inst.extra_count as usize).step_by(2) {
                    let at = inst.extra_first as usize + k;
                    if (&self.c.body.operands)[at + 1] == member {
                        let block = (&self.c.body.operands)[at].index;
                        let truncated = crate::compat::cpp_try!(Self::at_block_end(
                            &mut self.c.body,
                            &mut self.truncated,
                            self.wide,
                            ConvertOp::Trunc,
                            self.narrow,
                            wide,
                            block
                        ));
                        (&mut self.c.body.operands)[at + 1] = truncated;
                    }
                }
                continue;
            }
            let mut truncated = Value::none();
            let block = self.c.block_of[user];
            for k in 0..3 {
                if (&self.c.body.instructions)[user].ops[k] == member {
                    if truncated.is(ValueKind::None) {
                        let after = previous_in_block(&self.c.body, block, exit.user);
                        truncated = crate::compat::cpp_try!(Self::convert(
                            &mut self.c.body,
                            self.wide,
                            ConvertOp::Trunc,
                            self.narrow,
                            wide,
                            block,
                            after
                        ));
                    }
                    (&mut self.c.body.instructions)[user].ops[k] = truncated;
                }
            }
            for k in 0..inst.extra_count as usize {
                let at = inst.extra_first as usize + k;
                if (&self.c.body.operands)[at] == member {
                    if truncated.is(ValueKind::None) {
                        let after = previous_in_block(&self.c.body, block, exit.user);
                        truncated = crate::compat::cpp_try!(Self::convert(
                            &mut self.c.body,
                            self.wide,
                            ConvertOp::Trunc,
                            self.narrow,
                            wide,
                            block,
                            after
                        ));
                    }
                    (&mut self.c.body.operands)[at] = truncated;
                }
            }
        }
        let body_ref = &mut *self.c.body;
        for &id in &self.members {
            if self.role[id as usize] == Role::Trunc || self.role[id as usize] == Role::Extend {
                let block = self.c.block_of[id as usize];
                let previous = previous_in_block(&*body_ref, block, id);
                unlink_after(&mut *body_ref, block, previous, id);
            }
        }
        Ok(())
    }

    fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            let mut any = false;
            let body_ref = &*self.c.body;
            for &b in &body_ref.layout {
                let mut i = (&body_ref.blocks)[b as usize].first;
                while i != kNoId && (&body_ref.instructions)[i as usize].op == Opcode::Phi && !any {
                    let inst = &(&body_ref.instructions)[i as usize];
                    let kind = inst.r#type.kind();
                    any = matches!(
                        kind,
                        TypeKind::I8 | TypeKind::I16 | TypeKind::U8 | TypeKind::U16
                    );
                    i = inst.next;
                }
            }
            if !any {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
            if self.forest.loops.is_empty() {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&WIDEN_ACCUMULATORS), true));
            let body_on_entry = &*self.c.body;
            crate::compat::cpp_try!(vector::assign(
                &mut self.first,
                body_on_entry.temps.len() + 1,
                0
            ));
            for &b in &body_on_entry.layout {
                let mut i = body_on_entry.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body_on_entry.instructions[i as usize];
                    crate::compat::cpp_try!(for_each_operand_const(body_on_entry, inst, |v| {
                        if v.is(ValueKind::Temp) {
                            let count = &mut self.first[v.index as usize + 1];
                            *count = count.wrapping_add(1);
                        }
                        Ok::<_, BadAlloc>(())
                    }));
                    i = inst.next;
                }
            }
            for t in 1..self.first.len() {
                self.first[t] = self.first[t].wrapping_add(self.first[t - 1]);
            }
            crate::compat::cpp_try!(vector::resize(
                &mut self.users,
                self.first[self.first.len() - 1] as usize,
                0
            ));
            let mut fill = Vec::new();
            crate::compat::cpp_try!(vector::insert_copy(
                &mut fill,
                &self.first[..self.first.len() - 1]
            ));
            for &b in &body_on_entry.layout {
                let mut i = body_on_entry.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body_on_entry.instructions[i as usize];
                    crate::compat::cpp_try!(for_each_operand_const(body_on_entry, inst, |v| {
                        if v.is(ValueKind::Temp) {
                            let at = &mut fill[v.index as usize];
                            self.users[*at as usize] = i;
                            *at = at.wrapping_add(1);
                        }
                        Ok::<_, BadAlloc>(())
                    }));
                    i = inst.next;
                }
            }
            crate::compat::cpp_try!(vector::assign(
                &mut self.role,
                body_on_entry.instructions.len(),
                Role::Outside
            ));
            crate::compat::cpp_try!(vector::assign(
                &mut self.touched,
                body_on_entry.instructions.len(),
                0
            ));
            let mut changed = false;
            for loop_id in 0..self.forest.loops.len() as u32 {
                let mut i = (&self.c.body.blocks)
                    [self.forest.loops[loop_id as usize].header as usize]
                    .first;
                while i != kNoId && (&self.c.body.instructions)[i as usize].op == Opcode::Phi {
                    let kind = (&self.c.body.instructions)[i as usize].r#type.kind();
                    if matches!(
                        kind,
                        TypeKind::I8 | TypeKind::I16 | TypeKind::U8 | TypeKind::U16
                    ) && self.touched[i as usize] == 0
                    {
                        if crate::compat::cpp_try!(self.collect(loop_id, i)) && self.worth(loop_id)
                        {
                            crate::compat::cpp_try!(self.rewrite(loop_id));
                            changed = true;
                        }
                        for &id in &self.members {
                            self.role[id as usize] = Role::Outside;
                        }
                    }
                    i = (&self.c.body.instructions)[i as usize].next;
                }
            }
            if changed {
                self.c.invalidate_block_of();
            }
            Ok(changed)
        }
    }
}

impl Drop for AccumulatorWidening<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.truncated));
        drop(std::mem::take(&mut self.defined));
        drop(std::mem::take(&mut self.extended));
        drop(std::mem::take(&mut self.exits));
        drop(std::mem::take(&mut self.members));
        drop(std::mem::take(&mut self.touched));
        drop(std::mem::take(&mut self.role));
        drop(std::mem::take(&mut self.users));
        drop(std::mem::take(&mut self.first));
        drop(std::mem::take(&mut self.forest));
    }
}

pub static WIDEN_COUNTERS: PassFunction = PassFunction {
    run: widen_counters,
};
pub fn widen_counters(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = CounterWidening::new(context);
    pass.run()
}

pub static WIDEN_ACCUMULATORS: PassFunction = PassFunction {
    run: widen_accumulators,
};

pub fn widen_accumulators(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = AccumulatorWidening::new(context);
    pass.run()
}
