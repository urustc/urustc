use super::function_ir_h::*;
use super::ir_symbol_model_h::CRM_NONNULL;
use super::jump_threading_cpp::{signed_mask, unsigned_mask};
use super::loops_cpp::find_loops;
use super::loops_cpp::in_loop;
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_model_h::IF_NONNULL;
use super::lowir_program_h::{FunctionBody, SymbolKind};
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use super::scalar_fold_h::{literal_constant, normalize_integer};
use super::target_model_h::is_i386;
use crate::compat::{BadAlloc, vector};
const kTestInstructions: usize = 3;
const kJoinInstructions: usize = 2;
const kBitInstructions: u32 = 3;
const kMaskTerms: usize = 8;
const kMaskSteps: u32 = 4;
const kChainBlocks: usize = 8;
#[derive(Clone, Copy, PartialEq)]
enum TestKind {
    Run,
    Masked,
}
#[derive(Clone, Copy)]
struct Test {
    kind: TestKind,
    value: Value,
    masked: Value,
    r#type: Type,
    all: u64,
    low: u64,
    span: u64,
    mask: u64,
    bits: u64,
    differs: bool,
}
impl Default for Test {
    fn default() -> Self {
        Self {
            kind: TestKind::Run,
            value: Value::none(),
            masked: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
            all: 0,
            low: 0,
            span: 0,
            mask: 0,
            bits: 0,
            differs: false,
        }
    }
}
fn all_bits(r#type: Type) -> u64 {
    u64::MAX >> (64 - 8 * storage_bytes(r#type))
}
fn test_type(r#type: Type) -> bool {
    matches!(
        r#type.kind(),
        TypeKind::I8
            | TypeKind::U8
            | TypeKind::I16
            | TypeKind::U16
            | TypeKind::I32
            | TypeKind::U32
            | TypeKind::I64
    )
}
fn run_of(
    predicate: ComparePredicate,
    literal: u64,
    all: u64,
    low: &mut u64,
    span: &mut u64,
) -> bool {
    let least = (all >> 1) + 1;
    let most = all >> 1;
    match predicate {
        ComparePredicate::Eq => {
            *low = literal;
            *span = 0;
            true
        }
        ComparePredicate::Ne => {
            *low = literal.wrapping_add(1) & all;
            *span = all - 1;
            true
        }
        ComparePredicate::Ult => {
            *low = 0;
            *span = literal.wrapping_sub(1);
            literal != 0
        }
        ComparePredicate::Ule => {
            *low = 0;
            *span = literal;
            literal != all
        }
        ComparePredicate::Ugt => {
            *low = literal.wrapping_add(1);
            *span = all.wrapping_sub(literal).wrapping_sub(1);
            literal != all
        }
        ComparePredicate::Uge => {
            *low = literal;
            *span = all.wrapping_sub(literal);
            literal != 0
        }
        ComparePredicate::Lt => {
            *low = least;
            *span = literal.wrapping_sub(least).wrapping_sub(1) & all;
            literal != least
        }
        ComparePredicate::Le => {
            *low = least;
            *span = literal.wrapping_sub(least) & all;
            literal != most
        }
        ComparePredicate::Gt => {
            *low = literal.wrapping_add(1) & all;
            *span = most.wrapping_sub(literal).wrapping_sub(1) & all;
            literal != most
        }
        ComparePredicate::Ge => {
            *low = literal;
            *span = most.wrapping_sub(literal) & all;
            literal != least
        }
        _ => false,
    }
}
fn complement(mut t: Test) -> Test {
    if t.kind == TestKind::Masked {
        t.differs = !t.differs;
        return t;
    }
    t.low = t.low.wrapping_add(t.span).wrapping_add(1) & t.all;
    t.span = t.all - t.span - 1;
    t
}
fn shorter(t: &mut Test) -> bool {
    if t.kind != TestKind::Run || t.span <= t.all / 2 {
        return false;
    }
    *t = complement(*t);
    true
}
fn unite(a: &Test, b: &Test, out: &mut Test) -> bool {
    if a.kind != b.kind || a.value != b.value || a.r#type != b.r#type {
        return false;
    }
    *out = *a;
    if a.kind == TestKind::Masked {
        let mut x = *a;
        let mut y = *b;
        for t in [&mut x, &mut y] {
            if !t.differs && (t.mask & t.mask.wrapping_sub(1)) == 0 {
                t.bits ^= t.mask;
                t.differs = true;
            }
        }
        let none = x.bits == 0 && y.bits == 0;
        let full = x.bits == x.mask && y.bits == y.mask;
        if !x.differs || !y.differs || (!none && !full) {
            return false;
        }
        out.mask = x.mask | y.mask;
        out.bits = if none { 0 } else { out.mask };
        out.differs = true;
        return true;
    }
    let mut first = a;
    let mut second = b;
    let mut offset = b.low.wrapping_sub(a.low) & a.all;
    if offset > a.span + 1 {
        first = b;
        second = a;
        offset = a.low.wrapping_sub(b.low) & a.all;
    }
    if offset <= first.span + 1 {
        if second.span >= a.all - offset {
            return false;
        }
        out.low = first.low;
        out.span = first.span.max(offset + second.span);
        return true;
    }
    let bit = a.low ^ b.low;
    if a.span != 0 || b.span != 0 || (bit & bit.wrapping_sub(1)) != 0 {
        return false;
    }
    out.kind = TestKind::Masked;
    out.mask = a.all & !bit;
    out.bits = a.low & !bit;
    out.differs = false;
    true
}
enum ChainPlan {
    SingleRun(Test),
    BitMask {
        mask_ty: Type,
        base: u64,
        span: u64,
        mask: u64,
    },
}

fn analyze_run_chain(runs: &[Test], allow_64: bool) -> Option<ChainPlan> {
    if runs.len() < 2 {
        return None;
    }
    let all = runs[0].all;
    let mut intervals = [(0u64, 0u64); kChainBlocks * 2];
    let mut count = 0usize;
    for t in runs {
        if t.span >= all {
            return None;
        }
        if t.low <= all - t.span {
            intervals[count] = (t.low, t.low + t.span);
            count += 1;
        } else {
            intervals[count] = (t.low, all);
            count += 1;
            intervals[count] = (0, t.low.wrapping_add(t.span) & all);
            count += 1;
        }
    }
    intervals[..count].sort_unstable_by_key(|&(lo, _)| lo);
    let mut merged = [(0u64, 0u64); kChainBlocks * 2];
    let mut m = 0usize;
    for &(lo, hi) in &intervals[..count] {
        if m > 0 && (merged[m - 1].1 == u64::MAX || lo <= merged[m - 1].1 + 1) {
            merged[m - 1].1 = merged[m - 1].1.max(hi);
        } else {
            merged[m] = (lo, hi);
            m += 1;
        }
    }
    if m == 0 || (m == 1 && merged[0].0 == 0 && merged[0].1 == all) {
        return None;
    }
    if m == 1 {
        let mut single = runs[0];
        single.kind = TestKind::Run;
        single.low = merged[0].0;
        single.span = merged[0].1 - merged[0].0;
        return Some(ChainPlan::SingleRun(single));
    }
    if m == 2 && merged[0].0 == 0 && merged[1].1 == all {
        let low = merged[1].0;
        let span = (all - low) + 1 + merged[0].1;
        if span < all {
            let mut single = runs[0];
            single.kind = TestKind::Run;
            single.low = low;
            single.span = span;
            return Some(ChainPlan::SingleRun(single));
        }
        return None;
    }
    let min_v = merged[0].0;
    let max_v = merged[m - 1].1;
    let range = max_v - min_v;
    if runs.len() == 2 && !(allow_64 && range < 32 && (runs[0].span > 0 || runs[1].span > 0)) {
        return None;
    }
    let (mask_ty, base, span) = if max_v < 32 {
        (Type::scalar(TypeKind::U32), 0, max_v)
    } else if range < 32 {
        (Type::scalar(TypeKind::U32), min_v, range)
    } else if allow_64 && max_v < 64 {
        (Type::scalar(TypeKind::I64), 0, max_v)
    } else if allow_64 && range < 64 {
        (Type::scalar(TypeKind::I64), min_v, range)
    } else {
        return None;
    };
    let mut mask = 0u64;
    for &(lo, hi) in &merged[..m] {
        for v in lo..=hi {
            mask |= 1u64 << (v - base);
        }
    }
    if mask == 0 {
        return None;
    }
    Some(ChainPlan::BitMask {
        mask_ty,
        base,
        span,
        mask,
    })
}

fn duplicate_phi_incoming(
    body: &mut FunctionBody,
    block: BlockId,
    from: BlockId,
    to1: BlockId,
    to2: BlockId,
) -> Result<(), BadAlloc> {
    let mut pairs = Vec::new();
    let mut i = body.blocks[block as usize].first;
    while i != kNoId {
        let phi = body.instructions[i as usize];
        if phi.op != Opcode::Phi {
            break;
        }
        let first = phi.extra_first as usize;
        let count = (phi.extra_count & !1) as usize;
        pairs.clear();
        let mut extra_val = Value::none();
        for pair in body.operands[first..first + count].as_chunks::<2>().0 {
            if pair[0].index == from {
                vector::push(&mut pairs, Value::block(to1))?;
                vector::push(&mut pairs, pair[1])?;
                extra_val = pair[1];
            } else {
                vector::push(&mut pairs, pair[0])?;
                vector::push(&mut pairs, pair[1])?;
            }
        }
        if !extra_val.is(ValueKind::None) {
            vector::push(&mut pairs, Value::block(to2))?;
            vector::push(&mut pairs, extra_val)?;
            let new_first = append_operands(body, &pairs, pairs.len() as u32)?;
            body.instructions[i as usize].extra_first = new_first;
            body.instructions[i as usize].extra_count = pairs.len() as u32;
        }
        i = phi.next;
    }
    Ok(())
}

fn exits_mid_loop(forest: &LoopForest, e: BlockId, shared: BlockId, rest: BlockId) -> bool {
    if e as usize >= forest.innermost.len() || forest.innermost[e as usize] == kNoId {
        return false;
    }
    let l = forest.innermost[e as usize];
    let stays = in_loop(forest, l, shared);
    stays != in_loop(forest, l, rest)
        && (if stays { shared } else { rest }) != forest.loops[l as usize].header
}
#[derive(Clone, Copy)]
struct Term {
    value: Value,
    root: Value,
    from: Type,
    mask: u64,
    dying: u32,
    lead: usize,
    members: u32,
}
// Index of the branch operand selected when the two integers are equal.
fn equality_side(test: &Instruction, ty: Type, a: Value, b: Value) -> Option<usize> {
    let [x, y, _] = test.ops;
    if test.op != Opcode::Compare
        || test.r#type != ty
        || !((x == a && y == b) || (x == b && y == a))
    {
        return None;
    }
    match ComparePredicate(test.sub) {
        ComparePredicate::Eq => Some(1),
        ComparePredicate::Ne => Some(2),
        _ => None,
    }
}

struct TestMerging<'a, 'ctx> {
    c: HeldFunction<'a, 'ctx>,
    join: bool,
    chains: bool,
    forest: LoopForest,
    def_block: Vec<BlockId>,
    uses: Vec<u32>,
    touched: Vec<u8>,
    block_of: Vec<BlockId>,
}
impl<'a, 'ctx> TestMerging<'a, 'ctx> {
    #[inline(always)]
    fn body(&self) -> &FunctionBody {
        self.c.body()
    }

    #[inline(always)]
    fn body_mut(&mut self) -> &mut FunctionBody {
        self.c.body_mut()
    }

    fn new(context: &'a mut FunctionContext<'ctx>, join: bool, chains: bool) -> Self {
        Self {
            c: HeldFunction::new(context),
            join,
            chains,
            forest: LoopForest::default(),
            def_block: Vec::new(),
            uses: Vec::new(),
            touched: Vec::new(),
            block_of: Vec::new(),
        }
    }
    fn used_once(&self, v: Value) -> bool {
        v.is(ValueKind::Temp)
            && (v.index as usize) < self.uses.len()
            && self.uses[v.index as usize] == 1
    }
    /// Whether an instruction of `inst`'s block after it, up to `last`,
    /// reads its result. A block that merged tests skip is dropped with
    /// what it computes, so a value read only later must keep it.
    fn read_in_block(&self, inst: &Instruction, last: InstId) -> bool {
        let body = self.body();
        let mut user = inst.next;
        loop {
            let reader = &body.instructions[user as usize];
            if reader.ops.contains(&Value::temp(inst.result)) {
                return true;
            }
            if user == last {
                return false;
            }
            user = reader.next;
        }
    }
    fn producer(&self, v: Value) -> Option<Instruction> {
        let body_ref = self.body();
        if !v.is(ValueKind::Temp)
            || v.index < body_ref.parameter_count
            || (&body_ref.temps)[v.index as usize].def == kNoId
        {
            return None;
        }
        Some((&body_ref.instructions)[(&body_ref.temps)[v.index as usize].def as usize])
    }
    fn dies(&self, condition: Value) -> bool {
        let def = self.producer(condition);
        def.is_none_or(|d| !matches!(d.op, Opcode::Compare | Opcode::Binary))
            || self.used_once(condition)
    }
    fn literal_bits(&self, v: Value, all: u64, out: &mut u64) -> bool {
        {
            let mut c = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            if !literal_constant(self.body(), v, &mut c) || c.kind != ValueKind::Integer {
                return false;
            }
            *out = c.bits.low & all;
            true
        }
    }
    fn test_of(&self, v: Value, truth: bool, out: &mut Test) -> bool {
        if !v.is(ValueKind::Temp) {
            return false;
        }
        let def = self.producer(v);
        let compare = def.is_some_and(|d| d.op == Opcode::Compare);
        if !compare && !truth {
            return false;
        }
        // A source-valid live temp; snapshot reads end before all subsequent operations.
        out.r#type = if compare {
            def.unwrap().r#type
        } else {
            (&self.body().temps)[v.index as usize].r#type
        };
        if !test_type(out.r#type) {
            return false;
        }
        out.all = all_bits(out.r#type);
        out.low = 0;
        out.span = 0;
        out.mask = 0;
        out.bits = 0;
        out.differs = false;
        out.value = if compare { def.unwrap().ops[0] } else { v };
        out.masked = out.value;
        let mut literal = 0;
        if compare && !self.literal_bits(def.unwrap().ops[1], out.all, &mut literal) {
            return false;
        }
        let predicate = if compare {
            ComparePredicate(def.unwrap().sub)
        } else {
            ComparePredicate::Ne
        };
        let inner = self.producer(out.value);
        let mut step = 0;
        let stepped = inner.is_some_and(|i| {
            i.op == Opcode::Binary
                && i.r#type == out.r#type
                && self.literal_bits(i.ops[1], out.all, &mut step)
        });
        let op = if stepped {
            BinaryOp(inner.unwrap().sub)
        } else {
            BinaryOp::Mul
        };
        if op == BinaryOp::And
            && step != 0
            && matches!(predicate, ComparePredicate::Eq | ComparePredicate::Ne)
            && (literal == 0 || literal == step)
        {
            out.kind = TestKind::Masked;
            out.value = inner.unwrap().ops[0];
            out.mask = step;
            out.bits = literal;
            out.differs = predicate == ComparePredicate::Ne;
            return true;
        }
        out.kind = TestKind::Run;
        if !run_of(predicate, literal, out.all, &mut out.low, &mut out.span) {
            return false;
        }
        if matches!(op, BinaryOp::Sub | BinaryOp::Add) {
            out.value = inner.unwrap().ops[0];
            out.low = if op == BinaryOp::Sub {
                out.low.wrapping_add(step)
            } else {
                out.low.wrapping_sub(step)
            } & out.all;
        }
        true
    }
    fn add(
        &mut self,
        block: BlockId,
        at: &mut InstId,
        inst: Instruction,
        result: Type,
    ) -> Result<Value, BadAlloc> {
        let body_ref = self.c.lent_body_mut();
        {
            let n = append_instruction(&mut *body_ref, inst)?;
            let t = append_temp(&mut *body_ref, result, n)?;
            (&mut body_ref.instructions)[n as usize].result = t;
            insert_after(&mut *body_ref, block, *at, n);
            *at = n;
            vector::resize(&mut self.uses, body_ref.temps.len(), 1)?;
            Ok(Value::temp(t))
        }
    }
    fn emit(
        &mut self,
        block: BlockId,
        at: &mut InstId,
        test: &Test,
        location: u32,
    ) -> Result<Instruction, BadAlloc> {
        {
            let literal = |body: &mut FunctionBody, bits: u64| {
                integer_value(
                    &mut *body,
                    normalize_integer(test.r#type, Literal { low: bits, high: 0 }),
                )
            };
            let compare = |body: &mut FunctionBody,
                           predicate: ComparePredicate,
                           value: Value,
                           bits: u64|
             -> Result<Instruction, BadAlloc> {
                let mut cmp = make_instruction(Opcode::Compare, test.r#type);
                cmp.sub = predicate.0;
                cmp.location = location;
                cmp.ops[0] = value;
                cmp.ops[1] = literal(body, bits)?;
                Ok(cmp)
            };
            let binary = |this: &mut Self,
                          at: &mut InstId,
                          op: BinaryOp,
                          bits: u64|
             -> Result<Value, BadAlloc> {
                let mut inst = make_instruction(Opcode::Binary, test.r#type);
                inst.sub = op.0;
                inst.location = location;
                inst.ops[0] = test.value;
                inst.ops[1] = literal(this.body_mut(), bits)?;
                this.add(block, at, inst, test.r#type)
            };
            if test.kind == TestKind::Masked {
                let value = binary(self, at, BinaryOp::And, test.mask)?;
                return compare(
                    self.body_mut(),
                    if test.differs {
                        ComparePredicate::Ne
                    } else {
                        ComparePredicate::Eq
                    },
                    value,
                    test.bits,
                );
            }
            let all = test.all;
            let low = test.low;
            let span = test.span;
            let high = low.wrapping_add(span) & all;
            let least = (all >> 1) + 1;
            let most = all >> 1;
            if span == 0 {
                return compare(self.body_mut(), ComparePredicate::Eq, test.value, low);
            }
            if span == all - 1 {
                return compare(
                    self.body_mut(),
                    ComparePredicate::Ne,
                    test.value,
                    low.wrapping_sub(1) & all,
                );
            }
            if low == 0 {
                return compare(self.body_mut(), ComparePredicate::Ule, test.value, span);
            }
            if high == all {
                return compare(self.body_mut(), ComparePredicate::Uge, test.value, low);
            }
            let is_signed = matches!(
                test.r#type.kind(),
                TypeKind::I8 | TypeKind::I16 | TypeKind::I32 | TypeKind::I64
            );
            if is_signed && low == least {
                return compare(self.body_mut(), ComparePredicate::Le, test.value, high);
            }
            if is_signed && high == most {
                return compare(self.body_mut(), ComparePredicate::Ge, test.value, low);
            }
            let value = binary(self, at, BinaryOp::Sub, low)?;
            compare(self.body_mut(), ComparePredicate::Ule, value, span)
        }
    }
    fn merge_select(
        &mut self,
        block: BlockId,
        mut before: InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        {
            let select = (&self.body().instructions)[id as usize];
            if select.result == kNoId || !self.dies(select.ops[0]) {
                return Ok(false);
            }
            let mut constant = 0;
            let second_literal = self.literal_bits(select.ops[2], u64::MAX, &mut constant);
            if !second_literal && !self.literal_bits(select.ops[1], u64::MAX, &mut constant) {
                return Ok(false);
            }
            let other = select.ops[if second_literal { 1 } else { 2 }];
            if constant > 1 || !self.used_once(other) {
                return Ok(false);
            }
            let (mut condition, mut value, mut merged) =
                (Test::default(), Test::default(), Test::default());
            let compare = self.producer(other);
            if compare.is_none_or(|c| c.op != Opcode::Compare)
                || !self.test_of(select.ops[0], true, &mut condition)
                || !self.test_of(other, false, &mut value)
            {
                return Ok(false);
            }
            if second_literal == (constant == 1) {
                condition = complement(condition);
            }
            if constant == 1 {
                if !unite(&condition, &value, &mut merged) {
                    return Ok(false);
                }
            } else {
                if !unite(&complement(condition), &complement(value), &mut merged) {
                    return Ok(false);
                }
                merged = complement(merged);
            }
            let mut test = self.emit(block, &mut before, &merged, select.location)?;
            test.result = select.result;
            test.next = select.next;
            (&mut self.body_mut().instructions)[id as usize] = test;
            #[cfg(not(feature = "telemetry-off"))]
            {
                let stats = self.c.stats_mut();
                stats.branches_folded = stats.branches_folded.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats_mut().branches_folded.pre_increment();
            }
            Ok(true)
        }
    }
    fn merge_nested(
        &mut self,
        block: BlockId,
        mut before: InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        {
            let select = (&self.body().instructions)[id as usize];
            if select.result == kNoId || !self.dies(select.ops[0]) {
                return Ok(false);
            }
            for arm in 1..=2 {
                let inner = self.producer(select.ops[arm]);
                let same = select.ops[3 - arm];
                let Some(inner) = inner else {
                    continue;
                };
                if inner.op != Opcode::Select
                    || inner.r#type != select.r#type
                    || !self.used_once(select.ops[arm])
                    || !self.dies(inner.ops[0])
                    || (inner.ops[1] == same) == (inner.ops[2] == same)
                {
                    continue;
                }
                let on_true = inner.ops[1] == same;
                let rest = inner.ops[if on_true { 2 } else { 1 }];
                let (mut first, mut second, mut merged) =
                    (Test::default(), Test::default(), Test::default());
                if !self.test_of(select.ops[0], true, &mut first)
                    || !self.test_of(inner.ops[0], true, &mut second)
                {
                    continue;
                }
                if arm == 1 {
                    first = complement(first);
                }
                if !on_true {
                    second = complement(second);
                }
                if !unite(&first, &second, &mut merged) {
                    continue;
                }
                let other = shorter(&mut merged);
                let test = self.emit(block, &mut before, &merged, select.location)?;
                let condition = self.add(block, &mut before, test, Type::scalar(TypeKind::I64))?;
                let out = &mut (&mut self.body_mut().instructions)[id as usize];
                out.ops[0] = condition;
                out.ops[1] = if other { rest } else { same };
                out.ops[2] = if other { same } else { rest };
                #[cfg(not(feature = "telemetry-off"))]
                {
                    let stats = self.c.stats_mut();
                    stats.branches_folded = stats.branches_folded.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    self.c.stats_mut().branches_folded.pre_increment();
                }
                return Ok(true);
            }
            Ok(false)
        }
    }
    fn move_bit(
        &mut self,
        block: BlockId,
        mut before: InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        // Literal and instruction growth retain only copied records and ids.
        let select = self.body().instructions[id as usize];
        let mut test = Test::default();
        if select.result == kNoId
            || !test_type(select.r#type)
            || !self.test_of(select.ops[0], true, &mut test)
            || test.kind != TestKind::Masked
            || (test.mask & test.mask.wrapping_sub(1)) != 0
            || (test.bits != 0 && test.bits != test.mask)
        {
            return Ok(false);
        }
        let set = test.differs == (test.bits == 0);
        let to_type = select.r#type;
        let to_width = (8 * storage_bytes(to_type)) as u32;
        let mut arms = [0u64; 2];
        for (arm, arm_entry) in arms.iter_mut().enumerate() {
            if select.ops[arm + 1] == test.masked {
                *arm_entry = if (arm == 0) == set { test.mask } else { 0 };
            } else if !self.literal_bits(
                select.ops[arm + 1],
                u64::MAX >> (64 - to_width),
                arm_entry,
            ) {
                return Ok(false);
            }
        }
        let bit = arms[0] | arms[1];
        if (arms[0] != 0) == (arms[1] != 0) || (bit & bit.wrapping_sub(1)) != 0 {
            return Ok(false);
        }
        let inverted = (arms[0] != 0) != set;
        let from_type = test.r#type;
        let from_width = (8 * storage_bytes(from_type)) as u32;
        let from = test.mask.trailing_zeros();
        let to = bit.trailing_zeros();
        let early = to < from_width;
        let converts = from_type != to_type;
        if u32::from(from != to)
            + 1
            + u32::from(inverted)
            + u32::from(converts)
            + u32::from(!self.dies(select.ops[0]))
            > kBitInstructions
        {
            return Ok(false);
        }
        let mut steps = Vec::new();
        let binary = |steps: &mut Vec<Instruction>,
                      body: &mut FunctionBody,
                      op: BinaryOp,
                      r#type: Type,
                      bits: u64|
         -> Result<(), BadAlloc> {
            let mut inst = make_instruction(Opcode::Binary, r#type);
            inst.sub = op.0;
            inst.location = select.location;
            inst.ops[1] = integer_value(
                body,
                normalize_integer(r#type, Literal { low: bits, high: 0 }),
            )?;
            vector::push(steps, inst)
        };
        let convert = |steps: &mut Vec<Instruction>| -> Result<(), BadAlloc> {
            let mut inst = make_instruction(Opcode::Convert, to_type);
            inst.sub = if to_width < from_width {
                ConvertOp::Trunc.0
            } else {
                ConvertOp::ZExt.0
            };
            inst.location = select.location;
            set_convert_source_type(&mut inst, from_type);
            if to_width == from_width {
                inst.op = Opcode::Copy;
                inst.sub = 0;
            }
            vector::push(steps, inst)
        };
        let r#type = if early { from_type } else { to_type };
        if converts && !early {
            convert(&mut steps)?;
        }
        if from != to {
            binary(
                &mut steps,
                self.body_mut(),
                if to > from {
                    BinaryOp::Shl
                } else {
                    BinaryOp::UShr
                },
                r#type,
                if to > from {
                    (to - from) as u64
                } else {
                    (from - to) as u64
                },
            )?;
        }
        binary(&mut steps, self.body_mut(), BinaryOp::And, r#type, bit)?;
        if inverted {
            binary(&mut steps, self.body_mut(), BinaryOp::Xor, r#type, bit)?;
        }
        if converts && early {
            convert(&mut steps)?;
        }
        let mut value = test.value;
        for k in 0..steps.len() {
            steps[k].ops[0] = value;
            if k + 1 == steps.len() {
                break;
            }
            let result = if steps[k].op == Opcode::Binary {
                steps[k].r#type
            } else {
                to_type
            };
            value = self.add(block, &mut before, steps[k], result)?;
        }
        let mut last = *steps.last().unwrap();
        last.result = select.result;
        last.next = select.next;
        self.body_mut().instructions[id as usize] = last;
        #[cfg(not(feature = "telemetry-off"))]
        {
            let stats = self.c.stats_mut();
            stats.branches_folded = stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats_mut().branches_folded.pre_increment();
        }
        Ok(true)
    }
    fn second_block(&self, b: BlockId, from: BlockId) -> bool {
        let body_ref = self.body();
        {
            let cfg = &self.c.context().cfg;
            if b == from
                || self.touched[b as usize] != 0
                || (cfg.flags[b as usize] & (BF_HANDLER | BF_EH)) != 0
                || cfg.pred_count(b) != 1
                || cfg.pred.targets()[cfg.pred.offsets()[b as usize] as usize] != from
            {
                return false;
            }
            let last = (&body_ref.blocks)[b as usize].last;
            if last == kNoId || (&body_ref.instructions)[last as usize].op != Opcode::Branch {
                return false;
            }
            let mut values = [0; kTestInstructions];
            let mut count = 0;
            let mut read = 0;
            let mut i = (&body_ref.blocks)[b as usize].first;
            loop {
                let inst = (&body_ref.instructions)[i as usize];
                for_each_operand_const(body_ref, &inst, |v| {
                    for value_entry in values[..count].iter() {
                        if !v.is(ValueKind::Temp) {
                            break;
                        }
                        read += u32::from(v.index == *value_entry);
                    }
                    Ok::<_, std::convert::Infallible>(())
                })
                .unwrap();
                if i == last {
                    return read == count as u32;
                }
                if count == kTestInstructions
                    || !matches!(inst.op, Opcode::Binary | Opcode::Compare)
                    || inst.result == kNoId
                    || !self.used_once(Value::temp(inst.result))
                    || !test_type(inst.r#type)
                {
                    return false;
                }
                values[count] = inst.result;
                count += 1;
                i = inst.next;
            }
        }
    }
    // A branch into a join already proved that two incoming values differ.
    // Only the other edge needs to test the replacement values. Move that
    // test to the edge, retaining the original join on success.
    fn move_recheck(&mut self, join: BlockId) -> Option<()> {
        let body = self.body();
        let insts = &body.instructions;
        let first = insts.get(body.blocks[join as usize].first as usize)?;
        if first.op != Opcode::Phi || first.extra_count != 4 || !first.r#type.is_integer() {
            return None;
        }
        let second = insts.get(first.next as usize)?;
        if second.op != Opcode::Phi || second.extra_count != 4 || second.r#type != first.r#type {
            return None;
        }

        // On failure we can bypass address calculations and ordinary loads.
        // Do not skip volatile reads, stores, calls, or exception handling.
        let mut prev = first.next;
        let mut id = second.next;
        while let Some(i) = insts.get(id as usize) {
            if i.op != Opcode::Index && !(i.op == Opcode::Load && i.flags & IF_VOLATILE.0 == 0) {
                break;
            }
            prev = id;
            id = i.next;
        }
        let test = *insts.get(id as usize)?;
        let branch = *insts.get(test.next as usize)?;
        let equal = equality_side(
            &test,
            first.r#type,
            Value::temp(first.result),
            Value::temp(second.result),
        )?;
        if branch.op != Opcode::Branch
            || branch.ops[0] != Value::temp(test.result)
            || !self.used_once(branch.ops[0])
        {
            return None;
        }
        let fail = branch.ops[equal].index;
        let pass = branch.ops[3 - equal].index;
        if fail == pass || pass == join || fail == join {
            return None;
        }
        // The new failure edge cannot supply any definitions from the join.
        let exit = &body.blocks[fail as usize];
        let stop = insts.get(exit.first as usize)?;
        match stop.op {
            Opcode::Unreachable => {}
            Opcode::Return if stop.ops[0].is_literal() || stop.r#type.is_void() => {}
            Opcode::Call
                if stop.ops[0].is(ValueKind::Symbol)
                    && stop.extra_count == 0
                    && stop.next == exit.last
                    && insts[exit.last as usize].op == Opcode::Unreachable => {}
            _ => return None,
        }

        let cfg = &self.c.context().cfg;
        let &[mut fast, mut slow] = cfg.pred.row_slice(join) else {
            return None;
        };
        if fast == slow || fast == join || slow == join {
            return None;
        }
        for b in [fast, slow, join, fail] {
            if self.touched[b as usize] != 0 || cfg.flags[b as usize] & (BF_HANDLER | BF_EH) != 0 {
                return None;
            }
        }
        if insts.get(body.blocks[fast as usize].last as usize)?.op == Opcode::Jump {
            std::mem::swap(&mut fast, &mut slow);
        }
        let slow_end = body.blocks[slow as usize].last;
        let jump = *insts.get(slow_end as usize)?;
        let guard = insts.get(body.blocks[fast as usize].last as usize)?;
        if jump.op != Opcode::Jump
            || jump.ops[0] != Value::block(join)
            || guard.op != Opcode::Branch
            || guard.ops[1] == guard.ops[2]
        {
            return None;
        }
        let cmp = self.producer(guard.ops[0])?;
        let equal_before = equality_side(
            &cmp,
            test.r#type,
            phi_incoming(body, first, fast),
            phi_incoming(body, second, fast),
        )?;
        if guard.ops[3 - equal_before] != Value::block(join) {
            return None;
        }

        let left = phi_incoming(body, first, slow);
        let right = phi_incoming(body, second, slow);
        let before_jump = previous_in_block(body, slow, slow_end);
        let body = self.body_mut();
        unlink_after(body, join, prev, id);
        insert_after(body, slow, before_jump, id);
        body.instructions[id as usize].ops[0] = left;
        body.instructions[id as usize].ops[1] = right;
        body.instructions[slow_end as usize] = branch;
        body.instructions[slow_end as usize].ops[3 - equal] = Value::block(join);
        body.instructions[test.next as usize] = jump;
        body.instructions[test.next as usize].ops[0] = Value::block(pass);
        for b in [slow, join, fail] {
            self.touched[b as usize] = 1;
        }
        Some(())
    }

    fn merge_run_chain(
        &mut self,
        head: (BlockId, InstId, Instruction),
        pair: (Test, Test),
        targets: (BlockId, BlockId, BlockId),
    ) -> Result<bool, BadAlloc> {
        let (e, _, _) = head;
        let (first, second) = pair;
        let (next, shared, rest) = targets;
        if !self.chains
            || first.kind != TestKind::Run
            || second.kind != TestKind::Run
            || first.value != second.value
            || first.r#type != second.r#type
        {
            return Ok(false);
        }
        let mut blocks = [kNoId; kChainBlocks];
        let mut runs = [Test::default(); kChainBlocks];
        let mut tails = [kNoId; kChainBlocks];
        blocks[0] = e;
        runs[0] = first;
        tails[0] = next;
        blocks[1] = next;
        runs[1] = second;
        tails[1] = rest;
        let mut n = 2usize;
        let mut cur = rest;
        let mut keep_last = false;
        let mut last_jump_target = kNoId;
        while n < kChainBlocks {
            if cur == e || cur == shared || blocks[..n].contains(&cur) {
                break;
            }
            let plain = self.second_block(cur, blocks[n - 1]);
            if !plain {
                let cfg = &self.c.context().cfg;
                let body = self.body();
                if self.touched[cur as usize] != 0
                    || (cfg.flags[cur as usize] & (BF_HANDLER | BF_EH)) != 0
                    || cfg.pred_count(cur) != 1
                    || cfg.pred.targets()[cfg.pred.offsets()[cur as usize] as usize]
                        != blocks[n - 1]
                {
                    break;
                }
                let last = body.blocks[cur as usize].last;
                if last == kNoId || body.instructions[last as usize].op != Opcode::Branch {
                    break;
                }
                let mut pure_ok = true;
                let mut ii = body.blocks[cur as usize].first;
                while ii != kNoId && ii != last {
                    let inst = body.instructions[ii as usize];
                    if inst.op == Opcode::Phi || !is_pure(&inst) || inst.flags & IF_VOLATILE.0 != 0
                    {
                        pure_ok = false;
                        break;
                    }
                    ii = inst.next;
                }
                if !pure_ok {
                    break;
                }
            }
            let inner = self.body().instructions[self.body().blocks[cur as usize].last as usize];
            if plain && !self.dies(inner.ops[0]) {
                break;
            }
            let inner_true = inner.ops[1].index;
            let inner_false = inner.ops[2].index;
            if (inner_true != shared) == (inner_false != shared)
                || inner_true == cur
                || inner_false == cur
            {
                break;
            }
            let next_tail = if inner_true == shared {
                inner_false
            } else {
                inner_true
            };
            if plain
                && (next_tail == e
                    || next_tail == shared
                    || blocks[..n].contains(&next_tail)
                    || self.touched[next_tail as usize] != 0
                    || (self.c.context().cfg.flags[next_tail as usize] & BF_HANDLER) != 0)
            {
                break;
            }
            let mut agree = true;
            let body = self.body();
            let mut i = body.blocks[shared as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi && agree {
                let phi = body.instructions[i as usize];
                agree = phi_incoming(body, &phi, e) == phi_incoming(body, &phi, cur);
                i = phi.next;
            }
            if !agree {
                break;
            }
            let mut t_cur = Test::default();
            if !self.test_of(inner.ops[0], true, &mut t_cur) {
                break;
            }
            if inner_true != shared {
                t_cur = complement(t_cur);
            }
            if t_cur.kind != TestKind::Run
                || t_cur.value != first.value
                || t_cur.r#type != first.r#type
            {
                break;
            }
            blocks[n] = cur;
            runs[n] = t_cur;
            if !plain {
                tails[n] = cur;
                keep_last = true;
                last_jump_target = next_tail;
                n += 1;
                break;
            }
            tails[n] = next_tail;
            cur = next_tail;
            n += 1;
        }
        if n < 2 {
            return Ok(false);
        }
        let allow_64 = !is_i386(self.c.context().program().target);
        let mut chosen: Option<(usize, ChainPlan)> = None;
        for k in (2..=n).rev() {
            if let Some(plan) = analyze_run_chain(&runs[..k], allow_64) {
                chosen = Some((k, plan));
                break;
            }
        }
        let Some((k, plan)) = chosen else {
            return Ok(false);
        };
        self.emit_run_chain(
            head,
            first,
            &blocks[..k],
            (shared, tails[k - 1]),
            (keep_last && k == n).then_some(last_jump_target),
            plan,
        )
    }
    fn emit_run_chain(
        &mut self,
        head: (BlockId, InstId, Instruction),
        first: Test,
        blocks: &[BlockId],
        exits: (BlockId, BlockId),
        kept_jump: Option<BlockId>,
        plan: ChainPlan,
    ) -> Result<bool, BadAlloc> {
        let (e, term, branch) = head;
        let k = blocks.len();
        let (shared, tail) = exits;
        let dead_end = k - usize::from(kept_jump.is_some());
        match plan {
            ChainPlan::SingleRun(mut single) => {
                let other = shorter(&mut single);
                let mut at = previous_in_block(self.body(), e, term);
                let test = self.emit(e, &mut at, &single, branch.location)?;
                let condition = self.add(e, &mut at, test, Type::scalar(TypeKind::I64))?;
                let body = self.body_mut();
                let out = &mut body.instructions[term as usize];
                out.ops[0] = condition;
                out.ops[1] = Value::block(if other { tail } else { shared });
                out.ops[2] = Value::block(if other { shared } else { tail });
                out.sub = BranchPrediction::None.0;
                for &b in &blocks[1..k] {
                    remove_phi_incoming(body, shared, b);
                }
                if let Some(last_jump_target) = kept_jump {
                    let last = body.blocks[tail as usize].last;
                    let end = &mut body.instructions[last as usize];
                    end.op = Opcode::Jump;
                    end.sub = 0;
                    end.ops = [Value::block(last_jump_target), Value::none(), Value::none()];
                } else {
                    rename_phi_incoming(body, tail, blocks[k - 1], e);
                }
                for &b in &blocks[1..dead_end] {
                    let last = body.blocks[b as usize].last;
                    let end = &mut body.instructions[last as usize];
                    end.op = Opcode::Unreachable;
                    end.ops = [Value::none(); 3];
                }
                for &b in &blocks[..k] {
                    self.touched[b as usize] = 1;
                }
                self.touched[shared as usize] = 1;
                self.touched[tail as usize] = 1;
                #[cfg(not(feature = "telemetry-off"))]
                {
                    let stats = self.c.stats_mut();
                    stats.branches_folded = stats.branches_folded.wrapping_add((k - 1) as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    for _ in 1..k {
                        self.c.stats_mut().branches_folded.pre_increment();
                    }
                }
                Ok(true)
            }
            ChainPlan::BitMask {
                mask_ty,
                base,
                span,
                mask,
            } => {
                let b1 = blocks[1];
                let orig_ty = first.r#type;
                let mut at = previous_in_block(self.body(), e, term);
                let off = if base == 0 {
                    first.value
                } else {
                    let mut sub = make_instruction(Opcode::Binary, orig_ty);
                    sub.sub = BinaryOp::Sub.0;
                    sub.location = branch.location;
                    sub.ops[0] = first.value;
                    sub.ops[1] = integer_value(
                        self.body_mut(),
                        normalize_integer(orig_ty, Literal { low: base, high: 0 }),
                    )?;
                    self.add(e, &mut at, sub, orig_ty)?
                };
                let mut guard_cmp = make_instruction(Opcode::Compare, orig_ty);
                guard_cmp.sub = ComparePredicate::Ule.0;
                guard_cmp.location = branch.location;
                guard_cmp.ops[0] = off;
                guard_cmp.ops[1] = integer_value(
                    self.body_mut(),
                    normalize_integer(orig_ty, Literal { low: span, high: 0 }),
                )?;
                let guard = self.add(e, &mut at, guard_cmp, Type::scalar(TypeKind::I64))?;
                {
                    let out = &mut self.body_mut().instructions[term as usize];
                    out.ops[0] = guard;
                    out.ops[1] = Value::block(b1);
                    out.ops[2] = Value::block(tail);
                    out.sub = BranchPrediction::None.0;
                }

                let b1_term = self.body().blocks[b1 as usize].last;
                let b1_loc = self.body().instructions[b1_term as usize].location;
                self.body_mut().blocks[b1 as usize].first = b1_term;
                let mut b1_at = kNoId;
                let orig_bytes = storage_bytes(orig_ty);
                let mask_bytes = storage_bytes(mask_ty);
                let idx = if orig_ty == mask_ty {
                    off
                } else if orig_bytes == mask_bytes {
                    let mut cp = make_instruction(Opcode::Copy, mask_ty);
                    cp.location = b1_loc;
                    cp.ops[0] = off;
                    self.add(b1, &mut b1_at, cp, mask_ty)?
                } else {
                    let mut cv = make_instruction(Opcode::Convert, mask_ty);
                    cv.sub = if orig_bytes < mask_bytes {
                        ConvertOp::ZExt.0
                    } else {
                        ConvertOp::Trunc.0
                    };
                    cv.location = b1_loc;
                    cv.ops[0] = off;
                    set_convert_source_type(&mut cv, orig_ty);
                    self.add(b1, &mut b1_at, cv, mask_ty)?
                };
                let mut shl = make_instruction(Opcode::Binary, mask_ty);
                shl.sub = BinaryOp::Shl.0;
                shl.location = b1_loc;
                shl.ops[0] = integer_value(
                    self.body_mut(),
                    normalize_integer(mask_ty, Literal { low: 1, high: 0 }),
                )?;
                shl.ops[1] = idx;
                let bit = self.add(b1, &mut b1_at, shl, mask_ty)?;
                let mut and = make_instruction(Opcode::Binary, mask_ty);
                and.sub = BinaryOp::And.0;
                and.location = b1_loc;
                and.ops[0] = bit;
                and.ops[1] = integer_value(
                    self.body_mut(),
                    normalize_integer(mask_ty, Literal { low: mask, high: 0 }),
                )?;
                let hit = self.add(b1, &mut b1_at, and, mask_ty)?;
                {
                    let b1_out = &mut self.body_mut().instructions[b1_term as usize];
                    b1_out.ops[0] = hit;
                    b1_out.ops[1] = Value::block(shared);
                    b1_out.ops[2] = Value::block(tail);
                    b1_out.sub = BranchPrediction::None.0;
                }
                let body = self.body_mut();
                remove_phi_incoming(body, shared, e);
                for &b in &blocks[2..k] {
                    remove_phi_incoming(body, shared, b);
                }
                if let Some(last_jump_target) = kept_jump {
                    let last = body.blocks[tail as usize].last;
                    let end = &mut body.instructions[last as usize];
                    end.op = Opcode::Jump;
                    end.sub = 0;
                    end.ops = [Value::block(last_jump_target), Value::none(), Value::none()];
                } else {
                    duplicate_phi_incoming(body, tail, blocks[k - 1], e, b1)?;
                }
                for &b in &blocks[2..dead_end] {
                    let last = body.blocks[b as usize].last;
                    let end = &mut body.instructions[last as usize];
                    end.op = Opcode::Unreachable;
                    end.ops = [Value::none(); 3];
                }
                for &b in &blocks[..k] {
                    self.touched[b as usize] = 1;
                }
                self.touched[shared as usize] = 1;
                self.touched[tail as usize] = 1;
                #[cfg(not(feature = "telemetry-off"))]
                {
                    let stats = self.c.stats_mut();
                    stats.branches_folded = stats.branches_folded.wrapping_add((k - 2) as u64);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    for _ in 2..k {
                        self.c.stats_mut().branches_folded.pre_increment();
                    }
                }
                Ok(true)
            }
        }
    }

    fn known_nonzero_value(&self, mut v: Value) -> bool {
        let body = self.body();
        let program = self.c.context().program();
        for _ in 0..8 {
            if v.is(ValueKind::Integer) {
                let lit = body.literals[v.index as usize];
                return lit.low != 0 || lit.high != 0;
            }
            if v.is(ValueKind::Symbol) {
                return matches!(
                    program.symbols[v.index as usize].kind,
                    SymbolKind::GlobalDefinition | SymbolKind::FunctionDefinition
                );
            }
            if !v.is(ValueKind::Temp) {
                return false;
            }
            if v.index < body.parameter_count {
                let entry = &program.signatures[program.functions
                    [program.symbols[self.c.context().symbol as usize].detail as usize]
                    .signature as usize];
                if v.index < entry.parameter_count
                    && program.parameters[entry.first_parameter as usize + v.index as usize]
                        .metadata
                        .object_bytes
                        != 0
                {
                    return true;
                }
                return false;
            }
            let def_id = body.temps[v.index as usize].def;
            if def_id == kNoId {
                return false;
            }
            let def = &body.instructions[def_id as usize];
            if def.op == Opcode::Copy {
                if (def.flags & IF_NONNULL.0) != 0 {
                    return true;
                }
                v = def.ops[0];
                continue;
            }
            if def.op == Opcode::Addr {
                return def.ops[0].is(ValueKind::Slot)
                    || (def.ops[0].is(ValueKind::Symbol)
                        && matches!(
                            program.symbols[def.ops[0].index as usize].kind,
                            SymbolKind::GlobalDefinition | SymbolKind::FunctionDefinition
                        ));
            }
            if def.op == Opcode::Call && def.r#type.is_pointer() {
                return program
                    .call_signature(def)
                    .is_some_and(|sig| sig.boundary.returns == CRM_NONNULL);
            }
            return false;
        }
        false
    }

    // Fold (x != 0) && (x == y) -> (x == y) across two short-circuit branches
    // when y is known nonzero (e.g. Option<&T>::is_some_and(|p| ptr::eq(p, y))).
    fn merge_nonzero_equality(
        &mut self,
        e: BlockId,
        term: InstId,
        branch: Instruction,
        side: usize,
        next: BlockId,
        shared: BlockId,
    ) -> Result<bool, BadAlloc> {
        let (cmp_ty, v, w, rest) = {
            let cfg = &self.c.context().cfg;
            if next == e
                || self.touched[next as usize] != 0
                || (cfg.flags[next as usize] & (BF_HANDLER | BF_EH)) != 0
                || cfg.pred_count(next) != 1
                || cfg.pred.targets()[cfg.pred.offsets()[next as usize] as usize] != e
            {
                return Ok(false);
            }
            let body = self.body();
            let last = body.blocks[next as usize].last;
            if last == kNoId || body.instructions[last as usize].op != Opcode::Branch {
                return Ok(false);
            }
            let inner = body.instructions[last as usize];
            let inner_true = inner.ops[1].index;
            let inner_false = inner.ops[2].index;
            if (inner_true != shared) == (inner_false != shared)
                || inner_true == next
                || inner_false == next
            {
                return Ok(false);
            }
            let rest = if inner_true == shared {
                inner_false
            } else {
                inner_true
            };
            if rest == e
                || self.touched[rest as usize] != 0
                || (cfg.flags[shared as usize] & BF_HANDLER) != 0
                || (cfg.flags[rest as usize] & BF_HANDLER) != 0
            {
                return Ok(false);
            }
            let mut phi_i = body.blocks[shared as usize].first;
            while phi_i != kNoId && body.instructions[phi_i as usize].op == Opcode::Phi {
                let phi = &body.instructions[phi_i as usize];
                if phi_incoming(body, phi, e) != phi_incoming(body, phi, next) {
                    return Ok(false);
                }
                phi_i = phi.next;
            }
            // Inspect next: allow optional single-use Copy, one Compare, and optional Trunc i1.
            let mut copy_temp = kNoId;
            let mut copy_src = Value::none();
            let mut cmp_id = kNoId;
            let mut cond_val = Value::none();
            let mut cur = body.blocks[next as usize].first;
            while cur != last {
                let inst = &body.instructions[cur as usize];
                if inst.result == kNoId
                    || !self.used_once(Value::temp(inst.result))
                    || !self.read_in_block(inst, last)
                {
                    return Ok(false);
                }
                match inst.op {
                    Opcode::Copy if copy_temp == kNoId && cmp_id == kNoId => {
                        copy_temp = inst.result;
                        copy_src = inst.ops[0];
                    }
                    Opcode::Compare if cmp_id == kNoId => {
                        cmp_id = cur;
                        cond_val = Value::temp(inst.result);
                    }
                    Opcode::Convert
                        if cmp_id != kNoId
                            && inst.ops[0] == cond_val
                            && ConvertOp(inst.sub) == ConvertOp::Trunc
                            && inst.r#type.kind() == TypeKind::I1 =>
                    {
                        cond_val = Value::temp(inst.result);
                    }
                    _ => return Ok(false),
                }
                cur = inst.next;
            }
            if cmp_id == kNoId || inner.ops[0] != cond_val {
                return Ok(false);
            }
            let c2 = body.instructions[cmp_id as usize];
            if !(c2.r#type.is_pointer() || test_type(c2.r#type)) {
                return Ok(false);
            }
            let c2_eq_to_rest = match ComparePredicate(c2.sub) {
                ComparePredicate::Eq => inner_false == shared,
                ComparePredicate::Ne => inner_true == shared,
                _ => return Ok(false),
            };
            if !c2_eq_to_rest {
                return Ok(false);
            }
            // Extract first branch condition: must prove (v != 0) on edge e -> next.
            let is_zero = |val: Value| -> bool {
                val.is(ValueKind::Integer)
                    && body.literals[val.index as usize].low == 0
                    && body.literals[val.index as usize].high == 0
            };
            let unwrap_cmp = |val: Value| -> Option<Instruction> {
                let d = self.producer(val)?;
                if d.op == Opcode::Compare {
                    return Some(d);
                }
                if d.op == Opcode::Convert
                    && matches!(ConvertOp(d.sub), ConvertOp::Trunc | ConvertOp::ZExt)
                    && let Some(inner_d) = self.producer(d.ops[0])
                    && inner_d.op == Opcode::Compare
                {
                    return Some(inner_d);
                }
                None
            };
            let first_val = if let Some(c1) = unwrap_cmp(branch.ops[0]) {
                if c1.r#type != c2.r#type {
                    return Ok(false);
                }
                let nonzero_to_next = match ComparePredicate(c1.sub) {
                    ComparePredicate::Eq => side == 1,
                    ComparePredicate::Ne => side == 0,
                    _ => return Ok(false),
                };
                if !nonzero_to_next {
                    return Ok(false);
                }
                if is_zero(c1.ops[1]) {
                    c1.ops[0]
                } else if is_zero(c1.ops[0]) {
                    c1.ops[1]
                } else {
                    return Ok(false);
                }
            } else if side == 0
                && branch.ops[0].is(ValueKind::Temp)
                && body.temps[branch.ops[0].index as usize].r#type == c2.r#type
            {
                branch.ops[0]
            } else {
                return Ok(false);
            };
            let resolve_copy = |val: Value| -> Value {
                if copy_temp != kNoId && val == Value::temp(copy_temp) {
                    copy_src
                } else {
                    val
                }
            };
            let a = resolve_copy(c2.ops[0]);
            let b = resolve_copy(c2.ops[1]);
            let other = if a == first_val {
                b
            } else if b == first_val {
                a
            } else {
                return Ok(false);
            };
            if copy_temp != kNoId && other == Value::temp(copy_temp) {
                return Ok(false);
            }
            if other.is(ValueKind::Temp) && other.index >= body.parameter_count {
                let def = body.temps[other.index as usize].def;
                if def == kNoId || self.block_of[def as usize] == next {
                    return Ok(false);
                }
            }
            if !self.known_nonzero_value(other) {
                return Ok(false);
            }
            (c2.r#type, first_val, other, rest)
        };
        let mut at = previous_in_block(self.body(), e, term);
        let mut cmp = make_instruction(Opcode::Compare, cmp_ty);
        cmp.sub = ComparePredicate::Eq.0;
        cmp.ops[0] = v;
        cmp.ops[1] = w;
        cmp.location = branch.location;
        let condition = self.add(e, &mut at, cmp, Type::scalar(TypeKind::I64))?;
        let body = self.body_mut();
        let out = &mut body.instructions[term as usize];
        out.ops[0] = condition;
        out.ops[1] = Value::block(rest);
        out.ops[2] = Value::block(shared);
        remove_phi_incoming(body, shared, next);
        rename_phi_incoming(body, rest, next, e);
        let last = body.blocks[next as usize].last;
        let end = &mut body.instructions[last as usize];
        end.op = Opcode::Unreachable;
        end.ops = [Value::none(); 3];
        for b in [e, next, shared, rest] {
            self.touched[b as usize] = 1;
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            let stats = self.c.stats_mut();
            stats.branches_folded = stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats_mut().branches_folded.pre_increment();
        }
        Ok(true)
    }

    // Extract `(root, root_ty, mask, bits)` meaning `cond == want_truth` iff
    // `(root & mask) == bits` on a proper bitfield of `root`.
    fn extract_bitfield_eq(
        &self,
        cond: Value,
        want_truth: bool,
    ) -> Option<(Value, Type, u64, u64)> {
        let body = self.body();
        let mut cur_cond = cond;
        for _ in 0..3 {
            let Some(d) = self.producer(cur_cond) else {
                break;
            };
            if d.op == Opcode::Copy {
                cur_cond = d.ops[0];
            } else if d.op == Opcode::Convert
                && matches!(ConvertOp(d.sub), ConvertOp::Trunc | ConvertOp::ZExt)
                && self
                    .producer(d.ops[0])
                    .is_some_and(|p| p.op == Opcode::Compare)
            {
                cur_cond = d.ops[0];
                break;
            } else {
                break;
            }
        }
        let (mut cur, mut cur_ty, mut bits, mut is_eq) =
            if let Some(cmp) = self.producer(cur_cond).filter(|d| d.op == Opcode::Compare) {
                if !test_type(cmp.r#type) {
                    return None;
                }
                let all = all_bits(cmp.r#type);
                let pred = ComparePredicate(cmp.sub);
                let eq = match pred {
                    ComparePredicate::Eq => want_truth,
                    ComparePredicate::Ne => !want_truth,
                    _ => return None,
                };
                let mut lit = 0u64;
                if self.literal_bits(cmp.ops[1], all, &mut lit) {
                    (cmp.ops[0], cmp.r#type, lit, eq)
                } else if self.literal_bits(cmp.ops[0], all, &mut lit) {
                    (cmp.ops[1], cmp.r#type, lit, eq)
                } else {
                    return None;
                }
            } else {
                if !cur_cond.is(ValueKind::Temp) {
                    return None;
                }
                let ty = body.temps[cur_cond.index as usize].r#type;
                if !test_type(ty) {
                    return None;
                }
                (cur_cond, ty, 0u64, !want_truth)
            };
        let mut mask = all_bits(cur_ty);
        for _ in 0..4 {
            let Some(def) = self.producer(cur) else {
                break;
            };
            match def.op {
                // A copy can also hold a float's bits, which no test reads
                // where they are.
                Opcode::Copy
                    if def.r#type == cur_ty
                        && def.ops[0].is(ValueKind::Temp)
                        && test_type(body.temps[def.ops[0].index as usize].r#type) =>
                {
                    cur = def.ops[0];
                }
                Opcode::Binary if BinaryOp(def.sub) == BinaryOp::And && def.r#type == cur_ty => {
                    let all = all_bits(cur_ty);
                    let mut m = 0u64;
                    if !self.literal_bits(def.ops[1], all, &mut m) || m == 0 {
                        break;
                    }
                    if !is_eq {
                        if (m & m.wrapping_sub(1)) == 0 && (bits == 0 || bits == m) {
                            bits ^= m;
                            is_eq = true;
                        } else {
                            return None;
                        }
                    }
                    if (bits & !m) != 0 {
                        return None;
                    }
                    mask &= m;
                    cur = def.ops[0];
                }
                Opcode::Convert if ConvertOp(def.sub) == ConvertOp::Trunc => {
                    let src_ty = convert_source_type(&def);
                    if !test_type(src_ty) || storage_bytes(src_ty) <= storage_bytes(cur_ty) {
                        break;
                    }
                    if !is_eq {
                        return None;
                    }
                    cur_ty = src_ty;
                    cur = def.ops[0];
                }
                Opcode::Binary if BinaryOp(def.sub) == BinaryOp::UShr && def.r#type == cur_ty => {
                    let all = all_bits(cur_ty);
                    let width = (8 * storage_bytes(cur_ty)) as u64;
                    let mut s = 0u64;
                    if !self.literal_bits(def.ops[1], all, &mut s) || s == 0 || s >= width {
                        break;
                    }
                    if !is_eq {
                        return None;
                    }
                    let top_zero = all >> s;
                    if (bits & !top_zero) != 0 {
                        return None;
                    }
                    mask = (mask & top_zero) << s;
                    bits <<= s;
                    cur = def.ops[0];
                }
                _ => break,
            }
        }
        if !is_eq || !cur.is(ValueKind::Temp) || mask == 0 || mask == all_bits(cur_ty) {
            return None;
        }
        Some((cur, cur_ty, mask, bits))
    }

    // Fold two short-circuit tests on disjoint bitfields of the same integer word:
    //   ((x & m1) == b1) && ((x & m2) == b2) -> (x & (m1 | m2)) == (b1 | b2)
    // and its De Morgan dual (e.g. `(trunc32(x) == 0) && ((x >> 32) == 0)` -> `x == 0`).
    fn merge_disjoint_field_tests(
        &mut self,
        e: BlockId,
        term: InstId,
        branch: Instruction,
        side: usize,
        next: BlockId,
        shared: BlockId,
    ) -> Result<bool, BadAlloc> {
        let (root, root_ty, cmask, cbits, rest) = {
            let cfg = &self.c.context().cfg;
            if next == e
                || self.touched[next as usize] != 0
                || (cfg.flags[next as usize] & (BF_HANDLER | BF_EH)) != 0
                || cfg.pred_count(next) != 1
                || cfg.pred.targets()[cfg.pred.offsets()[next as usize] as usize] != e
            {
                return Ok(false);
            }
            let body = self.body();
            let last = body.blocks[next as usize].last;
            if last == kNoId || body.instructions[last as usize].op != Opcode::Branch {
                return Ok(false);
            }
            let inner = body.instructions[last as usize];
            let inner_true = inner.ops[1].index;
            let inner_false = inner.ops[2].index;
            if (inner_true != shared) == (inner_false != shared)
                || inner_true == next
                || inner_false == next
            {
                return Ok(false);
            }
            let rest = if inner_true == shared {
                inner_false
            } else {
                inner_true
            };
            if rest == e
                || self.touched[rest as usize] != 0
                || (cfg.flags[shared as usize] & BF_HANDLER) != 0
                || (cfg.flags[rest as usize] & BF_HANDLER) != 0
            {
                return Ok(false);
            }
            let mut phi_i = body.blocks[shared as usize].first;
            while phi_i != kNoId && body.instructions[phi_i as usize].op == Opcode::Phi {
                let phi = &body.instructions[phi_i as usize];
                if phi_incoming(body, phi, e) != phi_incoming(body, phi, next) {
                    return Ok(false);
                }
                phi_i = phi.next;
            }
            // Verify `next` contains only pure single-use extraction/compare instructions.
            let mut cur = body.blocks[next as usize].first;
            let mut count = 0u32;
            while cur != last {
                let inst = &body.instructions[cur as usize];
                if count >= 6
                    || inst.result == kNoId
                    || !self.used_once(Value::temp(inst.result))
                    || (inst.flags & IF_VOLATILE.0) != 0
                {
                    return Ok(false);
                }
                let ok = match inst.op {
                    Opcode::Copy => true,
                    Opcode::Binary => {
                        matches!(BinaryOp(inst.sub), BinaryOp::And | BinaryOp::UShr)
                            && inst.ops[1].is(ValueKind::Integer)
                            && test_type(inst.r#type)
                    }
                    Opcode::Convert => {
                        matches!(ConvertOp(inst.sub), ConvertOp::Trunc | ConvertOp::ZExt)
                            && (inst.r#type.kind() == TypeKind::I1 || test_type(inst.r#type))
                    }
                    Opcode::Compare => test_type(inst.r#type),
                    _ => false,
                };
                if !ok {
                    return Ok(false);
                }
                if !self.read_in_block(inst, last) {
                    return Ok(false);
                }
                count += 1;
                cur = inst.next;
            }
            let Some((r1, t1, m1, b1)) = self.extract_bitfield_eq(branch.ops[0], side == 0) else {
                return Ok(false);
            };
            let Some((r2, t2, m2, b2)) =
                self.extract_bitfield_eq(inner.ops[0], inner_false == shared)
            else {
                return Ok(false);
            };
            if r1 != r2 || t1 != t2 || (m1 & m2) != 0 {
                return Ok(false);
            }
            if r1.is(ValueKind::Temp) && r1.index >= body.parameter_count {
                let def = body.temps[r1.index as usize].def;
                if def == kNoId || self.block_of[def as usize] == next {
                    return Ok(false);
                }
            }
            let cmask = m1 | m2;
            let cbits = b1 | b2;
            let all = all_bits(t1);
            let full_word = cmask == all;
            let fits_i32 = |v: u64| v <= u64::from(i32::MAX as u32);
            let low_shift_zero = !full_word
                && cbits == 0
                && cmask > u64::from(u32::MAX)
                && (cmask & cmask.wrapping_add(1)) == 0;
            if !full_word
                && !low_shift_zero
                && !(storage_bytes(t1) <= 4 || (fits_i32(cmask) && fits_i32(cbits)))
            {
                return Ok(false);
            }
            (r1, t1, cmask, cbits, rest)
        };
        let mut at = previous_in_block(self.body(), e, term);
        let all = all_bits(root_ty);
        let (lhs, rhs_bits) = if cmask == all {
            (root, cbits)
        } else if cbits == 0 && cmask > u64::from(u32::MAX) && (cmask & (cmask + 1)) == 0 {
            let shift = (8 * storage_bytes(root_ty)) as u64 - cmask.count_ones() as u64;
            let mut shl = make_instruction(Opcode::Binary, root_ty);
            shl.sub = BinaryOp::Shl.0;
            shl.location = branch.location;
            shl.ops[0] = root;
            shl.ops[1] = integer_value(
                self.body_mut(),
                normalize_integer(
                    root_ty,
                    Literal {
                        low: shift,
                        high: 0,
                    },
                ),
            )?;
            (self.add(e, &mut at, shl, root_ty)?, 0u64)
        } else {
            let mut and = make_instruction(Opcode::Binary, root_ty);
            and.sub = BinaryOp::And.0;
            and.location = branch.location;
            and.ops[0] = root;
            and.ops[1] = integer_value(
                self.body_mut(),
                normalize_integer(
                    root_ty,
                    Literal {
                        low: cmask,
                        high: 0,
                    },
                ),
            )?;
            (self.add(e, &mut at, and, root_ty)?, cbits)
        };
        let mut cmp = make_instruction(Opcode::Compare, root_ty);
        cmp.sub = ComparePredicate::Eq.0;
        cmp.location = branch.location;
        cmp.ops[0] = lhs;
        cmp.ops[1] = integer_value(
            self.body_mut(),
            normalize_integer(
                root_ty,
                Literal {
                    low: rhs_bits,
                    high: 0,
                },
            ),
        )?;
        let condition = self.add(e, &mut at, cmp, Type::scalar(TypeKind::I64))?;
        let body = self.body_mut();
        let out = &mut body.instructions[term as usize];
        out.ops[0] = condition;
        out.ops[1] = Value::block(rest);
        out.ops[2] = Value::block(shared);
        out.sub = BranchPrediction::None.0;
        remove_phi_incoming(body, shared, next);
        rename_phi_incoming(body, rest, next, e);
        let last = body.blocks[next as usize].last;
        let end = &mut body.instructions[last as usize];
        end.op = Opcode::Unreachable;
        end.ops = [Value::none(); 3];
        for b in [e, next, shared, rest] {
            self.touched[b as usize] = 1;
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            let stats = self.c.stats_mut();
            stats.branches_folded = stats.branches_folded.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.c.stats_mut().branches_folded.pre_increment();
        }
        Ok(true)
    }

    fn merge_branches(&mut self, e: BlockId) -> Result<bool, BadAlloc> {
        // All instructions and phi inputs are copied; the body is borrowed
        // again after each call that edits it.
        let body = self.body();
        let term = body.blocks[e as usize].last;
        if term == kNoId || body.instructions[term as usize].op != Opcode::Branch {
            return Ok(false);
        }
        let branch = body.instructions[term as usize];
        if branch.ops[1].index == branch.ops[2].index {
            return Ok(false);
        }
        let dying = self.dies(branch.ops[0]);
        for side in 0..2 {
            let next = branch.ops[1 + side].index;
            let shared = branch.ops[2 - side].index;
            if shared == e || self.touched[shared as usize] != 0 {
                continue;
            }
            if self.chains
                && (self.merge_nonzero_equality(e, term, branch, side, next, shared)?
                    || self.merge_disjoint_field_tests(e, term, branch, side, next, shared)?)
            {
                return Ok(true);
            }
            let tests = dying && self.second_block(next, e);
            if !tests && !(self.join && self.joined_block(next, e)) {
                continue;
            }
            let body = self.body();
            let inner = body.instructions[body.blocks[next as usize].last as usize];
            let inner_true = inner.ops[1].index;
            let inner_false = inner.ops[2].index;
            if (inner_true != shared) == (inner_false != shared)
                || inner_true == next
                || inner_false == next
            {
                continue;
            }
            let rest = if inner_true == shared {
                inner_false
            } else {
                inner_true
            };
            if rest == e
                || self.touched[rest as usize] != 0
                || (self.c.context().cfg.flags[shared as usize] & BF_HANDLER) != 0
                || (self.c.context().cfg.flags[rest as usize] & BF_HANDLER) != 0
            {
                continue;
            }
            let mut agree = true;
            let mut i = body.blocks[shared as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi && agree {
                let phi = body.instructions[i as usize];
                agree = phi_incoming(body, &phi, e) == phi_incoming(body, &phi, next);
                i = body.instructions[i as usize].next;
            }
            if !agree {
                continue;
            }
            let (mut first, mut second, mut merged) =
                (Test::default(), Test::default(), Test::default());
            let mut one = tests
                && self.test_of(branch.ops[0], true, &mut first)
                && self.test_of(inner.ops[0], true, &mut second);
            if one {
                if side == 0 {
                    first = complement(first);
                }
                if inner_true != shared {
                    second = complement(second);
                }
                if self.merge_run_chain((e, term, branch), (first, second), (next, shared, rest))? {
                    return Ok(true);
                }
                one = unite(&first, &second, &mut merged);
            }
            if !one {
                if self.join
                    && self.joined_block(next, e)
                    && self.join_branches(e, side, next, shared, rest)?
                {
                    return Ok(true);
                }
                continue;
            }
            let other = shorter(&mut merged);
            let mut at = previous_in_block(self.body(), e, term);
            let test = self.emit(e, &mut at, &merged, branch.location)?;
            let condition = self.add(e, &mut at, test, Type::scalar(TypeKind::I64))?;
            let body = self.body_mut();
            let out = &mut body.instructions[term as usize];
            out.ops[0] = condition;
            out.ops[1] = Value::block(if other { rest } else { shared });
            out.ops[2] = Value::block(if other { shared } else { rest });
            remove_phi_incoming(body, shared, next);
            rename_phi_incoming(body, rest, next, e);
            let last = body.blocks[next as usize].last;
            let end = &mut body.instructions[last as usize];
            end.op = Opcode::Unreachable;
            end.ops = [Value::none(); 3];
            for b in [e, next, shared, rest] {
                self.touched[b as usize] = 1;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                let stats = self.c.stats_mut();
                stats.branches_folded = stats.branches_folded.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats_mut().branches_folded.pre_increment();
            }
            return Ok(true);
        }
        Ok(false)
    }
    fn joined_block(&self, b: BlockId, from: BlockId) -> bool {
        let body_ref = self.body();
        {
            let cfg = &self.c.context().cfg;
            if b == from
                || self.touched[b as usize] != 0
                || (cfg.flags[b as usize] & (BF_HANDLER | BF_EH)) != 0
                || cfg.pred_count(b) != 1
                || cfg.pred.targets()[cfg.pred.offsets()[b as usize] as usize] != from
            {
                return false;
            }
            let last = (&body_ref.blocks)[b as usize].last;
            if last == kNoId || (&body_ref.instructions)[last as usize].op != Opcode::Branch {
                return false;
            }
            let mut values = [0; kJoinInstructions];
            let mut count = 0;
            let mut read = 0;
            let mut i = (&body_ref.blocks)[b as usize].first;
            loop {
                let inst = (&body_ref.instructions)[i as usize];
                for_each_operand_const(body_ref, &inst, |v| {
                    for value_entry in values[..count].iter() {
                        if !v.is(ValueKind::Temp) {
                            break;
                        }
                        read += u32::from(v.index == *value_entry);
                    }
                    Ok::<_, std::convert::Infallible>(())
                })
                .unwrap();
                if i == last {
                    return read == count as u32;
                }
                if count == kJoinInstructions
                    || inst.result == kNoId
                    || !self.used_once(Value::temp(inst.result))
                {
                    return false;
                }
                let op = BinaryOp(inst.sub);
                let compare = inst.op == Opcode::Compare
                    && (test_type(inst.r#type) || inst.r#type.is_pointer());
                let plain = inst.op == Opcode::Binary
                    && test_type(inst.r#type)
                    && matches!(
                        op,
                        BinaryOp::Add
                            | BinaryOp::Sub
                            | BinaryOp::And
                            | BinaryOp::Or
                            | BinaryOp::Xor
                    );
                if !compare && !plain {
                    return false;
                }
                values[count] = inst.result;
                count += 1;
                i = inst.next;
            }
        }
    }
    fn joins(&self, condition: Value, inverted: bool) -> bool {
        if !condition.is(ValueKind::Temp) {
            return false;
        }
        let def = self.producer(condition);
        if let Some(def) = def
            && def.op == Opcode::Compare
        {
            return !inverted
                || ((test_type(def.r#type) || def.r#type.is_pointer())
                    && self.used_once(condition));
        }
        let r#type = (&self.body().temps)[condition.index as usize].r#type;
        test_type(r#type) || r#type.is_pointer()
    }
    fn truth(
        &mut self,
        block: BlockId,
        at: &mut InstId,
        condition: Value,
        invert: bool,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        {
            let def = self.producer(condition);
            if let Some(def) = def
                && def.op == Opcode::Compare
            {
                if invert {
                    let id = (&self.body().temps)[condition.index as usize].def;
                    let compare = &mut (&mut self.body_mut().instructions)[id as usize];
                    compare.sub = inverted(ComparePredicate(compare.sub)).0;
                }
                return Ok(condition);
            }
            let mut compare = make_instruction(
                Opcode::Compare,
                (&self.body().temps)[condition.index as usize].r#type,
            );
            compare.sub = if invert {
                ComparePredicate::Eq.0
            } else {
                ComparePredicate::Ne.0
            };
            compare.location = location;
            compare.ops[0] = condition;
            compare.ops[1] = integer_value(self.body_mut(), Literal { low: 0, high: 0 })?;
            self.add(block, at, compare, Type::scalar(TypeKind::I64))
        }
    }
    fn mostly(&self, condition: Value, truth: bool) -> bool {
        let def = self.producer(condition);
        let mut tested = condition;
        if let Some(def) = def.filter(|d| d.op == Opcode::Compare) {
            let predicate = ComparePredicate(def.sub);
            if !matches!(predicate, ComparePredicate::Eq | ComparePredicate::Ne)
                || (predicate == ComparePredicate::Ne) != truth
                || !(test_type(def.r#type) || def.r#type.is_pointer())
            {
                return false;
            }
            let mut bits = 0;
            if !self.literal_bits(def.ops[1], u64::MAX, &mut bits) || bits != 0 {
                return true;
            }
            tested = def.ops[0];
        } else if !truth {
            return false;
        }
        let value = self.producer(tested);
        let mut mask = 0;
        value.is_none_or(|v| {
            v.op != Opcode::Binary
                || BinaryOp(v.sub) != BinaryOp::And
                || !self.literal_bits(v.ops[1], u64::MAX, &mut mask)
                || (mask & mask.wrapping_sub(1)) != 0
        })
    }
    /// The one compare that two joined tests of the same pair of values
    /// amount to: `a < b` or `a == b` is `a <= b`.
    fn pair_test(
        &self,
        conditions: [Value; 2],
        truths: [bool; 2],
        either: bool,
    ) -> Option<Instruction> {
        let first = self
            .producer(conditions[0])
            .filter(|d| d.op == Opcode::Compare)?;
        let second = self
            .producer(conditions[1])
            .filter(|d| d.op == Opcode::Compare)?;
        if first.r#type != second.r#type || !(test_type(first.r#type) || first.r#type.is_pointer())
        {
            return None;
        }
        let mut predicates = [ComparePredicate(first.sub), ComparePredicate(second.sub)];
        if first.ops[0] != second.ops[0] || first.ops[1] != second.ops[1] {
            if first.ops[0] != second.ops[1] || first.ops[1] != second.ops[0] {
                return None;
            }
            predicates[1] = swapped(predicates[1]);
        }
        for k in 0..2 {
            if truths[k] != either {
                predicates[k] = inverted(predicates[k]);
            }
        }
        const UNSIGNED: [ComparePredicate; 6] = [
            ComparePredicate::Ult,
            ComparePredicate::Eq,
            ComparePredicate::Ule,
            ComparePredicate::Ugt,
            ComparePredicate::Ne,
            ComparePredicate::Uge,
        ];
        const SIGNED: [ComparePredicate; 6] = [
            ComparePredicate::Lt,
            ComparePredicate::Eq,
            ComparePredicate::Le,
            ComparePredicate::Gt,
            ComparePredicate::Ne,
            ComparePredicate::Ge,
        ];
        // Orders as a mask of less, equal and greater; both tests must
        // read the pair in one signedness.
        for (mask, named) in [
            (unsigned_mask as fn(ComparePredicate) -> u8, UNSIGNED),
            (signed_mask, SIGNED),
        ] {
            let (a, b) = (mask(predicates[0]), mask(predicates[1]));
            if a == 0 || b == 0 {
                continue;
            }
            let orders = if either { a | b } else { a & b };
            if orders == 0 || orders == 0b111 {
                return None;
            }
            let mut compare = make_instruction(Opcode::Compare, first.r#type);
            compare.sub = named[orders as usize - 1].0;
            compare.ops[0] = first.ops[0];
            compare.ops[1] = first.ops[1];
            return Some(compare);
        }
        None
    }
    fn join_branches(
        &mut self,
        e: BlockId,
        side: usize,
        next: BlockId,
        shared: BlockId,
        rest: BlockId,
    ) -> Result<bool, BadAlloc> {
        {
            let term = (&self.body().blocks)[e as usize].last;
            let inner_term = (&self.body().blocks)[next as usize].last;
            let branch = (&self.body().instructions)[term as usize];
            let inner = (&self.body().instructions)[inner_term as usize];
            let none = BranchPrediction::None.0;
            if branch.sub != none || inner.sub != none {
                return Ok(false);
            }
            let truths = [side == 1, inner.ops[1].index == shared];
            let conditions = [branch.ops[0], inner.ops[0]];
            let Some(either) = self.choose_join(conditions, truths) else {
                return Ok(false);
            };
            let mut same = 0;
            for k in 0..2 {
                let def = self.producer(conditions[k]);
                let mut p = ComparePredicate::Ne;
                if let Some(def) = def.filter(|d| d.op == Opcode::Compare) {
                    p = ComparePredicate(def.sub);
                }
                if truths[k] != either {
                    p = inverted(p);
                }
                same += u32::from(
                    p == if either {
                        ComparePredicate::Eq
                    } else {
                        ComparePredicate::Ne
                    },
                );
            }
            if same == 2 {
                return Ok(false);
            }
            if (e as usize) < self.forest.innermost.len()
                && self.forest.innermost[e as usize] != kNoId
            {
                for condition in conditions {
                    if self.invariant_test(self.forest.innermost[e as usize], condition) {
                        return Ok(false);
                    }
                }
            }
            let pair = if self.chains {
                self.pair_test(conditions, truths, either)
            } else {
                None
            };
            let mut tested = [Value::none(); 2];
            let mut tested_type = Type::scalar(TypeKind::I64);
            let mut or_form = pair.is_none();
            let mut k = 0;
            let body_ref = self.body();
            while k < 2 && or_form {
                let def = self.producer(conditions[k]);
                let mut p = ComparePredicate::Ne;
                let mut t = (&body_ref.temps)[conditions[k].index as usize].r#type;
                tested[k] = conditions[k];
                if let Some(def) = def.filter(|d| d.op == Opcode::Compare) {
                    let mut bits = 0;
                    or_form = self.literal_bits(def.ops[1], u64::MAX, &mut bits)
                        && bits == 0
                        && self.used_once(conditions[k]);
                    p = ComparePredicate(def.sub);
                    t = def.r#type;
                    tested[k] = def.ops[0];
                }
                if truths[k] != either {
                    p = inverted(p);
                }
                or_form = or_form
                    && p == if either {
                        ComparePredicate::Ne
                    } else {
                        ComparePredicate::Eq
                    }
                    && (test_type(t) || t.is_pointer())
                    && (k == 0 || t.kind() == tested_type.kind());
                tested_type = t;
                k += 1;
            }
            let mut sign = ComparePredicate::Eq;
            let mut sign_form = !or_form && pair.is_none();
            let mut k = 0;
            while k < 2 && sign_form {
                let def = self.producer(conditions[k]);
                let mut bits = 0;
                sign_form = def.is_some_and(|d| {
                    d.op == Opcode::Compare
                        && test_type(d.r#type)
                        && self.used_once(conditions[k])
                        && self.literal_bits(d.ops[1], all_bits(d.r#type), &mut bits)
                        && (k == 0 || d.r#type.kind() == tested_type.kind())
                });
                if !sign_form {
                    break;
                }
                let def = def.unwrap();
                let mut p = ComparePredicate(def.sub);
                if truths[k] != either {
                    p = inverted(p);
                }
                if bits == all_bits(def.r#type)
                    && matches!(p, ComparePredicate::Gt | ComparePredicate::Le)
                {
                    p = if p == ComparePredicate::Gt {
                        ComparePredicate::Ge
                    } else {
                        ComparePredicate::Lt
                    };
                    bits = 0;
                }
                sign_form = bits == 0
                    && matches!(p, ComparePredicate::Lt | ComparePredicate::Ge)
                    && (k == 0 || p == sign);
                sign = p;
                tested[k] = def.ops[0];
                tested_type = def.r#type;
                k += 1;
            }
            if !or_form
                && !sign_form
                && pair.is_none()
                && (self.mostly(conditions[0], truths[0])
                    || self.mostly(conditions[0], !truths[0])
                    || exits_mid_loop(&self.forest, e, shared, rest))
            {
                return Ok(false);
            }
            let mut at = previous_in_block(self.body(), e, term);
            let mut i = (&self.body().blocks)[next as usize].first;
            let body_ref = self.c.lent_body_mut();
            while i != inner_term {
                let following = (&body_ref.instructions)[i as usize].next;
                unlink_after(&mut *body_ref, next, kNoId, i);
                insert_after(&mut *body_ref, e, at, i);
                (&mut body_ref.instructions)[i as usize].flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
                if (i as usize) < self.block_of.len() {
                    self.block_of[i as usize] = e;
                }
                at = i;
                i = following;
            }
            if let Some(mut compare) = pair {
                compare.location = branch.location;
                let condition = self.add(e, &mut at, compare, Type::scalar(TypeKind::I64))?;
                self.finish_join(e, next, shared, rest, condition, either);
                return Ok(true);
            }
            if sign_form {
                let mut joined = make_instruction(Opcode::Binary, tested_type);
                joined.sub = if either == (sign == ComparePredicate::Lt) {
                    BinaryOp::Or.0
                } else {
                    BinaryOp::And.0
                };
                joined.location = branch.location;
                joined.ops[0] = tested[0];
                joined.ops[1] = tested[1];
                let value = self.add(e, &mut at, joined, tested_type)?;
                let mut compare = make_instruction(Opcode::Compare, tested_type);
                compare.sub = sign.0;
                compare.location = branch.location;
                compare.ops[0] = value;
                compare.ops[1] = integer_value(self.body_mut(), Literal { low: 0, high: 0 })?;
                let condition = self.add(e, &mut at, compare, Type::scalar(TypeKind::I64))?;
                self.finish_join(e, next, shared, rest, condition, either);
                return Ok(true);
            }
            if or_form {
                if tested_type.is_pointer() {
                    tested_type = Type::scalar(if tested_type.pointer_bytes() == 4 {
                        TypeKind::I32
                    } else {
                        TypeKind::I64
                    });
                    for tested_entry in tested.iter_mut() {
                        let mut integer = make_instruction(Opcode::Copy, tested_type);
                        integer.location = branch.location;
                        integer.ops[0] = *tested_entry;
                        *tested_entry = self.add(e, &mut at, integer, tested_type)?;
                    }
                }
                let mut joined = make_instruction(Opcode::Binary, tested_type);
                joined.sub = BinaryOp::Or.0;
                joined.location = branch.location;
                joined.ops[0] = tested[0];
                joined.ops[1] = tested[1];
                let condition = self.add(e, &mut at, joined, tested_type)?;
                self.finish_join(e, next, shared, rest, condition, true);
                return Ok(true);
            }
            let mut results = [Value::none(); 2];
            for k in 0..2 {
                results[k] = self.truth(
                    e,
                    &mut at,
                    conditions[k],
                    truths[k] != either,
                    branch.location,
                )?;
            }
            let mut joined = make_instruction(Opcode::Binary, Type::scalar(TypeKind::I64));
            joined.sub = if either {
                BinaryOp::Or.0
            } else {
                BinaryOp::And.0
            };
            joined.location = branch.location;
            joined.ops[0] = results[0];
            joined.ops[1] = results[1];
            let condition = self.add(e, &mut at, joined, Type::scalar(TypeKind::I64))?;
            self.finish_join(e, next, shared, rest, condition, either);
            Ok(true)
        }
    }
    fn choose_join(&self, conditions: [Value; 2], truths: [bool; 2]) -> Option<bool> {
        let mut chosen = -1;
        let mut least = 3;
        for either in (0..=1).rev() {
            let mut flips = 0;
            let mut can = true;
            for k in 0..2 {
                let flip = truths[k] != (either == 1);
                can = can && self.joins(conditions[k], flip);
                flips += u32::from(flip);
            }
            if can && flips < least {
                least = flips;
                chosen = either;
            }
        }

        (chosen >= 0).then_some(chosen == 1)
    }
    fn invariant_value(&self, r#loop: u32, v: Value, depth: u32) -> bool {
        let body_ref = self.body();
        {
            if !v.is(ValueKind::Temp) || v.index < body_ref.parameter_count {
                return true;
            }
            let def = (&body_ref.temps)[v.index as usize].def;
            if def == kNoId
                || def as usize >= self.def_block.len()
                || self.def_block[def as usize] == kNoId
            {
                return false;
            }
            if !in_loop(&self.forest, r#loop, self.def_block[def as usize]) {
                return true;
            }
            let inst = (&body_ref.instructions)[def as usize];
            if depth == 0
                || !matches!(
                    inst.op,
                    Opcode::Binary
                        | Opcode::Compare
                        | Opcode::Convert
                        | Opcode::Unary
                        | Opcode::Copy
                )
            {
                return false;
            }
            for k in 0..2 {
                if !inst.ops[k].is(ValueKind::None)
                    && !self.invariant_value(r#loop, inst.ops[k], depth - 1)
                {
                    return false;
                }
            }
            true
        }
    }
    fn invariant_test(&self, r#loop: u32, condition: Value) -> bool {
        self.invariant_value(r#loop, condition, 2)
    }
    fn finish_join(
        &mut self,
        e: BlockId,
        next: BlockId,
        shared: BlockId,
        rest: BlockId,
        condition: Value,
        either: bool,
    ) {
        let body_ref = self.body_mut();
        {
            let last = (&body_ref.blocks)[e as usize].last;
            let out = &mut (&mut body_ref.instructions)[last as usize];
            out.ops[0] = condition;
            out.ops[1] = Value::block(if either { shared } else { rest });
            out.ops[2] = Value::block(if either { rest } else { shared });
            remove_phi_incoming(&mut *body_ref, shared, next);
            rename_phi_incoming(&mut *body_ref, rest, next, e);
            let last = (&body_ref.blocks)[next as usize].last;
            let end = &mut (&mut body_ref.instructions)[last as usize];
            end.op = Opcode::Unreachable;
            end.ops = [Value::none(); 3];
            for b in [e, next, shared, rest] {
                self.touched[b as usize] = 1;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                let stats = self.c.stats_mut();
                stats.branches_folded = stats.branches_folded.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats_mut().branches_folded.pre_increment();
            }
        }
    }
    fn own(&self, def: &Instruction, block: BlockId) -> bool {
        let at = (&self.body().temps)[def.result as usize].def;
        self.used_once(Value::temp(def.result))
            && (at as usize) < self.block_of.len()
            && self.block_of[at as usize] == block
    }
    fn term(&self, v: Value, r#type: Type, block: BlockId) -> Term {
        let mut t = Term {
            value: v,
            root: v,
            from: r#type,
            mask: all_bits(r#type),
            dying: 0,
            lead: 0,
            members: 1,
        };
        let mut owned = true;
        for _step in 0..kMaskSteps {
            let Some(def) = self.producer(t.root) else {
                break;
            };
            if def.r#type != t.from {
                break;
            }
            let mut next = t.from;
            let mut kept = 0;
            if def.op == Opcode::Convert
                && ConvertOp(def.sub) == ConvertOp::ZExt
                && test_type(convert_source_type(&def))
            {
                next = convert_source_type(&def);
                kept = all_bits(next);
            } else if def.op != Opcode::Binary
                || BinaryOp(def.sub) != BinaryOp::And
                || !self.literal_bits(def.ops[1], all_bits(t.from), &mut kept)
            {
                break;
            }
            owned = owned && self.own(&def, block);
            t.dying += u32::from(owned);
            t.mask &= kept;
            t.root = def.ops[0];
            t.from = next;
        }
        t
    }
    fn unite_masks(
        &mut self,
        block: BlockId,
        mut before: InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        {
            let seen = (&self.body().instructions)[id as usize];
            let r#type = seen.r#type;
            if !test_type(r#type) {
                return Ok(false);
            }
            let inert = Term {
                value: Value::none(),
                root: Value::none(),
                from: r#type,
                mask: 0,
                dying: 0,
                lead: 0,
                members: 0,
            };
            let mut terms = [inert; kMaskTerms];
            let mut pending = [Value::none(); kMaskTerms];
            pending[0] = seen.ops[1];
            pending[1] = seen.ops[0];
            let mut pending_count = 2;
            let mut count = 0;
            while pending_count != 0 {
                pending_count -= 1;
                let v = pending[pending_count];
                let def = self.producer(v);
                if let Some(def) = def.filter(|d| {
                    d.op == Opcode::Binary
                        && BinaryOp(d.sub) == BinaryOp::Or
                        && d.r#type == r#type
                        && self.own(d, block)
                        && count + pending_count + 2 <= kMaskTerms
                }) {
                    pending[pending_count] = def.ops[1];
                    pending_count += 1;
                    pending[pending_count] = def.ops[0];
                    pending_count += 1;
                    continue;
                }
                terms[count] = self.term(v, r#type, block);
                count += 1;
            }
            let mut groups = 0;
            let mut was = count as u32 - 1;
            let mut now = 0;
            for i in 0..count {
                terms[i].lead = i;
                let mut j = 0;
                while j < i && terms[i].lead == i {
                    if terms[j].lead == j
                        && terms[j].root == terms[i].root
                        && terms[j].from == terms[i].from
                    {
                        terms[i].lead = j;
                    }
                    j += 1;
                }
                if terms[i].lead == i {
                    groups += 1;
                    continue;
                }
                let t = terms[i];
                let lead = &mut terms[t.lead];
                lead.mask |= t.mask;
                lead.dying += t.dying;
                lead.members += 1;
            }
            for (i, term_entry) in terms[..count].iter().enumerate() {
                if term_entry.lead == i && term_entry.members > 1 {
                    was += term_entry.dying;
                    now += u32::from(term_entry.mask != all_bits(term_entry.from))
                        + u32::from(term_entry.from != r#type);
                }
            }
            if groups == count || now + groups as u32 > was {
                return Ok(false);
            }
            let mut values = [Value::none(); kMaskTerms];
            groups = 0;
            for (i, term_entry) in terms[..count].iter().enumerate() {
                if term_entry.lead != i {
                    continue;
                }
                let merged = term_entry.members > 1;
                let from = term_entry.from;
                let mut value = if merged {
                    term_entry.root
                } else {
                    term_entry.value
                };
                if merged && term_entry.mask != all_bits(from) {
                    let mut inst = make_instruction(Opcode::Binary, from);
                    inst.sub = BinaryOp::And.0;
                    inst.location = seen.location;
                    inst.ops[0] = value;
                    inst.ops[1] = integer_value(
                        self.body_mut(),
                        normalize_integer(
                            from,
                            Literal {
                                low: term_entry.mask,
                                high: 0,
                            },
                        ),
                    )?;
                    value = self.add(block, &mut before, inst, from)?;
                }
                if merged && from != r#type {
                    let mut inst = make_instruction(Opcode::Convert, r#type);
                    inst.sub = ConvertOp::ZExt.0;
                    set_convert_source_type(&mut inst, from);
                    inst.location = seen.location;
                    inst.ops[0] = value;
                    value = self.add(block, &mut before, inst, r#type)?;
                }
                values[groups] = value;
                groups += 1;
            }
            let mut chain = values[0];
            for value_entry in values[..groups - 1].iter().skip(1) {
                let mut inst = make_instruction(Opcode::Binary, r#type);
                inst.sub = BinaryOp::Or.0;
                inst.location = seen.location;
                inst.ops[0] = chain;
                inst.ops[1] = *value_entry;
                chain = self.add(block, &mut before, inst, r#type)?;
            }
            let changed = &mut (&mut self.body_mut().instructions)[id as usize];
            changed.flags = 0;
            changed.ops[0] = chain;
            if groups == 1 {
                changed.op = Opcode::Copy;
                changed.sub = 0;
                changed.ops[1] = Value::none();
            } else {
                changed.ops[1] = values[groups - 1];
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                let stats = self.c.stats_mut();
                stats.folded = stats.folded.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats_mut().folded.pre_increment();
            }
            Ok(true)
        }
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        // Live next links are reread after rewrites; only copied ids survive
        // calls, and the body is borrowed again after each.
        self.c.ensure_cfg()?;
        if self.join {
            find_loops(self.c.lent_body(), &self.c.context().cfg, &mut self.forest)?;
            map_instruction_blocks(self.c.lent_body(), &mut self.def_block)?;
        }
        count_uses(self.c.lent_body(), &mut self.uses)?;
        vector::assign(&mut self.touched, self.c.lent_body().blocks.len(), 0)?;
        vector::assign(
            &mut self.block_of,
            self.c.lent_body().instructions.len(),
            kNoId,
        )?;
        let mut changed = false;
        for k in 0..self.body().layout.len() {
            let body = self.body();
            let b = body.layout[k];
            if !self.c.context().cfg.reachable(b)
                || (self.c.context().cfg.flags[b as usize] & BF_EH) != 0
            {
                continue;
            }
            let mut i = body.blocks[b as usize].first;
            let mut before = kNoId;
            loop {
                // The link test doubles as the bound test (an instruction
                // id is never kNoId: the merges below append through u32
                // ids). The record is read in place, as the source reads
                // its reference: op, sub and type are taken before the
                // merge that may append and move the vector, and nothing
                // of it is read afterwards.
                let linked = self.c.body().instructions.get(i as usize);
                let Some(inst) = linked else {
                    assert!(i == kNoId, "invalid instruction link");
                    break;
                };
                if (i as usize) < self.block_of.len() {
                    self.block_of[i as usize] = b;
                }
                if !self.join {
                    let o3_u8 = (self.chains || self.c.context().level >= 3)
                        && inst.r#type.kind() == TypeKind::U8;
                    if inst.op == Opcode::Select {
                        changed = match inst.r#type.kind() {
                            TypeKind::I1 => self.boolean_select(i),
                            TypeKind::U8 if o3_u8 => {
                                self.merge_u8_select(b, before, i)? || self.boolean_select(i)
                            }
                            TypeKind::I64 => self.merge_select(b, before, i)?,
                            _ => false,
                        } || self.merge_nested(b, before, i)?
                            || self.move_bit(b, before, i)?
                            || changed;
                    } else if inst.op == Opcode::Binary {
                        let op = BinaryOp(inst.sub);
                        if (inst.r#type.kind() == TypeKind::I1 || o3_u8)
                            && matches!(op, BinaryOp::And | BinaryOp::Or)
                        {
                            changed = self.merge_boolean(b, before, i)? || changed;
                        } else if op == BinaryOp::Or {
                            changed = self.unite_masks(b, before, i)? || changed;
                        }
                    }
                }
                before = i;
                i = self.c.body().instructions[i as usize].next;
            }
            if self.touched[b as usize] == 0 {
                changed = (self.join && self.move_recheck(b).is_some())
                    || self.merge_branches(b)?
                    || changed;
            }
        }
        if changed {
            self.c.invalidate_cfg();
        }
        Ok(changed)
    }
}
impl Drop for TestMerging<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.block_of));
        drop(std::mem::take(&mut self.touched));
        drop(std::mem::take(&mut self.uses));
        drop(std::mem::take(&mut self.def_block));
        drop(std::mem::take(&mut self.forest));
    }
}
pub fn merge_value_tests(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut merging = TestMerging::new(context, false, false);
    merging.run()
}
pub fn join_branch_tests(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut merging = TestMerging::new(context, true, false);
    merging.run()
}
pub static MERGE_VALUE_TESTS: PassFunction = PassFunction {
    run: merge_value_tests,
};
pub(super) static MERGE_VALUE_TESTS_O3: PassFunction = PassFunction {
    run: |context| TestMerging::new(context, false, true).run(),
};
pub static JOIN_BRANCH_TESTS: PassFunction = PassFunction {
    run: join_branch_tests,
};
pub(super) static JOIN_BRANCH_TESTS_O3: PassFunction = PassFunction {
    run: |context| TestMerging::new(context, true, true).run(),
};

#[path = "test_merging/boolean.rs"]
mod boolean;
