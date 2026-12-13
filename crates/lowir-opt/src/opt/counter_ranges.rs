//! Translation of dev/src/opt/counter_ranges.cpp.
use super::function_ir_h::*;
use super::loops_cpp::{find_loops, in_loop};
use super::loops_h::{Loop, LoopForest};
use super::lowir_builder_cpp::integer_literal;
use super::lowir_instruction_h::*;
use super::lowir_model_h::integer_bits;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::normalize_integer;
use crate::compat::{BadAlloc, vector};

struct Counter {
    value: TempId,
    next: TempId,
    init: Value,
}
impl Default for Counter {
    fn default() -> Self {
        Self {
            value: 0,
            next: 0,
            init: Value::none(),
        }
    }
}

fn counter(body: &FunctionBody, r#loop: &Loop, id: InstId, out: &mut Counter) -> bool {
    let phi = &body.instructions[id as usize];
    if phi.extra_count != 4 || r#loop.latches.len() != 1 {
        return false;
    }
    let next = phi_incoming(body, phi, r#loop.latches[0]);
    if !next.is(ValueKind::Temp) || body.temps[next.index as usize].def == kNoId {
        return false;
    }
    out.value = phi.result;
    out.next = next.index;
    for k in (0..phi.extra_count).step_by(2) {
        if body.operands[(phi.extra_first + k) as usize].index != r#loop.latches[0] {
            out.init = body.operands[(phi.extra_first + k + 1) as usize];
        }
    }
    let step = &body.instructions[body.temps[next.index as usize].def as usize];
    step.op == Opcode::Binary
        && step.r#type == phi.r#type
        && BinaryOp(step.sub) == BinaryOp::Add
        && step.ops[0] == Value::temp(phi.result)
        && step.ops[1].is(ValueKind::Integer)
        && normalize_integer(step.r#type, body.literals[step.ops[1].index as usize]).low == 1
}
#[derive(Clone, Copy, Default)]
struct Interval {
    lo: i128,
    hi: i128,
}
#[derive(Clone, Copy, Default)]
struct Node {
    temp: TempId,
    range: Interval,
    ready: bool,
}
struct BoundedPhis<'a, 'ctx> {
    c: &'a FunctionContext<'ctx>,
    body: &'a FunctionBody,
    forest: &'a LoopForest,
    r#loop: u32,
    r#type: Type,
    minimum: i128,
    maximum: i128,
    hypothesis: Interval,
    phis: [TempId; 8],
    nodes: [Node; 64],
    phi_count: u32,
    node_count: u32,
    remaining: u32,
    useful: bool,
}
impl<'a, 'ctx> BoundedPhis<'a, 'ctx> {
    fn new(
        c: &'a FunctionContext<'ctx>,
        body: &'a FunctionBody,
        forest: &'a LoopForest,
        r#loop: u32,
        r#type: Type,
    ) -> Self {
        let limit = 1i128 << (integer_bits(r#type.kind()) - 1);
        Self {
            c,
            body,
            forest,
            r#loop,
            r#type,
            minimum: -limit,
            maximum: limit - 1,
            hypothesis: Interval::default(),
            phis: [0; 8],
            nodes: [Node::default(); 64],
            phi_count: 0,
            node_count: 0,
            remaining: 128,
            useful: false,
        }
    }
    fn seeds(&mut self) -> bool {
        let r#loop = &self.forest.loops[self.r#loop as usize];
        self.hypothesis = Interval {
            lo: self.maximum,
            hi: self.minimum,
        };
        let mut id = self.body.blocks[r#loop.header as usize].first;
        while id != kNoId && self.body.instructions[id as usize].op == Opcode::Phi {
            let phi = &self.body.instructions[id as usize];
            if phi.r#type == self.r#type {
                if self.phi_count == 8 {
                    return false;
                }
                self.phis[self.phi_count as usize] = phi.result;
                self.phi_count += 1;
                let (mut entered, mut carried) = (false, false);
                for k in (0..phi.extra_count).step_by(2) {
                    let pred = self.body.operands[(phi.extra_first + k) as usize].index;
                    let v = self.body.operands[(phi.extra_first + k + 1) as usize];
                    if pred == r#loop.latches[0] {
                        carried = true;
                        continue;
                    }
                    if in_loop(self.forest, self.r#loop, pred) || !v.is(ValueKind::Integer) {
                        return false;
                    }
                    let seed = normalize_integer(self.r#type, self.body.literals[v.index as usize])
                        .low as i64;
                    if seed < 0 {
                        return false;
                    }
                    self.hypothesis.lo = self.hypothesis.lo.min(i128::from(seed));
                    self.hypothesis.hi = self.hypothesis.hi.max(i128::from(seed));
                    entered = true;
                }
                if !entered || !carried {
                    return false;
                }
            }
            id = self.body.instructions[id as usize].next;
        }
        self.phi_count != 0 && self.hypothesis.lo < self.hypothesis.hi
    }
    fn header_range(&self, v: Value, r#use: BlockId, result: &mut Interval) {
        let r#loop = &self.forest.loops[self.r#loop as usize];
        if r#use == r#loop.header || !in_loop(self.forest, self.r#loop, r#use) {
            return;
        }
        let term = &self.body.instructions[self.body.blocks[r#loop.header as usize].last as usize];
        if term.op != Opcode::Branch || !term.ops[0].is(ValueKind::Temp) {
            return;
        }
        let on_true = in_loop(self.forest, self.r#loop, term.ops[1].index);
        if on_true == in_loop(self.forest, self.r#loop, term.ops[2].index) {
            return;
        }
        let def = self.body.temps[term.ops[0].index as usize].def;
        if def == kNoId {
            return;
        }
        let cmp = &self.body.instructions[def as usize];
        if cmp.op != Opcode::Compare || cmp.r#type != self.r#type {
            return;
        }
        for side in 0..2 {
            if cmp.ops[side] != v {
                continue;
            }
            let other = cmp.ops[1 - side];
            let mut range = Interval::default();
            let mut known = other.is(ValueKind::Integer);
            if known {
                let n = normalize_integer(self.r#type, self.body.literals[other.index as usize]).low
                    as i64;
                range = Interval {
                    lo: i128::from(n),
                    hi: i128::from(n),
                };
            } else {
                for k in 0..self.phi_count {
                    if other.is(ValueKind::Temp) && other.index == self.phis[k as usize] {
                        range = self.hypothesis;
                        known = true;
                    }
                }
            }
            if !known {
                continue;
            }
            let mut pred = ComparePredicate(cmp.sub);
            if side != 0 {
                pred = swapped(pred);
            }
            if !on_true {
                pred = inverted(pred);
            }
            if pred == ComparePredicate::Lt
                || pred == ComparePredicate::Le
                || pred == ComparePredicate::Eq
            {
                result.hi = result
                    .hi
                    .min(range.hi - i128::from(pred == ComparePredicate::Lt));
            }
            if pred == ComparePredicate::Gt
                || pred == ComparePredicate::Ge
                || pred == ComparePredicate::Eq
            {
                result.lo = result
                    .lo
                    .max(range.lo + i128::from(pred == ComparePredicate::Gt));
            }
        }
    }
    fn value(&mut self, v: Value, result: &mut Interval, r#use: BlockId) -> bool {
        if self.remaining == 0 {
            return false;
        }
        self.remaining -= 1;
        if v.is(ValueKind::Integer) {
            let x = normalize_integer(self.r#type, self.body.literals[v.index as usize]).low as i64;
            *result = Interval {
                lo: i128::from(x),
                hi: i128::from(x),
            };
            return true;
        }
        if !v.is(ValueKind::Temp) || self.body.temps[v.index as usize].r#type != self.r#type {
            return false;
        }
        for k in 0..self.phi_count {
            if v.index == self.phis[k as usize] {
                *result = self.hypothesis;
                self.header_range(v, r#use, result);
                return result.lo <= result.hi;
            }
        }
        for k in 0..self.node_count {
            if self.nodes[k as usize].temp == v.index {
                *result = self.nodes[k as usize].range;
                return self.nodes[k as usize].ready;
            }
        }
        let def = self.body.temps[v.index as usize].def;
        if self.node_count == 64
            || def == kNoId
            || self.c.block_of[def as usize] == kNoId
            || !in_loop(self.forest, self.r#loop, self.c.block_of[def as usize])
        {
            return false;
        }
        let k = self.node_count as usize;
        self.node_count += 1;
        self.nodes[k] = Node {
            temp: v.index,
            range: Interval { lo: 0, hi: 0 },
            ready: false,
        };
        let inst = self.body.instructions[def as usize];
        if !self.instruction(&inst, result, self.c.block_of[def as usize])
            || result.lo < self.minimum
            || result.hi > self.maximum
        {
            return false;
        }
        self.nodes[k].range = *result;
        self.nodes[k].ready = true;
        true
    }
    fn instruction(&mut self, inst: &Instruction, result: &mut Interval, block: BlockId) -> bool {
        if inst.r#type != self.r#type {
            return false;
        }
        if inst.op == Opcode::Copy || inst.op == Opcode::Const {
            return self.value(inst.ops[0], result, block);
        }
        if inst.op == Opcode::Binary {
            return self.arithmetic(inst, result, block);
        }
        if inst.op != Opcode::Phi && inst.op != Opcode::Select {
            return false;
        }
        *result = Interval {
            lo: self.maximum,
            hi: self.minimum,
        };
        let count = if inst.op == Opcode::Phi {
            inst.extra_count / 2
        } else {
            2
        };
        for k in 0..count {
            let mut part = Interval::default();
            let v = if inst.op == Opcode::Phi {
                self.body.operands[(inst.extra_first + 2 * k + 1) as usize]
            } else {
                inst.ops[(k + 1) as usize]
            };
            if !self.value(
                v,
                &mut part,
                if inst.op == Opcode::Phi {
                    self.body.operands[(inst.extra_first + 2 * k) as usize].index
                } else {
                    block
                },
            ) {
                return false;
            }
            result.lo = result.lo.min(part.lo);
            result.hi = result.hi.max(part.hi);
        }
        count != 0
    }
    fn arithmetic(&mut self, inst: &Instruction, result: &mut Interval, block: BlockId) -> bool {
        let op = BinaryOp(inst.sub);
        if op != BinaryOp::Add && op != BinaryOp::Sub && op != BinaryOp::Div && op != BinaryOp::Mod
        {
            return false;
        }
        let (mut a, mut b) = (Interval::default(), Interval::default());
        if !self.value(inst.ops[0], &mut a, block) || !self.value(inst.ops[1], &mut b, block) {
            return false;
        }
        if op == BinaryOp::Add {
            *result = Interval {
                lo: a.lo + b.lo,
                hi: a.hi + b.hi,
            };
        } else if op == BinaryOp::Sub {
            *result = Interval {
                lo: a.lo - b.hi,
                hi: a.hi - b.lo,
            };
        } else {
            if b.lo != b.hi || b.lo <= 0 {
                return false;
            }
            *result = if op == BinaryOp::Div {
                Interval {
                    lo: a.lo / b.lo,
                    hi: a.hi / b.lo,
                }
            } else {
                Interval {
                    lo: if a.lo < 0 { 1 - b.lo } else { 0 },
                    hi: if a.hi > 0 { b.lo - 1 } else { 0 },
                }
            };
            let divisor = b.lo as u64;
            self.useful = self.useful || (a.lo >= 0 && (divisor & (divisor - 1)) == 0);
        }
        true
    }
    fn update(&mut self, v: Value, result: &mut Interval) -> bool {
        if !self.value(
            v,
            result,
            self.forest.loops[self.r#loop as usize].latches[0],
        ) {
            return false;
        }
        let r#loop = &self.forest.loops[self.r#loop as usize];
        let term =
            self.body.instructions[self.body.blocks[r#loop.latches[0] as usize].last as usize];
        if term.op != Opcode::Branch || !term.ops[0].is(ValueKind::Temp) {
            return true;
        }
        let def = self.body.temps[term.ops[0].index as usize].def;
        if def == kNoId {
            return true;
        }
        let cmp = self.body.instructions[def as usize];
        if cmp.op != Opcode::Compare
            || cmp.r#type != self.r#type
            || term.ops[1].index == term.ops[2].index
        {
            return true;
        }
        for side in 0..2 {
            let mut other = Interval::default();
            if cmp.ops[side] != v || !self.value(cmp.ops[1 - side], &mut other, r#loop.latches[0]) {
                continue;
            }
            let mut pred = ComparePredicate(cmp.sub);
            if side != 0 {
                pred = swapped(pred);
            }
            if term.ops[1].index != r#loop.header {
                pred = inverted(pred);
            }
            if pred == ComparePredicate::Lt
                || pred == ComparePredicate::Le
                || pred == ComparePredicate::Eq
            {
                result.hi = result
                    .hi
                    .min(other.hi - i128::from(pred == ComparePredicate::Lt));
            }
            if pred == ComparePredicate::Gt
                || pred == ComparePredicate::Ge
                || pred == ComparePredicate::Eq
            {
                result.lo = result
                    .lo
                    .max(other.lo + i128::from(pred == ComparePredicate::Gt));
            }
        }
        result.lo <= result.hi
    }
    fn mark(&mut self, nonnegative: &mut Vec<u8>) -> Result<(), BadAlloc> {
        if !self.seeds() {
            return Ok(());
        }
        let r#loop = &self.forest.loops[self.r#loop as usize];
        for k in 0..self.phi_count {
            let mut range = Interval::default();
            let phi = self.body.instructions
                [self.body.temps[self.phis[k as usize] as usize].def as usize];
            if !self.update(phi_incoming(self.body, &phi, r#loop.latches[0]), &mut range)
                || range.lo < self.hypothesis.lo
                || range.hi > self.hypothesis.hi
            {
                return Ok(());
            }
        }
        if !self.useful {
            return Ok(());
        }
        if nonnegative.is_empty() {
            crate::compat::cpp_try!(vector::assign(nonnegative, self.body.temps.len(), 0));
        }
        for k in 0..self.phi_count {
            nonnegative[self.phis[k as usize] as usize] = 1;
        }
        for k in 0..self.node_count {
            if self.nodes[k as usize].ready && self.nodes[k as usize].range.lo >= 0 {
                nonnegative[self.nodes[k as usize].temp as usize] = 1;
            }
        }
        Ok(())
    }
}
pub static MARK_NO_WRAP_COUNTERS: PassFunction = PassFunction {
    run: mark_no_wrap_counters,
};
pub fn mark_no_wrap_counters(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    crate::compat::cpp_try!(context.ensure_cfg());
    let mut forest = LoopForest::default();
    crate::compat::cpp_try!(context.entry_block_of(Some(&MARK_NO_WRAP_COUNTERS), true));
    let invariant = |body: &FunctionBody, r#loop: u32, value: Value, forest: &LoopForest| {
        if !value.is(ValueKind::Temp) || value.index < body.parameter_count {
            return true;
        }
        let def = body.temps[value.index as usize].def;
        def != kNoId
            && context.block_of[def as usize] != kNoId
            && !in_loop(forest, r#loop, context.block_of[def as usize])
    };
    crate::compat::cpp_try!(find_loops(&context.body, &context.cfg, &mut forest));
    let mut any = false;
    let mut nonnegative = Vec::new();
    for r#loop in 0..forest.loops.len() as u32 {
        let l = &forest.loops[r#loop as usize];
        if l.latches.len() != 1 {
            continue;
        }
        for kind in [TypeKind::I8, TypeKind::I16, TypeKind::I32, TypeKind::I64] {
            crate::compat::cpp_try!(
                BoundedPhis::new(context, &context.body, &forest, r#loop, Type::scalar(kind))
                    .mark(&mut nonnegative)
            );
        }
        let mut i = context.body.blocks[l.header as usize].first;
        while i != kNoId && context.body.instructions[i as usize].op == Opcode::Phi {
            let ty = context.body.instructions[i as usize].r#type;
            let kind = ty.kind();
            if [
                TypeKind::I8,
                TypeKind::U8,
                TypeKind::I16,
                TypeKind::U16,
                TypeKind::I32,
                TypeKind::I64,
            ]
            .contains(&kind)
            {
                let mut iv = Counter::default();
                if counter(&context.body, l, i, &mut iv)
                    && invariant(&context.body, r#loop, iv.init, &forest)
                {
                    let step = context.body.temps[iv.next as usize].def;
                    if context.body.instructions[step as usize].op == Opcode::Binary
                        && BinaryOp(context.body.instructions[step as usize].sub) == BinaryOp::Add
                    {
                        let is_signed = kind == TypeKind::I8
                            || kind == TypeKind::I16
                            || kind == TypeKind::I32
                            || kind == TypeKind::I64;
                        let mut start_below_max = false;
                        if iv.init.is(ValueKind::Integer) {
                            let bits = (8 * storage_bytes(ty)) as u32 - u32::from(is_signed);
                            let start = normalize_integer(
                                ty,
                                context.body.literals[iv.init.index as usize],
                            );
                            start_below_max = (start.low as i64) < ((1u64 << bits) - 1) as i64;
                        }
                        let mut step_in_header = false;
                        let mut k = context.body.blocks[l.header as usize].first;
                        while k != kNoId && !step_in_header {
                            step_in_header = k == step;
                            k = context.body.instructions[k as usize].next;
                        }
                        let mut guarded = false;
                        let mut which = 0;
                        while which < 2 && !guarded {
                            if !((which == 0 && step_in_header) || (which == 1 && !start_below_max))
                            {
                                let b = if which == 0 { l.header } else { l.latches[0] };
                                let term = (context.body.instructions)
                                    [context.body.blocks[b as usize].last as usize];
                                if term.op == Opcode::Branch
                                    && term.ops[0].is(ValueKind::Temp)
                                    && context.body.temps[term.ops[0].index as usize].def != kNoId
                                {
                                    let cmp = context.body.instructions[(context.body.temps)
                                        [term.ops[0].index as usize]
                                        .def
                                        as usize];
                                    if cmp.op == Opcode::Compare && cmp.r#type == ty {
                                        let in1 = in_loop(&forest, r#loop, term.ops[1].index);
                                        let in2 = in_loop(&forest, r#loop, term.ops[2].index);
                                        if in1 != in2 {
                                            let continue_on_true = in1;
                                            let tested =
                                                if which == 0 { iv.value } else { iv.next };
                                            let mut side = 0;
                                            while side < 2 && !guarded {
                                                if cmp.ops[side].is(ValueKind::Temp)
                                                    && cmp.ops[side].index == tested
                                                    && invariant(
                                                        &context.body,
                                                        r#loop,
                                                        cmp.ops[1 - side],
                                                        &forest,
                                                    )
                                                {
                                                    let mut pred = if side == 0 {
                                                        ComparePredicate(cmp.sub)
                                                    } else {
                                                        swapped(ComparePredicate(cmp.sub))
                                                    };
                                                    if !continue_on_true {
                                                        pred = inverted(pred);
                                                    }
                                                    guarded = pred
                                                        == if is_signed {
                                                            ComparePredicate::Lt
                                                        } else {
                                                            ComparePredicate::Ult
                                                        };
                                                }
                                                side += 1;
                                            }
                                        }
                                    }
                                }
                            }
                            which += 1;
                        }
                        if guarded {
                            if context.body.instructions[step as usize].flags & IF_NO_WRAP.0 == 0 {
                                context.body.instructions[step as usize].flags |= IF_NO_WRAP.0;
                                any = true;
                            }
                            if is_signed
                                && iv.init.is(ValueKind::Integer)
                                && normalize_integer(
                                    ty,
                                    context.body.literals[iv.init.index as usize],
                                )
                                .low as i64
                                    >= 0
                            {
                                if nonnegative.is_empty() {
                                    crate::compat::cpp_try!(vector::assign(
                                        &mut nonnegative,
                                        context.body.temps.len(),
                                        0
                                    ));
                                }
                                nonnegative[iv.value as usize] = 1;
                                nonnegative[iv.next as usize] = 1;
                            }
                        }
                    }
                }
            }
            i = context.body.instructions[i as usize].next;
        }
    }
    if nonnegative.is_empty() {
        return Ok(any);
    }
    for at in 0..context.body.layout.len() {
        let b = context.body.layout[at];
        let mut i = context.body.blocks[b as usize].first;
        while i != kNoId {
            let inst = context.body.instructions[i as usize];
            if inst.op == Opcode::Binary
                && inst.ops[0].is(ValueKind::Temp)
                && nonnegative[inst.ops[0].index as usize] != 0
                && context.body.temps[inst.ops[0].index as usize].r#type == inst.r#type
                && inst.ops[1].is(ValueKind::Integer)
            {
                let op = BinaryOp(inst.sub);
                if op == BinaryOp::Mod || op == BinaryOp::Div {
                    let divisor = normalize_integer(
                        inst.r#type,
                        context.body.literals[inst.ops[1].index as usize],
                    )
                    .low as i64;
                    if divisor > 0 && (divisor & (divisor - 1)) == 0 {
                        let mut operand = (divisor - 1) as u64;
                        if op == BinaryOp::Div {
                            operand = 0;
                            let mut value = divisor as u64;
                            while value > 1 {
                                operand += 1;
                                value >>= 1;
                            }
                        }
                        context.body.instructions[i as usize].sub = if op == BinaryOp::Mod {
                            BinaryOp::And.0
                        } else {
                            BinaryOp::UShr.0
                        };
                        let value = crate::compat::cpp_try!(integer_value(
                            &mut context.body,
                            integer_literal(operand as i64)
                        ));
                        context.body.instructions[i as usize].ops[1] = value;
                        context.body.instructions[i as usize].flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
                        any = true;
                    }
                }
            }
            i = context.body.instructions[i as usize].next;
        }
    }
    Ok(any)
}
