#![forbid(unsafe_code)]
//! Translation of dev/src/opt/phi_equivalence.cpp.
use super::function_ir_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::*;
use super::lowir_types_h::*;
use super::passes_h::FunctionContext;
use super::phi_equivalence_h::{Diamond, PhiComparison, QuietBlocks};
use super::scalar_fold_h::*;
use crate::compat::{BadAlloc, vector};

impl PhiComparison {
    pub fn equal(
        &mut self,
        c: &FunctionContext,
        a: &Instruction,
        b: &Instruction,
        replacements: &[Value],
    ) -> Result<bool, BadAlloc> {
        let body = &*c.body;
        let resolve = |mut v: Value| {
            while v.is(ValueKind::Temp) && !replacements[v.index as usize].is(ValueKind::None) {
                v = replacements[v.index as usize];
            }
            v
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
        if self.pred_input.len() < body.blocks.len() {
            vector::resize(&mut self.pred_input, body.blocks.len(), Value::none())?;
            vector::resize(&mut self.pred_stamp, body.blocks.len(), 0)?;
        }
        let mut pairs = [(kNoId, kNoId); 16];
        pairs[0] = (
            body.temps[a.result as usize].def,
            body.temps[b.result as usize].def,
        );
        let mut count = 1;
        let mut work = 0u32;
        let mut at = 0;
        while at < count {
            let left = body.instructions[pairs[at].0 as usize];
            let right = body.instructions[pairs[at].1 as usize];
            if left.r#type != right.r#type
                || left.extra_count != right.extra_count
                || c.block_of[pairs[at].0 as usize] != c.block_of[pairs[at].1 as usize]
            {
                return Ok(false);
            }
            work = work.wrapping_add(left.extra_count);
            if at != 0 && work > 256 {
                return Ok(false);
            }
            self.stamp = self.stamp.wrapping_add(1);
            for k in (0..right.extra_count).step_by(2) {
                let pred = body.operands[(right.extra_first + k) as usize].index as usize;
                if self.pred_stamp[pred] != self.stamp {
                    self.pred_stamp[pred] = self.stamp;
                    self.pred_input[pred] =
                        resolve(body.operands[(right.extra_first + k + 1) as usize]);
                }
            }
            for k in (0..left.extra_count).step_by(2) {
                let pred = body.operands[(left.extra_first + k) as usize].index as usize;
                let input = if self.pred_stamp[pred] == self.stamp {
                    self.pred_input[pred]
                } else {
                    Value::none()
                };
                let mine = resolve(body.operands[(left.extra_first + k + 1) as usize]);
                if input == mine {
                    continue;
                }
                let mut lhs = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                let mut rhs = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                if literal_constant(body, input, &mut lhs)
                    && literal_constant(body, mine, &mut rhs)
                    && same_constant(left.r#type, &lhs, &rhs)
                {
                    continue;
                }
                let p = producer(input);
                let q = producer(mine);
                if p.is_none()
                    || q.is_none()
                    || p.unwrap().op != Opcode::Phi
                    || q.unwrap().op != Opcode::Phi
                {
                    return Ok(false);
                }
                let p = p.unwrap();
                let q = q.unwrap();
                let pair = (
                    body.temps[p.result as usize].def,
                    body.temps[q.result as usize].def,
                );
                let mut seen = false;
                for previous in pairs.iter().take(count) {
                    seen =
                        seen || *previous == pair || (previous.0 == pair.1 && previous.1 == pair.0);
                }
                if seen {
                    continue;
                }
                if count == 16 {
                    return Ok(false);
                }
                pairs[count] = pair;
                count += 1;
            }
            at += 1;
        }
        Ok(true)
    }
}

pub fn phi_signature(body: &FunctionBody, block_of: &[BlockId], phi: &Instruction) -> u64 {
    let params = body.parameter_count;
    let non_param_temps = if (params as usize) <= body.temps.len() {
        &body.temps[params as usize..]
    } else {
        &[]
    };
    let instructions = &body.instructions[..body.instructions.len().min(kNoId as usize)];
    let producer = |v: Value| -> Option<Instruction> {
        if v.is(ValueKind::Temp) {
            let temp = non_param_temps.get(v.index.wrapping_sub(params) as usize)?;
            instructions.get(temp.def as usize).copied()
        } else {
            None
        }
    };
    let bits = phi.r#type.0;
    let mut sum = 0u64;
    let start = phi.extra_first as usize;
    let end = start + (phi.extra_count & !1) as usize;
    let pairs = if phi.extra_count >= 2 {
        &body.operands[start..end]
    } else {
        &[]
    };
    for pair in pairs.as_chunks::<2>().0 {
        let block_op = pair[0];
        let input = pair[1];
        let incoming = producer(input);
        let from_phi = incoming.is_some_and(|v| v.op == Opcode::Phi);
        let mut h = (block_op.index as u64)
            .wrapping_add(1)
            .wrapping_mul(0x9e3779b97f4a7c15);
        let mut constant = Constant {
            kind: ValueKind::None,
            float_kind: TypeKind::Void,
            bits: Literal { low: 0, high: 0 },
        };
        if literal_constant(body, input, &mut constant) {
            let bits = if constant.kind == ValueKind::Integer {
                normalize_integer(phi.r#type, constant.bits)
            } else {
                constant.bits
            };
            h ^= bits.low.wrapping_mul(0xc2b2ae3d27d4eb4f)
                ^ bits.high.wrapping_mul(0x165667b19e3779f9);
        } else {
            h ^= if from_phi {
                (block_of[body.temps[incoming.unwrap().result as usize].def as usize] as u64)
                    .wrapping_add(1)
                    .wrapping_mul(0x5bd1e995)
            } else {
                ((input.kind.0 as u64) << 32 | input.index as u64).wrapping_mul(0xc2b2ae3d27d4eb4f)
            };
        }
        sum = sum.wrapping_add(h ^ (h >> 31));
    }
    sum ^ bits.wrapping_mul(0x165667b19e3779f9) ^ phi.extra_count as u64
}

pub fn retype_copy_phis(
    c: &mut FunctionContext,
    block: BlockId,
    replacements: &mut Vec<Value>,
    uses: &mut Vec<u32>,
) -> Result<bool, BadAlloc> {
    {
        // Context-owned CFG/block maps and caller scratch are separate from
        // the body; instruction snapshots and closure arguments retain no
        // borrow across growth.
        let body = &mut *c.body;
        let resolve = |mut v: Value, replacements: &[Value]| {
            while v.is(ValueKind::Temp) {
                let Some(&r) = replacements.get(v.index as usize) else {
                    break;
                };
                if r.is(ValueKind::None) {
                    break;
                }
                v = r;
            }
            v
        };
        let retyped = |t: Type| {
            t.is_pointer()
                || (t.is_integer() && t.kind() != TypeKind::I1 && t.kind() != TypeKind::I128)
        };
        let zero = |body: &FunctionBody, v: Value| {
            let mut k = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            literal_constant(body, v, &mut k)
                && k.kind == ValueKind::Integer
                && (k.bits.low | k.bits.high) == 0
        };
        let same_step = |a: &Instruction, b: &Instruction, body: &FunctionBody| {
            let mut x = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut y = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            a.r#type == b.r#type
                && a.sub == b.sub
                && a.flags == b.flags
                && a.order == b.order
                && literal_constant(body, a.ops[1], &mut x)
                && literal_constant(body, b.ops[1], &mut y)
                && same_constant(Type::scalar(TypeKind::I64), &x, &y)
        };
        let mut header = false;
        let pred_first = c.cfg.pred.offsets();
        let preds = c.cfg.pred.targets();
        let pb = pred_first[block as usize] as usize;
        let pe = pred_first[(block + 1) as usize] as usize;
        for &pred in &preds[pb..pe] {
            header = header || c.cfg.dominates(block, pred);
        }
        let mut pairs = Vec::new();
        let mut changed = false;
        let mut id = body.blocks[block as usize].first;
        while let Some(inst) = body.instructions.get(id as usize) {
            if inst.op != Opcode::Phi {
                break;
            }
            let next = inst.next;
            if !retyped(inst.r#type) || inst.extra_count == 0 {
                id = next;
                continue;
            }
            let phi = *inst;
            let mut from = phi.r#type;
            let mut step = kNoId;
            let mut all = true;
            pairs.clear();
            let start = phi.extra_first as usize;
            let end = start + (phi.extra_count & !1) as usize;
            let mut k = 0u32;
            for pair in body.operands[start..end].as_chunks::<2>().0 {
                if !all {
                    break;
                }
                let mut input = resolve(pair[1], replacements);
                let def = if input.is(ValueKind::Temp) && input.index >= body.parameter_count {
                    body.temps
                        .get(input.index as usize)
                        .and_then(|t| body.instructions.get(t.def as usize))
                        .copied()
                } else {
                    None
                };
                if input.is(ValueKind::Temp) && input.index == phi.result {
                    input = Value::none();
                } else if def.is_some_and(|d| d.op == Opcode::Copy && d.flags & IF_NONNULL.0 == 0)
                    && step == kNoId
                {
                    input = resolve(def.unwrap().ops[0], replacements);
                    let ty = if input.is(ValueKind::Temp) {
                        body.temps[input.index as usize].r#type
                    } else {
                        phi.r#type
                    };
                    all = if input.is(ValueKind::Temp) {
                        ty != phi.r#type
                            && retyped(ty)
                            && storage_bytes(ty) == storage_bytes(phi.r#type)
                            && (from == phi.r#type || from == ty)
                    } else {
                        zero(body, input)
                    };
                    if all && input.is(ValueKind::Temp) {
                        from = ty;
                    }
                } else if def.is_some_and(|d| d.op == Opcode::Index && d.ops[1].is_literal())
                    && !header
                    && from == phi.r#type
                    && k == (if step == kNoId { 0 } else { k })
                    && (step == kNoId
                        || same_step(&body.instructions[step as usize], &def.unwrap(), body))
                {
                    step = body.temps[input.index as usize].def;
                    input = resolve(def.unwrap().ops[0], replacements);
                    all = input.is(ValueKind::Temp);
                } else {
                    all = step == kNoId && zero(body, input);
                }
                vector::push(&mut pairs, pair[0])?;
                vector::push(&mut pairs, input)?;
                k += 2;
            }
            if !all || (from == phi.r#type && step == kNoId) {
                id = next;
                continue;
            }
            let mut merged = make_instruction(Opcode::Phi, from);
            merged.location = phi.location;
            let at = append_instruction(&mut *body, merged)?;
            let result = append_temp(body, from, at)?;
            vector::resize(replacements, body.temps.len(), Value::none())?;
            vector::resize(uses, body.temps.len(), 0)?;
            uses[result as usize] = 1;
            for k in (1..pairs.len()).step_by(2) {
                let old = resolve(body.operands[phi.extra_first as usize + k], replacements);
                if old.is(ValueKind::Temp)
                    && old.index != phi.result
                    && uses[old.index as usize] != u32::MAX
                    && uses[old.index as usize] != 0
                {
                    uses[old.index as usize] -= 1;
                }
                if pairs[k].is(ValueKind::None) {
                    pairs[k] = Value::temp(result);
                }
                if pairs[k].is(ValueKind::Temp) && uses[pairs[k].index as usize] != u32::MAX {
                    uses[pairs[k].index as usize] = uses[pairs[k].index as usize].wrapping_add(1);
                }
            }
            let first = append_operands(body, &pairs, pairs.len() as u32)?;
            body.instructions[at as usize].result = result;
            body.instructions[at as usize].extra_first = first;
            body.instructions[at as usize].extra_count = pairs.len() as u32;
            let mut prev = kNoId;
            let mut last = kNoId;
            let mut i = body.blocks[block as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                prev = if i == id { last } else { prev };
                last = i;
                i = body.instructions[i as usize].next;
            }
            unlink_after(body, block, prev, id);
            let mut after = if step == kNoId {
                make_instruction(Opcode::Copy, phi.r#type)
            } else {
                body.instructions[step as usize]
            };
            after.result = phi.result;
            after.location = phi.location;
            after.ops[0] = Value::temp(result);
            body.instructions[id as usize] = after;
            insert_after(body, block, if last == id { prev } else { last }, id);
            insert_after(body, block, kNoId, at);
            vector::resize(&mut c.block_of, body.instructions.len(), kNoId)?;
            c.block_of[at as usize] = block;
            changed = true;
            id = next;
        }
        Ok(changed)
    }
}

pub fn convert_matching_phis(
    c: &mut FunctionContext,
    block: BlockId,
    replacements: &mut [Value],
    uses: &mut [u32],
) -> Result<bool, BadAlloc> {
    {
        // Replacement/use scratch is separate from the body; producer
        // snapshots are consumed before any linked-list edit.
        let body = &mut *c.body;
        let resolve = |mut v: Value| {
            while v.is(ValueKind::Temp) && !replacements[v.index as usize].is(ValueKind::None) {
                v = replacements[v.index as usize];
            }
            v
        };
        let producer = |body: &FunctionBody, v: Value| -> Option<Instruction> {
            if v.is(ValueKind::Temp)
                && v.index >= body.parameter_count
                && body.temps[v.index as usize].def != kNoId
            {
                Some(body.instructions[body.temps[v.index as usize].def as usize])
            } else {
                None
            }
        };
        let whole =
            |t: Type| t.is_integer() && t.kind() != TypeKind::I1 && t.kind() != TypeKind::I128;
        let mut changed = false;
        let mut id = body.blocks[block as usize].first;
        while let Some(inst) = body.instructions.get(id as usize) {
            if inst.op != Opcode::Phi {
                break;
            }
            let phi = *inst;
            let next = phi.next;
            if !whole(phi.r#type) || phi.extra_count == 0 || phi.extra_count > 16 {
                id = next;
                continue;
            }
            let mut conversion: Option<Instruction> = None;
            let mut all = true;
            let mut k = 1;
            while k < phi.extra_count && all {
                let input = resolve(body.operands[(phi.extra_first + k) as usize]);
                let def = producer(body, input);
                let mut value = Constant {
                    kind: ValueKind::None,
                    float_kind: TypeKind::Void,
                    bits: Literal { low: 0, high: 0 },
                };
                if def.is_some_and(|d| d.op == Opcode::Convert && whole(convert_source_type(&d))) {
                    let def = def.unwrap();
                    let step = producer(body, resolve(def.ops[0]));
                    all = ConvertOp(def.sub) <= ConvertOp::Trunc
                        && (step
                            .is_none_or(|s| s.op != Opcode::Binary || s.flags & IF_NO_WRAP.0 == 0))
                        && conversion.is_none_or(|v| {
                            v.sub == def.sub && convert_source_type(&v) == convert_source_type(&def)
                        });
                    conversion = Some(def);
                } else {
                    all = literal_constant(body, input, &mut value)
                        && value.kind == ValueKind::Integer;
                }
                k += 2;
            }
            if !all || conversion.is_none() {
                id = next;
                continue;
            }
            let conversion = conversion.unwrap();
            let op = ConvertOp(conversion.sub);
            let from = convert_source_type(&conversion);
            let converts = |body: &FunctionBody, source: &Instruction| -> Result<bool, BadAlloc> {
                for k in (0..phi.extra_count).step_by(2) {
                    let mut narrow = Value::none();
                    for j in (0..source.extra_count).step_by(2) {
                        if body.operands[(source.extra_first + j) as usize].index
                            == body.operands[(phi.extra_first + k) as usize].index
                        {
                            narrow = resolve(body.operands[(source.extra_first + j + 1) as usize]);
                        }
                    }
                    let input = resolve(body.operands[(phi.extra_first + k + 1) as usize]);
                    let def = producer(body, input);
                    let mut x = Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    };
                    let mut y = Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    };
                    let mut r = Constant {
                        kind: ValueKind::None,
                        float_kind: TypeKind::Void,
                        bits: Literal { low: 0, high: 0 },
                    };
                    if if def.is_some_and(|d| d.op == Opcode::Convert) {
                        resolve(def.unwrap().ops[0]) != narrow
                    } else {
                        !literal_constant(body, narrow, &mut x)
                            || !literal_constant(body, input, &mut y)
                            || !crate::compat::cpp_try!(fold_convert(
                                op, phi.r#type, from, &x, &mut r
                            ))
                            || !same_constant(phi.r#type, &r, &y)
                    } {
                        return Ok(false);
                    }
                }
                Ok(true)
            };
            let mut source = kNoId;
            let mut last = kNoId;
            let mut prev = kNoId;
            let mut i = body.blocks[block as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                let other = body.instructions[i as usize];
                if source == kNoId
                    && i != id
                    && other.r#type == from
                    && other.extra_count == phi.extra_count
                    && replacements[other.result as usize].is(ValueKind::None)
                    && crate::compat::cpp_try!(converts(body, &other))
                {
                    source = i;
                }
                prev = if i == id { last } else { prev };
                last = i;
                i = other.next;
            }
            if source == kNoId {
                id = next;
                continue;
            }
            for k in (1..phi.extra_count).step_by(2) {
                let old = resolve(body.operands[(phi.extra_first + k) as usize]);
                if old.is(ValueKind::Temp)
                    && uses[old.index as usize] != u32::MAX
                    && uses[old.index as usize] != 0
                {
                    uses[old.index as usize] -= 1;
                }
            }
            let narrow = body.instructions[source as usize].result;
            if uses[narrow as usize] != u32::MAX {
                uses[narrow as usize] = uses[narrow as usize].wrapping_add(1);
            }
            unlink_after(body, block, prev, id);
            let mut after = make_instruction(Opcode::Convert, phi.r#type);
            after.sub = op.0;
            set_convert_source_type(&mut after, from);
            after.result = phi.result;
            after.location = phi.location;
            after.ops[0] = Value::temp(narrow);
            body.instructions[id as usize] = after;
            insert_after(body, block, if last == id { prev } else { last }, id);
            changed = true;
            id = next;
        }
        Ok(changed)
    }
}

const kDerivedSteps: usize = 3;
const kDerivedPhis: u32 = 16;
pub fn derive_matching_phis(
    c: &mut FunctionContext,
    block: BlockId,
    replacements: &mut Vec<Value>,
    uses: &mut Vec<u32>,
) -> Result<bool, BadAlloc> {
    {
        let body = &mut *c.body;
        let mut changed = false;
        let mut id = body.blocks[block as usize].first;
        while let Some(inst) = body.instructions.get(id as usize) {
            if inst.op != Opcode::Phi {
                break;
            }
            let next = inst.next;
            let ty = inst.r#type;
            if !ty.is_integer()
                || ty.kind() == TypeKind::I1
                || ty.kind() == TypeKind::I128
                || inst.extra_count < 4
                || inst.extra_count > 16
            {
                id = next;
                continue;
            }
            let phi = *inst;
            let bits = super::lowir_types_h::integer_bits(ty.kind());
            let mask = if bits >= 64 {
                u64::MAX
            } else {
                (1u64 << bits) - 1
            };
            let mut steps: Vec<Step> = Vec::new();

            let input_of =
                |body: &FunctionBody, replacements: &[Value], other: &Instruction, k: u32| {
                    for j in (0..other.extra_count).step_by(2) {
                        if body.operands[(other.extra_first + j) as usize].index
                            == body.operands[(phi.extra_first + k) as usize].index
                        {
                            return resolve(
                                body.operands[(other.extra_first + j + 1) as usize],
                                replacements,
                            );
                        }
                    }
                    Value::none()
                };
            let mut sole = true;
            let mut k = 1;
            while k < phi.extra_count && sole {
                let input = resolve(body.operands[(phi.extra_first + k) as usize], replacements);
                sole = !input.is(ValueKind::Temp)
                    || ((input.index as usize) < uses.len() && uses[input.index as usize] == 1);
                k += 2;
            }
            let mut source = kNoId;
            let mut last = kNoId;
            let mut prev = kNoId;
            let mut k = 0;
            while k < phi.extra_count && sole && source == kNoId {
                let mut v = resolve(
                    body.operands[(phi.extra_first + k + 1) as usize],
                    replacements,
                );
                steps.clear();
                let mut step = Step {
                    op: BinaryOp::Add,
                    literal: Value::none(),
                };
                while source == kNoId
                    && steps.len() < kDerivedSteps
                    && step_of(body, replacements, producer(body, v), ty, &mut step)
                {
                    vector::push(&mut steps, step)?;
                    v = resolve(producer(body, v).unwrap().ops[0], replacements);
                    let mut seen = 0;
                    let mut i = body.blocks[block as usize].first;
                    while i != kNoId
                        && body.instructions[i as usize].op == Opcode::Phi
                        && seen < kDerivedPhis
                        && source == kNoId
                    {
                        let other = body.instructions[i as usize];
                        if i != id
                            && other.r#type == ty
                            && other.extra_count == phi.extra_count
                            && replacements[other.result as usize].is(ValueKind::None)
                            && input_of(body, replacements, &other, k) == v
                        {
                            let mut all = true;
                            let mut j = 0;
                            while j < phi.extra_count && all {
                                all = crate::compat::cpp_try!(derives_from_steps(
                                    body,
                                    replacements,
                                    &steps,
                                    resolve(
                                        body.operands[(phi.extra_first + j + 1) as usize],
                                        replacements,
                                    ),
                                    input_of(body, replacements, &other, j),
                                    ty,
                                    mask,
                                ));
                                j += 2;
                            }
                            if all {
                                source = i;
                            }
                        }
                        i = body.instructions[i as usize].next;
                        seen += 1;
                    }
                }
                k += 2;
            }
            if source == kNoId {
                id = next;
                continue;
            }
            let mut i = body.blocks[block as usize].first;
            while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
                prev = if i == id { last } else { prev };
                last = i;
                i = body.instructions[i as usize].next;
            }
            for k in (1..phi.extra_count).step_by(2) {
                let old = resolve(body.operands[(phi.extra_first + k) as usize], replacements);
                if old.is(ValueKind::Temp)
                    && uses[old.index as usize] != u32::MAX
                    && uses[old.index as usize] != 0
                {
                    uses[old.index as usize] -= 1;
                }
            }
            let from = body.instructions[source as usize].result;
            if uses[from as usize] != u32::MAX {
                uses[from as usize] = uses[from as usize].wrapping_add(1);
            }
            unlink_after(body, block, prev, id);
            let mut after = if last == id { prev } else { last };
            let mut value = Value::temp(from);
            for k in (0..steps.len()).rev() {
                let mut inst = make_instruction(Opcode::Binary, ty);
                inst.sub = steps[k].op.0;
                inst.ops[0] = value;
                inst.ops[1] = steps[k].literal;
                inst.location = phi.location;
                if k == 0 {
                    inst.result = phi.result;
                    body.instructions[id as usize] = inst;
                    insert_after(body, block, after, id);
                    break;
                }
                let at = append_instruction(&mut *body, inst)?;
                let t = append_temp(body, ty, at)?;
                body.instructions[at as usize].result = t;
                insert_after(body, block, after, at);
                after = at;
                vector::resize(replacements, body.temps.len(), Value::none())?;
                vector::resize(uses, body.temps.len(), 0)?;
                uses[t as usize] = 1;
                value = Value::temp(t);
            }
            changed = true;
            id = next;
        }
        Ok(changed)
    }
}

fn derives_from_steps(
    body: &FunctionBody,
    replacements: &[Value],
    steps: &[Step],
    mut v: Value,
    x: Value,
    ty: Type,
    mask: u64,
) -> Result<bool, BadAlloc> {
    let affine = |body: &FunctionBody, replacements: &[Value], mut v: Value, offset: &mut u64| {
        *offset = 0;
        for _depth in 0..8 {
            let Some(def) = producer(body, v) else {
                break;
            };
            if def.op != Opcode::Binary || def.r#type != ty {
                break;
            }
            let op = BinaryOp(def.sub);
            let a = resolve(def.ops[0], replacements);
            let b = resolve(def.ops[1], replacements);
            if (op == BinaryOp::Add || op == BinaryOp::Sub) && b.is(ValueKind::Integer) {
                let k = normalize_integer(ty, body.literals[b.index as usize]).low;
                *offset = offset.wrapping_add(if op == BinaryOp::Add {
                    k
                } else {
                    0u64.wrapping_sub(k)
                });
                v = a;
            } else if op == BinaryOp::Add && a.is(ValueKind::Integer) {
                *offset =
                    offset.wrapping_add(normalize_integer(ty, body.literals[a.index as usize]).low);
                v = b;
            } else {
                break;
            }
        }
        if v.is(ValueKind::Integer) {
            *offset =
                offset.wrapping_add(normalize_integer(ty, body.literals[v.index as usize]).low);
            v = Value::none();
        }
        v
    };

    let mut cv = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    let mut cx = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    if literal_constant(body, v, &mut cv) && literal_constant(body, x, &mut cx) {
        for k in (0..steps.len()).rev() {
            let mut by = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            let mut out = Constant {
                kind: ValueKind::None,
                float_kind: TypeKind::Void,
                bits: Literal { low: 0, high: 0 },
            };
            if !literal_constant(body, steps[k].literal, &mut by)
                || !crate::compat::cpp_try!(fold_binary(steps[k].op, ty, &cx, &by, &mut out))
            {
                return Ok(false);
            }
            cx = out;
        }
        return Ok(cv.kind == cx.kind && same_constant(ty, &cv, &cx));
    }
    let mut k = 0;
    while k < steps.len() {
        let mut tail = true;
        let mut j = k;
        while j < steps.len() && tail {
            tail = sums(&steps[j]);
            j += 1;
        }
        if tail {
            break;
        }
        let mut step = Step {
            op: BinaryOp::Add,
            literal: Value::none(),
        };
        let def = producer(body, v);
        if !step_of(body, replacements, def, ty, &mut step)
            || step.op != steps[k].op
            || normalize_integer(ty, body.literals[step.literal.index as usize]).low
                != normalize_integer(ty, body.literals[steps[k].literal.index as usize]).low
        {
            return Ok(false);
        }
        v = resolve(def.unwrap().ops[0], replacements);
        k += 1;
    }
    let mut delta = 0u64;
    let mut from_v = 0;
    let mut from_x = 0;
    while k < steps.len() {
        let by = normalize_integer(ty, body.literals[steps[k].literal.index as usize]).low;
        delta = delta.wrapping_add(if steps[k].op == BinaryOp::Add {
            by
        } else {
            0u64.wrapping_sub(by)
        });
        k += 1;
    }
    let base_v = affine(body, replacements, v, &mut from_v);
    let base_x = affine(body, replacements, x, &mut from_x);
    Ok(base_v == base_x && (from_v.wrapping_sub(from_x).wrapping_sub(delta) & mask) == 0)
}

fn resolve(mut v: Value, replacements: &[Value]) -> Value {
    while v.is(ValueKind::Temp) {
        let Some(&r) = replacements.get(v.index as usize) else {
            break;
        };
        if r.is(ValueKind::None) {
            break;
        }
        v = r;
    }
    v
}
fn producer(body: &FunctionBody, v: Value) -> Option<Instruction> {
    if v.is(ValueKind::Temp)
        && v.index >= body.parameter_count
        && body.temps[v.index as usize].def != kNoId
    {
        Some(body.instructions[body.temps[v.index as usize].def as usize])
    } else {
        None
    }
}
#[derive(Clone, Copy)]
struct Step {
    op: BinaryOp,
    literal: Value,
}
fn step_of(
    body: &FunctionBody,
    replacements: &[Value],
    def: Option<Instruction>,
    ty: Type,
    step: &mut Step,
) -> bool {
    let Some(def) = def else {
        return false;
    };
    if def.op != Opcode::Binary || def.r#type != ty {
        return false;
    }
    let k = resolve(def.ops[1], replacements);
    if !k.is(ValueKind::Integer) {
        return false;
    }
    *step = Step {
        op: BinaryOp(def.sub),
        literal: k,
    };
    let low = normalize_integer(ty, body.literals[k.index as usize]).low;
    match step.op {
        BinaryOp::Add
        | BinaryOp::Sub
        | BinaryOp::Mul
        | BinaryOp::And
        | BinaryOp::Or
        | BinaryOp::Xor => true,
        BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr => {
            low < super::lowir_types_h::integer_bits(ty.kind()) as u64
        }
        BinaryOp::Div | BinaryOp::Mod => (low as i64) > 0,
        BinaryOp::UDiv | BinaryOp::UMod => low != 0,
        _ => false,
    }
}
fn sums(step: &Step) -> bool {
    step.op == BinaryOp::Add || step.op == BinaryOp::Sub
}

pub fn diamond_at(body: &FunctionBody, cfg: &Cfg, head: BlockId, d: &mut Diamond) -> bool {
    let t = body.blocks[head as usize].last;
    let Some(term) = body.instructions.get(t as usize) else {
        return false;
    };
    if term.op != Opcode::Branch {
        return false;
    }
    d.head = head;
    d.condition = term.ops[0];
    d.on_true = term.ops[1].index;
    d.on_false = term.ops[2].index;
    if d.on_true == d.on_false {
        return false;
    }
    let mut merges = [kNoId; 2];
    let arms = [d.on_true, d.on_false];
    for k in 0..2 {
        let arm = arms[k];
        let last = body.blocks[arm as usize].last;
        let Some(jump) = body.instructions.get(last as usize) else {
            return false;
        };
        if cfg.pred_count(arm) != 1
            || jump.op != Opcode::Jump
            || cfg.flags[arm as usize] & BF_HANDLER != 0
        {
            return false;
        }
        merges[k] = jump.ops[0].index;
    }
    d.merge = merges[0];
    merges[0] == merges[1] && cfg.pred_count(d.merge) == 2
}

pub fn write_free(program: &Program, body: &FunctionBody, block: BlockId) -> bool {
    let mut i = body.blocks[block as usize].first;
    while i != kNoId {
        if may_write_memory(program, &body.instructions[i as usize])
            || body.instructions[i as usize].op == Opcode::Store
            || body.instructions[i as usize].flags & IF_VOLATILE.0 != 0
        {
            return false;
        }
        i = body.instructions[i as usize].next;
    }
    true
}

pub fn same_computation(
    body: &FunctionBody,
    a: Value,
    b: Value,
    depth: u32,
    quiet: &QuietBlocks<'_>,
) -> bool {
    if a == b {
        return true;
    }
    let mut x = Constant {
        kind: ValueKind::None,
        float_kind: TypeKind::Void,
        bits: Literal { low: 0, high: 0 },
    };
    let mut y = x;
    if literal_constant(body, a, &mut x) && literal_constant(body, b, &mut y) {
        return x.kind == y.kind && x.bits.low == y.bits.low && x.bits.high == y.bits.high;
    }
    if !a.is(ValueKind::Temp)
        || !b.is(ValueKind::Temp)
        || depth == 0
        || a.index < body.parameter_count
        || b.index < body.parameter_count
        || body.temps[a.index as usize].def == kNoId
        || body.temps[b.index as usize].def == kNoId
    {
        return false;
    }
    let p = body.instructions[body.temps[a.index as usize].def as usize];
    let q = body.instructions[body.temps[b.index as usize].def as usize];
    let load = p.op == Opcode::Load
        && p.flags & IF_VOLATILE.0 == 0
        && quiet.holds(body.temps[a.index as usize].def)
        && quiet.holds(body.temps[b.index as usize].def);
    if p.op != q.op
        || p.sub != q.sub
        || p.r#type != q.r#type
        || p.immediate != q.immediate
        || p.flags != q.flags
        || !(is_pure(&p) || load)
        || p.op == Opcode::Phi
        || p.extra_count != 0
        || q.extra_count != 0
    {
        return false;
    }
    for k in 0..3 {
        if !same_computation(body, p.ops[k], q.ops[k], depth - 1, quiet) {
            return false;
        }
    }
    true
}

pub fn phi_count(body: &FunctionBody, block: BlockId) -> u32 {
    let mut count = 0u32;
    let mut i = body.blocks[block as usize].first;
    while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
        count = count.wrapping_add(1);
        i = body.instructions[i as usize].next;
    }
    count
}
