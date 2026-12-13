//! Translation of dev/src/opt/loop_interchange.cpp.
use super::function_ir_h::*;
use super::loops_cpp::{find_loops, in_loop, locate, make_loop_preheader};
use super::loops_h::LoopForest;
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::*;
use super::lowir_local_kinds_h::BlockKind;
use super::lowir_program_h::FunctionBody;
use super::lowir_types_h::*;
use super::passes_h::{FunctionContext, PassFunction};
use crate::compat::{BadAlloc, sequence, vector};

// Each projection ends before an append, demand, or other conflicting access.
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
const kNestInstructions: usize = 64;
const kStrideDepth: u32 = 8;
const kRelay: u8 = 2;

struct LoopInterchange<'a, 'ctx> {
    c: &'a mut FunctionContext<'ctx>,
    // cfg_ is projected from c.cfg at each use, without a retained borrow.
    forest: LoopForest,
    outer: BlockId,
    inner: BlockId,
    exit: BlockId,
    after: BlockId,
    outer_phis: Vec<InstId>,
    outer_code: Vec<InstId>,
    inner_phis: Vec<InstId>,
    inner_code: Vec<InstId>,
    exit_code: Vec<InstId>,
    relays: Vec<InstId>,
    first_store: InstId,
    last_store: InstId,
    sum: InstId,
    start: Value,
    cell: Value,
    varying: Vec<u8>,
    copies: Vec<Value>,
}
impl<'a, 'ctx> LoopInterchange<'a, 'ctx> {
    fn new(context: &'a mut FunctionContext<'ctx>) -> Self {
        Self {
            c: context,
            forest: LoopForest::default(),
            outer: kNoId,
            inner: kNoId,
            exit: kNoId,
            after: kNoId,
            outer_phis: Vec::new(),
            outer_code: Vec::new(),
            inner_phis: Vec::new(),
            inner_code: Vec::new(),
            exit_code: Vec::new(),
            relays: Vec::new(),
            first_store: kNoId,
            last_store: kNoId,
            sum: kNoId,
            start: Value::none(),
            cell: Value::none(),
            varying: Vec::new(),
            copies: Vec::new(),
        }
    }
}
impl LoopInterchange<'_, '_> {
    fn varies(&self, v: Value) -> bool {
        v.kind == ValueKind::Temp && self.varying[v.index as usize] != 0
    }
    fn defined_in(&self, v: Value, block: BlockId) -> bool {
        let body_ref = &*self.c.body;
        {
            if v.kind != ValueKind::Temp || v.index < body_ref.parameter_count {
                return false;
            }
            let def = r!(body_ref, temps, v.index).def;
            def != kNoId && self.c.block_of[def as usize] == block
        }
    }
    fn same_value(&self, a: Value, b: Value) -> bool {
        let body_ref = &*self.c.body;
        if a.kind != b.kind {
            return false;
        }
        if a.kind == ValueKind::Integer || a.kind == ValueKind::Float {
            let x = &r!(body_ref, literals, a.index);
            let y = &r!(body_ref, literals, b.index);
            return x.low == y.low && x.high == y.high && a.float_kind == b.float_kind;
        }
        a == b
    }
    fn read_shape(&mut self, inner: u32) -> bool {
        let body_ref = &*self.c.body;
        let k = &self.forest.loops[inner as usize];
        if k.blocks.len() != 1 || k.parent == kNoId {
            return false;
        }
        let j = &self.forest.loops[k.parent as usize];
        if j.blocks.len() != 3 || j.header == k.header {
            return false;
        }
        self.outer = j.header;
        self.inner = k.header;
        self.exit = kNoId;
        for &b in &j.blocks {
            if b != self.outer && b != self.inner {
                self.exit = b;
            }
        }
        {
            let enter = r!(
                body_ref,
                instructions,
                r!(body_ref, blocks, self.outer).last
            );
            let repeat = r!(
                body_ref,
                instructions,
                r!(body_ref, blocks, self.inner).last
            );
            let back = r!(body_ref, instructions, r!(body_ref, blocks, self.exit).last);
            if enter.op != Opcode::Jump
                || enter.ops[0].index != self.inner
                || repeat.op != Opcode::Branch
                || back.op != Opcode::Branch
            {
                return false;
            }
            if !((repeat.ops[1].index == self.inner && repeat.ops[2].index == self.exit)
                || (repeat.ops[2].index == self.inner && repeat.ops[1].index == self.exit))
            {
                return false;
            }
            if back.ops[1].index != self.outer && back.ops[2].index != self.outer {
                return false;
            }
            self.after = if back.ops[1].index == self.outer {
                back.ops[2].index
            } else {
                back.ops[1].index
            };
        }
        self.after != self.outer && self.after != self.exit && self.after != self.inner
    }
    fn read_outer(&mut self) -> Result<bool, BadAlloc> {
        let body_ref = &*self.c.body;
        self.outer_phis.clear();
        self.outer_code.clear();
        self.first_store = kNoId;
        {
            let last = r!(body_ref, blocks, self.outer).last;
            let mut i = r!(body_ref, blocks, self.outer).first;
            while i != last {
                let inst = r!(body_ref, instructions, i);
                if inst.op == Opcode::Phi {
                    if inst.extra_count != 4 {
                        return Ok(false);
                    }
                    crate::compat::cpp_try!(vector::push(&mut self.outer_phis, i));
                    self.varying[inst.result as usize] = 1;
                } else if inst.op == Opcode::Store
                    && self.first_store == kNoId
                    && inst.flags & IF_VOLATILE.0 == 0
                {
                    self.first_store = i;
                } else if is_pure(&inst) && inst.extra_count == 0 && inst.op != Opcode::Load {
                    crate::compat::cpp_try!(vector::push(&mut self.outer_code, i));
                    self.varying[inst.result as usize] = 1;
                } else {
                    return Ok(false);
                }
                i = r!(body_ref, instructions, i).next;
            }
        }
        Ok(!self.outer_phis.is_empty())
    }
    fn read_exit(&mut self) -> Result<bool, BadAlloc> {
        let body_ref = &*self.c.body;
        self.exit_code.clear();
        self.relays.clear();
        self.last_store = kNoId;
        {
            let last = r!(body_ref, blocks, self.exit).last;
            let mut i = r!(body_ref, blocks, self.exit).first;
            while i != last {
                let inst = r!(body_ref, instructions, i);
                if inst.op == Opcode::Store
                    && self.last_store == kNoId
                    && inst.flags & IF_VOLATILE.0 == 0
                {
                    self.last_store = i;
                    i = r!(body_ref, instructions, i).next;
                    continue;
                }
                if inst.op == Opcode::Phi && inst.extra_count == 2 {
                    crate::compat::cpp_try!(vector::push(&mut self.relays, i));
                    self.varying[inst.result as usize] = kRelay;
                    i = r!(body_ref, instructions, i).next;
                    continue;
                }
                if !is_pure(&inst)
                    || inst.op == Opcode::Phi
                    || inst.op == Opcode::Load
                    || inst.extra_count != 0
                {
                    return Ok(false);
                }
                let mut clean = true;
                crate::compat::cpp_try!(for_each_operand_const::<BadAlloc>(
                    body_ref,
                    &inst,
                    |&v| {
                        clean = clean
                            && !self.defined_in(v, self.inner)
                            && !(v.kind == ValueKind::Temp
                                && self.varying[v.index as usize] == kRelay);
                        Ok(())
                    },
                ));
                if !clean {
                    return Ok(false);
                }
                crate::compat::cpp_try!(vector::push(&mut self.exit_code, i));
                self.varying[inst.result as usize] = 1;
                i = r!(body_ref, instructions, i).next;
            }
            if self.last_store == kNoId
                || self.defined_in(r!(body_ref, instructions, last).ops[0], self.inner)
            {
                return Ok(false);
            }
            self.cell = r!(body_ref, instructions, self.last_store).ops[1];
            if self.defined_in(self.cell, self.inner)
                || (self.cell.kind == ValueKind::Temp
                    && self.varying[self.cell.index as usize] == kRelay)
            {
                return Ok(false);
            }
            for &phi in &self.outer_phis {
                if self.defined_in(
                    phi_incoming(body_ref, &r!(body_ref, instructions, phi), self.exit),
                    self.inner,
                ) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
    fn read_inner(&mut self) -> Result<bool, BadAlloc> {
        let body_ref = &*self.c.body;
        self.inner_phis.clear();
        self.inner_code.clear();
        self.sum = kNoId;
        {
            let mut stored = r!(body_ref, instructions, self.last_store).ops[0];
            if stored.kind == ValueKind::Temp && self.varying[stored.index as usize] == kRelay {
                stored = r!(
                    body_ref,
                    operands,
                    r!(
                        body_ref,
                        instructions,
                        r!(body_ref, temps, stored.index).def
                    )
                    .extra_first
                        + 1
                );
            }
            let mut i = r!(body_ref, blocks, self.inner).first;
            while r!(body_ref, instructions, i).op == Opcode::Phi {
                let phi = r!(body_ref, instructions, i);
                if phi.extra_count != 4 || phi.r#type.is_object() {
                    return Ok(false);
                }
                if phi_incoming(body_ref, &phi, self.inner) == stored {
                    if self.sum != kNoId {
                        return Ok(false);
                    }
                    self.sum = i;
                    self.start = phi_incoming(body_ref, &phi, self.outer);
                    self.varying[phi.result as usize] = 1;
                } else {
                    crate::compat::cpp_try!(vector::push(&mut self.inner_phis, i));
                }
                i = r!(body_ref, instructions, i).next;
            }
            if self.sum == kNoId || self.varies(self.start) {
                return Ok(false);
            }
            let last = r!(body_ref, blocks, self.inner).last;
            while i != last {
                let inst = r!(body_ref, instructions, i);
                if self.inner_code.len() == kNestInstructions {
                    return Ok(false);
                }
                let mut moves = inst.op == Opcode::Load;
                if moves && inst.flags & IF_VOLATILE.0 != 0 {
                    return Ok(false);
                }
                if !moves && (!is_pure(&inst) || inst.extra_count != 0) {
                    return Ok(false);
                }
                crate::compat::cpp_try!(for_each_operand_const::<BadAlloc>(
                    body_ref,
                    &inst,
                    |&v| {
                        moves = moves || self.varies(v);
                        Ok(())
                    },
                ));
                self.varying[inst.result as usize] = u8::from(moves);
                crate::compat::cpp_try!(vector::push(&mut self.inner_code, i));
                i = r!(body_ref, instructions, i).next;
            }
            if self.varies(r!(body_ref, instructions, last).ops[0]) {
                return Ok(false);
            }
            for &phi in &self.inner_phis {
                let inst = r!(body_ref, instructions, phi);
                if self.varies(phi_incoming(body_ref, &inst, self.outer))
                    || self.varies(phi_incoming(body_ref, &inst, self.inner))
                {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }
    fn step_of(&self, phi: &Instruction, out: &mut i64) -> bool {
        let body_ref = &*self.c.body;
        {
            let loop_id = self.c.block_of[r!(body_ref, temps, phi.result).def as usize];
            let latch = if loop_id == self.outer {
                self.exit
            } else {
                self.inner
            };
            let next = phi_incoming(body_ref, phi, latch);
            if next.kind != ValueKind::Temp || next.index < body_ref.parameter_count {
                return false;
            }
            let mut step = r!(body_ref, instructions, r!(body_ref, temps, next.index).def);
            if step.op == Opcode::Convert
                && ConvertOp(step.sub) == ConvertOp::SExt
                && step.ops[0].kind == ValueKind::Temp
            {
                step = r!(
                    body_ref,
                    instructions,
                    r!(body_ref, temps, step.ops[0].index).def
                );
            }
            if (step.op != Opcode::Binary && step.op != Opcode::Index)
                || step.ops[1].kind != ValueKind::Integer
            {
                return false;
            }
            let by = r!(body_ref, literals, step.ops[1].index).low as i64;
            if step.op == Opcode::Index {
                *out = by.wrapping_mul(storage_bytes(step.r#type) as i64);
                return true;
            }
            let op = BinaryOp(step.sub);
            if op != BinaryOp::Add && op != BinaryOp::Sub {
                return false;
            }
            *out = if op == BinaryOp::Add {
                by
            } else {
                by.wrapping_neg()
            };
            true
        }
    }
    fn stride(&self, v: Value, loop_id: BlockId, out: &mut i64, depth: u32) -> bool {
        let body_ref = &*self.c.body;
        *out = 0;
        {
            if v.kind != ValueKind::Temp || v.index < body_ref.parameter_count {
                return true;
            }
            let def = r!(body_ref, temps, v.index).def;
            if def == kNoId
                || !in_loop(
                    &self.forest,
                    self.forest.innermost[self.outer as usize],
                    self.c.block_of[def as usize],
                )
            {
                return true;
            }
            if depth == 0 {
                return false;
            }
            let inst = r!(body_ref, instructions, def);
            let (mut a, mut b) = (0, 0);
            match inst.op {
                Opcode::Phi => self.c.block_of[def as usize] != loop_id || self.step_of(&inst, out),
                Opcode::Copy | Opcode::Convert => {
                    (inst.op == Opcode::Copy || ConvertOp(inst.sub) == ConvertOp::SExt)
                        && self.stride(inst.ops[0], loop_id, out, depth - 1)
                }
                Opcode::Index => {
                    if !self.stride(inst.ops[0], loop_id, &mut a, depth - 1)
                        || !self.stride(inst.ops[1], loop_id, &mut b, depth - 1)
                    {
                        return false;
                    }
                    *out = a.wrapping_add(b.wrapping_mul(storage_bytes(inst.r#type) as i64));
                    true
                }
                Opcode::Binary => {
                    let op = BinaryOp(inst.sub);
                    if !self.stride(inst.ops[0], loop_id, &mut a, depth - 1)
                        || !self.stride(inst.ops[1], loop_id, &mut b, depth - 1)
                    {
                        return false;
                    }
                    if op == BinaryOp::Add || op == BinaryOp::Sub {
                        *out = if op == BinaryOp::Add {
                            a.wrapping_add(b)
                        } else {
                            a.wrapping_sub(b)
                        };
                    } else if op == BinaryOp::Mul && inst.ops[1].kind == ValueKind::Integer {
                        *out = a.wrapping_mul(r!(body_ref, literals, inst.ops[1].index).low as i64);
                    } else {
                        return a == 0 && b == 0;
                    }
                    true
                }
                _ => false,
            }
        }
    }
    fn pays(&self) -> bool {
        let body_ref = &*self.c.body;
        {
            let cell = locate(body_ref, self.cell);
            if cell.root.kind != ValueKind::Symbol && cell.root.kind != ValueKind::Slot {
                return false;
            }
            let store = r!(body_ref, instructions, self.last_store);
            let mut step = 0;
            if !self.stride(self.cell, self.outer, &mut step, kStrideDepth)
                || step != storage_bytes(store.r#type) as i64
            {
                return false;
            }
            let mut blocked = false;
            for &id in &self.inner_code {
                let inst = r!(body_ref, instructions, id);
                if inst.op != Opcode::Load {
                    continue;
                }
                let from = locate(body_ref, inst.ops[0]);
                if (from.root.kind != ValueKind::Symbol && from.root.kind != ValueKind::Slot)
                    || from.root == cell.root
                {
                    return false;
                }
                let bytes = storage_bytes(inst.r#type) as i64;
                let (mut along, mut across) = (0, 0);
                if !self.stride(inst.ops[0], self.outer, &mut across, kStrideDepth)
                    || !self.stride(inst.ops[0], self.inner, &mut along, kStrideDepth)
                    || (across != 0 && across != bytes)
                {
                    return false;
                }
                blocked = blocked || (along != 0 && along != bytes && along != -bytes);
            }
            if !blocked {
                return false;
            }
            if self.first_store == kNoId {
                return true;
            }
            let first = r!(body_ref, instructions, self.first_store);
            first.ops[1] == self.cell
                && first.r#type.kind() == store.r#type.kind()
                && self.same_value(first.ops[0], self.start)
        }
    }
    fn copy_of(&self, v: Value) -> Value {
        if v.kind == ValueKind::Temp && self.copies[v.index as usize].kind != ValueKind::None {
            self.copies[v.index as usize]
        } else {
            v
        }
    }
    fn add_first_values(&mut self) -> Result<BlockId, BadAlloc> {
        // Every append receives a local copy; no table reference survives growth.
        // Closures borrow only their current scratch arguments and the body
        // they are handed.
        let block = crate::compat::cpp_try!(append_block(&mut self.c.body, BlockKind::ForBody));
        crate::compat::cpp_try!(vector::assign(
            &mut self.copies,
            self.c.body.temps.len(),
            Value::none(),
        ));
        let mut list = Vec::new();
        let clone = |body: &mut FunctionBody,
                     id: InstId,
                     list: &mut Vec<InstId>|
         -> Result<InstId, BadAlloc> {
            let mut copy = r!(body, instructions, id);
            copy.next = kNoId;
            let appended = append_instruction(body, copy);
            let made = crate::compat::cpp_try!(appended);
            crate::compat::cpp_try!(vector::push(list, made));
            Ok(made)
        };
        let mut phis = Vec::new();
        for &id in &self.outer_phis {
            let body = &mut *self.c.body;
            let phi = r!(body, instructions, id);
            let made = crate::compat::cpp_try!(clone(body, id, &mut list));
            let edges = [
                r!(body, operands, phi.extra_first),
                r!(body, operands, phi.extra_first + 1),
                r!(body, operands, phi.extra_first + 2),
                r!(body, operands, phi.extra_first + 3),
            ];
            let appended = append_operands(body, &edges, 4);
            let first = crate::compat::cpp_try!(appended);
            w!(body, instructions, made).extra_first = first;
            let temp = crate::compat::cpp_try!(append_temp(body, phi.r#type, made));
            w!(body, instructions, made).result = temp;
            self.copies[phi.result as usize] = Value::temp(temp);
            crate::compat::cpp_try!(vector::push(&mut phis, made));
        }
        let copy_code = move |this: &mut Self,
                              id: InstId,
                              list: &mut Vec<InstId>|
              -> Result<InstId, BadAlloc> {
            let made = crate::compat::cpp_try!(clone(&mut this.c.body, id, list));
            for k in 0..3 {
                let v = this.copy_of(r!(this.c.body, instructions, made).ops[k]);
                w!(this.c.body, instructions, made).ops[k] = v;
            }
            let was = r!(this.c.body, instructions, made).result;
            if was != kNoId {
                let ty = r!(this.c.body, temps, was).r#type;
                let temp = crate::compat::cpp_try!(append_temp(&mut this.c.body, ty, made));
                w!(this.c.body, instructions, made).result = temp;
                this.copies[was as usize] = Value::temp(temp);
            }
            Ok(made)
        };
        for k in 0..self.outer_code.len() {
            crate::compat::cpp_try!(copy_code(self, self.outer_code[k], &mut list));
        }
        for k in 0..self.exit_code.len() {
            crate::compat::cpp_try!(copy_code(self, self.exit_code[k], &mut list));
        }
        let write = crate::compat::cpp_try!(clone(&mut self.c.body, self.last_store, &mut list));
        w!(self.c.body, instructions, write).ops[0] = self.start;
        let cell = self.copy_of(self.cell);
        w!(self.c.body, instructions, write).ops[1] = cell;
        let back = r!(
            self.c.body,
            instructions,
            r!(self.c.body, blocks, self.exit).last
        );
        let last = r!(self.c.body, blocks, self.exit).last;
        let branch = crate::compat::cpp_try!(clone(&mut self.c.body, last, &mut list,));
        let cond = self.copy_of(back.ops[0]);
        w!(self.c.body, instructions, branch).ops[0] = cond;
        let stay = if back.ops[1].index == self.outer {
            1
        } else {
            2
        };
        w!(self.c.body, instructions, branch).ops[stay] = Value::block(block);
        w!(self.c.body, instructions, branch).ops[3 - stay] = Value::block(self.inner);
        for &id in &phis {
            let phi = r!(self.c.body, instructions, id);
            for k in (0..4).step_by(2) {
                if r!(self.c.body, operands, phi.extra_first + k).index == self.exit {
                    w!(self.c.body, operands, phi.extra_first + k) = Value::block(block);
                    let v = self.copy_of(r!(self.c.body, operands, phi.extra_first + k + 1));
                    w!(self.c.body, operands, phi.extra_first + k + 1) = v;
                }
            }
        }
        self.set_block(block, &list);
        Ok(block)
    }
    fn set_block(&mut self, block: BlockId, list: &[InstId]) {
        let body_ref = &mut *self.c.body;
        w!(body_ref, blocks, block).first = list[0];
        w!(body_ref, blocks, block).last = *list.last().unwrap();
        for k in 0..list.len() {
            w!(body_ref, instructions, list[k]).next = if k + 1 < list.len() {
                list[k + 1]
            } else {
                kNoId
            };
        }
    }
    fn rewrite(&mut self, preheader: BlockId) -> Result<(), BadAlloc> {
        let first = crate::compat::cpp_try!(self.add_first_values());
        {
            let enter = r!(self.c.body, blocks, self.outer).last;
            let repeat = r!(self.c.body, blocks, self.inner).last;
            let back = r!(self.c.body, blocks, self.exit).last;
            let last = r!(self.c.body, blocks, preheader).last;
            w!(self.c.body, instructions, last).ops[0] = Value::block(first);
            rename_phi_incoming(&mut self.c.body, self.outer, preheader, self.inner);
            rename_phi_incoming(&mut self.c.body, self.outer, self.exit, self.outer);
            rename_phi_incoming(&mut self.c.body, self.inner, self.outer, first);
            rename_phi_incoming(&mut self.c.body, self.inner, self.inner, self.exit);
            let mut load =
                make_instruction(Opcode::Load, r!(self.c.body, instructions, self.sum).r#type);
            load.result = r!(self.c.body, instructions, self.sum).result;
            load.ops[0] = self.cell;
            load.flags = r!(self.c.body, instructions, self.last_store).flags;
            w!(self.c.body, instructions, self.sum) = load;
            let mut joined = Vec::new();
            crate::compat::cpp_try!(sequence::insert(&mut joined, &self.outer_phis));
            crate::compat::cpp_try!(sequence::insert(&mut joined, &self.outer_code));
            crate::compat::cpp_try!(sequence::insert(&mut joined, &self.exit_code));
            crate::compat::cpp_try!(vector::push(&mut joined, self.sum));
            crate::compat::cpp_try!(sequence::insert(&mut joined, &self.inner_code));
            let body_ref = &mut *self.c.body;
            for &id in &self.relays {
                let mut copy =
                    make_instruction(Opcode::Copy, r!(body_ref, instructions, id).r#type);
                copy.result = r!(body_ref, instructions, id).result;
                copy.ops[0] = r!(
                    body_ref,
                    operands,
                    r!(body_ref, instructions, id).extra_first + 1
                );
                w!(body_ref, instructions, id) = copy;
                crate::compat::cpp_try!(vector::push(&mut joined, id));
            }
            crate::compat::cpp_try!(vector::push(&mut joined, self.last_store));
            let leave = if r!(self.c.body, instructions, back).ops[1].index == self.outer {
                2
            } else {
                1
            };
            w!(self.c.body, instructions, back).ops[leave] = Value::block(self.exit);
            crate::compat::cpp_try!(vector::push(&mut joined, back));
            self.set_block(self.outer, &joined);
            let mut head = crate::compat::cpp_try!(sequence::copy(&self.inner_phis));
            w!(self.c.body, instructions, enter).ops[0] = Value::block(self.outer);
            crate::compat::cpp_try!(vector::push(&mut head, enter));
            self.set_block(self.inner, &head);
            let done = if r!(self.c.body, instructions, repeat).ops[1].index == self.inner {
                2
            } else {
                1
            };
            w!(self.c.body, instructions, repeat).ops[done] = Value::block(self.after);
            let mut one = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut one, 1, repeat));
            self.set_block(self.exit, &one);
            drop(one);
            let pos = self
                .c
                .body
                .layout
                .iter()
                .position(|&b| b == self.inner)
                .unwrap();
            self.c.body.layout.remove(pos);
            let where_ = self
                .c
                .body
                .layout
                .iter()
                .position(|&b| b == self.outer)
                .unwrap();
            // Same trivial forward-range insert capacity/failure semantics;
            // rotate the copied IDs into position after the fallible append.
            crate::compat::cpp_try!(sequence::insert(
                &mut self.c.body.layout,
                &[first, self.inner],
            ));
            (&mut self.c.body.layout)[where_..].rotate_right(2);
            #[cfg(not(feature = "telemetry-off"))]
            {
                (*self.c.stats).loops_interchanged =
                    (*self.c.stats).loops_interchanged.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.c.stats.loops_interchanged.pre_increment();
            }
        }
        Ok(())
    }
    fn run(&mut self) -> Result<bool, BadAlloc> {
        {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
            if self.forest.loops.len() < 2 {
                return Ok(false);
            }
            crate::compat::cpp_try!(self.c.entry_block_of(Some(&INTERCHANGE_LOOPS), true));
            let mut changed = false;
            let mut tried = Vec::new();
            crate::compat::cpp_try!(vector::assign(&mut tried, self.c.body.blocks.len(), 0u8));
            for _round in 0..16 {
                let mut one = false;
                let mut inner = 0;
                while inner < self.forest.loops.len() && !one {
                    if tried[self.forest.loops[inner].header as usize] != 0
                        || !self.read_shape(inner as u32)
                    {
                        inner += 1;
                        continue;
                    }
                    tried[self.inner as usize] = 1;
                    crate::compat::cpp_try!(vector::assign(
                        &mut self.varying,
                        self.c.body.temps.len(),
                        0,
                    ));
                    if !crate::compat::cpp_try!(self.read_outer())
                        || !crate::compat::cpp_try!(self.read_exit())
                        || !crate::compat::cpp_try!(self.read_inner())
                        || !self.pays()
                    {
                        inner += 1;
                        continue;
                    }
                    let parent = self.forest.loops[inner].parent;
                    if self.forest.loops[parent as usize].preheader == kNoId {
                        one = crate::compat::cpp_try!(make_loop_preheader(
                            &mut self.c.body,
                            &self.c.cfg,
                            &self.forest,
                            parent,
                        ));
                        tried[self.inner as usize] = 0;
                        inner += 1;
                        continue;
                    }
                    crate::compat::cpp_try!(
                        self.rewrite(self.forest.loops[parent as usize].preheader)
                    );
                    one = true;
                    inner += 1;
                }
                if !one {
                    break;
                }
                changed = true;
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
                crate::compat::cpp_try!(
                    map_instruction_blocks(&self.c.body, &mut self.c.block_of,)
                );
                self.c.invalidate_block_of();
                crate::compat::cpp_try!(vector::resize(&mut tried, self.c.body.blocks.len(), 0,));
            }
            Ok(changed)
        }
    }
}
impl Drop for LoopInterchange<'_, '_> {
    fn drop(&mut self) {
        drop(std::mem::take(&mut self.copies));
        drop(std::mem::take(&mut self.varying));
        drop(std::mem::take(&mut self.relays));
        drop(std::mem::take(&mut self.exit_code));
        drop(std::mem::take(&mut self.inner_code));
        drop(std::mem::take(&mut self.inner_phis));
        drop(std::mem::take(&mut self.outer_code));
        drop(std::mem::take(&mut self.outer_phis));
        drop(std::mem::take(&mut self.forest));
    }
}
pub static INTERCHANGE_LOOPS: PassFunction = PassFunction {
    run: interchange_loops,
};
pub fn interchange_loops(context: &mut FunctionContext) -> Result<bool, BadAlloc> {
    let mut pass = LoopInterchange::new(context);
    pass.run()
}
