use super::function_ir_h::*;
use super::integer_patterns_h::IntegerPatternFacts;
use super::loops_cpp::locate;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::integer_bits as type_bits;
use super::lowir_types_h::*;
use super::passes_h::FunctionContext;
use super::scalar_fold_h::integer_bits;
use super::scalar_fold_h::*;
use crate::compat::BadAlloc;

fn returned_powers(body: &FunctionBody, value: Value, r#type: Type, budget: &mut u32) -> u64 {
    if *budget == 0 || !r#type.is_integer() || r#type.kind() == TypeKind::I128 {
        return 0;
    }
    *budget -= 1;
    let mut c = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    let mut bits = c.bits;
    if literal_constant(body, value, &mut c) && integer_bits(r#type, &c, &mut bits) {
        return if bits.high == 0 && bits.low != 0 && bits.low & (bits.low - 1) == 0 {
            bits.low
        } else {
            0
        };
    }
    if !value.is(ValueKind::Temp)
        || value.index < body.parameter_count
        || body.temps[value.index as usize].def == kNoId
    {
        return 0;
    }
    let def = body.instructions[body.temps[value.index as usize].def as usize];
    if def.r#type != r#type {
        return 0;
    }
    if def.op == Opcode::Phi || def.op == Opcode::Select {
        let mut out = 0;
        let count = if def.op == Opcode::Phi {
            def.extra_count / 2
        } else {
            2
        };
        for i in 0..count {
            let operand = if def.op == Opcode::Phi {
                body.operands[(def.extra_first + i * 2 + 1) as usize]
            } else {
                def.ops[(i + 1) as usize]
            };
            let choice = returned_powers(body, operand, r#type, budget);
            if choice == 0 {
                return 0;
            }
            out |= choice;
        }
        return out;
    }
    if def.op == Opcode::Binary
        && BinaryOp(def.sub) == BinaryOp::Shl
        && literal_constant(body, def.ops[0], &mut c)
        && is_integer(r#type, &c, 1)
    {
        let width = type_bits(r#type.kind());
        return if width == 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
    }
    if def.op == Opcode::Copy {
        let from = if def.ops[0].is(ValueKind::Temp) {
            body.temps[def.ops[0].index as usize].r#type
        } else {
            r#type
        };
        return if storage_bytes(from) == storage_bytes(r#type) {
            returned_powers(body, def.ops[0], from, budget)
        } else {
            0
        };
    }
    if def.op == Opcode::Convert {
        let from = convert_source_type(&def);
        let op = ConvertOp(def.sub);
        let powers = returned_powers(body, def.ops[0], from, budget);
        let width = type_bits(r#type.kind());
        let input = type_bits(from.kind());
        if op == ConvertOp::ZExt {
            return powers;
        }
        if op == ConvertOp::Trunc {
            return if width == 64 || powers >> width == 0 {
                powers
            } else {
                0
            };
        }
        if op == ConvertOp::SExt {
            return if powers >> (input - 1) == 0 {
                powers
            } else {
                0
            };
        }
    }
    0
}

struct IntegerPatterns<'a> {
    body: &'a mut FunctionBody,
    uses: &'a [u32],
    facts: &'a mut dyn IntegerPatternFacts,
}
impl<'a> IntegerPatterns<'a> {
    fn new(
        body: &'a mut FunctionBody,
        uses: &'a [u32],
        facts: &'a mut dyn IntegerPatternFacts,
    ) -> Self {
        Self { body, uses, facts }
    }
    fn resolve(&mut self, v: Value) -> Value {
        self.facts.resolve(v)
    }
    fn possible_bits(&mut self, v: Value, t: Type) -> u64 {
        self.facts.possible_bits(self.body, v, t, 0)
    }
    #[inline(always)]
    fn constant(&self, v: Value, _t: Type, out: &mut Constant) -> bool {
        literal_constant(self.body, v, out)
    }
    fn producer(&self, v: Value) -> Option<Instruction> {
        if v.is(ValueKind::Temp)
            && v.index >= self.body.parameter_count
            && self.body.temps[v.index as usize].def != kNoId
        {
            Some(self.body.instructions[self.body.temps[v.index as usize].def as usize])
        } else {
            None
        }
    }
    fn power_of_two(
        &mut self,
        mut value: Value,
        r#type: Type,
        budget: &mut u32,
        mut width: u32,
    ) -> bool {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        value = self.resolve(value);
        width = width.min(type_bits(r#type.kind()));
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = c.bits;
        if self.constant(value, r#type, &mut c) && integer_bits(r#type, &c, &mut bits) {
            return width != 0
                && bits.high == 0
                && bits.low != 0
                && (width == 64 || bits.low >> width == 0)
                && bits.low & (bits.low - 1) == 0;
        }
        let Some(def) = self.producer(value) else {
            return false;
        };
        if def.r#type != r#type {
            return false;
        }
        if def.op == Opcode::Call && def.ops[0].is(ValueKind::Symbol) {
            let powers = self.facts.returned_power_bits(def.ops[0].index, r#type);
            return powers != 0 && (width == 64 || powers >> width == 0);
        }
        if def.op == Opcode::Copy {
            let from = if def.ops[0].is(ValueKind::Temp) {
                self.body.temps[def.ops[0].index as usize].r#type
            } else {
                r#type
            };
            return from.is_integer()
                && storage_bytes(from) == storage_bytes(r#type)
                && self.power_of_two(def.ops[0], from, budget, width);
        }
        if def.op == Opcode::Convert {
            let op = ConvertOp(def.sub);
            let from = convert_source_type(&def);
            if !from.is_integer()
                || from.kind() == TypeKind::I128
                || !matches!(op, ConvertOp::ZExt | ConvertOp::SExt | ConvertOp::Trunc)
            {
                return false;
            }
            if op == ConvertOp::SExt {
                width = width.min(type_bits(from.kind()) - 1);
            }
            return self.power_of_two(def.ops[0], from, budget, width);
        }
        if def.op == Opcode::Select {
            return self.power_of_two(def.ops[1], r#type, budget, width)
                && self.power_of_two(def.ops[2], r#type, budget, width);
        }
        if def.op == Opcode::Phi && def.extra_count != 0 {
            for k in (1..def.extra_count).step_by(2) {
                if !self.power_of_two(
                    self.body.operands[(def.extra_first + k) as usize],
                    r#type,
                    budget,
                    width,
                ) {
                    return false;
                }
            }
            return true;
        }
        if def.op == Opcode::Binary
            && BinaryOp(def.sub) == BinaryOp::Shl
            && self.constant(def.ops[0], r#type, &mut c)
            && is_integer(r#type, &c, 1)
            && (width == type_bits(r#type.kind())
                || self.possible_bits(def.ops[1], r#type) < width as u64)
        {
            return true;
        }
        false
    }
    fn variable_power_division(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let inst = self.body.instructions[id as usize];
        if inst.op != Opcode::Binary
            || !matches!(inst.r#type.kind(), TypeKind::U32 | TypeKind::I64)
            || !matches!(BinaryOp(inst.sub), BinaryOp::UDiv | BinaryOp::UMod)
            || self.resolve(inst.ops[1]).is(ValueKind::Integer)
        {
            return Ok(false);
        }
        let mut budget = 128;
        if !self.power_of_two(inst.ops[1], inst.r#type, &mut budget, 64) {
            return Ok(false);
        }
        let division = BinaryOp(inst.sub) == BinaryOp::UDiv;
        let mut helper = make_instruction(
            if division {
                Opcode::Unary
            } else {
                Opcode::Binary
            },
            inst.r#type,
        );
        helper.sub = if division {
            UnaryOp::CountTrailingZeros.0
        } else {
            BinaryOp::Sub.0
        };
        helper.ops[0] = inst.ops[1];
        if !division {
            helper.ops[1] = integer_value(self.body, Literal { low: 1, high: 0 })?;
        }
        helper.location = inst.location;
        let at = append_instruction(self.body, helper)?;
        let temp = append_temp(self.body, inst.r#type, at)?;
        self.body.instructions[at as usize].result = temp;
        insert_after(self.body, block, *prev, at);
        *prev = at;
        let changed = &mut self.body.instructions[id as usize];
        changed.sub = if division {
            BinaryOp::UShr.0
        } else {
            BinaryOp::And.0
        };
        changed.ops[1] = Value::temp(temp);
        changed.flags &= !(IF_EXACT.0 | IF_NO_WRAP.0);
        Ok(true)
    }
    fn round_power_alignment(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
    ) -> Result<bool, BadAlloc> {
        let inst = self.body.instructions[id as usize];
        if inst.op != Opcode::Binary
            || !matches!(BinaryOp(inst.sub), BinaryOp::Mul | BinaryOp::Shl)
            || !matches!(inst.r#type.kind(), TypeKind::U32 | TypeKind::I64)
        {
            return Ok(false);
        }
        let scaled = BinaryOp(inst.sub) == BinaryOp::Shl;
        let mut scale = 0u32;
        if scaled {
            let mut c = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut count = c.bits;
            if !self.constant(inst.ops[1], inst.r#type, &mut c)
                || !integer_bits(inst.r#type, &c, &mut count)
                || count.high != 0
                || count.low >= type_bits(inst.r#type.kind()) as u64
            {
                return Ok(false);
            }
            scale = count.low as u32;
        }
        for side in 0..if scaled { 1 } else { 2 } {
            let mut divisor = if scaled {
                Value::none()
            } else {
                self.resolve(inst.ops[1 - side])
            };
            let Some(sum) = self.producer(inst.ops[side]) else {
                continue;
            };
            if sum.op != Opcode::Binary
                || sum.r#type != inst.r#type
                || BinaryOp(sum.sub) != BinaryOp::Add
                || self.uses[sum.result as usize] != 1
            {
                continue;
            }
            for arm in 0..2 {
                let flag = self.resolve(sum.ops[arm]);
                let Some(quotient) = self.producer(sum.ops[1 - arm]) else {
                    continue;
                };
                if quotient.op != Opcode::Binary
                    || quotient.r#type != inst.r#type
                    || self.uses[quotient.result as usize] != 1
                {
                    continue;
                }
                let qop = BinaryOp(quotient.sub);
                let mut divided = qop == BinaryOp::UDiv && self.resolve(quotient.ops[1]) == divisor;
                if !divided && !scaled && qop == BinaryOp::UDiv {
                    let mut a = Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    };
                    let mut b = a;
                    divided = self.constant(quotient.ops[1], inst.r#type, &mut a)
                        && self.constant(divisor, inst.r#type, &mut b)
                        && same_constant(inst.r#type, &a, &b);
                }
                if scaled && matches!(qop, BinaryOp::UDiv | BinaryOp::UShr) {
                    let mut c = Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    };
                    let mut bits = c.bits;
                    divided = self.constant(quotient.ops[1], inst.r#type, &mut c)
                        && integer_bits(inst.r#type, &c, &mut bits)
                        && bits.high == 0
                        && bits.low
                            == if qop == BinaryOp::UDiv {
                                1u64 << scale
                            } else {
                                scale as u64
                            };
                }
                if !scaled && qop == BinaryOp::UShr {
                    let scan = self.producer(quotient.ops[1]);
                    divided = scan.is_some_and(|s| {
                        s.op == Opcode::Unary
                            && UnaryOp(s.sub) == UnaryOp::CountTrailingZeros
                            && self.resolve(s.ops[0]) == divisor
                    });
                    let mut d = Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    };
                    let mut c = d;
                    let mut bits = d.bits;
                    let mut count = bits;
                    if !divided
                        && self.constant(divisor, inst.r#type, &mut d)
                        && integer_bits(inst.r#type, &d, &mut bits)
                        && bits.high == 0
                        && bits.low != 0
                        && bits.low & (bits.low - 1) == 0
                        && self.constant(quotient.ops[1], inst.r#type, &mut c)
                        && integer_bits(inst.r#type, &c, &mut count)
                    {
                        let mut shift = 0;
                        while 1u64 << shift != bits.low {
                            shift += 1;
                        }
                        divided = count.high == 0 && count.low == shift;
                    }
                }
                if !divided {
                    continue;
                }
                let Some(sub) = self.producer(quotient.ops[0]) else {
                    continue;
                };
                if sub.op != Opcode::Binary
                    || sub.r#type != inst.r#type
                    || BinaryOp(sub.sub) != BinaryOp::Sub
                    || self.resolve(sub.ops[1]) != flag
                    || self.uses[sub.result as usize] != 1
                {
                    continue;
                }
                let x = self.resolve(sub.ops[0]);
                let mut truth = self.producer(flag);
                let mut depth = 0;
                while truth
                    .is_some_and(|t| depth < 4 && matches!(t.op, Opcode::Copy | Opcode::Convert))
                {
                    let t = truth.unwrap();
                    if !t.r#type.is_integer() {
                        break;
                    }
                    if t.op == Opcode::Convert
                        && !matches!(ConvertOp(t.sub), ConvertOp::Trunc | ConvertOp::ZExt)
                    {
                        break;
                    }
                    truth = self.producer(t.ops[0]);
                    depth += 1;
                }
                let mut zero = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                if truth.is_none()
                    || truth.unwrap().op != Opcode::Compare
                    || truth.unwrap().r#type != inst.r#type
                    || ComparePredicate(truth.unwrap().sub) != ComparePredicate::Ne
                    || self.resolve(truth.unwrap().ops[0]) != x
                    || !self.constant(truth.unwrap().ops[1], inst.r#type, &mut zero)
                    || !is_integer(inst.r#type, &zero, 0)
                {
                    continue;
                }
                let mut budget = 128;
                if !scaled && !self.power_of_two(divisor, inst.r#type, &mut budget, 64) {
                    continue;
                }
                if scaled {
                    divisor = integer_value(
                        self.body,
                        Literal {
                            low: 1u64 << scale,
                            high: 0,
                        },
                    )?;
                }
                let mut emit = |body: &mut FunctionBody,
                                op: Opcode,
                                sub: u8,
                                a: Value,
                                b: Value|
                 -> Result<Value, BadAlloc> {
                    let mut helper = make_instruction(op, inst.r#type);
                    helper.sub = sub;
                    helper.ops[0] = a;
                    helper.ops[1] = b;
                    helper.location = inst.location;
                    let at = append_instruction(body, helper)?;
                    let temp = append_temp(body, inst.r#type, at)?;
                    body.instructions[at as usize].result = temp;
                    insert_after(body, block, *prev, at);
                    *prev = at;
                    Ok(Value::temp(temp))
                };
                let one = integer_value(self.body, Literal { low: 1, high: 0 })?;
                let pad = emit(self.body, Opcode::Binary, BinaryOp::Sub.0, divisor, one)?;
                let rounded = emit(self.body, Opcode::Binary, BinaryOp::Add.0, x, pad)?;
                let mask = emit(
                    self.body,
                    Opcode::Unary,
                    UnaryOp::Neg.0,
                    divisor,
                    Value::none(),
                )?;
                let changed = &mut self.body.instructions[id as usize];
                changed.sub = BinaryOp::And.0;
                changed.ops[0] = rounded;
                changed.ops[1] = mask;
                changed.flags = 0;
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn narrow_truncation(&mut self, inst: &mut Instruction) -> Result<bool, BadAlloc> {
        if inst.op != Opcode::Convert
            || ConvertOp(inst.sub) != ConvertOp::Trunc
            || !inst.r#type.is_integer()
            || inst.r#type.kind() == TypeKind::I1
        {
            return Ok(false);
        }
        let def = self.producer(inst.ops[0]);
        if def.is_some_and(|d| {
            d.op == Opcode::Unary
                && d.r#type.is_integer()
                && matches!(UnaryOp(d.sub), UnaryOp::Neg | UnaryOp::BitNot)
        }) {
            let def = def.unwrap();
            let wide = self.producer(def.ops[0]);
            if wide.is_none()
                || wide.unwrap().op != Opcode::Convert
                || !matches!(
                    ConvertOp(wide.unwrap().sub),
                    ConvertOp::SExt | ConvertOp::ZExt
                )
                || !wide.unwrap().ops[0].is(ValueKind::Temp)
                || self.body.temps[wide.unwrap().ops[0].index as usize].r#type != inst.r#type
            {
                return Ok(false);
            }
            let mut rewritten = make_instruction(Opcode::Unary, inst.r#type);
            rewritten.sub = def.sub;
            rewritten.ops[0] = wide.unwrap().ops[0];
            rewritten.result = inst.result;
            rewritten.next = inst.next;
            rewritten.location = inst.location;
            *inst = rewritten;
            return Ok(true);
        }
        let Some(def) = def else {
            return Ok(false);
        };
        if def.op != Opcode::Binary || !def.r#type.is_integer() {
            return Ok(false);
        }
        let op = BinaryOp(def.sub);
        let shift = op == BinaryOp::Shl;
        // A packed payload shifted above the tag contributes no tag bits.
        if shift && def.ops[1].is(ValueKind::Integer) {
            let count = self.body.literals[def.ops[1].index as usize];
            if count.high == 0
                && count.low >= type_bits(inst.r#type.kind()) as u64
                && count.low < type_bits(def.r#type.kind()) as u64
            {
                let mut zero = make_instruction(Opcode::Copy, inst.r#type);
                zero.ops[0] = integer_value(self.body, Literal { low: 0, high: 0 })?;
                zero.result = inst.result;
                zero.next = inst.next;
                zero.location = inst.location;
                *inst = zero;
                return Ok(true);
            }
        }
        let product = op == BinaryOp::Mul && storage_bytes(inst.r#type) > 1;
        if !matches!(
            op,
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::And | BinaryOp::Or | BinaryOp::Xor
        ) && !shift
            && !product
        {
            return Ok(false);
        }
        let mut narrow = [Value::none(); 2];
        for (k, narrow_entry) in narrow.iter_mut().enumerate() {
            let v = def.ops[k];
            let mut c = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut bits = c.bits;
            if self.constant(v, def.r#type, &mut c) {
                if !integer_bits(def.r#type, &c, &mut bits)
                    || (shift && k == 1 && bits.low >= 8 * storage_bytes(inst.r#type))
                {
                    return Ok(false);
                }
                *narrow_entry = integer_value(self.body, normalize_integer(inst.r#type, bits))?;
                continue;
            }
            let wide = self.producer(v);
            if (shift && k == 1)
                || wide.is_none()
                || wide.unwrap().op != Opcode::Convert
                || !matches!(
                    ConvertOp(wide.unwrap().sub),
                    ConvertOp::SExt | ConvertOp::ZExt
                )
                || !wide.unwrap().ops[0].is(ValueKind::Temp)
                || self.body.temps[wide.unwrap().ops[0].index as usize].r#type != inst.r#type
            {
                return Ok(false);
            }
            *narrow_entry = wide.unwrap().ops[0];
        }
        if narrow[0].is(ValueKind::Integer) && narrow[1].is(ValueKind::Integer) {
            return Ok(false);
        }
        let mut rewritten = make_instruction(Opcode::Binary, inst.r#type);
        rewritten.sub = op.0;
        rewritten.ops[0] = narrow[0];
        rewritten.ops[1] = narrow[1];
        rewritten.result = inst.result;
        rewritten.next = inst.next;
        rewritten.location = inst.location;
        *inst = rewritten;
        Ok(true)
    }
    fn successor_compare(&mut self, inst: &mut Instruction) -> bool {
        if inst.op != Opcode::Compare
            || !inst.r#type.is_integer()
            || inst.r#type.kind() == TypeKind::I128
        {
            return false;
        }
        let (side, to) = match ComparePredicate(inst.sub) {
            ComparePredicate::Ugt => (0, ComparePredicate::Uge),
            ComparePredicate::Ule => (0, ComparePredicate::Ult),
            ComparePredicate::Ult => (1, ComparePredicate::Ule),
            ComparePredicate::Uge => (1, ComparePredicate::Ugt),
            _ => return false,
        };
        let sum = self.producer(inst.ops[side]);
        let mut one = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if sum.is_none()
            || sum.unwrap().op != Opcode::Binary
            || BinaryOp(sum.unwrap().sub) != BinaryOp::Add
            || sum.unwrap().r#type != inst.r#type
            || !sum.unwrap().ops[0].is(ValueKind::Temp)
            || !self.constant(sum.unwrap().ops[1], inst.r#type, &mut one)
            || !is_integer(inst.r#type, &one, 1)
        {
            return false;
        }
        let sum = sum.unwrap();
        let width = type_bits(inst.r#type.kind());
        let all = if width >= 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
        if self.possible_bits(sum.ops[0], inst.r#type) == all {
            return false;
        }
        inst.ops[side] = sum.ops[0];
        inst.sub = to.0;
        true
    }
    fn advanced_compare(&mut self, inst: &mut Instruction) -> Result<bool, BadAlloc> {
        let pred = ComparePredicate(inst.sub);
        if inst.op != Opcode::Compare
            || !inst.r#type.is_pointer()
            || !matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne)
        {
            return Ok(false);
        }
        for side in 0..2 {
            let Some(step) = self.producer(inst.ops[side]) else {
                continue;
            };
            if step.op != Opcode::Index
                || !step.ops[1].is(ValueKind::Temp)
                || self.resolve(step.ops[0]) != self.resolve(inst.ops[1 - side])
                || storage_bytes(step.r#type) == 0
            {
                continue;
            }
            let mut n = self.resolve(step.ops[1]);
            let r#type = self.body.temps[n.index as usize].r#type;
            if !r#type.is_integer() || matches!(r#type.kind(), TypeKind::I128 | TypeKind::I1) {
                return Ok(false);
            }
            let width = type_bits(r#type.kind());
            let all = if width >= 64 {
                u64::MAX
            } else {
                (1u64 << width) - 1
            };
            if step.index_bounds() != IndexBounds::InBounds
                && (width != 64 || self.possible_bits(n, r#type) > all / storage_bytes(step.r#type))
            {
                return Ok(false);
            }
            for _depth in 0..2 {
                let scaled = self.producer(n);
                let mut c = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                let mut k = c.bits;
                if scaled.is_none()
                    || scaled.unwrap().op != Opcode::Binary
                    || scaled.unwrap().r#type != r#type
                    || !scaled.unwrap().ops[0].is(ValueKind::Temp)
                    || !self.constant(scaled.unwrap().ops[1], r#type, &mut c)
                    || !integer_bits(r#type, &c, &mut k)
                    || k.high != 0
                    || k.low == 0
                {
                    break;
                }
                let scaled = scaled.unwrap();
                let op = BinaryOp(scaled.sub);
                let from = self.possible_bits(scaled.ops[0], r#type);
                if !(op == BinaryOp::Mul && from <= all / k.low)
                    && !(op == BinaryOp::Shl && k.low < width as u64 && from <= all >> k.low)
                {
                    break;
                }
                n = self.resolve(scaled.ops[0]);
            }
            inst.ops[0] = n;
            inst.ops[1] = integer_value(self.body, Literal { low: 0, high: 0 })?;
            inst.r#type = r#type;
            return Ok(true);
        }
        Ok(false)
    }
    fn top_range_compare(&mut self, inst: &mut Instruction) -> Result<bool, BadAlloc> {
        if inst.op != Opcode::Compare
            || !inst.r#type.is_integer()
            || matches!(inst.r#type.kind(), TypeKind::I128 | TypeKind::I1)
        {
            return Ok(false);
        }
        let width = type_bits(inst.r#type.kind());
        let all = if width >= 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = c.bits;
        if !self.constant(inst.ops[1], inst.r#type, &mut c)
            || !integer_bits(inst.r#type, &c, &mut bits)
        {
            return Ok(false);
        }
        let mut count = bits.low & all;
        let mut inside = true;
        match ComparePredicate(inst.sub) {
            ComparePredicate::Ult => (),
            ComparePredicate::Uge => inside = false,
            ComparePredicate::Ugt | ComparePredicate::Ule => {
                if ComparePredicate(inst.sub) == ComparePredicate::Ugt {
                    inside = false;
                }
                if count == all {
                    return Ok(false);
                }
                count += 1;
            }
            _ => return Ok(false),
        }
        let moved = self.producer(inst.ops[0]);
        if count == 0
            || moved.is_none()
            || moved.unwrap().op != Opcode::Binary
            || moved.unwrap().r#type != inst.r#type
            || !moved.unwrap().ops[0].is(ValueKind::Temp)
            || !self.constant(moved.unwrap().ops[1], inst.r#type, &mut c)
            || !integer_bits(inst.r#type, &c, &mut bits)
        {
            return Ok(false);
        }
        let moved = moved.unwrap();
        let op = BinaryOp(moved.sub);
        if !matches!(op, BinaryOp::Sub | BinaryOp::Add) {
            return Ok(false);
        }
        let low = (if op == BinaryOp::Sub {
            bits.low
        } else {
            0u64.wrapping_sub(bits.low)
        }) & all;
        if low.wrapping_add(count) & all != 0 {
            return Ok(false);
        }
        inst.ops[0] = moved.ops[0];
        inst.ops[1] = integer_value(
            self.body,
            normalize_integer(inst.r#type, Literal { low, high: 0 }),
        )?;
        inst.sub = if inside {
            ComparePredicate::Uge.0
        } else {
            ComparePredicate::Ult.0
        };
        Ok(true)
    }
    fn offset_equality(&mut self, inst: &mut Instruction) -> Result<bool, BadAlloc> {
        let pred = ComparePredicate(inst.sub);
        if inst.op != Opcode::Compare
            || !inst.r#type.is_integer()
            || matches!(inst.r#type.kind(), TypeKind::I128 | TypeKind::I1)
            || !matches!(pred, ComparePredicate::Eq | ComparePredicate::Ne)
        {
            return Ok(false);
        }
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut k = c.bits;
        let mut a = k;
        let moved = self.producer(inst.ops[0]);
        if moved.is_none()
            || !moved.unwrap().ops[0].is(ValueKind::Temp)
            || !self.constant(inst.ops[1], inst.r#type, &mut c)
            || !integer_bits(inst.r#type, &c, &mut k)
        {
            return Ok(false);
        }
        let moved = moved.unwrap();
        if moved.op == Opcode::Copy {
            let from = self.body.temps[moved.ops[0].index as usize].r#type;
            if !from.is_integer()
                || from == inst.r#type
                || from.kind() == TypeKind::I1
                || type_bits(from.kind()) != type_bits(inst.r#type.kind())
            {
                return Ok(false);
            }
            inst.ops[0] = moved.ops[0];
            inst.ops[1] = integer_value(self.body, normalize_integer(from, k))?;
            inst.r#type = from;
            return Ok(true);
        }
        if moved.op == Opcode::Convert {
            let from = convert_source_type(&moved);
            let width = type_bits(inst.r#type.kind());
            if ConvertOp(moved.sub) != ConvertOp::Trunc
                || !from.is_integer()
                || matches!(from.kind(), TypeKind::I128 | TypeKind::I1)
                || width >= 64
            {
                return Ok(false);
            }
            let all = (1u64 << width) - 1;
            if self.possible_bits(moved.ops[0], from) & !all != 0 {
                return Ok(false);
            }
            inst.ops[0] = moved.ops[0];
            inst.ops[1] = integer_value(
                self.body,
                normalize_integer(
                    from,
                    Literal {
                        low: k.low & all,
                        high: 0,
                    },
                ),
            )?;
            inst.r#type = from;
            return Ok(true);
        }
        let op = BinaryOp(moved.sub);
        if moved.op != Opcode::Binary
            || moved.r#type != inst.r#type
            || !matches!(op, BinaryOp::Add | BinaryOp::Sub)
            || !self.constant(moved.ops[1], inst.r#type, &mut c)
            || !integer_bits(inst.r#type, &c, &mut a)
        {
            return Ok(false);
        }
        let counter = if self.uses[moved.result as usize] > 1 {
            self.producer(moved.ops[0])
        } else {
            None
        };
        if let Some(counter) = counter.filter(|c| c.op == Opcode::Phi) {
            for k in (1..counter.extra_count).step_by(2) {
                if self.body.operands[(counter.extra_first + k) as usize]
                    == Value::temp(moved.result)
                {
                    return Ok(false);
                }
            }
        }
        inst.ops[0] = moved.ops[0];
        inst.ops[1] = integer_value(
            self.body,
            normalize_integer(
                inst.r#type,
                Literal {
                    low: if op == BinaryOp::Sub {
                        k.low.wrapping_add(a.low)
                    } else {
                        k.low.wrapping_sub(a.low)
                    },
                    high: 0,
                },
            ),
        )?;
        Ok(true)
    }
    fn retyped(&self, mut v: Value, width: u32) -> Value {
        while let Some(def) = self.producer(v).filter(|d| d.op == Opcode::Copy) {
            let from = def.ops[0];
            if !def.r#type.is_integer()
                || type_bits(def.r#type.kind()) != width
                || !from.is(ValueKind::Temp)
                || !self.body.temps[from.index as usize].r#type.is_integer()
                || type_bits(self.body.temps[from.index as usize].r#type.kind()) != width
            {
                break;
            }
            v = from;
        }
        v
    }
    fn binary(&self, v: Value, width: u32, op: BinaryOp, literal: &mut u64) -> Option<Instruction> {
        let def = self.producer(self.retyped(v, width));
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = c.bits;
        if def.is_none()
            || def.unwrap().op != Opcode::Binary
            || BinaryOp(def.unwrap().sub) != op
            || !def.unwrap().r#type.is_integer()
            || type_bits(def.unwrap().r#type.kind()) != width
            || !literal_constant(self.body, def.unwrap().ops[1], &mut c)
            || !integer_bits(def.unwrap().r#type, &c, &mut bits)
        {
            return None;
        }
        *literal = bits.low;
        def
    }
    fn unmasked(&self, mut v: Value, width: u32, kept: u64) -> Value {
        let mut mask = 0;
        while let Some(def) = self.binary(v, width, BinaryOp::And, &mut mask) {
            if mask & kept != kept {
                break;
            }
            v = def.ops[0];
        }
        v
    }
    fn unmasked_truncation(&mut self, inst: &mut Instruction) -> bool {
        if inst.op != Opcode::Convert
            || ConvertOp(inst.sub) != ConvertOp::Trunc
            || !inst.r#type.is_integer()
            || inst.r#type.kind() == TypeKind::I1
        {
            return false;
        }
        let from = convert_source_type(inst);
        if !from.is_integer() || from.kind() == TypeKind::I128 {
            return false;
        }
        let width = type_bits(from.kind());
        let narrow = type_bits(inst.r#type.kind());
        if narrow >= width {
            return false;
        }
        let v = self.unmasked(inst.ops[0], width, (1u64 << narrow) - 1);
        if v == inst.ops[0]
            || !v.is(ValueKind::Temp)
            || !self.body.temps[v.index as usize].r#type.is_integer()
            || type_bits(self.body.temps[v.index as usize].r#type.kind()) != width
        {
            return false;
        }
        let mut scanned = 0;
        let mut i = inst.next;
        while i != kNoId && scanned < 64 {
            let user = self.body.instructions[i as usize];
            if user.op == Opcode::Convert
                && ConvertOp(user.sub) == ConvertOp::ZExt
                && user.ops[0] == Value::temp(inst.result)
            {
                return false;
            }
            i = self.body.instructions[i as usize].next;
            scanned += 1;
        }
        inst.ops[0] = v;
        inst.flags = 0;
        set_convert_source_type(inst, self.body.temps[v.index as usize].r#type);
        true
    }
    fn sign_copies(&self, v: Value, r#type: Type, budget: &mut u32) -> u32 {
        if *budget == 0
            || !r#type.is_integer()
            || matches!(r#type.kind(), TypeKind::I128 | TypeKind::I1)
        {
            return 1;
        }
        *budget -= 1;
        let width = type_bits(r#type.kind());
        let mut c = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        let mut bits = c.bits;
        if literal_constant(self.body, v, &mut c) {
            if !integer_bits(r#type, &c, &mut bits) {
                return 1;
            }
            let sign = (bits.low >> (width - 1)) & 1;
            let mut copies = 1;
            while copies < width && (bits.low >> (width - 1 - copies)) & 1 == sign {
                copies += 1;
            }
            return copies;
        }
        let def = self.producer(v);
        if def.is_none()
            || !def.unwrap().r#type.is_integer()
            || type_bits(def.unwrap().r#type.kind()) != width
        {
            return 1;
        }
        let def = def.unwrap();
        if def.op == Opcode::Copy {
            let from = if def.ops[0].is(ValueKind::Temp) {
                self.body.temps[def.ops[0].index as usize].r#type
            } else {
                def.r#type
            };
            return if from.is_integer() && type_bits(from.kind()) == width {
                self.sign_copies(def.ops[0], from, budget)
            } else {
                1
            };
        }
        if def.op == Opcode::Convert {
            let op = ConvertOp(def.sub);
            let from = convert_source_type(&def);
            if !from.is_integer() || type_bits(from.kind()) >= width {
                return 1;
            }
            let added = width - type_bits(from.kind());
            return if op == ConvertOp::SExt {
                added + self.sign_copies(def.ops[0], from, budget)
            } else if op == ConvertOp::ZExt {
                added
            } else {
                1
            };
        }
        let bitwise = def.op == Opcode::Binary
            && matches!(
                BinaryOp(def.sub),
                BinaryOp::And | BinaryOp::Or | BinaryOp::Xor
            );
        if def.op != Opcode::Phi && def.op != Opcode::Select && !bitwise {
            return 1;
        }
        let mut least = width;
        let count = if def.op == Opcode::Phi {
            def.extra_count / 2
        } else {
            2
        };
        for i in 0..count {
            if least <= 1 {
                break;
            }
            let input = if def.op == Opcode::Phi {
                self.body.operands[(def.extra_first + i * 2 + 1) as usize]
            } else {
                def.ops[(if def.op == Opcode::Select { i + 1 } else { i }) as usize]
            };
            if !(input.is(ValueKind::Temp) && input.index == def.result) {
                least = least.min(self.sign_copies(input, def.r#type, budget));
            }
        }
        least
    }
    fn repeated_extension(&mut self, inst: &mut Instruction) -> bool {
        if inst.op != Opcode::Convert
            || ConvertOp(inst.sub) != ConvertOp::SExt
            || !inst.r#type.is_integer()
            || inst.r#type.kind() == TypeKind::I128
        {
            return false;
        }
        let from = convert_source_type(inst);
        let cut = self.producer(inst.ops[0]);
        if !from.is_integer()
            || from.kind() == TypeKind::I1
            || cut.is_none()
            || cut.unwrap().op != Opcode::Convert
            || ConvertOp(cut.unwrap().sub) != ConvertOp::Trunc
            || !cut.unwrap().ops[0].is(ValueKind::Temp)
        {
            return false;
        }
        let cut = cut.unwrap();
        let wide = self.body.temps[cut.ops[0].index as usize].r#type;
        let width = type_bits(inst.r#type.kind());
        let narrow = type_bits(from.kind());
        let mut budget = 16;
        if !wide.is_integer()
            || type_bits(wide.kind()) != width
            || narrow >= width
            || type_bits(cut.r#type.kind()) != narrow
            || self.sign_copies(cut.ops[0], wide, &mut budget) < width - narrow + 1
        {
            return false;
        }
        inst.op = Opcode::Copy;
        inst.sub = 0;
        inst.flags = 0;
        inst.immediate = 0;
        inst.ops[0] = cut.ops[0];
        true
    }
    // An exact-width truncate followed by a zero extension retains precisely
    // the low "bits" bits. A sign extension could overwrite a higher field.
    fn low_field(&self, lo: &Instruction, ty: Type, bits: u64) -> Option<Value> {
        if lo.op != Opcode::Convert
            || ConvertOp(lo.sub) != ConvertOp::ZExt
            || !convert_source_type(lo).is_integer()
            || u64::from(type_bits(convert_source_type(lo).kind())) != bits
        {
            return None;
        }
        let cut = self.producer(lo.ops[0])?;
        (cut.op == Opcode::Convert
            && ConvertOp(cut.sub) == ConvertOp::Trunc
            && convert_source_type(&cut) == ty)
            .then_some(cut.ops[0])
    }

    // Recognize (zext(trunc(original >> start))) << start. Require the
    // exact interval [start, end) of the same scalar, including both shifts.
    fn restored_field(&self, v: Value, ty: Type, original: Value, end: u64) -> Option<u64> {
        let width = type_bits(ty.kind());
        let mut start = 0;
        let put = self.binary(v, width, BinaryOp::Shl, &mut start)?;
        if start == 0 || start >= end || !start.is_multiple_of(8) {
            return None;
        }
        let field = self.producer(self.retyped(put.ops[0], width))?;
        let source = self.low_field(&field, ty, end - start)?;
        let mut offset = 0;
        let read = self
            .binary(source, width, BinaryOp::UShr, &mut offset)
            .or_else(|| self.binary(source, width, BinaryOp::Shr, &mut offset))?;
        (offset == start && read.r#type == ty && read.ops[0] == original).then_some(start)
    }

    // Splitting aggregate slots can expose an unchanged integer as a series
    // of fields. The top field's left shift discards any sign extension.
    fn rejoined_value(
        &self,
        upper: Value,
        mut lower: Value,
        ty: Type,
        mut split: u64,
    ) -> Option<Value> {
        let width = type_bits(ty.kind());
        let mut read = 0;
        let shift = self
            .binary(upper, width, BinaryOp::UShr, &mut read)
            .or_else(|| self.binary(upper, width, BinaryOp::Shr, &mut read))?;
        if read != split || shift.r#type != ty {
            return None;
        }
        let original = shift.ops[0];
        loop {
            let lo = self.producer(self.retyped(lower, width))?;
            if lo.op == Opcode::Binary && BinaryOp(lo.sub) == BinaryOp::And {
                let mut mask = 0;
                let keep = self.binary(lower, width, BinaryOp::And, &mut mask)?;
                return (mask == (1u64 << split) - 1 && keep.ops[0] == original)
                    .then_some(original);
            }
            if lo.op != Opcode::Binary || BinaryOp(lo.sub) != BinaryOp::Or {
                return self.low_field(&lo, ty, split).filter(|&v| v == original);
            }
            // Peel one whole field at a time, at most seven on a 64-bit word.
            (split, lower) = (0..2).find_map(|k| {
                let start = self.restored_field(lo.ops[k], ty, original, split)?;
                Some((start, lo.ops[1 - k]))
            })?;
        }
    }

    fn field_step(&mut self, inst: &mut Instruction) -> Result<bool, BadAlloc> {
        if inst.op != Opcode::Binary
            || BinaryOp(inst.sub) != BinaryOp::Or
            || !inst.r#type.is_integer()
            || matches!(inst.r#type.kind(), TypeKind::I128 | TypeKind::I1)
        {
            return Ok(false);
        }
        let width = type_bits(inst.r#type.kind());
        let all = if width >= 64 {
            u64::MAX
        } else {
            (1u64 << width) - 1
        };
        for k in 0..2 {
            let (mut count, mut step, mut read, mut mask) = (0, 0, 0, 0);
            let placed = self.binary(inst.ops[k], width, BinaryOp::Shl, &mut count);
            if placed.is_none() || count == 0 || count >= width as u64 {
                continue;
            }
            let kept = all >> count;
            let low = (1u64 << count) - 1;
            let sum = self.unmasked(placed.unwrap().ops[0], width, kept);
            let mut stepped = self.binary(sum, width, BinaryOp::Add, &mut step);
            let down = stepped.is_none();
            if down {
                stepped = self.binary(sum, width, BinaryOp::Sub, &mut step);
                if stepped.is_none() {
                    if let Some(value) =
                        self.rejoined_value(sum, inst.ops[1 - k], inst.r#type, count)
                    {
                        inst.op = Opcode::Copy;
                        inst.ops[0] = value;
                        inst.ops[1] = Value::none();
                        inst.sub = 0;
                        inst.flags = 0;
                        inst.immediate = 0;
                        return Ok(true);
                    }
                    continue;
                }
            }
            let field = self.unmasked(stepped.unwrap().ops[0], width, kept);
            let mut shift = self.binary(field, width, BinaryOp::UShr, &mut read);
            if shift.is_none() {
                shift = self.binary(field, width, BinaryOp::Shr, &mut read);
                if shift.is_none() {
                    continue;
                }
            }
            let rest = self.binary(inst.ops[1 - k], width, BinaryOp::And, &mut mask);
            if read != count
                || rest.is_none()
                || mask & all != low
                || self.retyped(rest.unwrap().ops[0], width)
                    != self.retyped(shift.unwrap().ops[0], width)
            {
                continue;
            }
            let unit = self.retyped(rest.unwrap().ops[0], width);
            let mut from = Value::none();
            for v in [rest.unwrap().ops[0], shift.unwrap().ops[0], unit] {
                if v.is(ValueKind::Temp) && self.body.temps[v.index as usize].r#type == inst.r#type
                {
                    from = v;
                }
            }
            if from.is(ValueKind::None) {
                continue;
            }
            inst.sub = BinaryOp::Add.0;
            inst.flags = 0;
            inst.ops[0] = from;
            inst.ops[1] = integer_value(
                self.body,
                normalize_integer(
                    inst.r#type,
                    Literal {
                        low: ((if down { 0u64.wrapping_sub(step) } else { step }) << count) & all,
                        high: 0,
                    },
                ),
            )?;
            return Ok(true);
        }
        Ok(false)
    }
}

#[derive(Clone, Copy)]
struct Term {
    value: Value,
    negative: bool,
}
struct PointerDistance<'a> {
    body: &'a mut FunctionBody,
    facts: &'a mut dyn IntegerPatternFacts,
    stride: u64,
    magnitude: u64,
    terms: [Term; 6],
    count: u32,
}
impl<'a> PointerDistance<'a> {
    fn new(
        body: &'a mut FunctionBody,
        facts: &'a mut dyn IntegerPatternFacts,
        stride: u64,
    ) -> Self {
        Self {
            body,
            facts,
            stride,
            magnitude: 0,
            terms: [Term {
                value: Value::none(),
                negative: false,
            }; 6],
            count: 0,
        }
    }
    fn producer(&self, value: Value) -> Option<Instruction> {
        if value.is(ValueKind::Temp)
            && value.index >= self.body.parameter_count
            && self.body.temps[value.index as usize].def != kNoId
        {
            Some(self.body.instructions[self.body.temps[value.index as usize].def as usize])
        } else {
            None
        }
    }
    fn record(
        &mut self,
        mut value: Value,
        mut bytes: u64,
        mut negative: bool,
    ) -> Result<bool, BadAlloc> {
        value = self.facts.resolve(value);
        let mut def = self.producer(value);
        if def.is_some_and(|d| {
            d.op == Opcode::Binary
                && d.r#type.kind() == TypeKind::I64
                && BinaryOp(d.sub) == BinaryOp::Sub
                && d.ops[0].is(ValueKind::Integer)
                && self.body.literals[d.ops[0].index as usize].low == 0
        }) {
            value = self.facts.resolve(def.unwrap().ops[1]);
            negative = !negative;
            def = self.producer(value);
        } else if def.is_some_and(|d| {
            d.op == Opcode::Unary
                && d.r#type.kind() == TypeKind::I64
                && UnaryOp(d.sub) == UnaryOp::Neg
        }) {
            value = self.facts.resolve(def.unwrap().ops[0]);
            negative = !negative;
            def = self.producer(value);
        }
        if bytes != self.stride
            && def.is_some_and(|d| {
                d.op == Opcode::Binary
                    && d.r#type.kind() == TypeKind::I64
                    && d.ops[1].is(ValueKind::Integer)
            })
        {
            let d = def.unwrap();
            let mut scale = self.body.literals[d.ops[1].index as usize].low;
            let operation = BinaryOp(d.sub);
            if operation == BinaryOp::Shl && scale < 63 {
                scale = 1u64 << scale;
            } else if operation != BinaryOp::Mul {
                return Ok(false);
            }
            if bytes == 0 || !self.stride.is_multiple_of(bytes) || scale != self.stride / bytes {
                return Ok(false);
            }
            value = self.facts.resolve(d.ops[0]);
            def = self.producer(value);
            bytes = self.stride;
        }
        if self.count == 6 {
            return Ok(false);
        }
        let mut bound;
        if value.is(ValueKind::Integer) {
            let literal = self.body.literals[value.index as usize].low as i64;
            if bytes != self.stride {
                let absolute = if literal < 0 {
                    0u64.wrapping_sub(literal as u64)
                } else {
                    literal as u64
                };
                if bytes == 0
                    || absolute > i64::MAX as u64 / bytes
                    || (absolute * bytes).rem_euclid(self.stride) != 0
                {
                    return Ok(false);
                }
                let units = absolute * bytes / self.stride;
                value = integer_value(
                    self.body,
                    Literal {
                        low: if literal < 0 {
                            0u64.wrapping_sub(units)
                        } else {
                            units
                        },
                        high: if literal < 0 && units != 0 {
                            u64::MAX
                        } else {
                            0
                        },
                    },
                )?;
            }
            let bits = self.body.literals[value.index as usize].low;
            bound = if (bits as i64) < 0 {
                0u64.wrapping_sub(bits)
            } else {
                bits
            };
        } else {
            if bytes != self.stride
                || !value.is(ValueKind::Temp)
                || self.body.temps[value.index as usize].r#type.kind() != TypeKind::I64
            {
                return Ok(false);
            }
            bound = self
                .facts
                .possible_bits(self.body, value, Type::scalar(TypeKind::I64), 0);
            if bound > i64::MAX as u64
                && def
                    .is_some_and(|d| d.op == Opcode::Convert && ConvertOp(d.sub) == ConvertOp::SExt)
            {
                let width = type_bits(convert_source_type(&def.unwrap()).kind());
                if width > 0 && width < 64 {
                    bound = 1u64 << (width - 1);
                }
            }
        }
        if self.stride != 1
            && (bound > i64::MAX as u64 / self.stride
                || self.magnitude > i64::MAX as u64 / self.stride - bound)
        {
            return Ok(false);
        }
        self.magnitude = self.magnitude.wrapping_add(bound);
        self.terms[self.count as usize] = Term { value, negative };
        self.count += 1;
        Ok(true)
    }
    fn collect(&mut self, address: &mut Value, negative: bool) -> Result<bool, BadAlloc> {
        *address = self.facts.resolve(*address);
        for _depth in 0..4 {
            let index = self.producer(*address);
            if index.is_none() || index.unwrap().op != Opcode::Index {
                return Ok(true);
            }
            let index = index.unwrap();
            if !self.record(index.ops[1], storage_bytes(index.r#type), negative)? {
                return Ok(false);
            }
            *address = self.facts.resolve(index.ops[0]);
        }
        Ok(false)
    }
    fn emit(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        location: u32,
    ) -> Result<Value, BadAlloc> {
        let mut value = integer_value(self.body, Literal { low: 0, high: 0 })?;
        for i in 0..self.count {
            let mut next = make_instruction(Opcode::Binary, Type::scalar(TypeKind::I64));
            next.sub = if self.terms[i as usize].negative {
                BinaryOp::Sub.0
            } else {
                BinaryOp::Add.0
            };
            next.ops[0] = value;
            next.ops[1] = self.terms[i as usize].value;
            next.location = location;
            let id = append_instruction(self.body, next)?;
            self.body.instructions[id as usize].result = append_temp(self.body, next.r#type, id)?;
            insert_after(self.body, block, *prev, id);
            *prev = id;
            value = Value::temp(self.body.instructions[id as usize].result);
        }
        Ok(value)
    }
}

pub fn simplify_integer_compare(
    body: &mut FunctionBody,
    uses: &[u32],
    facts: &mut dyn IntegerPatternFacts,
    instruction: &mut Instruction,
) -> Result<bool, BadAlloc> {
    let mut patterns = IntegerPatterns::new(body, uses, facts);
    Ok(patterns.successor_compare(instruction)
        || patterns.advanced_compare(instruction)?
        || patterns.top_range_compare(instruction)?
        || patterns.offset_equality(instruction)?)
}
// Exact quotients can compare through their dividends.
pub fn simplify_exact_compare(
    body: &mut FunctionBody,
    inst: &mut Instruction,
) -> Result<bool, BadAlloc> {
    if !inst.r#type.is_integer() || inst.r#type.kind() == TypeKind::I128 {
        return Ok(false);
    }
    let pred = ComparePredicate(inst.sub);
    if pred != ComparePredicate::Eq && pred != ComparePredicate::Ne {
        return Ok(false);
    }
    let quotient = |v: Value| -> Option<Instruction> {
        if !v.is(ValueKind::Temp)
            || v.index < body.parameter_count
            || body.temps[v.index as usize].def == kNoId
        {
            return None;
        }
        let q = body.instructions[body.temps[v.index as usize].def as usize];
        if q.op != Opcode::Binary
            || q.flags & IF_EXACT.0 == 0
            || q.r#type != inst.r#type
            || !q.ops[0].is(ValueKind::Temp)
            || !q.ops[1].is(ValueKind::Integer)
        {
            return None;
        }
        if !matches!(
            BinaryOp(q.sub),
            BinaryOp::Div | BinaryOp::UDiv | BinaryOp::Shr | BinaryOp::UShr
        ) {
            return None;
        }
        let k = body.literals[q.ops[1].index as usize];
        (k.low != 0 || k.high != 0).then_some(q)
    };
    let dividend_type = |q: Instruction, out: &mut Type| {
        let t = body.temps[q.ops[0].index as usize].r#type;
        if t == inst.r#type || (t.is_pointer() && storage_bytes(inst.r#type) == 8) {
            *out = t;
            return true;
        }
        false
    };
    let a = quotient(inst.ops[0]);
    let mut typ = Type::scalar(TypeKind::Void);
    if let Some(a) = a.filter(|_| inst.ops[1].is(ValueKind::Integer)) {
        let zero = normalize_integer(inst.r#type, body.literals[inst.ops[1].index as usize]);
        if zero.low != 0 || zero.high != 0 || !dividend_type(a, &mut typ) {
            return Ok(false);
        }
        inst.ops[0] = a.ops[0];
        inst.ops[1] = integer_value(body, Literal { low: 0, high: 0 })?;
        inst.r#type = typ;
        return Ok(true);
    }
    let b = quotient(inst.ops[1]);
    let mut other = Type::scalar(TypeKind::Void);
    let (Some(a), Some(b)) = (a, b) else {
        return Ok(false);
    };
    if a.sub != b.sub
        || !(a.ops[1] == b.ops[1]
            || (body.literals[a.ops[1].index as usize].low
                == body.literals[b.ops[1].index as usize].low
                && body.literals[a.ops[1].index as usize].high
                    == body.literals[b.ops[1].index as usize].high))
        || !dividend_type(a, &mut typ)
        || !dividend_type(b, &mut other)
        || typ != other
    {
        return Ok(false);
    }
    inst.ops[0] = a.ops[0];
    inst.ops[1] = b.ops[0];
    inst.r#type = typ;
    Ok(true)
}

pub fn simplify_integer_conversion(
    body: &mut FunctionBody,
    uses: &[u32],
    facts: &mut dyn IntegerPatternFacts,
    instruction: &mut Instruction,
) -> Result<bool, BadAlloc> {
    let mut patterns = IntegerPatterns::new(body, uses, facts);
    Ok(patterns.narrow_truncation(instruction)?
        || patterns.unmasked_truncation(instruction)
        || patterns.repeated_extension(instruction))
}
pub fn simplify_field_step(
    body: &mut FunctionBody,
    uses: &[u32],
    facts: &mut dyn IntegerPatternFacts,
    instruction: &mut Instruction,
) -> Result<bool, BadAlloc> {
    let mut patterns = IntegerPatterns::new(body, uses, facts);
    patterns.field_step(instruction)
}

pub fn tested_not_negative(context: &FunctionContext, mut block: BlockId, v: Value) -> bool {
    const kTestedDominators: u32 = 8;
    let body = &*context.body;
    let cfg = &context.cfg;
    if !v.is(ValueKind::Temp) || block as usize >= cfg.idom.len() {
        return false;
    }
    let r#type = body.temps[v.index as usize].r#type;
    if !r#type.is_integer() || matches!(r#type.kind(), TypeKind::I1 | TypeKind::I128) {
        return false;
    }
    let spare = 64 - type_bits(r#type.kind());
    let signed_literal = |k: Value, out: &mut i64| {
        if !k.is(ValueKind::Integer) {
            return false;
        }
        *out = ((body.literals[k.index as usize].low << spare) as i64) >> spare;
        true
    };
    let mut above = Value::none();
    if v.index >= body.parameter_count && body.temps[v.index as usize].def != kNoId {
        let def = body.instructions[body.temps[v.index as usize].def as usize];
        let mut step = 0;
        if def.op == Opcode::Binary
            && def.r#type == r#type
            && signed_literal(def.ops[1], &mut step)
            && ((BinaryOp(def.sub) == BinaryOp::Sub && step == 1)
                || (BinaryOp(def.sub) == BinaryOp::Add && step == -1))
        {
            above = def.ops[0];
        }
    }
    // Rust has no C++ for-loop update expression. Every source continue
    // performs the same idom update before the next bounded iteration.
    macro_rules! next_dominator {
        () => {{
            block = cfg.idom[block as usize];
            continue;
        }};
    }
    for _up in 0..kTestedDominators {
        if block == kNoId {
            break;
        }
        if cfg.pred_count(block) != 1 {
            next_dominator!();
        }
        let from = cfg.pred.targets()[cfg.pred.offsets()[block as usize] as usize];
        let last = body.blocks[from as usize].last;
        if last == kNoId || body.instructions[last as usize].op != Opcode::Branch {
            next_dominator!();
        }
        let branch = body.instructions[last as usize];
        if !branch.ops[0].is(ValueKind::Temp)
            || branch.ops[1].index == branch.ops[2].index
            || (branch.ops[1].index != block && branch.ops[2].index != block)
            || branch.ops[0].index < body.parameter_count
            || body.temps[branch.ops[0].index as usize].def == kNoId
        {
            next_dominator!();
        }
        let test = body.instructions[body.temps[branch.ops[0].index as usize].def as usize];
        let mut bound = 0;
        if test.op != Opcode::Compare
            || test.r#type != r#type
            || !signed_literal(test.ops[1], &mut bound)
        {
            next_dominator!();
        }
        let mut held = ComparePredicate(test.sub);
        if branch.ops[1].index != block {
            held = inverted(held);
        }
        if !matches!(held, ComparePredicate::Gt | ComparePredicate::Ge)
            || (held == ComparePredicate::Gt && bound == i64::MAX)
        {
            next_dominator!();
        }
        let least = if held == ComparePredicate::Gt {
            bound + 1
        } else {
            bound
        };
        if (test.ops[0] == v && least >= 0) || (test.ops[0] == above && least >= 1) {
            return true;
        }
        block = cfg.idom[block as usize];
    }
    false
}
pub fn unsign_tested_division(
    context: &mut FunctionContext,
    block: BlockId,
    inst: &mut Instruction,
) -> Result<bool, BadAlloc> {
    if inst.op != Opcode::Binary
        || !inst.r#type.is_integer()
        || inst.r#type.kind() == TypeKind::I128
        || !inst.ops[1].is(ValueKind::Integer)
    {
        return Ok(false);
    }
    let op = BinaryOp(inst.sub);
    let by = normalize_integer(
        inst.r#type,
        (&context.body.literals)[inst.ops[1].index as usize],
    );
    let sign = 1u64 << (type_bits(inst.r#type.kind()) - 1);
    if !matches!(op, BinaryOp::Div | BinaryOp::Mod)
        || by.low < 2
        || by.low >= sign
        || by.low & (by.low - 1) != 0
        || !tested_not_negative(context, block, inst.ops[0])
    {
        return Ok(false);
    }
    let mut shift = 0;
    while 1u64 << shift != by.low {
        shift += 1;
    }
    inst.sub = if op == BinaryOp::Div {
        BinaryOp::UShr.0
    } else {
        BinaryOp::And.0
    };
    inst.ops[1] = integer_value(
        &mut context.body,
        Literal {
            low: if op == BinaryOp::Div {
                shift
            } else {
                by.low - 1
            },
            high: 0,
        },
    )?;
    inst.flags &= !(IF_EXACT.0 | IF_NO_WRAP.0);
    Ok(true)
}
pub fn affine_difference(
    body: &FunctionBody,
    facts: &mut dyn IntegerPatternFacts,
    x: Value,
    y: Value,
    typ: Type,
    difference: &mut u64,
) -> bool {
    if !typ.is_integer() || typ.kind() == TypeKind::I128 {
        return false;
    }
    let mut root = [x, y];
    let mut scale = [1u64; 2];
    let mut offset = [0u64; 2];
    for side in 0..2 {
        for _ in 0..4 {
            let v = root[side];
            if !v.is(ValueKind::Temp)
                || v.index < body.parameter_count
                || body.temps[v.index as usize].def == kNoId
            {
                break;
            }
            let def = body.instructions[body.temps[v.index as usize].def as usize];
            if def.op != Opcode::Binary || def.r#type != typ || !def.ops[1].is(ValueKind::Integer) {
                break;
            }
            let c = body.literals[def.ops[1].index as usize].low;
            let op = BinaryOp(def.sub);
            if op == BinaryOp::Add || op == BinaryOp::Sub {
                let bias = if op == BinaryOp::Add {
                    c
                } else {
                    c.wrapping_neg()
                };
                offset[side] = offset[side].wrapping_add(bias.wrapping_mul(scale[side]));
            } else if op == BinaryOp::Mul {
                scale[side] = scale[side].wrapping_mul(c);
            } else if op == BinaryOp::Shl && c < 64 {
                scale[side] <<= c;
            } else {
                break;
            }
            root[side] = facts.resolve(def.ops[0]);
        }
    }
    let width = 8 * storage_bytes(typ);
    let mask = if width >= 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    if root[0] != root[1] || ((scale[0] ^ scale[1]) & mask) != 0 {
        return false;
    }
    *difference = offset[0].wrapping_sub(offset[1]) & mask;
    true
}

pub fn index_difference(
    body: &FunctionBody,
    facts: &mut dyn IntegerPatternFacts,
    inst: &Instruction,
    bytes: &mut i64,
) -> bool {
    let x = facts.resolve(inst.ops[0]);
    let y = facts.resolve(inst.ops[1]);
    if !x.is(ValueKind::Temp)
        || !y.is(ValueKind::Temp)
        || x.index < body.parameter_count
        || y.index < body.parameter_count
        || body.temps[x.index as usize].def == kNoId
        || body.temps[y.index as usize].def == kNoId
    {
        return false;
    }
    let a = body.instructions[body.temps[x.index as usize].def as usize];
    let b = body.instructions[body.temps[y.index as usize].def as usize];
    if a.op != Opcode::Index
        || b.op != Opcode::Index
        || storage_bytes(a.r#type) != storage_bytes(b.r#type)
        || !a.ops[1].is(ValueKind::Temp)
        || !b.ops[1].is(ValueKind::Temp)
    {
        return false;
    }
    let index_type = body.temps[a.ops[1].index as usize].r#type;
    let ra = locate(body, a.ops[0]);
    let rb = locate(body, b.ops[0]);
    let mut difference = 0;
    if type_bits(index_type.kind()) != 64
        || body.temps[b.ops[1].index as usize].r#type != index_type
        || !ra.known
        || !rb.known
        || ra.root != rb.root
    {
        return false;
    }
    // The pinned host evaluates the two function arguments right to left.
    let by = facts.resolve(b.ops[1]);
    let ax = facts.resolve(a.ops[1]);
    if !affine_difference(body, facts, ax, by, index_type, &mut difference) {
        return false;
    }
    *bytes = ra
        .offset
        .wrapping_sub(rb.offset)
        .wrapping_add((difference as i64).wrapping_mul(storage_bytes(a.r#type) as i64));
    true
}

pub fn simplify_pointer_distance(
    body: &mut FunctionBody,
    facts: &mut dyn IntegerPatternFacts,
    block: BlockId,
    prev: &mut InstId,
    id: InstId,
) -> Result<bool, BadAlloc> {
    let seen = body.instructions[id as usize];
    if seen.op != Opcode::Binary
        || seen.r#type.kind() != TypeKind::I64
        || BinaryOp(seen.sub) != BinaryOp::Shr
        || seen.flags & IF_EXACT.0 == 0
    {
        return Ok(false);
    }
    let mut difference = seen;
    let mut stride = 1;
    if seen.r#type.kind() == TypeKind::I64
        && BinaryOp(seen.sub) == BinaryOp::Shr
        && seen.flags & IF_EXACT.0 != 0
        && seen.ops[1].is(ValueKind::Integer)
        && body.literals[seen.ops[1].index as usize].low < 63
        && seen.ops[0].is(ValueKind::Temp)
        && body.temps[seen.ops[0].index as usize].def != kNoId
    {
        stride = 1u64 << body.literals[seen.ops[1].index as usize].low;
        difference = body.instructions[body.temps[seen.ops[0].index as usize].def as usize];
    }
    if !difference.r#type.is_pointer()
        || BinaryOp(difference.sub) != BinaryOp::Sub
        || difference.op != Opcode::Binary
    {
        return Ok(false);
    }
    let mut a = difference.ops[0];
    let mut b = difference.ops[1];
    let mut proof = PointerDistance::new(body, facts, stride);
    if !proof.collect(&mut a, false)?
        || !proof.collect(&mut b, true)?
        || a != b
        || !matches!(
            a.kind,
            ValueKind::Temp | ValueKind::Symbol | ValueKind::Slot
        )
    {
        return Ok(false);
    }
    let value = proof.emit(block, prev, seen.location)?;
    let changed = &mut body.instructions[id as usize];
    changed.op = Opcode::Copy;
    changed.r#type = Type::scalar(TypeKind::I64);
    changed.sub = 0;
    changed.ops[0] = value;
    changed.ops[1] = Value::none();
    changed.flags = 0;
    Ok(true)
}
pub fn infer_return_power_bits(program: &Program, id: SymbolId) -> u64 {
    use super::ir_symbol_model_h::{SBM_INTERNAL, SBM_STRONG, SF_REPLACEABLE};
    let symbol = &program.symbols[id as usize];
    if symbol.kind != SymbolKind::FunctionDefinition
        || symbol.metadata.facts.flags & SF_REPLACEABLE.0 != 0
        || (symbol.metadata.facts.binding != SBM_INTERNAL
            && symbol.metadata.facts.binding != SBM_STRONG)
    {
        return 0;
    }
    let function = &program.functions[symbol.detail as usize];
    let r#type = program.signatures[function.signature as usize].result;
    let Some(body) = program.body_of(id) else {
        return 0;
    };
    if !r#type.is_integer() || r#type.kind() == TypeKind::I128 || body.layout.len() > 128 {
        return 0;
    }
    let mut budget = 512;
    let mut out = 0;
    for &b in &body.layout {
        let last = body.blocks[b as usize].last;
        if last == kNoId || body.instructions[last as usize].op != Opcode::Return {
            continue;
        }
        let ret = body.instructions[last as usize];
        let powers = if ret.r#type == r#type {
            returned_powers(&body, ret.ops[0], r#type, &mut budget)
        } else {
            0
        };
        if powers == 0 {
            return 0;
        }
        out |= powers;
    }
    out
}
pub fn simplify_integer_arithmetic(
    body: &mut FunctionBody,
    uses: &[u32],
    facts: &mut dyn IntegerPatternFacts,
    block: BlockId,
    previous: &mut InstId,
    instruction: InstId,
) -> Result<bool, BadAlloc> {
    let mut patterns = IntegerPatterns::new(body, uses, facts);
    let op = BinaryOp(patterns.body.instructions[instruction as usize].sub);
    if matches!(op, BinaryOp::Mul | BinaryOp::Shl) {
        patterns.round_power_alignment(block, previous, instruction)
    } else {
        patterns.variable_power_division(block, previous, instruction)
    }
}
pub fn merge_divisions(body: &mut FunctionBody, inst: &mut Instruction) -> Result<bool, BadAlloc> {
    let op = BinaryOp(inst.sub);
    if inst.op != Opcode::Binary
        || (op != BinaryOp::Div && op != BinaryOp::UDiv)
        || !inst.r#type.is_integer()
        || !inst.ops[0].is(ValueKind::Temp)
        || inst.ops[0].index < body.parameter_count
        || body.temps[inst.ops[0].index as usize].def == kNoId
    {
        return Ok(false);
    }
    let def = body.instructions[body.temps[inst.ops[0].index as usize].def as usize];
    let inner = BinaryOp(def.sub);
    let width = type_bits(inst.r#type.kind());
    let mut cx = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    let mut cy = cx;
    let mut a = cx.bits;
    let mut b = cy.bits;
    if def.op != Opcode::Binary
        || def.r#type != inst.r#type
        || width == 0
        || width > 64
        || !literal_constant(body, def.ops[1], &mut cx)
        || !literal_constant(body, inst.ops[1], &mut cy)
        || !integer_bits(inst.r#type, &cx, &mut a)
        || !integer_bits(inst.r#type, &cy, &mut b)
        || a.high != 0
        || b.high != 0
    {
        return Ok(false);
    }
    let all = if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    let mut factor = a.low;
    let mut unsigned_quotient = true;
    if inner == BinaryOp::UShr && a.low != 0 && a.low < u64::from(width) {
        factor = 1u64 << a.low;
    } else if inner != BinaryOp::UDiv || (op == BinaryOp::Div && a.low < 2) {
        if inner != BinaryOp::Div || op != BinaryOp::Div {
            return Ok(false);
        }
        unsigned_quotient = false;
    }
    let high = if unsigned_quotient { all } else { all >> 1 };
    if factor == 0 || b.low == 0 || factor > high || b.low > high || factor > high / b.low {
        return Ok(false);
    }
    inst.sub = if unsigned_quotient {
        BinaryOp::UDiv.0
    } else {
        BinaryOp::Div.0
    };
    inst.ops[0] = def.ops[0];
    inst.ops[1] = integer_value(
        body,
        Literal {
            low: factor * b.low,
            high: 0,
        },
    )?;
    inst.flags &= !(IF_NO_WRAP.0 | IF_EXACT.0);
    Ok(true)
}

pub fn simplify_floor_correction(
    context: &mut FunctionContext,
    block: BlockId,
    prev: &mut InstId,
    id: InstId,
) -> Result<bool, BadAlloc> {
    let body = &mut *context.body;
    let select = body.instructions[id as usize];
    let producer = |v: Value| -> Option<Instruction> {
        if v.is(ValueKind::Temp)
            && v.index >= body.parameter_count
            && body.temps[v.index as usize].def != kNoId
        {
            Some(body.instructions[body.temps[v.index as usize].def as usize])
        } else {
            None
        }
    };
    let Some(test) = producer(select.ops[0]) else {
        return Ok(false);
    };
    if test.op != Opcode::Compare || !matches!(test.r#type.kind(), TypeKind::I64 | TypeKind::I32) {
        return Ok(false);
    }
    let typ = test.r#type;
    let pred = ComparePredicate(test.sub);
    let mut zero = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    if (pred != ComparePredicate::Lt && pred != ComparePredicate::Ge)
        || !literal_constant(body, test.ops[1], &mut zero)
        || !is_integer(typ, &zero, 0)
    {
        return Ok(false);
    }
    let rem_value = test.ops[0];
    let Some(rem) = producer(rem_value) else {
        return Ok(false);
    };
    if rem.op != Opcode::Binary || rem.r#type != typ {
        return Ok(false);
    }
    let input = rem.ops[0];
    let normal = select.ops[if pred == ComparePredicate::Lt { 2 } else { 1 }];
    let adjusted = select.ops[if pred == ComparePredicate::Lt { 1 } else { 2 }];
    let mut amount = None;
    if BinaryOp(rem.sub) == BinaryOp::Sub {
        let Some(product) = producer(rem.ops[1]) else {
            return Ok(false);
        };
        if product.op != Opcode::Binary
            || BinaryOp(product.sub) != BinaryOp::Mul
            || product.r#type != typ
        {
            return Ok(false);
        }
        amount = producer(product.ops[0]);
        let mut factor = zero;
        let mut divisor = zero;
        let Some(a) = amount else {
            return Ok(false);
        };
        if a.op != Opcode::Binary
            || a.r#type != typ
            || BinaryOp(a.sub) != BinaryOp::Div
            || a.ops[0] != input
            || !literal_constant(body, product.ops[1], &mut factor)
            || !literal_constant(body, a.ops[1], &mut divisor)
            || !same_constant(typ, &factor, &divisor)
        {
            return Ok(false);
        }
    } else if BinaryOp(rem.sub) != BinaryOp::Mod {
        return Ok(false);
    }
    let mut divisor = zero;
    let mut scale = zero.bits;
    if !literal_constant(body, amount.unwrap_or(rem).ops[1], &mut divisor)
        || !integer_bits(typ, &divisor, &mut scale)
        || scale.high != 0
        || scale.low < 2
        || (scale.low & (scale.low - 1)) != 0
    {
        return Ok(false);
    }
    let Some(corrected) = producer(adjusted) else {
        return Ok(false);
    };
    let mut replacement;
    if select.r#type == typ && normal == rem_value {
        let mut bias = zero;
        if corrected.op != Opcode::Binary
            || BinaryOp(corrected.sub) != BinaryOp::Add
            || corrected.r#type != typ
            || corrected.ops[0] != rem_value
            || !literal_constant(body, corrected.ops[1], &mut bias)
            || !same_constant(typ, &bias, &divisor)
        {
            return Ok(false);
        }
        replacement = make_instruction(Opcode::Binary, typ);
        replacement.sub = BinaryOp::And.0;
        replacement.ops[0] = input;
        replacement.ops[1] = integer_value(
            body,
            Literal {
                low: scale.low - 1,
                high: 0,
            },
        )?;
    } else {
        let address = producer(normal);
        if !select.r#type.is_pointer()
            || corrected.op != Opcode::Index
            || address.is_none_or(|a| a.op != Opcode::Index)
            || corrected.ops[0] != normal
        {
            return Ok(false);
        }
        let address = address.unwrap();
        let mut element = address.r#type;
        let mut bytes = storage_bytes(element);
        let unit = storage_bytes(corrected.r#type);
        let mut quotient = producer(address.ops[1]);
        if let Some(q) = quotient.filter(|q| {
            q.op == Opcode::Binary
                && q.r#type.kind() == TypeKind::I64
                && BinaryOp(q.sub) == BinaryOp::Mul
        }) {
            let mut factor = zero;
            let mut multiplier = zero.bits;
            let max_element_bytes = (1u64 << 48) - 1;
            if bytes == 0
                || !literal_constant(body, q.ops[1], &mut factor)
                || !integer_bits(q.r#type, &factor, &mut multiplier)
                || multiplier.high != 0
                || multiplier.low == 0
                || multiplier.low > max_element_bytes / bytes
            {
                return Ok(false);
            }
            bytes *= multiplier.low;
            element = Type::object(bytes, 0);
            quotient = producer(q.ops[0]);
        }
        let mut step = zero;
        let mut by = zero;
        if unit == 0 || bytes == 0 || bytes > i64::MAX as u64 || !bytes.is_multiple_of(unit) {
            return Ok(false);
        }
        let Some(q) = quotient else {
            return Ok(false);
        };
        if q.op != Opcode::Binary
            || BinaryOp(q.sub) != BinaryOp::Div
            || q.r#type != typ
            || q.ops[0] != input
            || !literal_constant(body, q.ops[1], &mut by)
            || !same_constant(typ, &by, &divisor)
            || !literal_constant(body, corrected.ops[1], &mut step)
            || !is_integer(Type::scalar(TypeKind::I64), &step, -((bytes / unit) as i64))
        {
            return Ok(false);
        }
        replacement = make_instruction(Opcode::Index, element);
        replacement.ops[0] = address.ops[0];
        let mut shift = make_instruction(Opcode::Binary, typ);
        shift.location = select.location;
        shift.sub = BinaryOp::Shr.0;
        shift.ops[0] = input;
        shift.ops[1] = integer_value(
            body,
            Literal {
                low: u64::from(scale.low.trailing_zeros()),
                high: 0,
            },
        )?;
        let made = append_instruction(body, shift)?;
        let value = append_temp(body, typ, made)?;
        body.instructions[made as usize].result = value;
        insert_after(body, block, *prev, made);
        *prev = made;
        replacement.ops[1] = Value::temp(value);
    }
    replacement.location = select.location;
    replacement.result = select.result;
    replacement.next = select.next;
    body.instructions[id as usize] = replacement;
    Ok(true)
}

pub fn simplify_packed_wide_part(
    body: &mut FunctionBody,
    inst: &mut Instruction,
    truncation: bool,
) -> bool {
    let r#type = if truncation {
        convert_source_type(inst)
    } else {
        inst.r#type
    };
    let producer = |v: Value| -> Option<Instruction> {
        if v.is(ValueKind::Temp)
            && v.index >= body.parameter_count
            && body.temps[v.index as usize].def != kNoId
        {
            Some(body.instructions[body.temps[v.index as usize].def as usize])
        } else {
            None
        }
    };
    if truncation && storage_bytes(inst.r#type) > 8 {
        return false;
    }
    let count64 = |v: Value| {
        let mut value = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        literal_constant(body, v, &mut value) && value.bits.low == 64 && value.bits.high == 0
    };
    if !truncation && !count64(inst.ops[1]) {
        return false;
    }
    let zero_half = |v: Value, high: bool| {
        let mut value = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if literal_constant(body, v, &mut value) {
            return if high {
                value.bits.high
            } else {
                value.bits.low
            } == 0;
        }
        let d = producer(v);
        if d.is_none() || d.unwrap().r#type != r#type {
            return false;
        }
        let d = d.unwrap();
        if high
            && d.op == Opcode::Convert
            && ConvertOp(d.sub) == ConvertOp::ZExt
            && convert_source_type(&d).is_integer()
            && storage_bytes(convert_source_type(&d)) <= 8
        {
            return true;
        }
        d.op == Opcode::Binary
            && count64(d.ops[1])
            && BinaryOp(d.sub) == if high { BinaryOp::UShr } else { BinaryOp::Shl }
    };
    let d = producer(inst.ops[0]);
    if d.is_none() || d.unwrap().r#type != r#type || d.unwrap().op != Opcode::Binary {
        return false;
    }
    let d = d.unwrap();
    if !truncation
        && BinaryOp(d.sub) == BinaryOp::Shl
        && count64(d.ops[1])
        && zero_half(d.ops[0], true)
    {
        inst.op = Opcode::Copy;
        inst.ops[0] = d.ops[0];
        inst.ops[1] = Value::none();
        inst.sub = 0;
        inst.flags = 0;
        inst.immediate = 0;
        return true;
    }
    if BinaryOp(d.sub) != BinaryOp::Or {
        return false;
    }
    for k in 0..2 {
        if zero_half(d.ops[k], !truncation) {
            inst.ops[0] = d.ops[1 - k];
            return true;
        }
    }
    false
}

pub fn projected_or_input(
    body: &FunctionBody,
    facts: &mut dyn IntegerPatternFacts,
    input: Value,
    typ: Type,
    kept: u64,
) -> Value {
    let width = type_bits(typ.kind());
    let mut source = input;
    let mut value = input;
    for _ in 0..8 {
        let id = if value.is(ValueKind::Temp) {
            body.temps[value.index as usize].def
        } else {
            kNoId
        };
        if id == kNoId {
            break;
        }
        let def = body.instructions[id as usize];
        if !def.r#type.is_integer() || type_bits(def.r#type.kind()) != width {
            break;
        }
        if def.op == Opcode::Copy && def.ops[0].is(ValueKind::Temp) {
            let from = body.temps[def.ops[0].index as usize].r#type;
            if !from.is_integer() || type_bits(from.kind()) != width {
                break;
            }
            value = def.ops[0];
            continue;
        }
        if def.op != Opcode::Binary || BinaryOp(def.sub) != BinaryOp::Or {
            break;
        }
        if facts.possible_bits(body, def.ops[0], def.r#type, 0) & kept == 0 {
            value = def.ops[1];
        } else if facts.possible_bits(body, def.ops[1], def.r#type, 0) & kept == 0 {
            value = def.ops[0];
        } else {
            break;
        }
        source = value;
    }
    source
}
