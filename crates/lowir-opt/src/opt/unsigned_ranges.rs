//! Translation of dev/src/opt/unsigned_ranges.cpp.
use super::function_ir_h::*;
use super::loops_cpp::find_loops;
use super::loops_h::LoopForest;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::scalar_fold_h::normalize_integer;
use crate::compat::{BadAlloc, vector};
#[derive(Clone, Copy, Default)]
struct Range {
    low: u64,
    high: u64,
}
const kUnsignedMax: u64 = 0xffffffff;
fn phi_range(body: &FunctionBody, block: BlockId, phi: &Instruction, range: &mut Range) -> bool {
    if phi.r#type.kind() != TypeKind::U32 || phi.extra_count != 4 {
        return false;
    }
    let next = phi_incoming(body, phi, block);
    if next.is(ValueKind::None) {
        return false;
    }
    let entry = if body.operands[phi.extra_first as usize].index == block {
        3
    } else {
        1
    };
    let seed = body.operands[(phi.extra_first + entry) as usize];
    if !seed.is(ValueKind::Integer) {
        return false;
    }
    let branch = &body.instructions[body.blocks[block as usize].last as usize];
    if branch.op != Opcode::Branch
        || !branch.ops[0].is(ValueKind::Temp)
        || (branch.ops[1].index == block) == (branch.ops[2].index == block)
    {
        return false;
    }
    let def = body.temps[branch.ops[0].index as usize].def;
    if def == kNoId {
        return false;
    }
    let cmp = &body.instructions[def as usize];
    if cmp.op != Opcode::Compare || cmp.r#type != phi.r#type {
        return false;
    }
    let side = if cmp.ops[0] == next { 0 } else { 1 };
    if cmp.ops[side] != next || !cmp.ops[1 - side].is(ValueKind::Integer) {
        return false;
    }
    let mut pred = ComparePredicate(cmp.sub);
    if side != 0 {
        pred = swapped(pred);
    }
    if branch.ops[1].index != block {
        pred = inverted(pred);
    }
    if pred != ComparePredicate::Ult
        && pred != ComparePredicate::Ule
        && pred != ComparePredicate::Eq
    {
        return false;
    }
    let first = normalize_integer(phi.r#type, body.literals[seed.index as usize]).low;
    let bound = normalize_integer(phi.r#type, body.literals[cmp.ops[1 - side].index as usize]).low;
    let high = if pred == ComparePredicate::Ult && bound != 0 {
        bound - 1
    } else {
        bound
    };
    *range = Range {
        low: if pred == ComparePredicate::Eq {
            first.min(bound)
        } else {
            0
        },
        high: first.max(high),
    };
    let step_def = if next.is(ValueKind::Temp) {
        body.temps[next.index as usize].def
    } else {
        kNoId
    };
    if pred != ComparePredicate::Eq && step_def != kNoId {
        let step = &body.instructions[step_def as usize];
        if step.op == Opcode::Binary
            && BinaryOp(step.sub) == BinaryOp::Add
            && step.r#type == phi.r#type
            && step.ops[0] == Value::temp(phi.result)
            && step.ops[1].is(ValueKind::Integer)
            && range.high.wrapping_add(
                normalize_integer(phi.r#type, body.literals[step.ops[1].index as usize]).low,
            ) <= kUnsignedMax
        {
            range.low = first;
        }
    }
    true
}
fn arithmetic(body: &FunctionBody, inst: &Instruction, ranges: &[Range], out: &mut Range) -> bool {
    let range = |v: Value| {
        if v.is(ValueKind::Integer) {
            let n = normalize_integer(inst.r#type, body.literals[v.index as usize]).low;
            return Range { low: n, high: n };
        }
        if v.is(ValueKind::Temp) {
            ranges[v.index as usize]
        } else {
            Range {
                low: 0,
                high: kUnsignedMax,
            }
        }
    };
    let a = range(inst.ops[0]);
    let b = range(inst.ops[1]);
    match BinaryOp(inst.sub) {
        BinaryOp::Add => {
            *out = Range {
                low: a.low.wrapping_add(b.low),
                high: a.high.wrapping_add(b.high),
            }
        }
        BinaryOp::Sub => {
            if a.low < b.high {
                return false;
            }
            *out = Range {
                low: a.low - b.high,
                high: a.high - b.low,
            };
        }
        BinaryOp::Mul => {
            *out = Range {
                low: a.low.wrapping_mul(b.low),
                high: a.high.wrapping_mul(b.high),
            }
        }
        BinaryOp::Shl => {
            if b.low != b.high || b.high >= 32 {
                return false;
            }
            *out = Range {
                low: a.low << b.low,
                high: a.high << b.high,
            };
        }
        _ => return false,
    }
    out.high <= kUnsignedMax
}
pub static MARK_UNSIGNED_RANGES: PassFunction = PassFunction {
    run: mark_unsigned_ranges,
};
pub fn mark_unsigned_ranges(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut any = false;
    for inst in &context.body.instructions {
        any = any || (inst.op == Opcode::Phi && inst.r#type.kind() == TypeKind::U32);
    }
    if !any {
        return Ok(false);
    }
    let mut forest = LoopForest::default();
    crate::compat::cpp_try!(context.ensure_cfg());
    crate::compat::cpp_try!(find_loops(&context.body, &context.cfg, &mut forest));
    let body = &mut *context.body;
    let mut seeds = Vec::new();
    for r#loop in &forest.loops {
        if r#loop.blocks.len() != 1 {
            continue;
        }
        let mut id = body.blocks[r#loop.header as usize].first;
        while id != kNoId && body.instructions[id as usize].op == Opcode::Phi {
            let mut range = Range::default();
            if phi_range(
                body,
                r#loop.header,
                &body.instructions[id as usize],
                &mut range,
            ) && range.high < kUnsignedMax
            {
                crate::compat::cpp_try!(vector::push(
                    &mut seeds,
                    (body.instructions[id as usize].result, range)
                ));
            }
            id = body.instructions[id as usize].next;
        }
    }
    if seeds.is_empty() {
        return Ok(false);
    }
    let mut ranges = Vec::new();
    crate::compat::cpp_try!(vector::assign(
        &mut ranges,
        body.temps.len(),
        Range {
            low: 0,
            high: kUnsignedMax
        }
    ));
    for seed in &seeds {
        ranges[seed.0 as usize] = seed.1;
    }
    let mut changed = false;
    for &block in &context.cfg.rpo {
        let mut id = body.blocks[block as usize].first;
        while id != kNoId {
            let inst = body.instructions[id as usize];
            let mut range = Range::default();
            if inst.op == Opcode::Binary
                && inst.r#type.kind() == TypeKind::U32
                && arithmetic(body, &inst, &ranges, &mut range)
            {
                ranges[inst.result as usize] = range;
                changed = changed || (inst.flags & IF_NO_WRAP.0) == 0;
                body.instructions[id as usize].flags |= IF_NO_WRAP.0;
            }
            id = body.instructions[id as usize].next;
        }
    }
    Ok(changed)
}
