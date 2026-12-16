use super::function_ir_h::*;
use super::loops_cpp::find_loops;
use super::loops_cpp::in_loop;
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, HeldBody, HeldFunction, PassFunction};
use super::scalar_fold_h::{literal_constant, normalize_integer};
use crate::compat::{BadAlloc, vector};
const kTestInstructions: usize = 3;
const kJoinInstructions: usize = 2;
const kBitInstructions: u32 = 3;
const kMaskTerms: usize = 8;
const kMaskSteps: u32 = 4;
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

    fn new(context: &'a mut FunctionContext<'ctx>, join: bool) -> Self {
        Self {
            c: HeldFunction::new(context),
            join,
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
            if chosen < 0 {
                return Ok(false);
            }
            let either = chosen == 1;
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
            let mut tested = [Value::none(); 2];
            let mut tested_type = Type::scalar(TypeKind::I64);
            let mut or_form = true;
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
            let mut sign_form = !or_form;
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
                    if inst.op == Opcode::Select {
                        changed = match inst.r#type.kind() {
                            TypeKind::I1 => self.boolean_select(i),
                            TypeKind::I64 => self.merge_select(b, before, i)?,
                            _ => false,
                        } || self.merge_nested(b, before, i)?
                            || self.move_bit(b, before, i)?
                            || changed;
                    } else if inst.op == Opcode::Binary {
                        let op = BinaryOp(inst.sub);
                        if inst.r#type.kind() == TypeKind::I1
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
    let mut merging = TestMerging::new(context, false);
    merging.run()
}
pub fn join_branch_tests(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut merging = TestMerging::new(context, true);
    merging.run()
}
pub static MERGE_VALUE_TESTS: PassFunction = PassFunction {
    run: merge_value_tests,
};
pub static JOIN_BRANCH_TESTS: PassFunction = PassFunction {
    run: join_branch_tests,
};

#[path = "test_merging/boolean.rs"]
mod boolean;
