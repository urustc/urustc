use super::function_ir_h::*;
use super::loops_h::*;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::{FunctionBody, Program};
use super::lowir_types_h::*;
use crate::compat::{BadAlloc, vector};

pub use super::function_ir_cpp::{find_loops, in_loop};

pub fn locate(body: &FunctionBody, v: Value) -> Located {
    locate_offset(body, v, false)
}

// A variable subscript can still be a common base for two field
// addresses. Stop there when comparing offsets for a trip count.
// Alias analysis needs the underlying object and uses locate instead.
pub(crate) fn locate_offset(body: &FunctionBody, mut v: Value, relative: bool) -> Located {
    let mut out = Located {
        root: Value::none(),
        offset: 0,
        known: true,
    };
    for _step in 0..8 {
        if !v.is(ValueKind::Temp)
            || v.index < body.parameter_count
            || body.temps[v.index as usize].def == kNoId
        {
            break;
        }
        let def = &body.instructions[body.temps[v.index as usize].def as usize];
        if def.op == Opcode::Addr || (def.op == Opcode::Copy && def.r#type.is_pointer()) {
            v = def.ops[0];
        } else if def.op == Opcode::Index {
            if def.ops[1].is(ValueKind::Integer) {
                out.offset = out.offset.wrapping_add(
                    (body.literals[def.ops[1].index as usize].low as i64)
                        .wrapping_mul(storage_bytes(def.r#type) as i64),
                );
            } else if relative {
                break;
            } else {
                out.known = false;
            }
            v = def.ops[0];
        } else {
            break;
        }
    }
    out.root = v;
    out
}

// The open phi list is deliberately not popped: revisiting a phi adds no root.
fn stays_in_object(
    body: &FunctionBody,
    mut v: Value,
    open: &mut Vec<TempId>,
    budget: &mut u32,
    object: &mut Value,
) -> Result<bool, BadAlloc> {
    loop {
        if v.is(ValueKind::Slot) || v.is(ValueKind::Symbol) {
            if object.is(ValueKind::None) {
                *object = v;
            }
            return Ok(*object == v);
        }
        if !v.is(ValueKind::Temp)
            || v.index < body.parameter_count
            || body.temps[v.index as usize].def == kNoId
            || *budget == 0
        {
            return Ok(false);
        }
        *budget -= 1;
        let def = &body.instructions[body.temps[v.index as usize].def as usize];
        if def.op == Opcode::Addr
            || (def.op == Opcode::Copy && def.r#type.is_pointer())
            || def.op == Opcode::Index
        {
            v = def.ops[0];
            continue;
        }
        if def.op != Opcode::Phi {
            return Ok(false);
        }
        if open.contains(&v.index) {
            return Ok(true);
        }
        crate::compat::cpp_try!(vector::push(open, v.index));
        let mut k = 0;
        while k < def.extra_count {
            if !crate::compat::cpp_try!(stays_in_object(
                body,
                body.operands[(def.extra_first + k + 1) as usize],
                open,
                budget,
                object
            )) {
                return Ok(false);
            }
            k += 2;
        }
        return Ok(true);
    }
}

pub fn address_object(body: &FunctionBody, v: Value) -> Result<Value, BadAlloc> {
    let mut open = Vec::new();
    let mut budget = 24;
    let mut object = Value::none();
    let stays = stays_in_object(body, v, &mut open, &mut budget, &mut object);
    Ok(if crate::compat::cpp_try!(stays) {
        object
    } else {
        Value::none()
    })
}

pub fn rare_float_path(body: &FunctionBody, cfg: &Cfg, b: BlockId) -> bool {
    if cfg.pred_count(b) != 1 {
        return false;
    }
    let branch = &body.instructions[body.blocks
        [cfg.pred.targets()[cfg.pred.offsets()[b as usize] as usize] as usize]
        .last as usize];
    if branch.op != Opcode::Branch || !branch.ops[0].is(ValueKind::Temp) || branch.ops[1].index != b
    {
        return false;
    }
    let def = body.temps[branch.ops[0].index as usize].def;
    if def == kNoId {
        return false;
    }
    let test = &body.instructions[def as usize];
    if test.op != Opcode::Compare || !test.r#type.is_float() {
        return false;
    }
    let pred = ComparePredicate(test.sub);
    (pred == ComparePredicate::Ne && test.ops[0] == test.ops[1])
        || (pred == ComparePredicate::Lt
            && test.ops[1].is(ValueKind::Float)
            && body.literals[test.ops[1].index as usize].low == 0)
}
fn common_factor(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}
const kMultipleSteps: u32 = 32;
fn bounded_factor(body: &FunctionBody, v: Value) -> bool {
    if !v.is(ValueKind::Temp) || body.temps[v.index as usize].def == kNoId {
        return false;
    }
    let def = &body.instructions[body.temps[v.index as usize].def as usize];
    def.op == Opcode::Convert
        && (ConvertOp(def.sub) == ConvertOp::SExt || ConvertOp(def.sub) == ConvertOp::ZExt)
        && storage_bytes(convert_source_type(def)) <= 4
}
fn multiple_of(
    body: &FunctionBody,
    v: Value,
    open: &mut Vec<TempId>,
    steps: &mut u32,
) -> Result<u64, BadAlloc> {
    if v.is(ValueKind::Integer) {
        let low = body.literals[v.index as usize].low;
        return Ok(if low >> 63 != 0 {
            (!low).wrapping_add(1)
        } else {
            low
        });
    }
    if !v.is(ValueKind::Temp) || body.temps[v.index as usize].def == kNoId {
        return Ok(1);
    }
    *steps = steps.wrapping_add(1);
    if *steps > kMultipleSteps {
        return Ok(1);
    }
    let r#type = body.temps[v.index as usize].r#type;
    if r#type.kind() != TypeKind::I64 {
        return Ok(1);
    }
    let def = &body.instructions[body.temps[v.index as usize].def as usize];
    if def.op == Opcode::Copy {
        return multiple_of(body, def.ops[0], open, steps);
    }
    if def.op == Opcode::Phi {
        for &seen in open.iter() {
            if seen == v.index {
                return Ok(0);
            }
        }
        crate::compat::cpp_try!(vector::push(open, v.index));
        let mut factor = 0;
        let mut k = 0u32;
        while k < def.extra_count && factor != 1 {
            factor = common_factor(
                factor,
                crate::compat::cpp_try!(multiple_of(
                    body,
                    body.operands[def.extra_first.wrapping_add(k).wrapping_add(1) as usize],
                    open,
                    steps,
                )),
            );
            k = k.wrapping_add(2);
        }
        open.pop();
        return Ok(factor);
    }
    if def.op != Opcode::Binary {
        return Ok(1);
    }
    let op = BinaryOp(def.sub);
    if op == BinaryOp::Add || op == BinaryOp::Sub {
        crate::compat::cpp_try!(vector::push(open, v.index));
        let left = crate::compat::cpp_try!(multiple_of(body, def.ops[0], open, steps));
        let factor = if left == 1 {
            1
        } else {
            common_factor(
                left,
                crate::compat::cpp_try!(multiple_of(body, def.ops[1], open, steps)),
            )
        };
        open.pop();
        return Ok(factor);
    }
    if op != BinaryOp::Mul {
        return Ok(1);
    }
    let literal_first = def.ops[0].is(ValueKind::Integer);
    let literal = def.ops[if literal_first { 0 } else { 1 }];
    let factor = def.ops[if literal_first { 1 } else { 0 }];
    if !literal.is(ValueKind::Integer) {
        return Ok(1);
    }
    let scale = body.literals[literal.index as usize].low;
    if scale == 0 || scale >= 1u64 << 31 {
        return Ok(1);
    }
    Ok(
        if def.flags & IF_NO_WRAP.0 != 0 || bounded_factor(body, factor) {
            scale
        } else {
            scale & (!scale).wrapping_add(1)
        },
    )
}
pub fn strided_address(body: &FunctionBody, mut v: Value) -> Result<Strided, BadAlloc> {
    let mut out = Strided::default();
    let mut open = Vec::new();
    let mut steps = 0u32;
    for _step in 0..8 {
        if !v.is(ValueKind::Temp)
            || v.index < body.parameter_count
            || body.temps[v.index as usize].def == kNoId
        {
            break;
        }
        let def = &body.instructions[body.temps[v.index as usize].def as usize];
        if def.op == Opcode::Addr || (def.op == Opcode::Copy && def.r#type.is_pointer()) {
            v = def.ops[0];
        } else if def.op == Opcode::Index {
            let size = storage_bytes(def.r#type);
            if def.ops[1].is(ValueKind::Integer) {
                out.offset = out.offset.wrapping_add(
                    body.literals[def.ops[1].index as usize]
                        .low
                        .wrapping_mul(size) as i64,
                );
            } else {
                out.stride = common_factor(
                    out.stride,
                    crate::compat::cpp_try!(multiple_of(body, def.ops[1], &mut open, &mut steps,))
                        .wrapping_mul(size),
                );
            }
            v = def.ops[0];
        } else if def.op == Opcode::Phi && def.extra_count == 4 {
            let first = body.operands[def.extra_first.wrapping_add(1) as usize];
            let second = body.operands[def.extra_first.wrapping_add(3) as usize];
            let steps = |x: Value| {
                if !x.is(ValueKind::Temp) || body.temps[x.index as usize].def == kNoId {
                    return false;
                }
                let step_def = &body.instructions[body.temps[x.index as usize].def as usize];
                step_def.op == Opcode::Index
                    && step_def.ops[0] == v
                    && step_def.ops[1].is(ValueKind::Integer)
            };
            let first_steps = steps(first);
            if !first_steps && !steps(second) {
                break;
            }
            let step_def = &body.instructions
                [body.temps[if first_steps { first } else { second }.index as usize].def as usize];
            let size = storage_bytes(step_def.r#type)
                .wrapping_mul(body.literals[step_def.ops[1].index as usize].low);
            out.stride = common_factor(
                out.stride,
                if size >> 63 != 0 {
                    (!size).wrapping_add(1)
                } else {
                    size
                },
            );
            v = if first_steps { second } else { first };
        } else {
            break;
        }
    }
    out.base = v;
    Ok(out)
}
pub fn strided_apart(a: &Strided, a_bytes: u64, b: &Strided, b_bytes: u64) -> bool {
    if a.base != b.base || a.base.is(ValueKind::None) {
        return false;
    }
    let stride = common_factor(a.stride, b.stride);
    if stride <= 1 || a_bytes.wrapping_add(b_bytes) > stride {
        return false;
    }
    let modulus = stride as i64;
    let from = (b
        .offset
        .wrapping_sub(a.offset)
        .wrapping_rem(modulus)
        .wrapping_add(modulus))
    .wrapping_rem(modulus) as u64;
    from >= a_bytes && from.wrapping_add(b_bytes) <= stride
}
pub fn locate_steps(body: &FunctionBody, mut v: Value) -> Located {
    let mut out = Located {
        root: Value::none(),
        offset: 0,
        known: true,
    };
    for _step in 0..8 {
        if !v.is(ValueKind::Temp)
            || v.index < body.parameter_count
            || body.temps[v.index as usize].def == kNoId
        {
            break;
        }
        let def = &body.instructions[body.temps[v.index as usize].def as usize];
        if def.op == Opcode::Addr || (def.op == Opcode::Copy && def.r#type.is_pointer()) {
            v = def.ops[0];
        } else if def.op == Opcode::Index && def.ops[1].is(ValueKind::Integer) {
            out.offset = out.offset.wrapping_add(
                (body.literals[def.ops[1].index as usize].low as i64)
                    .wrapping_mul(storage_bytes(def.r#type) as i64),
            );
            v = def.ops[0];
        } else {
            break;
        }
    }
    out.root = v;
    out
}
fn merge_side_values(
    body: &mut FunctionBody,
    forest: &LoopForest,
    r#loop: u32,
    through: BlockId,
    back: bool,
) -> Result<(), BadAlloc> {
    let header = forest.loops[r#loop as usize].header;
    let mut at = kNoId;
    let mut i = body.blocks[header as usize].first;
    while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
        let phi = body.instructions[i as usize];
        let mut kept = Vec::new();
        let mut moved = Vec::new();
        let mut same = true;
        let mut k = 0u32;
        while k < phi.extra_count {
            let from = body.operands[phi.extra_first.wrapping_add(k) as usize];
            let value = body.operands[phi.extra_first.wrapping_add(k).wrapping_add(1) as usize];
            let is_kept = in_loop(forest, r#loop, from.index) != back;
            let side = if is_kept { &mut kept } else { &mut moved };
            crate::compat::cpp_try!(vector::push(side, from));
            crate::compat::cpp_try!(vector::push(side, value));
            same = same && (is_kept || value == moved[1]);
            k = k.wrapping_add(2);
        }
        let mut merged = moved[1];
        if !same {
            let mut values = make_instruction(Opcode::Phi, phi.r#type);
            values.extra_first =
                crate::compat::cpp_try!(append_operands(body, &moved, moved.len() as u32,));
            values.extra_count = moved.len() as u32;
            let id = crate::compat::cpp_try!(append_instruction(body, values));
            let result = crate::compat::cpp_try!(append_temp(body, phi.r#type, id));
            body.instructions[id as usize].result = result;
            insert_after(body, through, at, id);
            at = id;
            merged = Value::temp(result);
        }
        crate::compat::cpp_try!(vector::push(&mut kept, Value::block(through)));
        crate::compat::cpp_try!(vector::push(&mut kept, merged));
        let first = crate::compat::cpp_try!(append_operands(body, &kept, kept.len() as u32,));
        body.instructions[i as usize].extra_first = first;
        body.instructions[i as usize].extra_count = kept.len() as u32;
        i = body.instructions[i as usize].next;
    }
    Ok(())
}
pub fn make_loop_preheader(
    body: &mut FunctionBody,
    cfg: &Cfg,
    forest: &LoopForest,
    r#loop: u32,
) -> Result<bool, BadAlloc> {
    let l = &forest.loops[r#loop as usize];
    let mut entries = Vec::new();
    for k in
        cfg.pred.offsets()[l.header as usize]..cfg.pred.offsets()[l.header.wrapping_add(1) as usize]
    {
        let p = cfg.pred.targets()[k as usize];
        if in_loop(forest, r#loop, p) || entries.iter().position(|&value| value == p).is_some() {
            continue;
        }
        if cfg.flags[p as usize] & BF_HANDLER != 0 {
            return Ok(false);
        }
        crate::compat::cpp_try!(vector::push(&mut entries, p));
    }
    if entries.is_empty() {
        return Ok(false);
    }
    let pre = crate::compat::cpp_try!(append_block(body, BlockKind::LoopPreheader));
    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
    jump.ops[0] = Value::block(l.header);
    let id = crate::compat::cpp_try!(append_instruction(body, jump));
    insert_after(body, pre, kNoId, id);
    let mut layout = Vec::new();
    for &b in &body.layout {
        if b == l.header {
            crate::compat::cpp_try!(vector::push(&mut layout, pre));
        }
        crate::compat::cpp_try!(vector::push(&mut layout, b));
    }
    std::mem::swap(&mut body.layout, &mut layout);
    for &entry in &entries {
        let last = body.blocks[entry as usize].last;
        redirect_successors(body, last, l.header, pre);
    }
    if entries.len() == 1 {
        rename_phi_incoming(body, l.header, entries[0], pre);
        return Ok(true);
    }
    crate::compat::cpp_try!(merge_side_values(body, forest, r#loop, pre, false));
    Ok(true)
}
pub fn make_loop_latch(
    body: &mut FunctionBody,
    cfg: &Cfg,
    forest: &LoopForest,
    r#loop: u32,
) -> Result<bool, BadAlloc> {
    let l = &forest.loops[r#loop as usize];
    if l.latches.len() < 2 {
        return Ok(false);
    }
    for &b in &l.latches {
        if cfg.flags[b as usize] & BF_HANDLER != 0 {
            return Ok(false);
        }
    }
    let latch = crate::compat::cpp_try!(append_block(body, BlockKind::Split));
    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
    jump.ops[0] = Value::block(l.header);
    let id = crate::compat::cpp_try!(append_instruction(body, jump));
    insert_after(body, latch, kNoId, id);
    let mut last = 0;
    for k in 0..body.layout.len() {
        if in_loop(forest, r#loop, body.layout[k]) {
            last = k;
        }
    }
    crate::compat::cpp_try!(vector::insert_fill(&mut body.layout, last + 1, 1, latch));
    for &b in &l.latches {
        let last = body.blocks[b as usize].last;
        redirect_successors(body, last, l.header, latch);
    }
    crate::compat::cpp_try!(merge_side_values(body, forest, r#loop, latch, true));
    Ok(true)
}
const kNestLatches: usize = 8;

fn counter_step(body: &FunctionBody, t: TempId, v: Value) -> bool {
    if !v.is(ValueKind::Temp) || body.temps[v.index as usize].def == kNoId {
        return false;
    }
    let def = &body.instructions[body.temps[v.index as usize].def as usize];
    let op = BinaryOp(def.sub);
    (def.op == Opcode::Index
        || (def.op == Opcode::Binary && (op == BinaryOp::Add || op == BinaryOp::Sub)))
        && def.ops[0] == Value::temp(t)
        && def.ops[1].is(ValueKind::Integer)
}

fn counted_latch(body: &FunctionBody, header: BlockId, latch: BlockId, computed: &[u8]) -> bool {
    let branch = &body.instructions[body.blocks[latch as usize].last as usize];
    if branch.op != Opcode::Branch
        || !branch.ops[0].is(ValueKind::Temp)
        || body.temps[branch.ops[0].index as usize].def == kNoId
    {
        return false;
    }
    let test = &body.instructions[body.temps[branch.ops[0].index as usize].def as usize];
    if test.op != Opcode::Compare {
        return false;
    }
    let mut i = body.blocks[header as usize].first;
    while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
        let phi = &body.instructions[i as usize];
        let mut along = Value::none();
        for k in (0..phi.extra_count).step_by(2) {
            if body.operands[(phi.extra_first + k) as usize].index == latch {
                along = body.operands[(phi.extra_first + k + 1) as usize];
            }
        }
        if counter_step(body, phi.result, along) {
            for side in 0..2 {
                let counter = test.ops[side];
                let bound = test.ops[1 - side];
                if (counter == along || counter == Value::temp(phi.result))
                    && (!bound.is(ValueKind::Temp) || computed[bound.index as usize] == 0)
                {
                    return true;
                }
            }
        }
        i = phi.next;
    }
    false
}

pub fn separate_nested_loop(
    body: &mut FunctionBody,
    cfg: &Cfg,
    forest: &LoopForest,
    r#loop: u32,
) -> Result<bool, BadAlloc> {
    let l = &forest.loops[r#loop as usize];
    let header = l.header;
    if l.latches.len() < 2
        || l.latches.len() > kNestLatches
        || header == body.layout[0]
        || cfg.flags[header as usize] & BF_HANDLER != 0
    {
        return Ok(false);
    }
    let mut inner = Vec::new();
    vector::assign(&mut inner, body.blocks.len(), 0u8)?;
    let mut seen = Vec::new();
    vector::assign(&mut seen, body.blocks.len(), 0u8)?;
    let mut inner_block = Vec::new();
    vector::assign(&mut inner_block, body.blocks.len(), 0u8)?;
    let mut cycle = Vec::new();
    let mut inside = 0;
    let self_latch = l.latches.contains(&header);
    for &latch in &l.latches {
        vector::assign(&mut cycle, 1, latch)?;
        seen[latch as usize] = 1;
        let mut alone = latch == header || !self_latch;
        let mut n = 0;
        while n < cycle.len() && alone && latch != header {
            let b = cycle[n] as usize;
            let mut k = cfg.pred.offsets()[b];
            while k < cfg.pred.offsets()[b + 1] && alone {
                let y = cfg.pred.targets()[k as usize];
                if y != header && seen[y as usize] == 0 && in_loop(forest, r#loop, y) {
                    seen[y as usize] = 1;
                    alone = !l.latches.contains(&y);
                    vector::push(&mut cycle, y)?;
                }
                k += 1;
            }
            n += 1;
        }
        for &b in &cycle {
            seen[b as usize] = 0;
            inner_block[b as usize] = u8::from(inner_block[b as usize] != 0 || alone);
        }
        inner[latch as usize] = u8::from(alone);
        inside += usize::from(alone);
    }
    if inside == 0 || inside == l.latches.len() {
        return Ok(false);
    }
    let predecessors = cfg.pred.offsets()[header as usize]..cfg.pred.offsets()[header as usize + 1];
    for k in predecessors.clone() {
        if cfg.flags[cfg.pred.targets()[k as usize] as usize] & BF_HANDLER != 0 {
            return Ok(false);
        }
    }
    let mut kept = false;
    let mut i = body.blocks[header as usize].first;
    while i != kNoId && body.instructions[i as usize].op == Opcode::Phi && !kept {
        let phi = &body.instructions[i as usize];
        let self_value = Value::temp(phi.result);
        let (mut unchanged, mut stepped) = (true, false);
        for k in (0..phi.extra_count).step_by(2) {
            let pred = body.operands[(phi.extra_first + k) as usize].index;
            let same = body.operands[(phi.extra_first + k + 1) as usize] == self_value;
            if inner[pred as usize] != 0 {
                unchanged = unchanged && same;
            } else if l.latches.contains(&pred) {
                stepped = stepped || !same;
            }
        }
        kept = unchanged && stepped;
        i = phi.next;
    }
    if !kept {
        return Ok(false);
    }
    let mut computed = Vec::new();
    vector::assign(&mut computed, body.temps.len(), 0u8)?;
    inner_block[header as usize] = 1;
    for (b, inner_block_entry) in inner_block[..body.blocks.len()].iter().enumerate() {
        let mut inside_outer = true;
        if *inner_block_entry != 0 {
            for k in cfg.succ.offsets()[b]..cfg.succ.offsets()[b + 1] {
                inside_outer =
                    inside_outer && in_loop(forest, r#loop, cfg.succ.targets()[k as usize]);
            }
        }
        if !inside_outer {
            return Ok(false);
        }
        let mut i = if *inner_block_entry != 0 {
            body.blocks[b].first
        } else {
            kNoId
        };
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let mut keeps = b == header as usize && inst.op == Opcode::Phi;
            let mut k = 0;
            while keeps && k < inst.extra_count {
                keeps = inner[body.operands[(inst.extra_first + k) as usize].index as usize] == 0
                    || body.operands[(inst.extra_first + k + 1) as usize]
                        == Value::temp(inst.result);
                k += 2;
            }
            if inst.result != kNoId && !keeps {
                computed[inst.result as usize] = 1;
            }
            i = inst.next;
        }
    }
    for &latch in &l.latches {
        if inner[latch as usize] != 0 && !counted_latch(body, header, latch, &computed) {
            return Ok(false);
        }
    }
    let outer = append_block(body, BlockKind::Split)?;
    let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
    jump.ops[0] = Value::block(header);
    let id = append_instruction(body, jump)?;
    insert_after(body, outer, kNoId, id);
    let position = body
        .layout
        .iter()
        .position(|&b| b == header)
        .unwrap_or(body.layout.len());
    vector::insert_fill(&mut body.layout, position, 1, outer)?;
    for k in predecessors {
        let pred = cfg.pred.targets()[k as usize] as usize;
        if inner[pred] == 0 {
            let last = body.blocks[pred].last;
            redirect_successors(body, last, header, outer);
        }
    }
    let mut tail = kNoId;
    let mut i = body.blocks[header as usize].first;
    while i != kNoId && body.instructions[i as usize].op == Opcode::Phi {
        let phi = body.instructions[i as usize];
        let mut from_outer = Vec::new();
        let mut from_inner = Vec::new();
        let mut common = Value::none();
        let mut same = true;
        for k in (0..phi.extra_count).step_by(2) {
            let pred = body.operands[(phi.extra_first + k) as usize];
            let value = body.operands[(phi.extra_first + k + 1) as usize];
            let pairs = if inner[pred.index as usize] != 0 {
                &mut from_inner
            } else {
                &mut from_outer
            };
            vector::push(pairs, pred)?;
            vector::push(pairs, value)?;
            if inner[pred.index as usize] == 0 {
                same = same && (common.is(ValueKind::None) || common == value);
                common = value;
            }
        }
        if !same {
            let mut merge = make_instruction(Opcode::Phi, phi.r#type);
            merge.location = phi.location;
            merge.extra_first = append_operands(body, &from_outer, from_outer.len() as u32)?;
            merge.extra_count = from_outer.len() as u32;
            let id = append_instruction(body, merge)?;
            body.instructions[id as usize].result = append_temp(body, phi.r#type, id)?;
            insert_after(body, outer, tail, id);
            tail = id;
            common = Value::temp(body.instructions[id as usize].result);
        }
        vector::push(&mut from_inner, Value::block(outer))?;
        vector::push(&mut from_inner, common)?;
        body.instructions[i as usize].extra_first =
            append_operands(body, &from_inner, from_inner.len() as u32)?;
        body.instructions[i as usize].extra_count = from_inner.len() as u32;
        i = body.instructions[i as usize].next;
    }
    Ok(true)
}

pub fn index_upper_bound(body: &FunctionBody, v: Value) -> u64 {
    if v.is(ValueKind::Integer) {
        return if body.literals[v.index as usize].high == 0
            && body.literals[v.index as usize].low >> 63 == 0
        {
            body.literals[v.index as usize].low
        } else {
            !0
        };
    }
    if !v.is(ValueKind::Temp) {
        return !0;
    }
    let kind = body.temps[v.index as usize].r#type.kind();
    if kind == TypeKind::U8 || kind == TypeKind::U16 {
        return if kind == TypeKind::U8 { 0xff } else { 0xffff };
    }
    let d = body.temps[v.index as usize].def;
    if d == kNoId {
        return !0;
    }
    let def = &body.instructions[d as usize];
    if def.op == Opcode::Convert && ConvertOp(def.sub) == ConvertOp::ZExt {
        let from = storage_bytes(convert_source_type(def));
        return if from < 8 {
            (1u64 << (8 * from)).wrapping_sub(1)
        } else {
            !0
        };
    }
    if def.op == Opcode::Binary && BinaryOp(def.sub) == BinaryOp::And {
        return index_upper_bound(body, def.ops[0]).min(index_upper_bound(body, def.ops[1]));
    }
    !0
}
pub fn table_entry(body: &FunctionBody, address: Value, bytes: u64) -> bool {
    if !address.is(ValueKind::Temp) || body.temps[address.index as usize].def == kNoId {
        return false;
    }
    let def = &body.instructions[body.temps[address.index as usize].def as usize];
    if def.op != Opcode::Index {
        return false;
    }
    let base = locate(body, def.ops[0]);
    let bound = index_upper_bound(body, def.ops[1]);
    let element = storage_bytes(def.r#type);
    if !base.known
        || !base.root.is(ValueKind::Slot)
        || base.offset < 0
        || bound >= 1u64 << 32
        || element >= 1u64 << 16
    {
        return false;
    }
    (base.offset as u64)
        .wrapping_add(bound.wrapping_mul(element))
        .wrapping_add(bytes)
        <= storage_bytes(body.slots[base.root.index as usize].r#type)
}
fn same_address(body: &FunctionBody, mut a: Value, mut b: Value) -> bool {
    for _depth in 0..4 {
        if a == b {
            return true;
        }
        if !a.is(ValueKind::Temp)
            || !b.is(ValueKind::Temp)
            || body.temps[a.index as usize].def == kNoId
            || body.temps[b.index as usize].def == kNoId
        {
            return false;
        }
        let x = &body.instructions[body.temps[a.index as usize].def as usize];
        let y = &body.instructions[body.temps[b.index as usize].def as usize];
        if x.op != Opcode::Index
            || y.op != Opcode::Index
            || x.r#type != y.r#type
            || x.ops[1] != y.ops[1]
            || x.immediate != y.immediate
        {
            return false;
        }
        a = x.ops[0];
        b = y.ops[0];
    }
    false
}
pub fn read_in_preheader(
    program: &Program,
    body: &FunctionBody,
    cfg: &Cfg,
    pre: BlockId,
    load: &Instruction,
) -> Value {
    let mut blocks = [kNoId, pre];
    if cfg.pred.offsets()[pre.wrapping_add(1) as usize]
        .wrapping_sub(cfg.pred.offsets()[pre as usize])
        == 1
    {
        blocks[0] = cfg.pred.targets()[cfg.pred.offsets()[pre as usize] as usize];
    }
    let mut known = Value::none();
    for b in blocks {
        let mut i = if b == kNoId {
            kNoId
        } else {
            body.blocks[b as usize].first
        };
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            let same = inst.r#type == load.r#type && inst.flags & IF_VOLATILE.0 == 0;
            if inst.op == Opcode::Load && same && same_address(body, inst.ops[0], load.ops[0]) {
                known = Value::temp(inst.result);
            } else if inst.op == Opcode::Store
                && same
                && same_address(body, inst.ops[1], load.ops[0])
            {
                known = inst.ops[0];
            } else if may_write_memory(program, inst) {
                known = Value::none();
            }
            i = body.instructions[i as usize].next;
        }
    }
    known
}
pub fn fold_header_phis(body: &mut FunctionBody, header: BlockId, v: Value, uses: &mut [u32]) {
    let mut i = body.blocks[header as usize].first;
    let mut prev = kNoId;
    while i != kNoId {
        let phi = &body.instructions[i as usize];
        let next = phi.next;
        if phi.op != Opcode::Phi {
            break;
        }
        let mut same = true;
        let mut k = 1u32;
        while k < phi.extra_count && same {
            let incoming = body.operands[phi.extra_first.wrapping_add(k) as usize];
            same = incoming == v || incoming == Value::temp(phi.result);
            k = k.wrapping_add(2);
        }
        if !same {
            prev = i;
            i = next;
            continue;
        }
        let result = phi.result;
        unlink_after(body, header, prev, i);
        if v.is(ValueKind::Temp)
            && (v.index as usize) < uses.len()
            && (result as usize) < uses.len()
        {
            uses[v.index as usize] = uses[v.index as usize].wrapping_add(uses[result as usize]);
        }
        replace_all_uses(body, result, v);
        i = next;
    }
}
pub fn counted_trips(
    r#type: Type,
    pred: ComparePredicate,
    continue_on_true: bool,
    (mut init, step, mut bound, next): (i128, i128, i128, bool),
    (trips, last): (&mut i64, &mut i128),
) -> bool {
    let bits = integer_bits(r#type.kind());
    let unsigned_order = pred == ComparePredicate::Ult
        || pred == ComparePredicate::Ule
        || pred == ComparePredicate::Ugt
        || pred == ComparePredicate::Uge;
    if bits == 0 || bits > 64 {
        return false;
    }
    let lo = if unsigned_order {
        0
    } else {
        -(1i128 << (bits - 1))
    };
    let hi = if unsigned_order {
        (1i128 << bits) - 1
    } else {
        (1i128 << (bits - 1)) - 1
    };
    let in_range = |v: i128| v >= lo && v <= hi;
    let order = |mut v: i128| {
        let mask = (1i128 << bits) - 1;
        v &= mask;
        if !unsigned_order && v > hi {
            v -= mask + 1;
        }
        v
    };
    init = order(init);
    bound = order(bound);
    let holds = |x: i128| {
        let r = match pred {
            ComparePredicate::Eq => x == bound,
            ComparePredicate::Ne => x != bound,
            ComparePredicate::Lt | ComparePredicate::Ult => x < bound,
            ComparePredicate::Le | ComparePredicate::Ule => x <= bound,
            ComparePredicate::Gt | ComparePredicate::Ugt => x > bound,
            _ => x >= bound,
        };
        r == continue_on_true
    };
    let first = init.wrapping_add(if next { step } else { 0 });
    if !in_range(first) {
        return false;
    }
    if !holds(first) {
        *trips = 0;
        *last = first;
        return true;
    }
    let gap = bound.wrapping_sub(first);
    let k = if if step > 0 { gap < 0 } else { gap > 0 } {
        1
    } else {
        gap / step
    };
    let mut probe = if k > 1 { k - 1 } else { 1 };
    while probe <= k.wrapping_add(2) {
        let x = first.wrapping_add(probe.wrapping_mul(step));
        if !in_range(x) {
            return false;
        }
        if !holds(x) {
            let mut q = 1i128;
            while q < probe && q < 3 {
                if !holds(first.wrapping_add(q.wrapping_mul(step))) {
                    return false;
                }
                q += 1;
            }
            if probe > 0x7fffffff {
                return false;
            }
            *trips = probe as i64;
            *last = x;
            return true;
        }
        probe = probe.wrapping_add(1);
    }
    false
}
const kReadBefore: u32 = 4;
const kReadBetween: usize = 16;
pub fn same_place(a: &Located, a_type: Type, b: &Located, b_type: Type) -> bool {
    a.root == b.root && a.known && b.known && a.offset == b.offset && a_type == b_type
}
pub fn read_before_loop(
    body: &FunctionBody,
    cfg: &Cfg,
    forest: &LoopForest,
    r#loop: u32,
    at: &Located,
    r#type: Type,
) -> Result<bool, BadAlloc> {
    let header = forest.loops[r#loop as usize].header;
    let mut b = cfg.idom[header as usize];
    let mut step = 0u32;
    while b != kNoId && step < kReadBefore {
        let mut read = false;
        let mut call = false;
        let mut i = body.blocks[b as usize].first;
        while i != kNoId {
            let inst = &body.instructions[i as usize];
            if (inst.op == Opcode::Load || inst.op == Opcode::Store)
                && inst.flags & IF_VOLATILE.0 == 0
                && inst.r#type == r#type
                && same_place(
                    &locate(body, inst.ops[if inst.op == Opcode::Load { 0 } else { 1 }]),
                    inst.r#type,
                    at,
                    r#type,
                )
            {
                read = true;
            } else if inst.op == Opcode::Call || inst.op == Opcode::Asm {
                read = false;
                call = true;
            }
            i = body.instructions[i as usize].next;
        }
        if !read {
            if call {
                return Ok(false);
            }
            step = step.wrapping_add(1);
            b = cfg.idom[b as usize];
            continue;
        }
        let mut between = Vec::new();
        for k in
            cfg.pred.offsets()[header as usize]..cfg.pred.offsets()[header.wrapping_add(1) as usize]
        {
            if !in_loop(forest, r#loop, cfg.pred.targets()[k as usize])
                && cfg.pred.targets()[k as usize] != b
            {
                crate::compat::cpp_try!(vector::push(&mut between, cfg.pred.targets()[k as usize]));
            }
        }
        let mut n = 0usize;
        while n < between.len() {
            if between.len() > kReadBetween {
                return Ok(false);
            }
            let x = between[n];
            let mut i = body.blocks[x as usize].first;
            while i != kNoId {
                if body.instructions[i as usize].op == Opcode::Call
                    || body.instructions[i as usize].op == Opcode::Asm
                {
                    return Ok(false);
                }
                i = body.instructions[i as usize].next;
            }
            for k in cfg.pred.offsets()[x as usize]..cfg.pred.offsets()[x.wrapping_add(1) as usize]
            {
                let p = cfg.pred.targets()[k as usize];
                if p != b && between.iter().position(|&value| value == p).is_none() {
                    crate::compat::cpp_try!(vector::push(&mut between, p));
                }
            }
            n += 1;
        }
        return Ok(true);
    }
    Ok(false)
}
fn near_blocks(cfg: &Cfg, l: &Loop) -> Result<Vec<BlockId>, BadAlloc> {
    {
        let mut near = Vec::new();
        for &b in &l.blocks {
            crate::compat::cpp_try!(vector::push(&mut near, b));
            crate::compat::cpp_try!(
                cfg.successors()
                    .visit(b as usize, |succ| { vector::push(&mut near, succ) })
            );
        }
        for k in cfg.pred.offsets()[l.header as usize]
            ..cfg.pred.offsets()[l.header.wrapping_add(1) as usize]
        {
            crate::compat::cpp_try!(vector::push(&mut near, cfg.pred.targets()[k as usize]));
        }
        Ok(near)
    }
}
fn any_touched(near: &[BlockId], touched: &[u8]) -> bool {
    for &b in near {
        if touched[b as usize] != 0 {
            return true;
        }
    }
    false
}
pub fn claim_loop(cfg: &Cfg, l: &Loop, touched: &mut [u8]) -> Result<bool, BadAlloc> {
    let near = crate::compat::cpp_try!(near_blocks(cfg, l));
    if any_touched(&near, touched) {
        return Ok(false);
    }
    for &b in &near {
        touched[b as usize] = 1;
    }
    Ok(true)
}
pub fn loop_claimed(cfg: &Cfg, l: &Loop, touched: &[u8]) -> Result<bool, BadAlloc> {
    Ok(any_touched(
        &crate::compat::cpp_try!(near_blocks(cfg, l)),
        touched,
    ))
}
