use super::function_ir_h::*;
use super::loops_cpp::{claim_loop, find_loops, index_upper_bound, locate, make_loop_preheader};
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::{integer_literal, make_instruction};
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::ContextBody;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_cpp::normalize_integer;
use super::target_model_h::{is_aarch64, is_wasm};
use super::vector_lanes_h::{lane_bytes, lane_operation};
use crate::compat::{BadAlloc, sequence, vector};

macro_rules! r {
    ($p:expr, $f:ident, $i:expr) => {
        (&(*$p).$f)[$i as usize]
    };
}
macro_rules! w {
    ($p:expr, $f:ident, $i:expr) => {
        (&mut (*$p).$f)[$i as usize]
    };
}
const kBodyInstructions: usize = 128;
const kOverlapTests: usize = 8;
const kExpandedBodyInstructions: usize = 256;
const kExpandedOverlapTests: usize = 64;
const kCellGroups: i64 = 4;
const kCellModulus: i64 = 64;
const kNarrowDepth: u32 = 6;
const kPairedCode: usize = 12;
const kPairedOrderedCode: usize = 20;
#[repr(C)]
#[derive(Clone, Copy)]
struct Induction {
    phi: TempId,
    next: TempId,
    start: Value,
    step: i64,
    r#type: Type,
    no_wrap: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Reduction {
    phi: TempId,
    next: TempId,
    start: Value,
    operand: Value,
    op: BinaryOp,
    r#type: Type,
    ordered: bool,
    next_sum: Value,
    cell: Value,
    store: InstId,
    load: InstId,
    conditional: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Linear {
    offset: i64,
    scale: i64,
    term_scale: i64,
    term: Value,
}
impl Default for Linear {
    fn default() -> Self {
        Self {
            offset: 0,
            scale: 0,
            term_scale: 0,
            term: Value::none(),
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Access {
    inst: InstId,
    r#type: Type,
    store: bool,
    typed: bool,
    at: Linear,
    base: Value,
    object: Value,
    group: u32,
    pair: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Group {
    lowest: u32,
    low: i64,
    high: i64,
    scale: i64,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct LaneCell {
    load: InstId,
    store: InstId,
    value: TempId,
    next: TempId,
    base: Value,
    r#type: Type,
    modulus: i64,
    first: i64,
}
struct Limit {
    kept: Value,
    tested: Value,
    bound: i64,
    upper: bool,
}
impl Default for Limit {
    fn default() -> Self {
        Self {
            kept: Value::none(),
            tested: Value::none(),
            bound: 0,
            upper: false,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct PairSum {
    add: InstId,
    first: [InstId; 2],
    second: [InstId; 2],
    live: bool,
}
struct LoopVectorizer<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    // body_ is the context's lent body, reached through c at each use.
    // cfg_ is projected from c.cfg at each demand, with no retained borrow.
    forest: LoopForest,
    done: Vec<u8>,
    b: BlockId,
    inductions: Vec<Induction>,
    reductions: Vec<Reduction>,
    lane_cells: Vec<LaneCell>,
    pair_sums: Vec<PairSum>,
    copies: i64,
    code: Vec<InstId>,
    accesses: Vec<Access>,
    fixed_reads: Vec<u32>, // indices in accesses
    groups: Vec<Group>,
    tests: Vec<(u32, u32)>,
    narrow_counters: Vec<u8>,
    in_scalar: Vec<u8>,
    in_wide: Vec<u8>,
    counter: u32,
    backward: bool,
    bound: Value,
    bound_add: i64,
    unsigned_counter: bool,
    lane_bytes: u32,
    lanes: u32,
    block: BlockId,
    vector_pre: BlockId,
    tail: InstId,
    pre_tail: InstId,
    scalars: Vec<Value>,
    wides: Vec<Value>,
    fixed_lanes: Vec<u8>,
    broadcasts: Vec<((Value, TypeKind), Value)>,
    live_outs: Vec<TempId>,
}
impl<'ctx> ContextBody<'ctx> for LoopVectorizer<'_, 'ctx> {
    #[inline(always)]
    fn context(&self) -> &FunctionContext<'ctx> {
        self.c
    }

    #[inline(always)]
    fn context_mut(&mut self) -> &mut FunctionContext<'ctx> {
        self.c
    }
}

impl<'a, 'ctx> LoopVectorizer<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            done: Vec::new(),
            b: kNoId,
            inductions: Vec::new(),
            reductions: Vec::new(),
            lane_cells: Vec::new(),
            pair_sums: Vec::new(),
            copies: 1,
            code: Vec::new(),
            accesses: Vec::new(),
            fixed_reads: Vec::new(),
            groups: Vec::new(),
            tests: Vec::new(),
            narrow_counters: Vec::new(),
            in_scalar: Vec::new(),
            in_wide: Vec::new(),
            counter: 0,
            backward: false,
            bound: Value::none(),
            bound_add: 0,
            unsigned_counter: false,
            lane_bytes: 0,
            lanes: 0,
            block: kNoId,
            vector_pre: kNoId,
            tail: kNoId,
            pre_tail: kNoId,
            scalars: Vec::new(),
            wides: Vec::new(),
            fixed_lanes: Vec::new(),
            broadcasts: Vec::new(),
            live_outs: Vec::new(),
        }
    }
    fn literal(&mut self, value: i64) -> Result<Value, BadAlloc> {
        integer_value(self.body_mut(), integer_literal(value))
    }
}
fn lane_shift(op: BinaryOp, r#type: Type, out: &mut VectorOp) -> bool {
    let bytes = lane_bytes(r#type);
    if r#type.is_float() || bytes < 2 {
        return false;
    }
    *out = match op {
        BinaryOp::Shl => match bytes {
            2 => VectorOp::Psllwi,
            4 => VectorOp::Pslldi,
            _ => VectorOp::Psllqi,
        },
        BinaryOp::UShr => match bytes {
            2 => VectorOp::Psrlwi,
            4 => VectorOp::Psrldi,
            _ => VectorOp::Psrlqi,
        },
        BinaryOp::Shr => {
            if bytes == 2 {
                VectorOp::Psrawi
            } else {
                VectorOp::Psradi
            }
        }
        _ => return false,
    };
    op != BinaryOp::Shr || bytes <= 4
}
fn named(object: Value) -> bool {
    object.is(ValueKind::Slot) || object.is(ValueKind::Symbol)
}
fn swapped_operands(p: ComparePredicate) -> ComparePredicate {
    match p {
        ComparePredicate::Lt => ComparePredicate::Gt,
        ComparePredicate::Le => ComparePredicate::Ge,
        ComparePredicate::Gt => ComparePredicate::Lt,
        ComparePredicate::Ge => ComparePredicate::Le,
        ComparePredicate::Ult => ComparePredicate::Ugt,
        ComparePredicate::Ule => ComparePredicate::Uge,
        ComparePredicate::Ugt => ComparePredicate::Ult,
        ComparePredicate::Uge => ComparePredicate::Ule,
        _ => p,
    }
}
fn negated(p: ComparePredicate) -> ComparePredicate {
    match p {
        ComparePredicate::Eq => ComparePredicate::Ne,
        ComparePredicate::Ne => ComparePredicate::Eq,
        ComparePredicate::Lt => ComparePredicate::Ge,
        ComparePredicate::Le => ComparePredicate::Gt,
        ComparePredicate::Gt => ComparePredicate::Le,
        ComparePredicate::Ge => ComparePredicate::Lt,
        ComparePredicate::Ult => ComparePredicate::Uge,
        ComparePredicate::Ule => ComparePredicate::Ugt,
        ComparePredicate::Ugt => ComparePredicate::Ule,
        _ => ComparePredicate::Ult,
    }
}
impl LoopVectorizer<'_, '_> {
    fn in_body(&self, v: Value) -> bool {
        let p = self.body();
        {
            if !v.is(ValueKind::Temp) || v.index < p.parameter_count {
                return false;
            }
            let def = r!(p, temps, v.index).def;
            def != kNoId
                && (def as usize) < self.c.block_of.len()
                && self.c.block_of[def as usize] == self.b
        }
    }
    fn narrow_fits(&self, v: Value, r#type: Type, depth: u32) -> bool {
        if v.is(ValueKind::Integer) {
            return true;
        }
        let bytes = lane_bytes(r#type);
        let p = self.body();
        {
            if v.is(ValueKind::Temp) && !self.in_body(v) {
                return lane_bytes(r!(p, temps, v.index).r#type) >= bytes;
            }
            if !self.in_body(v) || depth == 0 {
                return false;
            }
            let def = r!(p, instructions, r!(p, temps, v.index).def);
            if def.op == Opcode::Convert {
                let op = ConvertOp(def.sub);
                let from = lane_bytes(convert_source_type(&def));
                if op == ConvertOp::SExt || op == ConvertOp::ZExt {
                    return from >= bytes
                        && (from == bytes || self.narrow_fits(def.ops[0], r#type, depth - 1));
                }
                return op == ConvertOp::Trunc && self.narrow_fits(def.ops[0], r#type, depth - 1);
            }
            if def.op != Opcode::Binary || !def.r#type.is_integer() {
                return false;
            }
            match BinaryOp(def.sub) {
                BinaryOp::Mul => {
                    if bytes != 2 {
                        return false;
                    }
                }
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::And | BinaryOp::Or | BinaryOp::Xor => {}
                _ => return false,
            }
            self.narrow_fits(def.ops[0], r#type, depth - 1)
                && self.narrow_fits(def.ops[1], r#type, depth - 1)
        }
    }

    fn choose_lanes(&mut self) -> bool {
        self.lane_bytes = 0;
        let p = &*self.c.body;
        {
            for &id in &self.code {
                let inst = r!(p, instructions, id);
                let wide = inst.op == Opcode::Store
                    || inst.op == Opcode::Load
                    || (inst.result != kNoId && self.in_wide[inst.result as usize] != 0);
                if !wide {
                    continue;
                }
                let bytes = lane_bytes(inst.r#type);
                self.lane_bytes = self.lane_bytes.max(bytes);
                if bytes == 0 || !self.supported(&inst) {
                    return false;
                }
                if inst.op == Opcode::Convert {
                    let mut bytes = lane_bytes(convert_source_type(&inst));
                    let mut to_unsigned = false;
                    self.packed_source(&inst, &mut bytes, &mut to_unsigned);
                    self.lane_bytes = self.lane_bytes.max(bytes);
                    if bytes == 0 {
                        return false;
                    }
                }
            }
            for r in &self.reductions {
                let bytes = lane_bytes(r.r#type);
                self.lane_bytes = self.lane_bytes.max(bytes);
                if bytes == 0 {
                    return false;
                }
            }
            for cell in &self.lane_cells {
                self.lane_bytes = self.lane_bytes.max(lane_bytes(cell.r#type));
            }
            for iv in &self.inductions {
                if self.in_wide[iv.phi as usize] != 0 {
                    let bytes = lane_bytes(iv.r#type);
                    self.lane_bytes = self.lane_bytes.max(bytes);
                    if bytes == 0 || iv.step != iv.step as i32 as i64 {
                        return false;
                    }
                }
            }
            if self.lane_bytes == 0
                || (self.accesses.is_empty()
                    && self.reductions.is_empty()
                    && self.lane_cells.is_empty())
                || !self.lanes_pay_for_order()
            {
                return false;
            }
            self.lanes = 16 / self.lane_bytes;
            (self.code.len() <= kBodyInstructions || self.lanes == 4) && self.lanes_pay_for_shifts()
        }
    }
    fn lanes_pay_for_shifts(&self) -> bool {
        let mut gain = 0i32;
        let mut shifts = 0u32;
        let p = self.body();
        {
            for &id in &self.code {
                let inst = r!(p, instructions, id);
                if inst.result == kNoId || self.in_wide[inst.result as usize] == 0 {
                    continue;
                }
                let mut op = VectorOp::Pzero;
                if inst.op == Opcode::Binary
                    && lane_shift(BinaryOp(inst.sub), inst.r#type, &mut op)
                    && !inst.ops[1].is(ValueKind::Integer)
                {
                    shifts += 1;
                } else if inst.op == Opcode::Load || inst.op == Opcode::Binary {
                    gain += if inst.op == Opcode::Binary
                        && BinaryOp(inst.sub) == BinaryOp::Mul
                        && inst.r#type.is_integer()
                        && lane_bytes(inst.r#type) == 4
                        && !self.c.costs.packed_i32_multiply
                    {
                        -4
                    } else {
                        3
                    };
                }
            }
        }
        shifts == 0 || (self.lanes == 4 && gain > shifts as i32 * 21)
    }
    fn lanes_pay_for_order(&self) -> bool {
        let mut ordered = false;
        for r in &self.reductions {
            ordered = ordered || r.ordered;
        }
        if !ordered {
            return true;
        }
        let p = self.body();
        {
            for &id in &self.code {
                let inst = r!(p, instructions, id);
                if !inst.r#type.is_float()
                    || inst.result == kNoId
                    || self.in_wide[inst.result as usize] == 0
                {
                    continue;
                }
                let operation = BinaryOp(inst.sub);
                if (inst.op == Opcode::Binary
                    && (operation == BinaryOp::Mul || operation == BinaryOp::Div))
                    || (inst.op == Opcode::Unary && UnaryOp(inst.sub) == UnaryOp::Sqrt)
                {
                    return true;
                }
            }
            false
        }
    }
    fn same_group(&self, a: &Access, group: &Group, high: i64) -> bool {
        let b = &self.accesses[group.lowest as usize];
        if a.base != b.base || a.at.term != b.at.term || a.at.term_scale != b.at.term_scale {
            return false;
        }
        if a.at.scale != 0 || b.at.scale != 0 {
            return a.at.scale != 0 && b.at.scale != 0;
        }
        self.code.len() > kBodyInstructions
            && !a.store
            && !b.store
            && a.at.offset <= group.high
            && high >= group.low
    }
    fn add_overlap_test(&mut self, a: u32, b: u32, limit: usize) -> Result<bool, BadAlloc> {
        let test = (a.min(b), a.max(b));
        if !self.tests.contains(&test) {
            crate::compat::cpp_try!(vector::push(&mut self.tests, test));
        }
        Ok(self.tests.len() <= limit)
    }
    fn read_dependences(&mut self) -> Result<bool, BadAlloc> {
        self.groups.clear();
        self.tests.clear();
        let overlap_limit = if self.code.len() > kBodyInstructions {
            kExpandedOverlapTests
        } else {
            kOverlapTests
        };
        for i in 0..self.accesses.len() {
            let a = self.accesses[i];
            let bytes = if a.at.scale == 0 {
                lane_bytes(a.r#type) as i64
            } else {
                0
            };
            if a.at.offset > i64::MAX - bytes {
                return Ok(false);
            }
            let high = a.at.offset + bytes;
            let mut g = 0;
            while g < self.groups.len() {
                if self.same_group(&a, &self.groups[g], high) {
                    break;
                }
                g += 1;
            }
            if g == self.groups.len() {
                crate::compat::cpp_try!(vector::push(
                    &mut self.groups,
                    Group {
                        lowest: i as u32,
                        low: a.at.offset,
                        high,
                        scale: a.at.scale,
                    },
                ));
            } else {
                if a.at.offset < self.groups[g].low {
                    self.groups[g].low = a.at.offset;
                    self.groups[g].lowest = i as u32;
                }
                self.groups[g].high = self.groups[g].high.max(high);
                self.groups[g].scale = self.groups[g].scale.max(a.at.scale);
            }
            self.accesses[i].group = g as u32;
        }
        for i in 0..self.accesses.len() {
            for j in i + 1..self.accesses.len() {
                let first = self.accesses[i];
                let later = self.accesses[j];
                if !first.store && !later.store {
                    continue;
                }
                if first.group == later.group {
                    if first.pair || later.pair {
                        return Ok(false);
                    }
                    let apart = later
                        .at
                        .offset
                        .wrapping_sub(first.at.offset)
                        .wrapping_mul(if self.backward { -1 } else { 1 });
                    let whole =
                        (self.lanes as i64).wrapping_mul(first.at.scale.max(later.at.scale));
                    if (apart == 0 && first.at.scale == later.at.scale)
                        || apart >= whole
                        || apart <= whole.wrapping_neg()
                    {
                        continue;
                    }
                    if !first.store && later.store && apart < 0 && first.at.scale == later.at.scale
                    {
                        continue;
                    }
                    return Ok(false);
                }
                if first.object != later.object && named(first.object) && named(later.object) {
                    continue;
                }
                if first.typed && later.typed && typed_types_apart(first.r#type, later.r#type) {
                    continue;
                }
                if !crate::compat::cpp_try!(self.add_overlap_test(
                    first.group,
                    later.group,
                    overlap_limit
                )) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
    // The wide induction still supplies addresses and the scalar loop.
    fn read_packed_counters(&mut self) -> Result<(), BadAlloc> {
        self.narrow_counters.clear();
        let p = &*self.c.body;
        {
            if is_wasm(self.c.program().target) || self.lanes != 2 {
                return Ok(());
            }
            for iv in &self.inductions {
                if !iv.r#type.is_integer()
                    || lane_bytes(iv.r#type) != 8
                    || self.in_wide[iv.phi as usize] == 0
                    || self.in_wide[iv.next as usize] != 0
                {
                    continue;
                }
                let phi = Value::temp(iv.phi);
                let (mut narrow, mut used) = (true, false);
                for &id in &self.code {
                    let inst = r!(p, instructions, id);
                    if inst.op != Opcode::Store
                        && (inst.result == kNoId || self.in_wide[inst.result as usize] == 0)
                    {
                        continue;
                    }
                    for_each_operand_const(p, &inst, |v| {
                        if *v == phi {
                            used = true;
                            narrow = narrow
                                && inst.op == Opcode::Convert
                                && ConvertOp(inst.sub) == ConvertOp::Trunc
                                && inst.r#type.is_integer()
                                && lane_bytes(inst.r#type) == 4;
                        }
                        Ok::<(), BadAlloc>(())
                    })?;
                }
                if narrow && used {
                    if self.narrow_counters.is_empty() {
                        vector::resize(&mut self.narrow_counters, p.temps.len(), 0)?;
                    }
                    self.narrow_counters[iv.phi as usize] = 1;
                }
            }
        }
        Ok(())
    }
    fn packed_counter_type(&self, iv: &Induction) -> Type {
        if !self.narrow_counters.is_empty() && self.narrow_counters[iv.phi as usize] != 0 {
            Type::scalar(TypeKind::U32)
        } else {
            iv.r#type
        }
    }
    fn analyze(&mut self, r#loop: u32) -> Result<bool, BadAlloc> {
        let l = &self.forest.loops[r#loop as usize];
        if l.blocks.len() != 1
            || self.done[l.header as usize] != 0
            || self.forest.innermost[l.header as usize] != r#loop
        {
            return Ok(false);
        }
        {
            let body = &*self.c.body;
            let header_kind = body.blocks[l.header as usize].kind;
            if header_kind == BlockKind::WideLoop || header_kind == BlockKind::UnrolledGroup {
                return Ok(false);
            }
            let mut i = body.blocks[l.header as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::Vector || inst.r#type.is_vector() {
                    return Ok(false);
                }
                i = inst.next;
            }
        }
        self.b = l.header;
        crate::compat::cpp_try!(self.narrow_arithmetic());
        if !crate::compat::cpp_try!(self.read_phis())
            || !crate::compat::cpp_try!(self.read_exit())
        {
            return Ok(false);
        }
        {
            let body = &*self.c.body;
            let cfg = &self.c.cfg;
            let block_of = &self.c.block_of;
            let bound = self.bound;
            let block_has_vector = |b: BlockId| -> bool {
                if b == kNoId {
                    return false;
                }
                let k = body.blocks[b as usize].kind;
                if k == BlockKind::WideLoop || k == BlockKind::WideTail {
                    return true;
                }
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    if inst.op == Opcode::Vector || inst.r#type.is_vector() {
                        return true;
                    }
                    i = inst.next;
                }
                false
            };
            let strip_copy = |mut v: Value| -> Value {
                for _ in 0..4 {
                    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                        break;
                    }
                    let def = body.temps[v.index as usize].def;
                    if def == kNoId || body.instructions[def as usize].op != Opcode::Copy {
                        break;
                    }
                    v = body.instructions[def as usize].ops[0];
                }
                v
            };
            let exit_matches_bound = |edge_b: BlockId, iv_val: Value| -> bool {
                let last_id = body.blocks[edge_b as usize].last;
                if last_id == kNoId {
                    return true;
                }
                let term = &body.instructions[last_id as usize];
                if term.op != Opcode::Branch {
                    return true;
                }
                let cond = strip_copy(term.ops[0]);
                if !cond.is(ValueKind::Temp) || cond.index < body.parameter_count {
                    return true;
                }
                let cdef = body.temps[cond.index as usize].def;
                if cdef == kNoId || body.instructions[cdef as usize].op != Opcode::Compare {
                    return true;
                }
                let cmp = &body.instructions[cdef as usize];
                let a = strip_copy(cmp.ops[0]);
                let b = strip_copy(cmp.ops[1]);
                let bnd = strip_copy(bound);
                (a == iv_val && b == bnd) || (b == iv_val && a == bnd)
            };
            let from_wide_loop = |start: Value| -> bool {
                let v = strip_copy(start);
                if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                    return false;
                }
                let def = body.temps[v.index as usize].def;
                if def == kNoId {
                    return false;
                }
                let def_b = block_of.get(def as usize).copied().unwrap_or(kNoId);
                if block_has_vector(def_b) {
                    return true;
                }
                let inst = &body.instructions[def as usize];
                if inst.op != Opcode::Phi || inst.extra_count != 4 {
                    return false;
                }
                let preds = [
                    body.operands[inst.extra_first as usize].index,
                    body.operands[(inst.extra_first + 2) as usize].index,
                ];
                let vals = [
                    strip_copy(body.operands[(inst.extra_first + 1) as usize]),
                    strip_copy(body.operands[(inst.extra_first + 3) as usize]),
                ];
                for slot in 0..2 {
                    let iv = vals[slot];
                    if iv.is(ValueKind::Temp) && iv.index >= body.parameter_count {
                        let idef = body.temps[iv.index as usize].def;
                        if idef != kNoId {
                            let wide_b = block_of.get(idef as usize).copied().unwrap_or(kNoId);
                            if block_has_vector(wide_b)
                                && cfg.dominates(preds[1 - slot], wide_b)
                                && exit_matches_bound(preds[slot], iv)
                            {
                                return true;
                            }
                        }
                    }
                }
                false
            };
            let start = self.inductions[self.counter as usize].start;
            if from_wide_loop(start)
                || super::loop_passes_cpp::is_wide_fill_tail(body, start, bound)
            {
                return Ok(false);
            }
        }
        if !crate::compat::cpp_try!(self.read_code()) {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.read_cells());
        self.read_lane_cells()?;
        self.read_pair_sums()?;
        crate::compat::cpp_try!(self.mark_uses());
        if !crate::compat::cpp_try!(self.read_accesses())
            || !self.lane_cells_apart()?
            || !self.choose_lanes()
            || !self.lane_cells_fit()
            || !crate::compat::cpp_try!(self.read_dependences())
        {
            return Ok(false);
        }
        self.read_packed_counters()?;
        Ok(true)
    }
    fn at(&mut self, block: BlockId, tail: InstId) {
        self.block = block;
        self.tail = tail;
    }
    fn emit(&mut self, inst: Instruction, r#type: Type) -> Result<Value, BadAlloc> {
        let p = &mut *self.c.body;
        let id = crate::compat::cpp_try!(append_instruction(&mut *p, inst));
        let result = crate::compat::cpp_try!(append_temp(&mut *p, r#type, id));
        w!(p, instructions, id).result = result;
        insert_after(&mut *p, self.block, self.tail, id);
        self.tail = id;
        Ok(Value::temp(result))
    }
    fn emit_void(&mut self, inst: &Instruction) -> Result<(), BadAlloc> {
        let p = &mut *self.c.body;
        let id = crate::compat::cpp_try!(append_instruction(&mut *p, *inst));
        insert_after(&mut *p, self.block, self.tail, id);
        self.tail = id;
        Ok(())
    }
    fn finish_block(&mut self, terminator: Instruction) -> Result<(), BadAlloc> {
        self.emit_void(&terminator)
    }
    fn vector(
        &mut self,
        op: VectorOp,
        a: Value,
        b: Value,
        immediate: i32,
    ) -> Result<Value, BadAlloc> {
        let r#type = vector_result_type(op);
        let mut inst = make_instruction(Opcode::Vector, r#type);
        inst.sub = op.0;
        inst.ops[0] = a;
        inst.ops[1] = b;
        if immediate >= 0 {
            inst.ops[2] = crate::compat::cpp_try!(self.literal(immediate as i64));
        }
        self.emit(inst, r#type)
    }
    fn compare(
        &mut self,
        predicate: ComparePredicate,
        r#type: Type,
        a: Value,
        b: Value,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Compare, r#type);
        inst.sub = predicate.0;
        inst.ops[0] = a;
        inst.ops[1] = b;
        self.emit(inst, Type::scalar(TypeKind::I64))
    }
    fn binary(
        &mut self,
        op: BinaryOp,
        r#type: Type,
        a: Value,
        b: Value,
        result: Type,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Binary, r#type);
        inst.sub = op.0;
        inst.ops[0] = a;
        inst.ops[1] = b;
        self.emit(inst, result)
    }
    fn step_counter(&mut self, v: Value, by: i64) -> Result<Value, BadAlloc> {
        let r#type = self.inductions[self.counter as usize].r#type;
        if r#type.is_pointer() {
            let mut inst = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
            inst.ops[0] = v;
            inst.ops[1] = crate::compat::cpp_try!(self.literal(by));
            return self.emit(inst, r#type);
        }
        let by = crate::compat::cpp_try!(self.literal(by));
        self.binary(BinaryOp::Add, r#type, v, by, r#type)
    }
    fn convert(
        &mut self,
        op: ConvertOp,
        to: Type,
        from: Type,
        v: Value,
    ) -> Result<Value, BadAlloc> {
        let mut inst = make_instruction(Opcode::Convert, to);
        inst.sub = op.0;
        inst.ops[0] = v;
        set_convert_source_type(&mut inst, from);
        self.emit(inst, to)
    }
}
impl Drop for LoopVectorizer<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.live_outs));
        drop(std::mem::take(&mut self.broadcasts));
        drop(std::mem::take(&mut self.fixed_lanes));
        drop(std::mem::take(&mut self.wides));
        drop(std::mem::take(&mut self.scalars));
        drop(std::mem::take(&mut self.in_wide));
        drop(std::mem::take(&mut self.in_scalar));
        drop(std::mem::take(&mut self.narrow_counters));
        drop(std::mem::take(&mut self.tests));
        drop(std::mem::take(&mut self.groups));
        drop(std::mem::take(&mut self.fixed_reads));
        drop(std::mem::take(&mut self.accesses));
        drop(std::mem::take(&mut self.code));
        drop(std::mem::take(&mut self.pair_sums));
        drop(std::mem::take(&mut self.lane_cells));
        drop(std::mem::take(&mut self.reductions));
        drop(std::mem::take(&mut self.inductions));
        drop(std::mem::take(&mut self.done));
        drop(std::mem::take(&mut self.forest));
    }
}

pub static VECTORIZE_LOOPS: PassFunction = PassFunction {
    run: vectorize_loops,
};

#[path = "loop_vectorizer/reductions.rs"]
mod reductions;
#[path = "loop_vectorizer/widening.rs"]
mod widening;
pub use widening::vectorize_loops;
