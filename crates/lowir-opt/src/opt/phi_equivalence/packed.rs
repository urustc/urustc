use super::*;

const MAX_CANDIDATE_EDGES: u32 = 32;
const MAX_SLICES: usize = 4;
const MAX_ROUNDS: usize = 6;

#[inline(always)]
fn packed_word_bits(ty: Type) -> Option<u32> {
    match ty.kind() {
        TypeKind::I16 | TypeKind::U16 => Some(16),
        TypeKind::I32 | TypeKind::U32 => Some(32),
        TypeKind::I64 => Some(64),
        _ => None,
    }
}

#[inline(always)]
fn slice_bits_of(ty: Type) -> Option<u32> {
    match ty.kind() {
        TypeKind::I8 | TypeKind::U8 => Some(8),
        TypeKind::I16 | TypeKind::U16 => Some(16),
        TypeKind::I32 | TypeKind::U32 => Some(32),
        _ => None,
    }
}

#[inline(always)]
fn default_slice_type(bits: u32) -> Type {
    match bits {
        8 => Type::scalar(TypeKind::U8),
        16 => Type::scalar(TypeKind::U16),
        _ => Type::scalar(TypeKind::U32),
    }
}

#[inline(always)]
fn mask_bits_of(mask: u64, width: u32) -> Option<u32> {
    match mask {
        0xff if width > 8 => Some(8),
        0xffff if width > 16 => Some(16),
        0xffff_ffff if width > 32 => Some(32),
        _ => None,
    }
}

fn producer_inst(body: &FunctionBody, v: Value) -> Option<&Instruction> {
    if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
        return None;
    }
    let def = body.temps.get(v.index as usize)?.def;
    body.instructions.get(def as usize)
}

fn possible_bits(body: &FunctionBody, v: Value, ty: Type, depth: u32) -> u64 {
    let width = super::super::lowir_types_h::integer_bits(ty.kind());
    if width == 0 || width > 64 {
        return u64::MAX;
    }
    let all = if width == 64 {
        u64::MAX
    } else {
        (1u64 << width) - 1
    };
    if v.is(ValueKind::Integer) {
        return body
            .literals
            .get(v.index as usize)
            .map_or(all, |l| l.low & all);
    }
    if depth >= 6 {
        return all;
    }
    let Some(def) = producer_inst(body, v) else {
        return all;
    };
    match def.op {
        Opcode::Const => {
            if def.ops[0].is(ValueKind::Integer) {
                body.literals
                    .get(def.ops[0].index as usize)
                    .map_or(all, |l| l.low & all)
            } else {
                all
            }
        }
        Opcode::Copy => {
            if def.ops[0].is(ValueKind::Integer) {
                body.literals
                    .get(def.ops[0].index as usize)
                    .map_or(all, |l| l.low & all)
            } else if def.ops[0].is(ValueKind::Temp)
                && let Some(t) = body.temps.get(def.ops[0].index as usize)
                && t.r#type.is_integer()
                && super::super::lowir_types_h::integer_bits(t.r#type.kind()) == width
            {
                possible_bits(body, def.ops[0], t.r#type, depth + 1) & all
            } else {
                all
            }
        }
        Opcode::Compare => 1,
        Opcode::Unary if UnaryOp(def.sub) == UnaryOp::Not => 1,
        Opcode::Convert if matches!(ConvertOp(def.sub), ConvertOp::ZExt | ConvertOp::Trunc) => {
            let src = convert_source_type(def);
            if src.is_integer() && src.kind() != TypeKind::I128 {
                possible_bits(body, def.ops[0], src, depth + 1) & all
            } else {
                all
            }
        }
        Opcode::Select if def.r#type == ty => {
            (possible_bits(body, def.ops[1], ty, depth + 1)
                | possible_bits(body, def.ops[2], ty, depth + 1))
                & all
        }
        Opcode::Binary if def.r#type == ty => match BinaryOp(def.sub) {
            BinaryOp::Or | BinaryOp::Xor => {
                (possible_bits(body, def.ops[0], ty, depth + 1)
                    | possible_bits(body, def.ops[1], ty, depth + 1))
                    & all
            }
            BinaryOp::And => {
                possible_bits(body, def.ops[0], ty, depth + 1)
                    & possible_bits(body, def.ops[1], ty, depth + 1)
                    & all
            }
            BinaryOp::Shl if def.ops[1].is(ValueKind::Integer) => {
                let s = body
                    .literals
                    .get(def.ops[1].index as usize)
                    .map_or(u64::MAX, |l| l.low);
                if s >= u64::from(width) {
                    0
                } else {
                    (possible_bits(body, def.ops[0], ty, depth + 1) << s) & all
                }
            }
            BinaryOp::UShr if def.ops[1].is(ValueKind::Integer) => {
                let s = body
                    .literals
                    .get(def.ops[1].index as usize)
                    .map_or(u64::MAX, |l| l.low);
                if s >= u64::from(width) {
                    0
                } else {
                    (possible_bits(body, def.ops[0], ty, depth + 1) >> s) & all
                }
            }
            _ => all,
        },
        _ => all,
    }
}

#[derive(Clone, Copy)]
enum SliceVal {
    Lit(u64),
    Temp(Value, Type),
    SelfPhi,
}

#[derive(Clone, Copy)]
struct SliceQuery {
    phi_result: TempId,
    orig_start: u32,
    bits: u32,
}

fn extract_slice(
    body: &FunctionBody,
    q: SliceQuery,
    v: Value,
    ty: Type,
    start: u32,
    depth: u32,
) -> Option<SliceVal> {
    let bits = q.bits;
    let width = super::super::lowir_types_h::integer_bits(ty.kind());
    if width == 0 || width > 64 || start + bits > width {
        return None;
    }
    let slice_mask = (1u64 << bits) - 1;
    if v.is(ValueKind::Integer) {
        let lit = body.literals.get(v.index as usize)?;
        return Some(SliceVal::Lit((lit.low >> start) & slice_mask));
    }
    if !v.is(ValueKind::Temp) {
        return None;
    }
    if v.index == q.phi_result {
        return (start == q.orig_start).then_some(SliceVal::SelfPhi);
    }
    if start == 0 && width == bits {
        let mut cur = v;
        let mut cur_ty = body.temps.get(cur.index as usize)?.r#type;
        if !cur_ty.is_integer() || super::super::lowir_types_h::integer_bits(cur_ty.kind()) != bits
        {
            return None;
        }
        for _ in 0..4 {
            let Some(def) = producer_inst(body, cur) else {
                break;
            };
            if def.op == Opcode::Const && def.ops[0].is(ValueKind::Integer) {
                let lit = body.literals.get(def.ops[0].index as usize)?;
                return Some(SliceVal::Lit(lit.low & slice_mask));
            }
            if def.op == Opcode::Copy && def.flags == 0 {
                if def.ops[0].is(ValueKind::Integer) {
                    let lit = body.literals.get(def.ops[0].index as usize)?;
                    return Some(SliceVal::Lit(lit.low & slice_mask));
                }
                if def.ops[0].is(ValueKind::Temp)
                    && let Some(t) = body.temps.get(def.ops[0].index as usize)
                    && t.r#type.is_integer()
                    && super::super::lowir_types_h::integer_bits(t.r#type.kind()) == bits
                {
                    if def.ops[0].index == q.phi_result {
                        return (q.orig_start == 0).then_some(SliceVal::SelfPhi);
                    }
                    cur = def.ops[0];
                    cur_ty = t.r#type;
                    continue;
                }
            }
            break;
        }
        return Some(SliceVal::Temp(cur, cur_ty));
    }
    if depth >= 8 {
        return None;
    }
    let def = producer_inst(body, v)?;
    match def.op {
        Opcode::Const if def.ops[0].is(ValueKind::Integer) => {
            let lit = body.literals.get(def.ops[0].index as usize)?;
            Some(SliceVal::Lit((lit.low >> start) & slice_mask))
        }
        Opcode::Copy if def.flags == 0 => {
            if def.ops[0].is(ValueKind::Integer) {
                let lit = body.literals.get(def.ops[0].index as usize)?;
                return Some(SliceVal::Lit((lit.low >> start) & slice_mask));
            }
            if def.ops[0].is(ValueKind::Temp)
                && let Some(t) = body.temps.get(def.ops[0].index as usize)
                && t.r#type.is_integer()
                && super::super::lowir_types_h::integer_bits(t.r#type.kind()) == width
            {
                extract_slice(body, q, def.ops[0], t.r#type, start, depth + 1)
            } else {
                None
            }
        }
        Opcode::Convert if ConvertOp(def.sub) == ConvertOp::ZExt => {
            let src_ty = convert_source_type(def);
            if !src_ty.is_integer() || src_ty.kind() == TypeKind::I128 {
                return None;
            }
            let src_bits = super::super::lowir_types_h::integer_bits(src_ty.kind());
            if start >= src_bits {
                Some(SliceVal::Lit(0))
            } else if start + bits <= src_bits {
                extract_slice(body, q, def.ops[0], src_ty, start, depth + 1)
            } else {
                None
            }
        }
        Opcode::Convert if ConvertOp(def.sub) == ConvertOp::Trunc => {
            let src_ty = convert_source_type(def);
            if !src_ty.is_integer() || src_ty.kind() == TypeKind::I128 {
                return None;
            }
            extract_slice(body, q, def.ops[0], src_ty, start, depth + 1)
        }
        Opcode::Binary if def.r#type == ty => match BinaryOp(def.sub) {
            BinaryOp::Or => {
                let mask = slice_mask << start;
                if possible_bits(body, def.ops[1], ty, 0) & mask == 0 {
                    extract_slice(body, q, def.ops[0], ty, start, depth + 1)
                } else if possible_bits(body, def.ops[0], ty, 0) & mask == 0 {
                    extract_slice(body, q, def.ops[1], ty, start, depth + 1)
                } else {
                    None
                }
            }
            BinaryOp::Shl if def.ops[1].is(ValueKind::Integer) => {
                let s = body.literals.get(def.ops[1].index as usize)?.low;
                if s >= u64::from(start + bits) {
                    Some(SliceVal::Lit(0))
                } else if s <= u64::from(start) {
                    extract_slice(body, q, def.ops[0], ty, start - s as u32, depth + 1)
                } else {
                    None
                }
            }
            BinaryOp::UShr if def.ops[1].is(ValueKind::Integer) => {
                let s = body.literals.get(def.ops[1].index as usize)?.low;
                if s >= u64::from(width) || u64::from(start) + s >= u64::from(width) {
                    Some(SliceVal::Lit(0))
                } else if u64::from(start + bits) + s <= u64::from(width) {
                    extract_slice(body, q, def.ops[0], ty, start + s as u32, depth + 1)
                } else {
                    None
                }
            }
            BinaryOp::And if def.ops[1].is(ValueKind::Integer) => {
                let m = body.literals.get(def.ops[1].index as usize)?.low;
                let mask = slice_mask << start;
                if (m & mask) == 0 {
                    Some(SliceVal::Lit(0))
                } else if (m & mask) == mask {
                    extract_slice(body, q, def.ops[0], ty, start, depth + 1)
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum UseKind {
    Trunc(Type),
    ZExt,
}

#[derive(Clone, Copy)]
struct UseRecord {
    id: InstId,
    kind: UseKind,
    bits: u32,
}

#[derive(Clone, Copy)]
struct Rewrite {
    id: InstId,
    kind: UseKind,
    slice_idx: usize,
}

struct Candidate {
    phi_id: InstId,
    block: BlockId,
    result: TempId,
    ty: Type,
    width: u32,
    disqualified: bool,
    direct_uses: Vec<UseRecord>,
}

struct ShiftUse {
    id: InstId,
    result: TempId,
    shift: u32,
    cand_idx: usize,
    non_narrow: bool,
    consumers: Vec<UseRecord>,
}

// A join of literals alone is packed too: a result returned in a word is a
// literal on every path of the callee, and the caller reads one field of it.
fn has_packed_incoming(body: &FunctionBody, phi: &Instruction, width: u32) -> bool {
    let first = phi.extra_first as usize;
    let count = (phi.extra_count & !1) as usize;
    let Some(row) = body.operands.get(first..first + count) else {
        return false;
    };
    let mut saw_packed = false;
    let mut literals = true;
    for pair in row.as_chunks::<2>().0 {
        let v = pair[1];
        if v.is(ValueKind::Integer) {
            continue;
        }
        literals = false;
        if !v.is(ValueKind::Temp) {
            return false;
        }
        if v.index == phi.result {
            continue;
        }
        if let Some(def) = producer_inst(body, v) {
            let packed = match def.op {
                Opcode::Binary if def.r#type == phi.r#type => {
                    BinaryOp(def.sub) == BinaryOp::Or
                        || (BinaryOp(def.sub) == BinaryOp::Shl && def.ops[1].is(ValueKind::Integer))
                }
                Opcode::Convert if ConvertOp(def.sub) == ConvertOp::ZExt => {
                    let src = convert_source_type(def);
                    src.is_integer()
                        && src.kind() != TypeKind::I128
                        && super::super::lowir_types_h::integer_bits(src.kind()) < width
                }
                _ => false,
            };
            saw_packed = saw_packed || packed;
        }
    }
    saw_packed || literals
}

// An instruction that can read a part of its first operand.
fn narrows(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Convert => ConvertOp(inst.sub) == ConvertOp::Trunc,
        Opcode::Binary => matches!(BinaryOp(inst.sub), BinaryOp::And | BinaryOp::UShr),
        _ => false,
    }
}

// Rule out the phis that no instruction reads a part of, and count the others.
// Few bodies have one, so ask that before looking at any other use.
fn narrowed_candidates(
    body: &FunctionBody,
    cands: &mut [Candidate],
    cand_of: &mut Vec<u32>,
) -> Result<usize, BadAlloc> {
    let mut open = 0;
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            i = inst.next;
            if !narrows(inst)
                || !producer_inst(body, inst.ops[0]).is_some_and(|def| def.op == Opcode::Phi)
            {
                continue;
            }
            if cand_of.is_empty() {
                vector::assign(cand_of, body.temps.len(), kNoId)?;
                for (ci, cand) in cands.iter_mut().enumerate() {
                    cand_of[cand.result as usize] = ci as u32;
                    cand.disqualified = true;
                }
            }
            if let Some(cand) = cands.get_mut(cand_of[inst.ops[0].index as usize] as usize)
                && cand.disqualified
            {
                cand.disqualified = false;
                open += 1;
            }
        }
    }
    Ok(open)
}

fn classify_packed_uses(
    body: &FunctionBody,
    cands: &mut [Candidate],
    shifts: &mut Vec<ShiftUse>,
) -> Result<bool, BadAlloc> {
    let mut cand_of = Vec::new();
    // Candidates no use has ruled out yet.
    let mut open = narrowed_candidates(body, cands, &mut cand_of)?;
    if open == 0 {
        return Ok(false);
    }
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let mut classify = |v: Value| -> Result<(), BadAlloc> {
                if !v.is(ValueKind::Temp) {
                    return Ok(());
                }
                let ci = cand_of[v.index as usize];
                if ci == kNoId {
                    return Ok(());
                }
                let ci = ci as usize;
                if i == cands[ci].phi_id || cands[ci].disqualified {
                    return Ok(());
                }
                let width = cands[ci].width;
                let phi_ty = cands[ci].ty;
                if inst.op == Opcode::Convert
                    && ConvertOp(inst.sub) == ConvertOp::Trunc
                    && inst.ops[0] == v
                    && let Some(bits) = slice_bits_of(inst.r#type)
                    && bits < width
                {
                    vector::push(
                        &mut cands[ci].direct_uses,
                        UseRecord {
                            id: i,
                            kind: UseKind::Trunc(inst.r#type),
                            bits,
                        },
                    )?;
                } else if inst.op == Opcode::Binary
                    && BinaryOp(inst.sub) == BinaryOp::And
                    && inst.r#type == phi_ty
                    && inst.ops[0] == v
                    && inst.ops[1].is(ValueKind::Integer)
                    && let Some(lit) = body.literals.get(inst.ops[1].index as usize)
                    && let Some(bits) = mask_bits_of(lit.low, width)
                {
                    vector::push(
                        &mut cands[ci].direct_uses,
                        UseRecord {
                            id: i,
                            kind: UseKind::ZExt,
                            bits,
                        },
                    )?;
                } else if inst.op == Opcode::Binary
                    && BinaryOp(inst.sub) == BinaryOp::UShr
                    && inst.r#type == phi_ty
                    && inst.ops[0] == v
                    && inst.ops[1].is(ValueKind::Integer)
                    && inst.result != kNoId
                    && let Some(lit) = body.literals.get(inst.ops[1].index as usize)
                    && lit.low > 0
                    && lit.low < u64::from(width)
                {
                    vector::push(
                        shifts,
                        ShiftUse {
                            id: i,
                            result: inst.result,
                            shift: lit.low as u32,
                            cand_idx: ci,
                            non_narrow: false,
                            consumers: Vec::new(),
                        },
                    )?;
                } else {
                    cands[ci].disqualified = true;
                    open -= 1;
                }
                Ok(())
            };
            for v in inst.ops {
                classify(v)?;
            }
            if inst.extra_count != 0 {
                let first = inst.extra_first as usize;
                let end = first + inst.extra_count as usize;
                if inst.op == Opcode::Phi {
                    let mut k = first + 1;
                    while k < end {
                        classify(body.operands[k])?;
                        k += 2;
                    }
                } else if matches!(inst.op, Opcode::Call | Opcode::Asm) {
                    for k in first..end {
                        classify(body.operands[k])?;
                    }
                }
            }
            if open == 0 {
                // Nothing is left to split, whatever the rest reads.
                return Ok(false);
            }
            i = inst.next;
        }
    }

    if !shifts.is_empty() {
        let mut shift_of = Vec::new();
        vector::assign(&mut shift_of, body.temps.len(), kNoId)?;
        let mut active_shifts = false;
        for (si, sh) in shifts.iter().enumerate() {
            if !cands[sh.cand_idx].disqualified {
                shift_of[sh.result as usize] = si as u32;
                active_shifts = true;
            }
        }
        if active_shifts {
            for &b in &body.layout {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    let mut check_consumer = |v: Value| -> Result<(), BadAlloc> {
                        if !v.is(ValueKind::Temp) {
                            return Ok(());
                        }
                        let si = shift_of[v.index as usize];
                        if si == kNoId {
                            return Ok(());
                        }
                        let si = si as usize;
                        let ci = shifts[si].cand_idx;
                        if cands[ci].disqualified || shifts[si].non_narrow {
                            return Ok(());
                        }
                        let width = cands[ci].width;
                        let phi_ty = cands[ci].ty;
                        let shift = shifts[si].shift;
                        if inst.op == Opcode::Convert
                            && ConvertOp(inst.sub) == ConvertOp::Trunc
                            && inst.ops[0] == v
                            && let Some(bits) = slice_bits_of(inst.r#type)
                            && shift + bits <= width
                        {
                            vector::push(
                                &mut shifts[si].consumers,
                                UseRecord {
                                    id: i,
                                    kind: UseKind::Trunc(inst.r#type),
                                    bits,
                                },
                            )?;
                        } else if inst.op == Opcode::Binary
                            && BinaryOp(inst.sub) == BinaryOp::And
                            && inst.r#type == phi_ty
                            && inst.ops[0] == v
                            && inst.ops[1].is(ValueKind::Integer)
                            && let Some(lit) = body.literals.get(inst.ops[1].index as usize)
                            && let Some(bits) = mask_bits_of(lit.low, width)
                            && shift + bits <= width
                        {
                            vector::push(
                                &mut shifts[si].consumers,
                                UseRecord {
                                    id: i,
                                    kind: UseKind::ZExt,
                                    bits,
                                },
                            )?;
                        } else {
                            shifts[si].non_narrow = true;
                        }
                        Ok(())
                    };
                    for v in inst.ops {
                        check_consumer(v)?;
                    }
                    if inst.extra_count != 0 {
                        let first = inst.extra_first as usize;
                        let end = first + inst.extra_count as usize;
                        if inst.op == Opcode::Phi {
                            let mut k = first + 1;
                            while k < end {
                                check_consumer(body.operands[k])?;
                                k += 2;
                            }
                        } else if matches!(inst.op, Opcode::Call | Opcode::Asm) {
                            for k in first..end {
                                check_consumer(body.operands[k])?;
                            }
                        }
                    }
                    i = inst.next;
                }
            }
        }
    }

    Ok(true)
}
fn packed_candidates(body: &FunctionBody) -> Result<Vec<Candidate>, BadAlloc> {
    let mut cands: Vec<Candidate> = Vec::new();
    for &b in &body.layout {
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if inst.op != Opcode::Phi {
                break;
            }
            if inst.result != kNoId
                && inst.extra_count >= 4
                && inst.extra_count <= MAX_CANDIDATE_EDGES
                && let Some(width) = packed_word_bits(inst.r#type)
                && has_packed_incoming(body, inst, width)
            {
                vector::push(
                    &mut cands,
                    Candidate {
                        phi_id: i,
                        block: b,
                        result: inst.result,
                        ty: inst.r#type,
                        width,
                        disqualified: false,
                        direct_uses: Vec::new(),
                    },
                )?;
            }
            i = inst.next;
        }
    }

    Ok(cands)
}
fn rewrite_packed_phis(
    body: &mut FunctionBody,
    cands: &[Candidate],
    shifts: &[ShiftUse],
) -> Result<bool, BadAlloc> {
    let mut changed = false;
    let mut rewrites: Vec<Rewrite> = Vec::new();
    let mut pairs: Vec<Value> = Vec::new();
    for (ci, cand) in cands.iter().enumerate() {
        if cand.disqualified {
            continue;
        }
        rewrites.clear();
        let mut slices = [(0u32, 0u32); MAX_SLICES];
        let mut preferred_ty = [Type::scalar(TypeKind::Void); MAX_SLICES];
        let mut slice_count = 0usize;
        let mut ok = true;

        let mut add_slice = |start: u32, bits: u32, kind: UseKind| -> Option<usize> {
            for (idx, &(s, b)) in slices[..slice_count].iter().enumerate() {
                if s == start && b == bits {
                    if preferred_ty[idx].kind() == TypeKind::Void
                        && let UseKind::Trunc(t) = kind
                    {
                        preferred_ty[idx] = t;
                    }
                    return Some(idx);
                }
            }
            if slice_count == MAX_SLICES {
                return None;
            }
            let idx = slice_count;
            slices[idx] = (start, bits);
            if let UseKind::Trunc(t) = kind {
                preferred_ty[idx] = t;
            }
            slice_count += 1;
            Some(idx)
        };

        for &u in &cand.direct_uses {
            let Some(slice_idx) = add_slice(0, u.bits, u.kind) else {
                ok = false;
                break;
            };
            vector::push(
                &mut rewrites,
                Rewrite {
                    id: u.id,
                    kind: u.kind,
                    slice_idx,
                },
            )?;
        }
        if ok {
            for sh in shifts {
                if sh.cand_idx != ci {
                    continue;
                }
                if !sh.non_narrow {
                    for &u in &sh.consumers {
                        let Some(slice_idx) = add_slice(sh.shift, u.bits, u.kind) else {
                            ok = false;
                            break;
                        };
                        vector::push(
                            &mut rewrites,
                            Rewrite {
                                id: u.id,
                                kind: u.kind,
                                slice_idx,
                            },
                        )?;
                    }
                } else {
                    let rem = cand.width - sh.shift;
                    if !matches!(rem, 8 | 16 | 32) {
                        ok = false;
                        break;
                    }
                    let Some(slice_idx) = add_slice(sh.shift, rem, UseKind::ZExt) else {
                        ok = false;
                        break;
                    };
                    vector::push(
                        &mut rewrites,
                        Rewrite {
                            id: sh.id,
                            kind: UseKind::ZExt,
                            slice_idx,
                        },
                    )?;
                }
                if !ok {
                    break;
                }
            }
        }
        if !ok || rewrites.is_empty() || slice_count == 0 {
            continue;
        }

        let phi = body.instructions[cand.phi_id as usize];
        let edge_count = (phi.extra_count / 2) as usize;
        let mut arm_vals = [[SliceVal::Lit(0); (MAX_CANDIDATE_EDGES / 2) as usize]; MAX_SLICES];
        let mut slice_tys = [Type::scalar(TypeKind::Void); MAX_SLICES];
        let mut const_vals = [None::<u64>; MAX_SLICES];

        for s in 0..slice_count {
            let (start, bits) = slices[s];
            let mut inferred_ty: Option<Type> = None;
            let mut first_lit: Option<u64> = None;
            let mut all_same_lit = true;
            let query = SliceQuery {
                phi_result: cand.result,
                orig_start: start,
                bits,
            };
            for (e, slot) in arm_vals[s].iter_mut().enumerate().take(edge_count) {
                let arm_v = body.operands[phi.extra_first as usize + 2 * e + 1];
                let Some(sv) = extract_slice(body, query, arm_v, cand.ty, start, 0) else {
                    ok = false;
                    break;
                };
                match sv {
                    SliceVal::Lit(c) => {
                        if let Some(prev) = first_lit {
                            if prev != c {
                                all_same_lit = false;
                            }
                        } else {
                            first_lit = Some(c);
                        }
                    }
                    SliceVal::Temp(_, t) => {
                        all_same_lit = false;
                        if let Some(prev_t) = inferred_ty {
                            if prev_t != t {
                                ok = false;
                                break;
                            }
                        } else {
                            inferred_ty = Some(t);
                        }
                    }
                    SliceVal::SelfPhi => {}
                }
                *slot = sv;
            }
            if !ok {
                break;
            }
            slice_tys[s] = if let Some(t) = inferred_ty {
                t
            } else if preferred_ty[s].kind() != TypeKind::Void {
                preferred_ty[s]
            } else {
                default_slice_type(bits)
            };
            if all_same_lit && let Some(c) = first_lit {
                const_vals[s] = Some(c);
            }
        }
        if !ok {
            continue;
        }

        let mut slice_temps = [kNoId; MAX_SLICES];
        for s in 0..slice_count {
            if const_vals[s].is_some() {
                continue;
            }
            let st = slice_tys[s];
            let mut new_phi = make_instruction(Opcode::Phi, st);
            new_phi.location = phi.location;
            let new_id = append_instruction(body, new_phi)?;
            let new_res = append_temp(body, st, new_id)?;
            pairs.clear();
            for (e, &arm) in arm_vals[s].iter().enumerate().take(edge_count) {
                let pred = body.operands[phi.extra_first as usize + 2 * e];
                let val = match arm {
                    SliceVal::Lit(c) => {
                        integer_value(body, normalize_integer(st, Literal { low: c, high: 0 }))?
                    }
                    SliceVal::Temp(v, _) => v,
                    SliceVal::SelfPhi => Value::temp(new_res),
                };
                vector::push(&mut pairs, pred)?;
                vector::push(&mut pairs, val)?;
            }
            let first = append_operands(body, &pairs, pairs.len() as u32)?;
            {
                let inst_mut = &mut body.instructions[new_id as usize];
                inst_mut.result = new_res;
                inst_mut.extra_first = first;
                inst_mut.extra_count = pairs.len() as u32;
            }
            insert_after(body, cand.block, kNoId, new_id);
            slice_temps[s] = new_res;
        }

        for rw in &rewrites {
            let old = body.instructions[rw.id as usize];
            let s = rw.slice_idx;
            let mut replacement = match rw.kind {
                UseKind::Trunc(dst_ty) => {
                    if let Some(c) = const_vals[s] {
                        let mut inst = make_instruction(Opcode::Const, dst_ty);
                        inst.ops[0] = integer_value(
                            body,
                            normalize_integer(dst_ty, Literal { low: c, high: 0 }),
                        )?;
                        inst
                    } else {
                        let mut inst = make_instruction(Opcode::Copy, dst_ty);
                        inst.ops[0] = Value::temp(slice_temps[s]);
                        inst
                    }
                }
                UseKind::ZExt => {
                    if let Some(c) = const_vals[s] {
                        let mut inst = make_instruction(Opcode::Const, cand.ty);
                        inst.ops[0] = integer_value(
                            body,
                            normalize_integer(cand.ty, Literal { low: c, high: 0 }),
                        )?;
                        inst
                    } else {
                        let mut inst = make_instruction(Opcode::Convert, cand.ty);
                        inst.sub = ConvertOp::ZExt.0;
                        inst.ops[0] = Value::temp(slice_temps[s]);
                        set_convert_source_type(&mut inst, slice_tys[s]);
                        inst
                    }
                }
            };
            replacement.result = old.result;
            replacement.next = old.next;
            replacement.location = old.location;
            body.instructions[rw.id as usize] = replacement;
        }
        changed = true;
    }

    Ok(changed)
}
fn split_packed_phis_round(body: &mut FunctionBody) -> Result<bool, BadAlloc> {
    let mut cands = packed_candidates(body)?;
    if cands.is_empty() {
        return Ok(false);
    }
    let mut shifts = Vec::new();
    if !classify_packed_uses(body, &mut cands, &mut shifts)? {
        return Ok(false);
    }

    rewrite_packed_phis(body, &cands, &shifts)
}

pub fn split_packed_phis(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    if context.level < 3 || context.body.layout.len() <= 1 {
        return Ok(false);
    }
    let mut changed = false;
    for _ in 0..MAX_ROUNDS {
        if !split_packed_phis_round(&mut context.body)? {
            break;
        }
        changed = true;
    }
    if changed {
        context.invalidate_uses();
        context.invalidate_block_of();
    }
    Ok(changed)
}
