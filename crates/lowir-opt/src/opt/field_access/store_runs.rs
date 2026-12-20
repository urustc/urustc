use super::*;

// Stores of the parts of one value to neighbouring places, as an unrolled
// byte copy or a hand-written little-endian write leaves them, become one
// store of the value: the parts are stored at once, and a later load of the
// whole finds a store it can be forwarded from.
const kRunStores: usize = 8;
const kCutDepth: u32 = 8;

#[derive(Clone, Copy)]
struct Part {
    store: InstId,
    place: Place,
    // The value the part is cut from, or none for a literal part.
    root: Value,
    // The part's first bit in root, or the literal itself.
    shift: u64,
}

impl<'a, 'ctx> FieldMoves<'a, 'ctx> {
    fn part_bytes(inst: &Instruction) -> u64 {
        if inst.op == Opcode::Store
            && inst.flags & IF_VOLATILE.0 == 0
            && matches!(
                inst.r#type.kind(),
                TypeKind::I8
                    | TypeKind::U8
                    | TypeKind::I16
                    | TypeKind::U16
                    | TypeKind::I32
                    | TypeKind::U32
            )
        {
            storage_bytes(inst.r#type)
        } else {
            0
        }
    }
    fn whole_bits(ty: Type) -> u64 {
        if matches!(
            ty.kind(),
            TypeKind::I8
                | TypeKind::U8
                | TypeKind::I16
                | TypeKind::U16
                | TypeKind::I32
                | TypeKind::U32
                | TypeKind::I64
        ) {
            storage_bytes(ty) * 8
        } else {
            0
        }
    }
    // The value and first bit that bits of v are cut from: right shifts by a
    // literal, truncations, and extensions the bits lie below are looked
    // through.
    fn cut_from(&self, mut v: Value, bits: u64) -> (Value, u64) {
        let mut shift = 0u64;
        for _ in 0..kCutDepth {
            let Some(def) = self.producer(v) else {
                break;
            };
            if def.op == Opcode::Convert {
                let from = Self::whole_bits(convert_source_type(&def));
                let op = ConvertOp(def.sub);
                let under = op == ConvertOp::Trunc
                    || ((op == ConvertOp::ZExt || op == ConvertOp::SExt) && shift + bits <= from);
                if from == 0 || !under || !def.ops[0].is(ValueKind::Temp) {
                    break;
                }
                v = def.ops[0];
            } else if def.op == Opcode::Binary
                && (BinaryOp(def.sub) == BinaryOp::UShr || BinaryOp(def.sub) == BinaryOp::Shr)
                && def.ops[1].is(ValueKind::Integer)
                && def.ops[0].is(ValueKind::Temp)
            {
                let by = self.body().literals[def.ops[1].index as usize];
                let width = Self::whole_bits(def.r#type);
                if by.high != 0 || width == 0 || shift + by.low + bits > width {
                    break;
                }
                shift += by.low;
                v = def.ops[0];
            } else {
                break;
            }
        }
        (v, shift)
    }
    fn part_of(&self, id: InstId, bytes: u64) -> Option<Part> {
        let inst = self.body().instructions[id as usize];
        let place = self.place_of(inst.ops[1]);
        let v = inst.ops[0];
        if v.is(ValueKind::Integer) {
            let literal = self.body().literals[v.index as usize];
            return Some(Part {
                store: id,
                place,
                root: Value::none(),
                shift: literal.low & (u64::MAX >> (64 - bytes * 8)),
            });
        }
        if !v.is(ValueKind::Temp)
            || Self::whole_bits(self.body().temps[v.index as usize].r#type) != bytes * 8
        {
            return None;
        }
        let (root, shift) = self.cut_from(v, bytes * 8);
        Some(Part {
            store: id,
            place,
            root,
            shift,
        })
    }
    fn before_in(&self, block: BlockId, id: InstId) -> InstId {
        let body = self.body();
        let mut prev = kNoId;
        let mut i = body.blocks[block as usize].first;
        while i != id && i != kNoId {
            prev = i;
            i = body.instructions[i as usize].next;
        }
        prev
    }
    // parts are in address order and count of them from first fill one
    // whole: every part lies beside the one below it and holds the next bits
    // of the same value, or every part is a literal.
    fn fills(&self, parts: &[Part], bytes: u64) -> bool {
        let low = parts[0];
        let total = bytes * 8 * parts.len() as u64;
        if !low.root.is(ValueKind::None) {
            let width = Self::whole_bits(self.body().temps[low.root.index as usize].r#type);
            if low.shift + total > width {
                return false;
            }
        }
        // A literal whole of eight bytes is stored from an immediate only
        // when it is a sign-extended half.
        if low.root.is(ValueKind::None) && total == 64 {
            let mut literal = 0u64;
            for (n, part) in parts.iter().enumerate() {
                literal |= part.shift << (n as u64 * bytes * 8);
            }
            if literal as i64 != i64::from(literal as i32) {
                return false;
            }
        }
        parts.iter().enumerate().all(|(n, part)| {
            let n = n as u64;
            part.place.offset == low.place.offset.wrapping_add((n * bytes) as i64)
                && part.root == low.root
                && (low.root.is(ValueKind::None) || part.shift == low.shift + n * bytes * 8)
        })
    }
    fn join_run(&mut self, block: BlockId, run: &mut [Part], bytes: u64) -> Result<bool, BadAlloc> {
        if run.len() < 2 {
            return Ok(false);
        }
        // Instruction order is the order the run was gathered in.
        let mut order = [kNoId; kRunStores];
        for (n, part) in run.iter().enumerate() {
            order[n] = part.store;
        }
        let gathered = run.len();
        run.sort_by_key(|part| part.place.offset);
        let target = self.c.context().program().target;
        let widest = if is_i386(target) || is_wasm(target) {
            4
        } else {
            8
        };
        let mut changed = false;
        let mut from = 0;
        while from + 1 < run.len() {
            let mut count = (widest / bytes) as usize;
            while count >= 2
                && (from + count > run.len() || !self.fills(&run[from..from + count], bytes))
            {
                count /= 2;
            }
            if count < 2 {
                from += 1;
                continue;
            }
            let parts = &run[from..from + count];
            let low = parts[0];
            let total = bytes * count as u64;
            let ty = Type::scalar(match total {
                2 => TypeKind::U16,
                4 => TypeKind::U32,
                _ => TypeKind::I64,
            });
            // The whole is stored where the last part was.
            let last = order[..gathered]
                .iter()
                .rev()
                .copied()
                .find(|id| parts.iter().any(|part| part.store == *id))
                .unwrap();
            let location = self.body().instructions[last as usize].location;
            let address = self.body().instructions[low.store as usize].ops[1];
            let mut prev = self.before_in(block, last);
            let value = if low.root.is(ValueKind::None) {
                let mut literal = 0u64;
                for (n, part) in parts.iter().enumerate() {
                    literal |= part.shift << (n as u64 * bytes * 8);
                }
                integer_value(
                    self.body_mut(),
                    Literal {
                        low: literal,
                        high: 0,
                    },
                )?
            } else {
                let mut value = low.root;
                let from_type = self.body().temps[value.index as usize].r#type;
                if low.shift != 0 {
                    let mut down = make_instruction(Opcode::Binary, from_type);
                    down.sub = BinaryOp::UShr.0;
                    down.ops[0] = value;
                    down.ops[1] = integer_value(
                        self.body_mut(),
                        Literal {
                            low: low.shift,
                            high: 0,
                        },
                    )?;
                    down.location = location;
                    value = self.emit_before(block, &mut prev, down)?;
                }
                if Self::whole_bits(from_type) != total * 8 {
                    let mut cut = make_instruction(Opcode::Convert, ty);
                    cut.sub = ConvertOp::Trunc.0;
                    cut.ops[0] = value;
                    cut.location = location;
                    set_convert_source_type(&mut cut, from_type);
                    value = self.emit_before(block, &mut prev, cut)?;
                }
                value
            };
            let store_type = if value.is(ValueKind::Temp) {
                self.body().temps[value.index as usize].r#type
            } else {
                ty
            };
            let store = &mut self.body_mut().instructions[last as usize];
            store.r#type = store_type;
            store.ops[0] = value;
            store.ops[1] = address;
            store.flags &= !IF_TYPED.0;
            for part in &run[from..from + count] {
                let id = part.store;
                if id != last {
                    let before = self.before_in(block, id);
                    unlink_after(self.body_mut(), block, before, id);
                }
            }
            changed = true;
            from += count;
        }
        Ok(changed)
    }
    fn emit_before(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        inst: Instruction,
    ) -> Result<Value, BadAlloc> {
        let body = self.body_mut();
        let id = append_instruction(&mut *body, inst)?;
        let temp = append_temp(body, inst.r#type, id)?;
        body.instructions[id as usize].result = temp;
        insert_after(body, block, *prev, id);
        *prev = id;
        Ok(Value::temp(temp))
    }
    pub(super) fn join_parts(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        for n in 0..self.body().layout.len() {
            let block = self.body().layout[n];
            let mut run = [Part {
                store: kNoId,
                place: Place {
                    root: Value::none(),
                    index: Value::none(),
                    scale: 0,
                    offset: 0,
                },
                root: Value::none(),
                shift: 0,
            }; kRunStores];
            let mut held = 0usize;
            let mut bytes = 0u64;
            let mut i = self.body().blocks[block as usize].first;
            loop {
                let Some(inst) = chain!(self.body()).get(i as usize).copied() else {
                    assert!(i == kNoId, "invalid instruction link");
                    break;
                };
                let next = inst.next;
                let size = Self::part_bytes(&inst);
                let part = if size != 0 {
                    self.part_of(i, size)
                } else {
                    None
                };
                let joins = part.is_some_and(|part| {
                    held != 0
                        && held < kRunStores
                        && size == bytes
                        && part.place.root == run[0].place.root
                        && part.place.index == run[0].place.index
                        && part.place.scale == run[0].place.scale
                        && run[..held].iter().all(|other| {
                            let apart = part.place.offset.wrapping_sub(other.place.offset);
                            apart >= bytes as i64 || apart <= -(bytes as i64)
                        })
                });
                if joins {
                    run[held] = part.unwrap();
                    held += 1;
                } else if part.is_some() || !is_pure(&inst) || inst.op == Opcode::Phi {
                    // The run ends at anything that may read or write memory.
                    if self.join_run(block, &mut run[..held], bytes)? {
                        changed = true;
                    }
                    held = 0;
                    if let Some(part) = part {
                        run[0] = part;
                        held = 1;
                        bytes = size;
                    }
                }
                i = next;
            }
            if self.join_run(block, &mut run[..held], bytes)? {
                changed = true;
            }
        }
        Ok(changed)
    }
}
