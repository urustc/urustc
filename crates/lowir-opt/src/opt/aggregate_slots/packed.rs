use super::*;
impl<'a, 'ctx> AggregateSlots<'a, 'ctx> {
    fn packed_field(&self, slot: SlotId, offset: u64) -> u32 {
        let fields = &self.analysis.facts[slot as usize].fields;
        let mut k = 0;
        while !(fields[k].offset <= offset
            && offset
                < fields[k]
                    .offset
                    .wrapping_add(storage_bytes(fields[k].r#type)))
        {
            k += 1;
        }
        k as u32
    }
    pub(super) fn load_packed(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        slot: SlotId,
        offset: u64,
    ) -> Result<(), BadAlloc> {
        // Snapshot the original instruction and field before emit can grow
        // body vectors; no reference spans growth.
        let k = self.packed_field(slot, offset);
        let original = self.function.body().instructions[id as usize];
        let f = self.analysis.facts[slot as usize].fields[k as usize];
        let wide = f.r#type;
        let mut load = make_instruction(Opcode::Load, wide);
        load.ops[0] = Value::slot(self.first_field[slot as usize].wrapping_add(k));
        load.location = original.location;
        *prev = crate::compat::cpp_try!(self.emit(block, *prev, load, wide));
        let mut bits = Value::temp(self.function.body().instructions[*prev as usize].result);
        if offset > f.offset {
            let mut shift = make_instruction(Opcode::Binary, wide);
            shift.sub = BinaryOp::UShr.0;
            shift.ops[0] = bits;
            shift.ops[1] = crate::compat::cpp_try!(integer_value(
                self.function.body_mut(),
                integer_literal(8u64.wrapping_mul(offset.wrapping_sub(f.offset)) as i64),
            ));
            shift.location = original.location;
            *prev = crate::compat::cpp_try!(self.emit(block, *prev, shift, wide));
            bits = Value::temp(self.function.body().instructions[*prev as usize].result);
        }
        if original.r#type.kind() == TypeKind::I128 && offset == f.offset {
            let wide128 = original.r#type;
            let mut lo_ext = make_instruction(Opcode::Convert, wide128);
            lo_ext.sub = ConvertOp::ZExt.0;
            lo_ext.ops[0] = bits;
            set_convert_source_type(&mut lo_ext, wide);
            lo_ext.location = original.location;
            *prev = self.emit(block, *prev, lo_ext, wide128)?;
            let lo_w = Value::temp(self.function.body().instructions[*prev as usize].result);
            let mut high = make_instruction(Opcode::Load, wide);
            high.ops[0] = Value::slot(self.first_field[slot as usize] + k + 1);
            high.location = original.location;
            *prev = self.emit(block, *prev, high, wide)?;
            let hi_v = Value::temp(self.function.body().instructions[*prev as usize].result);
            let mut hi_ext = make_instruction(Opcode::Convert, wide128);
            hi_ext.sub = ConvertOp::ZExt.0;
            hi_ext.ops[0] = hi_v;
            set_convert_source_type(&mut hi_ext, wide);
            hi_ext.location = original.location;
            *prev = self.emit(block, *prev, hi_ext, wide128)?;
            let hi_w = Value::temp(self.function.body().instructions[*prev as usize].result);
            let mut shift = make_instruction(Opcode::Binary, wide128);
            shift.sub = BinaryOp::Shl.0;
            shift.ops[0] = hi_w;
            shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(64))?;
            shift.location = original.location;
            *prev = self.emit(block, *prev, shift, wide128)?;
            let hi_s = Value::temp(self.function.body().instructions[*prev as usize].result);
            let mut merge = make_instruction(Opcode::Binary, wide128);
            merge.sub = BinaryOp::Or.0;
            merge.ops[0] = lo_w;
            merge.ops[1] = hi_s;
            merge.location = original.location;
            merge.result = original.result;
            merge.next = original.next;
            self.function.body_mut().instructions[id as usize] = merge;
            return Ok(());
        }
        // The shift above extracted the low bytes. Merge the remaining high
        // bytes from the next chunk into the upper part of the result.
        if original.r#type.kind() == TypeKind::I64 && offset > f.offset {
            let low_bits =
                8u64.wrapping_mul(8u64.wrapping_sub(offset.wrapping_sub(f.offset))) as i64;
            let hi_ty = self.analysis.facts[slot as usize].fields[(k + 1) as usize].r#type;
            let mut high = make_instruction(Opcode::Load, hi_ty);
            high.ops[0] = Value::slot(self.first_field[slot as usize] + k + 1);
            high.location = original.location;
            *prev = self.emit(block, *prev, high, hi_ty)?;
            let mut hi_val = Value::temp(self.function.body().instructions[*prev as usize].result);
            if storage_bytes(hi_ty) < storage_bytes(wide) {
                let mut ext = make_instruction(Opcode::Convert, wide);
                ext.sub = ConvertOp::ZExt.0;
                ext.ops[0] = hi_val;
                set_convert_source_type(&mut ext, hi_ty);
                ext.location = original.location;
                *prev = self.emit(block, *prev, ext, wide)?;
                hi_val = Value::temp(self.function.body().instructions[*prev as usize].result);
            }
            let mut shift = make_instruction(Opcode::Binary, wide);
            shift.sub = BinaryOp::Shl.0;
            shift.ops[0] = hi_val;
            shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(low_bits))?;
            shift.location = original.location;
            *prev = self.emit(block, *prev, shift, wide)?;
            let mut merge = make_instruction(Opcode::Binary, wide);
            merge.sub = BinaryOp::Or.0;
            merge.ops[0] = bits;
            merge.ops[1] = Value::temp(self.function.body().instructions[*prev as usize].result);
            merge.location = original.location;
            merge.result = original.result;
            merge.next = original.next;
            self.function.body_mut().instructions[id as usize] = merge;
            return Ok(());
        }
        let bit_view = original.r#type.is_pointer()
            || original.r#type.kind() == TypeKind::F32
            || original.r#type.kind() == TypeKind::F64;
        if bit_view && storage_bytes(original.r#type) < storage_bytes(wide) {
            let word = filler_type(storage_bytes(original.r#type));
            let mut trunc = make_instruction(Opcode::Convert, word);
            trunc.sub = ConvertOp::Trunc.0;
            trunc.ops[0] = bits;
            set_convert_source_type(&mut trunc, wide);
            trunc.location = original.location;
            *prev = crate::compat::cpp_try!(self.emit(block, *prev, trunc, word));
            bits = Value::temp(self.function.body().instructions[*prev as usize].result);
        }
        let mut narrow = make_instruction(Opcode::Convert, original.r#type);
        narrow.sub = ConvertOp::Trunc.0;
        narrow.ops[0] = bits;
        set_convert_source_type(&mut narrow, wide);
        // An i1 occupies a full byte but a load observes only its low bit.
        if bit_view
            || (original.r#type.kind() != TypeKind::I1
                && storage_bytes(original.r#type) == storage_bytes(wide))
        {
            narrow.op = Opcode::Copy;
            narrow.sub = 0;
            narrow.immediate = 0;
        }
        narrow.result = original.result;
        narrow.next = original.next;
        narrow.location = original.location;
        self.function.body_mut().instructions[id as usize] = narrow;
        Ok(())
    }
    pub(super) fn store_packed(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        slot: SlotId,
        offset: u64,
    ) -> Result<(), BadAlloc> {
        let original = self.function.body().instructions[id as usize];
        if original.r#type.kind() == TypeKind::I128 && offset.is_multiple_of(8) {
            let k = self.packed_field(slot, offset);
            let word = self.analysis.facts[slot as usize].fields[k as usize].r#type;
            let lo_slot = Value::slot(self.first_field[slot as usize].wrapping_add(k));
            let hi_slot = Value::slot(self.first_field[slot as usize].wrapping_add(k + 1));
            let (lo_val, hi_val) = if original.ops[0].is(ValueKind::Integer) {
                let lit = self.function.body().literals[original.ops[0].index as usize];
                let lo = integer_value(self.function.body_mut(), integer_literal(lit.low as i64))?;
                let hi = integer_value(self.function.body_mut(), integer_literal(lit.high as i64))?;
                (lo, hi)
            } else {
                let mut lo_tr = make_instruction(Opcode::Convert, word);
                lo_tr.sub = ConvertOp::Trunc.0;
                lo_tr.ops[0] = original.ops[0];
                set_convert_source_type(&mut lo_tr, original.r#type);
                lo_tr.location = original.location;
                *prev = self.emit(block, *prev, lo_tr, word)?;
                let lo = Value::temp(self.function.body().instructions[*prev as usize].result);
                let mut shift = make_instruction(Opcode::Binary, original.r#type);
                shift.sub = BinaryOp::UShr.0;
                shift.ops[0] = original.ops[0];
                shift.ops[1] = integer_value(self.function.body_mut(), integer_literal(64))?;
                shift.location = original.location;
                *prev = self.emit(block, *prev, shift, original.r#type)?;
                let shifted = Value::temp(self.function.body().instructions[*prev as usize].result);
                let mut hi_tr = make_instruction(Opcode::Convert, word);
                hi_tr.sub = ConvertOp::Trunc.0;
                hi_tr.ops[0] = shifted;
                set_convert_source_type(&mut hi_tr, original.r#type);
                hi_tr.location = original.location;
                *prev = self.emit(block, *prev, hi_tr, word)?;
                let hi = Value::temp(self.function.body().instructions[*prev as usize].result);
                (lo, hi)
            };
            let mut lo_st = make_instruction(Opcode::Store, word);
            lo_st.ops[0] = lo_val;
            lo_st.ops[1] = lo_slot;
            lo_st.location = original.location;
            *prev = self.emit(block, *prev, lo_st, Type::scalar(TypeKind::Void))?;
            let mut hi_st = make_instruction(Opcode::Store, word);
            hi_st.ops[0] = hi_val;
            hi_st.ops[1] = hi_slot;
            hi_st.location = original.location;
            hi_st.next = original.next;
            self.function.body_mut().instructions[id as usize] = hi_st;
            return Ok(());
        }
        if original.r#type.kind() == TypeKind::I64 && !offset.is_multiple_of(8) {
            // Reuse the masked store for both chunks. The first shift
            // discards the high bytes and the second zeroes them.
            let low_bytes = 8 - (offset % 8);
            let low_bits = (8 * low_bytes) as u32;
            let high_bits = 64 - low_bits;
            let low = self.emit(block, *prev, original, Type::scalar(TypeKind::Void))?;
            self.store_packed_part(block, prev, low, slot, offset, low_bits)?;
            *prev = low;
            let mut shift = make_instruction(Opcode::Binary, original.r#type);
            shift.sub = BinaryOp::UShr.0;
            shift.ops[0] = original.ops[0];
            shift.ops[1] =
                integer_value(self.function.body_mut(), integer_literal(low_bits as i64))?;
            shift.location = original.location;
            *prev = self.emit(block, *prev, shift, original.r#type)?;
            let high = Value::temp(self.function.body().instructions[*prev as usize].result);
            self.function.body_mut().instructions[id as usize].ops[0] = high;
            return self.store_packed_part(block, prev, id, slot, offset + low_bytes, high_bits);
        }
        let bits = 8u64.wrapping_mul(storage_bytes(original.r#type)) as u32;
        self.store_packed_part(block, prev, id, slot, offset, bits)
    }

    fn store_packed_part(
        &mut self,
        block: BlockId,
        prev: &mut InstId,
        id: InstId,
        slot: SlotId,
        offset: u64,
        bits: u32,
    ) -> Result<(), BadAlloc> {
        // Retain only Copy records across literal/instruction growth. The
        // source binary lambda receives this pass and prev explicitly,
        // avoiding a captured mutable borrow that would overlap surrounding
        // emits.
        let k = self.packed_field(slot, offset);
        let original = self.function.body().instructions[id as usize];
        let f = self.analysis.facts[slot as usize].fields[k as usize];
        let wide = f.r#type;
        let shift = 8u64.wrapping_mul(offset.wrapping_sub(f.offset)) as u32;
        let mask = (if bits >= 64 {
            u64::MAX
        } else {
            (1u64 << bits).wrapping_sub(1)
        }) << shift;
        let start = f.offset;
        let end = start.wrapping_add(storage_bytes(wide));
        let mut written = 0u64;
        for w in &self.analysis.facts[slot as usize].writes {
            for at in w.0.max(start)..w.1.min(end) {
                written |= 0xffu64 << (8 * at.wrapping_sub(start));
            }
        }
        let keep = !mask & written;
        let field = Value::slot(self.first_field[slot as usize].wrapping_add(k));
        let binary = |this: &mut Self,
                      prev: &mut InstId,
                      op: BinaryOp,
                      a: Value,
                      b: Value|
         -> Result<Value, BadAlloc> {
            let mut inst = make_instruction(Opcode::Binary, wide);
            inst.sub = op.0;
            inst.ops[0] = a;
            inst.ops[1] = b;
            inst.location = original.location;
            *prev = crate::compat::cpp_try!(this.emit(block, *prev, inst, wide));
            Ok(Value::temp(
                this.function.body().instructions[*prev as usize].result,
            ))
        };
        let mut merged = Value::none();
        if keep != 0 {
            let mut load = make_instruction(Opcode::Load, wide);
            load.ops[0] = field;
            load.location = original.location;
            *prev = crate::compat::cpp_try!(self.emit(block, *prev, load, wide));
            let a = Value::temp(self.function.body().instructions[*prev as usize].result);
            let v = crate::compat::cpp_try!(integer_value(
                self.function.body_mut(),
                integer_literal(keep as i64),
            ));
            merged = crate::compat::cpp_try!(binary(self, prev, BinaryOp::And, a, v));
        }
        let v = original.ops[0];
        if v.is(ValueKind::Integer) {
            let low = self.function.body().literals[v.index as usize].low;
            let low = if original.r#type.kind() == TypeKind::I1 {
                low & 1
            } else {
                low
            };
            let put = (low << shift) & mask;
            if merged.is(ValueKind::None) {
                merged = crate::compat::cpp_try!(integer_value(
                    self.function.body_mut(),
                    integer_literal(put as i64),
                ));
            } else if put != 0 {
                let value = crate::compat::cpp_try!(integer_value(
                    self.function.body_mut(),
                    integer_literal(put as i64),
                ));
                merged = crate::compat::cpp_try!(binary(self, prev, BinaryOp::Or, merged, value,));
            }
        } else {
            let mut bits_value = v;
            let mut bits_type = original.r#type;
            if original.r#type.is_pointer()
                || original.r#type.kind() == TypeKind::F32
                || original.r#type.kind() == TypeKind::F64
            {
                bits_type = filler_type(storage_bytes(original.r#type));
                let mut bits_copy = make_instruction(Opcode::Copy, bits_type);
                bits_copy.ops[0] = v;
                bits_copy.location = original.location;
                *prev = crate::compat::cpp_try!(self.emit(block, *prev, bits_copy, bits_type));
                bits_value = Value::temp(self.function.body().instructions[*prev as usize].result);
            }
            // A store can take an integer wider than its declared width.
            // Preserve the truncation before zero-extending the stored bit.
            if bits_type.kind() == TypeKind::I1 && v.is(ValueKind::Temp) {
                let from = self.function.body().temps[v.index as usize].r#type;
                if from != bits_type {
                    let mut bit = make_instruction(Opcode::Convert, bits_type);
                    bit.sub = ConvertOp::Trunc.0;
                    bit.ops[0] = v;
                    bit.location = original.location;
                    set_convert_source_type(&mut bit, from);
                    *prev = self.emit(block, *prev, bit, bits_type)?;
                    bits_value =
                        Value::temp(self.function.body().instructions[*prev as usize].result);
                }
            }
            let mut widen = make_instruction(Opcode::Convert, wide);
            widen.sub = if storage_bytes(bits_type) > storage_bytes(wide) {
                ConvertOp::Trunc.0
            } else {
                ConvertOp::ZExt.0
            };
            widen.ops[0] = bits_value;
            set_convert_source_type(&mut widen, bits_type);
            // An i1 store overwrites the byte, including the upper seven bits.
            if original.r#type.kind() != TypeKind::I1
                && storage_bytes(original.r#type) == storage_bytes(wide)
            {
                widen.op = Opcode::Copy;
                widen.sub = 0;
                widen.immediate = 0;
            }
            widen.location = original.location;
            *prev = crate::compat::cpp_try!(self.emit(block, *prev, widen, wide));
            let mut placed = Value::temp(self.function.body().instructions[*prev as usize].result);
            if shift != 0 {
                let value = crate::compat::cpp_try!(integer_value(
                    self.function.body_mut(),
                    integer_literal(shift as i64),
                ));
                placed = crate::compat::cpp_try!(binary(self, prev, BinaryOp::Shl, placed, value,));
            }
            merged = if merged.is(ValueKind::None) {
                placed
            } else {
                crate::compat::cpp_try!(binary(self, prev, BinaryOp::Or, merged, placed,))
            };
        }
        let mut store = original;
        store.r#type = wide;
        store.flags &= !IF_TYPED.0;
        store.ops[0] = merged;
        store.ops[1] = field;
        self.function.body_mut().instructions[id as usize] = store;
        Ok(())
    }
}
