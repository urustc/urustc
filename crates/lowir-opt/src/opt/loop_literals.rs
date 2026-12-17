use super::aarch64_logical_immediate_h::logical_immediate;
use super::function_ir_h::*;
use super::loops_cpp::{find_loops, in_loop, rare_float_path};
use super::loops_h::{Loop, LoopForest};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use super::target_model_h;
use crate::compat::{BadAlloc, vector};

const kHeld: usize = 8;
const kHeldAddresses: usize = 4;
const kCheapHeldLoop: usize = 96;
const kX64Held: usize = 2;

fn x64_wide_literal(body: &FunctionBody, inst: &Instruction, k: u32, v: Value) -> bool {
    if k >= 2 || !v.is(ValueKind::Integer) || integer_bits(inst.r#type.kind()) != 64 {
        return false;
    }
    let raw = body.literals[v.index as usize].low;
    if raw as i32 as u64 == raw {
        return false;
    }
    match inst.op {
        Opcode::Compare => true,
        Opcode::Binary => match BinaryOp(inst.sub) {
            BinaryOp::And => raw > u64::from(u32::MAX),
            BinaryOp::Or | BinaryOp::Xor | BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul => true,
            _ => false,
        },
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Held {
    literal: Value,
    temp: Value,
    r#type: Type,
}

struct LoopLiterals<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    // cfg_ is projected from c.cfg on demand: no retained interior reference
    // may overlap the source's whole-context ensure/invalidation calls.
    forest: LoopForest,
    held: Vec<Held>,
    across_call: bool,
    cheap_held: bool,
}

impl<'a, 'ctx> LoopLiterals<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            held: Vec::new(),
            across_call: false,
            cheap_held: false,
        }
    }
}

fn arm_add_immediate(raw: u64, width: u32) -> bool {
    let value = if width == 32 {
        raw as i32 as i64
    } else {
        raw as i64
    };
    let magnitude = value.unsigned_abs();
    let shift = if magnitude & 4095 == 0 { 12 } else { 0 };
    (magnitude >> shift) <= 4095
}

impl LoopLiterals<'_, '_> {
    fn held_literal(&self, inst: &Instruction, k: u32, v: Value) -> bool {
        {
            let body = &*self.c.body;
            if v.is(ValueKind::Float) {
                return !self.across_call
                    && (v.float_kind == TypeKind::F32 || v.float_kind == TypeKind::F64)
                    && body.literals[v.index as usize].low != 0;
            }
            if !v.is(ValueKind::Integer) || !target_model_h::is_aarch64(self.c.program().target) {
                return false;
            }
            let width = integer_bits(inst.r#type.kind());
            let raw = body.literals[v.index as usize].low;
            let wide = width == 32 || width == 64;
            if inst.op == Opcode::Select {
                return self.cheap_held
                    && (k == 1 || k == 2)
                    && width != 0
                    && width <= 64
                    && raw != 0
                    && raw != 1;
            }
            if inst.op == Opcode::Compare {
                return self.cheap_held
                    && wide
                    && if k == 0 {
                        raw != 0
                    } else {
                        !arm_add_immediate(raw, width)
                    };
            }
            if inst.op != Opcode::Binary {
                return false;
            }
            let op = BinaryOp(inst.sub);
            if wide && (op == BinaryOp::Add || (op == BinaryOp::Sub && k == 1)) {
                return self.cheap_held && !arm_add_immediate(raw, width);
            }
            if wide && op == BinaryOp::Sub {
                return self.cheap_held && raw != 0;
            }
            if wide && (op == BinaryOp::Xor || op == BinaryOp::Or || op == BinaryOp::And) {
                let mut field = 0;
                return raw != 0 && !logical_immediate(raw, width, &mut field);
            }
            if self.across_call || op != BinaryOp::Mul || !wide {
                return false;
            }
            let factor = if width == 32 { raw as u32 as u64 } else { raw };
            if self.cheap_held
                && factor > 2
                && (factor & (factor - 1)) != 0
                && ((factor - 1) & (factor - 2)) != 0
            {
                return true;
            }
            if width != 64 {
                return false;
            }
            let stride = body.literals[v.index as usize].low;
            if inst.next != kNoId && stride != 0 && (stride & (stride - 1)) != 0 {
                let next = &body.instructions[inst.next as usize];
                if next.op == Opcode::Index
                    && storage_bytes(next.r#type) == 1
                    && next.ops[1] == Value::temp(inst.result)
                {
                    return true;
                }
            }
            let mut bits = body.literals[v.index as usize].low;
            let (mut nonzero, mut nonones) = (0, 0);
            for _ in 0..4 {
                nonzero += u32::from((bits & 65535) != 0);
                nonones += u32::from((bits & 65535) != 65535);
                bits >>= 16;
            }
            nonzero >= 3 && nonones >= 3
        }
    }

    fn has_call(&self, l: &Loop) -> bool {
        {
            let body = &*self.c.body;
            for &b in &l.blocks {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    if body.instructions[i as usize].op == Opcode::Call
                        && !rare_float_path(body, &self.c.cfg, b)
                    {
                        return true;
                    }
                    i = body.instructions[i as usize].next;
                }
            }
        }
        false
    }

    fn same_literal(&self, a: Value, b: Value) -> bool {
        let body_ref = &*self.c.body;
        {
            let x = &(&body_ref.literals)[a.index as usize];
            let y = &(&body_ref.literals)[b.index as usize];
            a.kind == b.kind && x.low == y.low && x.high == y.high && a.float_kind == b.float_kind
        }
    }

    fn reads_literal(&self, l: &Loop) -> bool {
        let mut found = false;
        {
            let body = &*self.c.body;
            for &b in &l.blocks {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId && !found {
                    let inst = &body.instructions[i as usize];
                    let mut k = 0;
                    while k < 3u32.wrapping_add(inst.extra_count)
                        && inst.op != Opcode::Store
                        && !found
                    {
                        let v = if k < 3 {
                            inst.ops[k as usize]
                        } else {
                            body.operands[inst.extra_first.wrapping_add(k).wrapping_sub(3) as usize]
                        };
                        found = self.held_literal(inst, k, v);
                        k += 1;
                    }
                    i = body.instructions[i as usize].next;
                }
            }
        }
        found
    }

    fn hold(&mut self, loop_id: u32, pre: BlockId) -> Result<bool, BadAlloc> {
        {
            let mut tail =
                previous_in_block(&self.c.body, pre, (&self.c.body.blocks)[pre as usize].last);
            self.held.clear();
            let mut changed = false;
            for bi in 0..self.forest.loops[loop_id as usize].blocks.len() {
                let b = self.forest.loops[loop_id as usize].blocks[bi];
                let mut i = (&self.c.body.blocks)[b as usize].first;
                while i != kNoId {
                    if (&self.c.body.instructions)[i as usize].op != Opcode::Store {
                        let extra = (&self.c.body.instructions)[i as usize].extra_count;
                        for k in 0..3u32.wrapping_add(extra) {
                            let first = (&self.c.body.instructions)[i as usize].extra_first;
                            let v = if k < 3 {
                                (&self.c.body.instructions)[i as usize].ops[k as usize]
                            } else {
                                (&self.c.body.operands)
                                    [first.wrapping_add(k).wrapping_sub(3) as usize]
                            };
                            if !self.held_literal(&(&self.c.body.instructions)[i as usize], k, v) {
                                continue;
                            }
                            if k >= 3
                                && (&self.c.body.instructions)[i as usize].op == Opcode::Phi
                                && !in_loop(
                                    &self.forest,
                                    loop_id,
                                    (&self.c.body.operands)
                                        [first.wrapping_add(k).wrapping_sub(4) as usize]
                                        .index,
                                )
                            {
                                continue;
                            }
                            let ty = if v.is(ValueKind::Float) {
                                Type::scalar(v.float_kind)
                            } else {
                                (&self.c.body.instructions)[i as usize].r#type
                            };
                            let mut temp = Value::none();
                            for h in &self.held {
                                if h.r#type == ty && self.same_literal(h.literal, v) {
                                    temp = h.temp;
                                }
                            }
                            if temp.kind == ValueKind::None {
                                if self.held.len() == kHeld {
                                    continue;
                                }
                                let mut copy = make_instruction(Opcode::Copy, ty);
                                copy.ops[0] = v;

                                let appended = append_instruction(&mut self.c.body, copy);
                                let id = crate::compat::cpp_try!(appended);
                                let result =
                                    crate::compat::cpp_try!(append_temp(&mut self.c.body, ty, id,));
                                (&mut self.c.body.instructions)[id as usize].result = result;
                                insert_after(&mut self.c.body, pre, tail, id);
                                tail = id;
                                temp = Value::temp(result);
                                crate::compat::cpp_try!(vector::push(
                                    &mut self.held,
                                    Held {
                                        literal: v,
                                        temp,
                                        r#type: ty
                                    },
                                ));
                            }
                            if k < 3 {
                                (&mut self.c.body.instructions)[i as usize].ops[k as usize] = temp;
                            } else {
                                (&mut self.c.body.operands)
                                    [first.wrapping_add(k).wrapping_sub(3) as usize] = temp;
                            }
                            changed = true;
                        }
                    }
                    i = (&self.c.body.instructions)[i as usize].next;
                }
            }
            Ok(changed)
        }
    }

    fn hold_addresses(&mut self, loop_id: u32) -> Result<bool, BadAlloc> {
        let body_ref = &mut *self.c.body;
        let pre = self.c.cfg.idom[self.forest.loops[loop_id as usize].header as usize];
        {
            let mut tail =
                previous_in_block(&*body_ref, pre, (&body_ref.blocks)[pre as usize].last);
            self.held.clear();
            let mut changed = false;
            for bi in 0..self.forest.loops[loop_id as usize].blocks.len() {
                let b = self.forest.loops[loop_id as usize].blocks[bi];
                let mut i = (&body_ref.blocks)[b as usize].first;
                while i != kNoId {
                    for k in 0..2 {
                        if (&body_ref.instructions)[i as usize].op != Opcode::Compare {
                            break;
                        }
                        let v = (&body_ref.instructions)[i as usize].ops[k];
                        if v.kind != ValueKind::Symbol {
                            continue;
                        }
                        let mut temp = Value::none();
                        for h in &self.held {
                            if h.literal == v {
                                temp = h.temp;
                            }
                        }
                        if temp.kind == ValueKind::None {
                            if self.held.len() == kHeldAddresses {
                                continue;
                            }
                            let ty = (*body_ref).pointer_type();
                            let mut addr = make_instruction(Opcode::Addr, ty);
                            addr.ops[0] = v;

                            let appended = append_instruction(&mut *body_ref, addr);
                            let id = crate::compat::cpp_try!(appended);
                            let result =
                                crate::compat::cpp_try!(append_temp(&mut *body_ref, ty, id));
                            (&mut body_ref.instructions)[id as usize].result = result;
                            insert_after(&mut *body_ref, pre, tail, id);
                            tail = id;
                            temp = Value::temp(result);
                            crate::compat::cpp_try!(vector::push(
                                &mut self.held,
                                Held {
                                    literal: v,
                                    temp,
                                    r#type: ty
                                },
                            ));
                        }
                        (&mut body_ref.instructions)[i as usize].ops[k] = temp;
                        changed = true;
                    }
                    i = (&body_ref.instructions)[i as usize].next;
                }
            }
            Ok(changed)
        }
    }

    fn run(&mut self, x64_wide: bool) -> Result<bool, BadAlloc> {
        if self.c.body.layout.len() == 1 {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.c.ensure_cfg());
        crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest,));
        let mut held = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut held, self.forest.loops.len(), 0u8));
        let mut changed = false;
        for loop_id in 0..self.forest.loops.len() as u32 {
            let parent = self.forest.loops[loop_id as usize].parent;
            if parent != kNoId && held[parent as usize] != 0 {
                held[loop_id as usize] = 1;
                continue;
            }
            let l = &self.forest.loops[loop_id as usize];
            self.across_call = self.has_call(l);
            let pre = {
                let body = &*self.c.body;
                let mut size =
                    if self.across_call || !target_model_h::is_aarch64(self.c.program().target) {
                        kCheapHeldLoop + 1
                    } else {
                        0
                    };
                for &b in &l.blocks {
                    let mut i = body.blocks[b as usize].first;
                    while i != kNoId && size <= kCheapHeldLoop {
                        size += 1;
                        i = body.instructions[i as usize].next;
                    }
                }
                self.cheap_held = size <= kCheapHeldLoop;
                if self.across_call && !target_model_h::is_aarch64(self.c.program().target) {
                    continue;
                }
                held[loop_id as usize] = u8::from(!self.across_call);
                if l.preheader == kNoId && target_model_h::is_aarch64(self.c.program().target) {
                    self.c.cfg.idom[l.header as usize]
                } else {
                    l.preheader
                }
            };
            if pre == kNoId || !self.reads_literal(l) {
                continue;
            }
            changed = crate::compat::cpp_try!(self.hold(loop_id, pre)) || changed;
        }
        let mut addressed = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut addressed, self.forest.loops.len(), 0u8,));
        for loop_id in 0..self.forest.loops.len() as u32 {
            let parent = self.forest.loops[loop_id as usize].parent;
            if parent != kNoId && addressed[parent as usize] != 0 {
                addressed[loop_id as usize] = 1;
                continue;
            }
            addressed[loop_id as usize] = u8::from(
                self.c.cfg.idom[self.forest.loops[loop_id as usize].header as usize] != kNoId,
            );
            if addressed[loop_id as usize] != 0 {
                changed = crate::compat::cpp_try!(self.hold_addresses(loop_id)) || changed;
            }
        }
        if x64_wide {
            let mut held_x64 = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut held_x64, self.forest.loops.len(), 0u8));
            for loop_id in 0..self.forest.loops.len() as u32 {
                let parent = self.forest.loops[loop_id as usize].parent;
                if parent != kNoId && held_x64[parent as usize] != 0 {
                    held_x64[loop_id as usize] = 1;
                    continue;
                }
                let (pre, ok) = {
                    let l = &self.forest.loops[loop_id as usize];
                    if l.preheader == kNoId || self.has_call(l) {
                        (kNoId, false)
                    } else {
                        let body = &*self.c.body;
                        let mut size = 0usize;
                        for &b in &l.blocks {
                            let mut i = body.blocks[b as usize].first;
                            while i != kNoId && size <= kCheapHeldLoop {
                                size += 1;
                                i = body.instructions[i as usize].next;
                            }
                        }
                        (l.preheader, size <= kCheapHeldLoop)
                    }
                };
                if ok && crate::compat::cpp_try!(self.hold_x64_loop_literals(loop_id, pre)) {
                    held_x64[loop_id as usize] = 1;
                    changed = true;
                }
            }
        }
        if changed {
            self.c.invalidate_block_of();
        }
        Ok(changed)
    }

    fn hold_x64_loop_literals(&mut self, loop_id: u32, pre: BlockId) -> Result<bool, BadAlloc> {
        #[derive(Clone, Copy)]
        struct Counted {
            literal: Value,
            r#type: Type,
            raw: u64,
            uses: u32,
            temp: Value,
        }
        let mut counts = [Counted {
            literal: Value::none(),
            r#type: Type::scalar(TypeKind::Void),
            raw: 0,
            uses: 0,
            temp: Value::none(),
        }; 16];
        let mut n = 0usize;
        {
            let body = &*self.c.body;
            for &b in &self.forest.loops[loop_id as usize].blocks {
                let mut i = body.blocks[b as usize].first;
                while i != kNoId {
                    let inst = &body.instructions[i as usize];
                    if matches!(inst.op, Opcode::Binary | Opcode::Compare) {
                        for k in 0..2 {
                            let v = inst.ops[k];
                            if !x64_wide_literal(body, inst, k as u32, v) {
                                continue;
                            }
                            let raw = body.literals[v.index as usize].low;
                            let mut found = false;
                            for item in &mut counts[..n] {
                                if item.r#type == inst.r#type && item.raw == raw {
                                    item.uses = item.uses.wrapping_add(1);
                                    found = true;
                                    break;
                                }
                            }
                            if !found && n < counts.len() {
                                counts[n] = Counted {
                                    literal: v,
                                    r#type: inst.r#type,
                                    raw,
                                    uses: 1,
                                    temp: Value::none(),
                                };
                                n += 1;
                            }
                        }
                    }
                    i = inst.next;
                }
            }
        }
        let mut picked = [usize::MAX; kX64Held];
        let mut picked_n = 0usize;
        for _ in 0..kX64Held {
            let mut best = usize::MAX;
            let mut best_uses = 1u32;
            for (idx, item) in counts[..n].iter().enumerate() {
                if item.uses > best_uses && !picked[..picked_n].contains(&idx) {
                    best = idx;
                    best_uses = item.uses;
                }
            }
            if best == usize::MAX {
                break;
            }
            picked[picked_n] = best;
            picked_n += 1;
        }
        if picked_n == 0 {
            return Ok(false);
        }
        let mut tail = previous_in_block(&self.c.body, pre, self.c.body.blocks[pre as usize].last);
        for &idx in &picked[..picked_n] {
            let item = &mut counts[idx];
            let mut copy = make_instruction(Opcode::Copy, item.r#type);
            copy.ops[0] = item.literal;
            let id = append_instruction(&mut self.c.body, copy)?;
            let result = append_temp(&mut self.c.body, item.r#type, id)?;
            self.c.body.instructions[id as usize].result = result;
            insert_after(&mut self.c.body, pre, tail, id);
            tail = id;
            item.temp = Value::temp(result);
        }
        let mut changed = false;
        for bi in 0..self.forest.loops[loop_id as usize].blocks.len() {
            let b = self.forest.loops[loop_id as usize].blocks[bi];
            let mut i = self.c.body.blocks[b as usize].first;
            while i != kNoId {
                let op = self.c.body.instructions[i as usize].op;
                if matches!(op, Opcode::Binary | Opcode::Compare) {
                    for k in 0..2 {
                        let inst = &self.c.body.instructions[i as usize];
                        let v = inst.ops[k];
                        if !x64_wide_literal(&self.c.body, inst, k as u32, v) {
                            continue;
                        }
                        let ty = inst.r#type;
                        let raw = self.c.body.literals[v.index as usize].low;
                        for &idx in &picked[..picked_n] {
                            let item = counts[idx];
                            if item.r#type == ty && item.raw == raw {
                                self.c.body.instructions[i as usize].ops[k] = item.temp;
                                changed = true;
                                break;
                            }
                        }
                    }
                }
                i = self.c.body.instructions[i as usize].next;
            }
        }
        Ok(changed)
    }
}

impl Drop for LoopLiterals<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.held));
        drop(std::mem::take(&mut self.forest));
    }
}

fn arm_block_literal(body: &FunctionBody, inst: &Instruction, operand: Value) -> bool {
    if operand.is(ValueKind::Float) {
        return operand.float_kind == inst.r#type.kind()
            && (inst.r#type.kind() == TypeKind::F32 || inst.r#type.kind() == TypeKind::F64)
            && body.literals[operand.index as usize].low != 0;
    }
    let width = integer_bits(inst.r#type.kind());
    if !operand.is(ValueKind::Integer) || (width != 32 && width != 64) {
        return false;
    }
    let op = BinaryOp(inst.sub);
    let raw = body.literals[operand.index as usize].low;
    let bits = if width == 32 { raw as u32 as u64 } else { raw };
    if op == BinaryOp::Mul {
        return bits >= 256 && (bits & (bits - 1)) != 0 && ((bits - 1) & (bits - 2)) != 0;
    }
    if op != BinaryOp::Add && op != BinaryOp::Sub {
        return false;
    }
    let signed_bits = if width == 32 {
        bits as i32 as i64
    } else {
        bits as i64
    };
    let magnitude = signed_bits.unsigned_abs();
    magnitude >= 4096 && ((magnitude & 4095) != 0 || (magnitude >> 12) >= 4096)
}

fn hold_arm_block_literals(body: &mut FunctionBody, block: BlockId) -> Result<bool, BadAlloc> {
    #[derive(Clone, Copy)]
    struct Repeated {
        literal: Value,
        replacement: Value,
        r#type: Type,
        uses: u32,
    }
    let mut constants = [Repeated {
        literal: Value::none(),
        replacement: Value::none(),
        r#type: Type::scalar(TypeKind::Void),
        uses: 0,
    }; 4];
    let matches = |body: &FunctionBody, item: &Repeated, ty, operand: Value| {
        item.r#type == ty
            && body.literals[item.literal.index as usize].low
                == body.literals[operand.index as usize].low
    };
    let mut length = 0u32;
    let mut phis = kNoId;
    let mut id = body.blocks[block as usize].first;
    while id != kNoId {
        let inst = &body.instructions[id as usize];
        length = length.wrapping_add(1);
        if inst.op == Opcode::Call {
            return Ok(false);
        }
        if inst.op == Opcode::Phi {
            phis = id;
        }
        id = inst.next;
        if inst.op != Opcode::Binary {
            continue;
        }
        for n in 0..2 {
            let literal = inst.ops[n];
            if !arm_block_literal(body, inst, literal) {
                continue;
            }
            for item in &mut constants {
                if item.uses == 0 || matches(body, item, inst.r#type, literal) {
                    item.literal = literal;
                    item.r#type = inst.r#type;
                    item.uses = item.uses.wrapping_add(1);
                    break;
                }
            }
        }
    }
    if length < 24 {
        return Ok(false);
    }
    let mut changed = false;
    for item in &mut constants {
        if item.uses >= 3 {
            let mut copy = make_instruction(Opcode::Copy, item.r#type);
            copy.ops[0] = item.literal;
            let id = append_instruction(body, copy)?;
            item.replacement = Value::temp(append_temp(body, copy.r#type, id)?);
            body.instructions[id as usize].result = item.replacement.index;
            insert_after(body, block, phis, id);
            phis = id;
            changed = true;
        }
    }
    if !changed {
        return Ok(false);
    }
    let mut id = body.blocks[block as usize].first;
    while id != kNoId {
        if body.instructions[id as usize].op == Opcode::Binary {
            for n in 0..2 {
                let inst = &body.instructions[id as usize];
                if arm_block_literal(body, inst, inst.ops[n]) {
                    for item in &constants {
                        if !item.replacement.is(ValueKind::None)
                            && matches(body, item, inst.r#type, inst.ops[n])
                        {
                            body.instructions[id as usize].ops[n] = item.replacement;
                            break;
                        }
                    }
                }
            }
        }
        id = body.instructions[id as usize].next;
    }
    Ok(true)
}

fn hold_x64_block_literals(body: &mut FunctionBody, block: BlockId) -> Result<bool, BadAlloc> {
    #[derive(Clone, Copy)]
    struct Repeated {
        literal: Value,
        replacement: Value,
        r#type: Type,
        raw: u64,
        uses: u32,
    }
    let mut constants = [Repeated {
        literal: Value::none(),
        replacement: Value::none(),
        r#type: Type::scalar(TypeKind::Void),
        raw: 0,
        uses: 0,
    }; 8];
    let mut count = 0usize;
    let mut phis = kNoId;
    let mut id = body.blocks[block as usize].first;
    while id != kNoId {
        let inst = &body.instructions[id as usize];
        if inst.op == Opcode::Call {
            return Ok(false);
        }
        if inst.op == Opcode::Phi {
            phis = id;
        }
        if matches!(inst.op, Opcode::Binary | Opcode::Compare) {
            for k in 0..2 {
                let v = inst.ops[k];
                if !x64_wide_literal(body, inst, k as u32, v) {
                    continue;
                }
                let raw = body.literals[v.index as usize].low;
                let mut found = false;
                for item in &mut constants[..count] {
                    if item.r#type == inst.r#type && item.raw == raw {
                        item.uses = item.uses.wrapping_add(1);
                        found = true;
                        break;
                    }
                }
                if !found && count < constants.len() {
                    constants[count] = Repeated {
                        literal: v,
                        replacement: Value::none(),
                        r#type: inst.r#type,
                        raw,
                        uses: 1,
                    };
                    count += 1;
                }
            }
        }
        id = inst.next;
    }
    let mut hoisted = 0usize;
    for item in &mut constants[..count] {
        if item.uses >= 2 && hoisted < kX64Held {
            let mut copy = make_instruction(Opcode::Copy, item.r#type);
            copy.ops[0] = item.literal;
            let cid = append_instruction(body, copy)?;
            item.replacement = Value::temp(append_temp(body, item.r#type, cid)?);
            body.instructions[cid as usize].result = item.replacement.index;
            insert_after(body, block, phis, cid);
            phis = cid;
            hoisted += 1;
        }
    }
    if hoisted == 0 {
        return Ok(false);
    }
    let mut id = body.blocks[block as usize].first;
    while id != kNoId {
        let op = body.instructions[id as usize].op;
        if matches!(op, Opcode::Binary | Opcode::Compare) {
            for k in 0..2 {
                let inst = &body.instructions[id as usize];
                let v = inst.ops[k];
                if x64_wide_literal(body, inst, k as u32, v) {
                    let ty = inst.r#type;
                    let raw = body.literals[v.index as usize].low;
                    for item in &constants[..count] {
                        if !item.replacement.is(ValueKind::None)
                            && item.r#type == ty
                            && item.raw == raw
                        {
                            body.instructions[id as usize].ops[k] = item.replacement;
                            break;
                        }
                    }
                }
            }
        }
        id = body.instructions[id as usize].next;
    }
    Ok(true)
}

pub static HOLD_LOOP_LITERALS: PassFunction = PassFunction {
    run: hold_loop_literals,
};

pub static HOLD_LOOP_LITERALS_O3: PassFunction = PassFunction {
    run: |context| hold_loop_literals_with(context, true),
};

pub fn hold_loop_literals(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    hold_loop_literals_with(context, false)
}

fn hold_loop_literals_with(context: &mut FunctionContext, o3: bool) -> Result<bool, BadAlloc> {
    let arm = target_model_h::is_aarch64(context.program().target);
    let x64_wide = !arm && o3 && context.program().target == target_model_h::Target::Linux;
    if !context.costs.floating_literal_loads && !arm && !x64_wide {
        return Ok(false);
    }
    let mut pass = LoopLiterals::new(context);
    let loops = pass.run(x64_wide)?;
    let mut changed = false;
    if arm && pass.c.level >= 2 && pass.c.body.instructions.len() >= 24 {
        let body = &mut *pass.c.body;
        for at in 0..body.layout.len() {
            changed = hold_arm_block_literals(body, body.layout[at])? || changed;
        }
    } else if x64_wide {
        let body = &mut *pass.c.body;
        for at in 0..body.layout.len() {
            changed = hold_x64_block_literals(body, body.layout[at])? || changed;
        }
    }
    if changed || loops {
        if changed {
            pass.c.invalidate_block_of();
        }
        pass.c.invalidate_uses();
    }
    Ok(changed || loops)
}
