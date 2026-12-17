use super::super::loops_cpp::locate;
use super::*;

struct ByteCopy {
    step: InstId,
    advance: InstId,
    read: InstId,
    write: InstId,
    bound: Value,
    word: Type,
    slot: u32,
}

// Account for the entire body: two phis, two adds, two addresses,
// the four memory operations in order, the test and the branch.
// This leaves no room for other effects or loop-carried values.
fn copy_memory(body: &FunctionBody, first: InstId) -> Option<[InstId; 4]> {
    let mut memory = [kNoId; 4];
    let mut n = 0;
    let mut id = first;
    for _ in 0..12 {
        if id == kNoId {
            return None;
        }
        let i = &body.instructions[id as usize];
        if i.op == Opcode::Load || i.op == Opcode::Store {
            if n == 4 || i.flags & IF_VOLATILE.0 != 0 {
                return None;
            }
            memory[n] = id;
            n += 1;
        }
        id = i.next;
    }
    if id == kNoId && n == 4 {
        Some(memory)
    } else {
        None
    }
}

impl ShortLoopUnrolling<'_, '_> {
    // A consuming array iterator stores its new cursor before reading the
    // byte, then reloads the cursor after writing through the output pointer.
    // Trace both inductions, allowing either phi order and either spelling
    // of the nonzero test.
    fn byte_copy(&self, s: &Shape) -> Option<ByteCopy> {
        if !s.stays_true || s.header != s.latch || !self.body().code_labels.is_empty() {
            return None;
        }
        let body = self.body();
        let block = &body.blocks[s.header as usize];
        let inst = |id: InstId| &body.instructions[id as usize];
        let def = |v: Value, op: Opcode| {
            if v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                let id = body.temps[v.index as usize].def;
                if id != kNoId && self.block_of[id as usize] == s.header && inst(id).op == op {
                    return Some(id);
                }
            }
            None
        };
        let constant = |v: Value| {
            if v.is(ValueKind::Integer) {
                Some(body.literals[v.index as usize].low)
            } else {
                None
            }
        };
        let test = inst(body.temps[s.truth.index as usize].def);
        if test.next != block.last
            || test.r#type.kind() != TypeKind::I64
            || !((test.op == Opcode::Compare && test.sub == ComparePredicate::Ne.0)
                || (test.op == Opcode::Binary && test.sub == BinaryOp::Sub.0))
        {
            return None;
        }
        let (value, bound) = if test.ops[0].is(ValueKind::Integer) {
            (test.ops[1], test.ops[0])
        } else {
            (test.ops[0], test.ops[1])
        };
        let width = constant(bound)?;
        let word = Type::scalar(match width {
            2 => TypeKind::U16,
            4 => TypeKind::U32,
            8 => TypeKind::I64,
            16 => TypeKind::I128,
            _ => return None,
        });
        let reload = def(value, Opcode::Load)?;
        let [save, read, write, last] = copy_memory(body, block.first)?;
        if last != reload
            || inst(save).op != Opcode::Store
            || inst(save).r#type.kind() != TypeKind::I64
            || inst(save).ops[1] != inst(reload).ops[0]
            || inst(read).op != Opcode::Load
            || inst(read).r#type.kind() != TypeKind::U8
            || inst(write).op != Opcode::Store
            || inst(write).r#type != inst(read).r#type
            || inst(write).ops[0] != Value::temp(inst(read).result)
            || self.uses[inst(read).result as usize] != 1
        {
            return None;
        }
        let source = inst(def(inst(read).ops[0], Opcode::Index)?);
        let dest = inst(def(inst(write).ops[1], Opcode::Index)?);
        let induction = |index: &Instruction| {
            let phi = inst(def(index.ops[1], Opcode::Phi)?);
            if storage_bytes(index.r#type) != 1
                || self.uses[index.result as usize] != 1
                || self.uses[phi.result as usize] != 2
                || phi.extra_count != 4
                || phi.r#type.kind() != TypeKind::I64
            {
                return None;
            }
            Some(phi)
        };
        let cursor = induction(source)?;
        let out = induction(dest)?;
        let step = def(inst(save).ops[0], Opcode::Binary)?;
        let advance = def(phi_incoming(body, out, s.header), Opcode::Binary)?;
        let increments = |id: InstId, phi: &Instruction| {
            let add = inst(id);
            add.sub == BinaryOp::Add.0
                && add.ops[0] == Value::temp(phi.result)
                && constant(add.ops[1]) == Some(1)
        };
        if cursor.result == out.result
            || !increments(step, cursor)
            || !increments(advance, out)
            || phi_incoming(body, cursor, s.header) != value
            || constant(phi_incoming(body, cursor, s.pre)) != Some(0)
        {
            return None;
        }
        // Both local ranges must fit and be disjoint. A pointer parameter
        // or loaded pointer cannot name the unescaped current-frame slot.
        let bytes = locate(body, source.ops[0]);
        let pos = locate(body, inst(save).ops[1]);
        if !bytes.known
            || !pos.known
            || !bytes.root.is(ValueKind::Slot)
            || bytes.root != pos.root
            || bytes.offset < 0
            || pos.offset < 0
        {
            return None;
        }
        let slot = bytes.root.index;
        let size = storage_bytes(body.slots[slot as usize].r#type);
        let a = bytes.offset as u64;
        let b = pos.offset as u64;
        if a + width > size || b + 8 > size || (a < b + 8 && b < a + width) {
            return None;
        }
        let output = locate(body, dest.ops[0]).root;
        if !output.is(ValueKind::Temp) {
            return None;
        }
        if output.index >= body.parameter_count {
            let producer = body.temps[output.index as usize].def;
            if producer == kNoId || inst(producer).op != Opcode::Load {
                return None;
            }
        }
        Some(ByteCopy {
            step,
            advance,
            read,
            write,
            bound,
            word,
            slot,
        })
    }

    pub(super) fn fold_byte_copy(
        &mut self,
        s: &Shape,
        escaped: &mut Option<Vec<u8>>,
    ) -> Result<bool, BadAlloc> {
        let Some(copy) = self.byte_copy(s) else {
            return Ok(false);
        };
        let slots = match escaped {
            Some(slots) => slots,
            None => escaped.insert(crate::compat::cpp_try!(escaped_slots(self.body(), true))),
        };
        if slots[copy.slot as usize] != 0 {
            return Ok(false);
        }
        let body = &mut *self.c.body;
        // Execute once at the initial addresses. The final cursor store
        // and the advanced output position remain observable at the exit.
        remove_phi_incoming(body, s.header, s.header);
        for id in [copy.step, copy.advance] {
            body.instructions[id as usize].ops[1] = copy.bound;
        }
        for id in [copy.read, copy.write] {
            let i = &mut body.instructions[id as usize];
            i.r#type = copy.word;
            i.flags &= !IF_TYPED.0;
        }
        let result = body.instructions[copy.read as usize].result;
        body.temps[result as usize].r#type = copy.word;
        let branch = body.blocks[s.header as usize].last;
        body.instructions[branch as usize] = Self::group_jump(Type::scalar(TypeKind::Void), s.exit);
        Ok(true)
    }
}
