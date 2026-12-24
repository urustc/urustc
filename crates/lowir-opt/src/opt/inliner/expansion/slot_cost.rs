use super::*;

// Price a word that can stay in a register like the load/store pair
// and address calculations on the two sides of the call. Cap the
// estimate by slot size to limit credit for repeated reads.
pub(super) const MAX_CREDIT: u32 = 32;
const WORD_CREDIT: u32 = 4;
pub(super) const MAX_ARGUMENTS: usize = 8;
const MAX_BYTES: u64 = 128;

#[derive(Clone, Copy, Default)]
struct Access {
    bytes: u32,
    words: u32,
}

fn local_bytes(caller: &FunctionBody, args: &[Value], index: usize) -> u32 {
    let arg = args[index];
    if !arg.is(ValueKind::Temp) || arg.index < caller.parameter_count {
        return 0;
    }
    let Some(def) = caller
        .instructions
        .get(caller.temps[arg.index as usize].def as usize)
    else {
        return 0;
    };
    if def.op != Opcode::Addr || !def.ops[0].is(ValueKind::Slot) {
        return 0;
    }
    let slot = def.ops[0];
    let bytes = storage_bytes(caller.slots[slot.index as usize].r#type);
    if bytes > MAX_BYTES {
        return 0;
    }
    for (i, &other) in args.iter().enumerate() {
        if i != index && (other == slot || addressed_slot(caller, other) == slot.index) {
            return 0;
        }
    }
    bytes as u32
}

// Only follow a direct parameter or a constant offset from it. Any
// other use of either address disqualifies the parameter below.
fn parameter(body: &FunctionBody, v: Value) -> Option<(usize, u64)> {
    if !v.is(ValueKind::Temp) {
        return None;
    }
    if v.index < body.parameter_count {
        return Some((v.index as usize, 0));
    }
    let def = body
        .instructions
        .get(body.temps[v.index as usize].def as usize)?;
    if def.op != Opcode::Index
        || !def.ops[0].is(ValueKind::Temp)
        || def.ops[0].index >= body.parameter_count
        || !def.ops[1].is(ValueKind::Integer)
    {
        return None;
    }
    let index = body.literals[def.ops[1].index as usize].low;
    Some((
        def.ops[0].index as usize,
        index.saturating_mul(storage_bytes(def.r#type)),
    ))
}

fn word_credit(words: u32) -> u32 {
    1 + WORD_CREDIT * words
}

// Return the lost credit when a use rules out a parameter. Once the
// remaining slots cannot cover the cost, skip the rest of the body.
fn record(body: &FunctionBody, args: &mut [Access], inst: &Instruction, v: Value) -> u32 {
    let Some((p, offset)) = parameter(body, v) else {
        return 0;
    };
    let arg = &mut args[p];
    if arg.bytes == 0 {
        return 0;
    }
    let bytes = match inst.op {
        Opcode::Index
            if v.index < body.parameter_count
                && inst.ops[0] == v
                && inst.ops[1].is(ValueKind::Integer) =>
        {
            return 0;
        }
        Opcode::Load => storage_bytes(inst.r#type),
        Opcode::Store if inst.ops[1] == v && inst.ops[0] != v => storage_bytes(inst.r#type),
        Opcode::CopyObject | Opcode::ZeroInit => inst.immediate as u64,
        _ => 0,
    };
    if bytes == 0
        || offset.saturating_add(bytes) > u64::from(arg.bytes)
        || inst.flags & IF_VOLATILE.0 != 0
    {
        let lost = word_credit(arg.bytes.div_ceil(8));
        arg.bytes = 0;
        lost
    } else {
        arg.words += bytes.div_ceil(8) as u32;
        0
    }
}

// Called only on a near miss. Bound the walk, allocate nothing and
// leave the actual promotion and alias checks to the existing passes.
#[inline(never)]
pub(super) fn covers(
    caller: &FunctionBody,
    call: &Instruction,
    body: &FunctionBody,
    needed: u32,
) -> bool {
    let args = &caller.operands[call.extra_first as usize..][..call.extra_count as usize];
    let mut access = [Access::default(); MAX_ARGUMENTS];
    let mut potential = 0;
    for (p, arg) in access
        .iter_mut()
        .enumerate()
        .take(body.parameter_count as usize)
    {
        arg.bytes = local_bytes(caller, args, p);
        if arg.bytes != 0 {
            potential += word_credit(arg.bytes.div_ceil(8));
        }
    }
    if potential < needed {
        return false;
    }
    let instructions = walk_extent(body);
    for &block in &body.layout {
        let mut i = body.blocks[block as usize].first;
        while let Some(inst) = linked(instructions, i) {
            if for_each_operand_const(body, inst, |v| {
                potential -= record(body, &mut access, inst, *v);
                if potential < needed { Err(()) } else { Ok(()) }
            })
            .is_err()
            {
                return false;
            }
            i = inst.next;
        }
    }
    let mut credit = 0;
    for arg in access {
        if arg.bytes != 0 && arg.words != 0 {
            credit += word_credit(arg.words.min(arg.bytes.div_ceil(8)));
        }
    }
    credit >= needed
}

// The definition of a value that an instruction computes.
fn definition(body: &FunctionBody, v: Value) -> Option<&Instruction> {
    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
        return None;
    }
    linked(&body.instructions, body.temps[v.index as usize].def)
}

// Whether the caller puts this argument together from parts, as it does for
// a small aggregate that travels in registers.
fn packed(caller: &FunctionBody, arg: Value) -> bool {
    definition(caller, arg).is_some_and(|or| {
        or.op == Opcode::Binary
            && or.sub == BinaryOp::Or.0
            && or.ops[..2].iter().any(|&part| {
                definition(caller, part).is_some_and(|shift| {
                    shift.op == Opcode::Binary
                        && shift.sub == BinaryOp::Shl.0
                        && shift.ops[1].is(ValueKind::Integer)
                })
            })
    })
}

// Whether an instruction does nothing but take a part out of an integer.
fn takes_part(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Convert => inst.sub == ConvertOp::Trunc.0 && convert_source_type(inst).is_integer(),
        Opcode::Binary => inst.sub == BinaryOp::UShr.0 && inst.ops[1].is(ValueKind::Integer),
        _ => false,
    }
}

// The parameter that `v` is a part of, taken out in at most four steps.
fn part_of(body: &FunctionBody, mut v: Value) -> Option<usize> {
    for _ in 0..4 {
        if v.is(ValueKind::Temp) && v.index < body.parameter_count {
            return Some(v.index as usize);
        }
        v = definition(body, v).filter(|def| takes_part(def))?.ops[0];
    }
    None
}

// Whether the instructions that take packed arguments apart, which go once
// both sides are in one body, make up for what the callee is over the limit.
#[inline(never)]
pub(super) fn covers_unpacking(
    caller: &FunctionBody,
    call: &Instruction,
    body: &FunctionBody,
    needed: u32,
) -> bool {
    let args = &caller.operands[call.extra_first as usize..][..call.extra_count as usize];
    let count = args.len().min(body.parameter_count as usize);
    let mut taken_apart = [false; MAX_ARGUMENTS];
    for (taken_apart, &arg) in taken_apart.iter_mut().zip(&args[..count]) {
        *taken_apart = packed(caller, arg);
    }
    if !taken_apart.contains(&true) {
        return false;
    }
    let instructions = walk_extent(body);
    let mut parts = 0;
    for &block in &body.layout {
        let mut i = body.blocks[block as usize].first;
        while let Some(inst) = linked(instructions, i) {
            let part = takes_part(inst)
                .then(|| part_of(body, inst.ops[0]))
                .flatten();
            if part.and_then(|p| taken_apart.get(p)) == Some(&true) {
                parts += 1;
                if parts >= needed {
                    return true;
                }
            }
            i = inst.next;
        }
    }
    false
}
