use super::*;
impl<'a, 'ctx> LoopPass<'a, 'ctx> {
    pub(super) fn builtin_symbol(
        &mut self,
        name: &[u8],
        object: &[u8],
        types: &[Type],
        count: u32,
    ) -> Result<SymbolId, BadAlloc> {
        if !self.builtin_available(name, object) {
            return Ok(kNoId);
        }
        let (program, body) = self.c.program_and_body_mut();
        {
            let id = crate::compat::cpp_try!(program.intern_name(name));
            let symbol = crate::compat::cpp_try!(program.symbol_for(id));
            if program.symbols[symbol as usize].kind != SymbolKind::Unresolved {
                return Ok(if is_function_kind(program.symbols[symbol as usize].kind) {
                    symbol
                } else {
                    kNoId
                });
            }
            let mut sig = Signature {
                first_parameter: 0,
                parameter_count: 0,
                result: Type::scalar(TypeKind::Void),
                boundary: Default::default(),
            };
            sig.first_parameter = program.parameters.len() as u32;
            sig.parameter_count = count;
            sig.result = body.pointer_type();
            sig.boundary.unwind = ir_model::CUM_NO;
            for k in 0..count {
                let mut p = Parameter {
                    metadata: Default::default(),
                    name: 0,
                    r#type: Type::scalar(TypeKind::Void),
                };
                p.name = 0;
                p.r#type = types[k as usize];
                p.metadata.pass = ir_model::PPM_DIRECT;
                p.metadata.object_bytes = 0;
                crate::compat::cpp_try!(vector::push(&mut program.parameters, p));
            }
            let signature = crate::compat::cpp_try!(program.add_signature(&sig));
            crate::compat::cpp_try!(program.declare_function(
                symbol,
                SymbolKind::FunctionDeclaration,
                signature,
            ));
            program.symbols[symbol as usize].metadata.facts.binding = ir_model::SBM_STRONG;
            let object = crate::compat::cpp_try!(program.intern_name(object));
            program.symbols[symbol as usize].metadata.object = object;
            Ok(symbol)
        }
    }
    pub(super) fn copy_pattern(
        &self,
        lp: u32,
        ivs: &[Induction],
        test: &ExitTest,
        src: &mut u32,
        dst: &mut u32,
    ) -> bool {
        let body = self.body();
        let c = &*self.c;
        let cfg = &self.c.cfg;
        // Read-only projections; closures retain no references across calls.
        {
            let mut store = kNoId;
            let mut load = kNoId;
            for &b in &self.forest.loops[lp as usize].blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Store || inst.op == Opcode::Load {
                        let slot = if inst.op == Opcode::Store {
                            &mut store
                        } else {
                            &mut load
                        };
                        if *slot != kNoId || inst.flags & IF_VOLATILE.0 != 0 {
                            return false;
                        }
                        *slot = i;
                    } else if !is_pure(&inst)
                        && inst.op != Opcode::Jump
                        && inst.op != Opcode::Branch
                    {
                        return false;
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            if store == kNoId || load == kNoId {
                return false;
            }
            let st = r!(body, instructions, store);
            let ld = r!(body, instructions, load);
            if !st.ops[0].is(ValueKind::Temp)
                || st.ops[0].index != ld.result
                || st.r#type != ld.r#type
                || !(st.r#type.is_integer() || st.r#type.is_pointer())
                || storage_bytes(st.r#type) == 0
            {
                return false;
            }
            let l = &self.forest.loops[lp as usize];
            for x in [load, store] {
                if r!(c, block_of, x) == l.header
                    || !(*cfg).dominates(r!(c, block_of, x), l.latches[0])
                {
                    return false;
                }
            }
            let mut reads = 0u32;
            for &b in &l.blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    for_each_operand_const(body, &r!(body, instructions, i), |v| {
                        if v.is(ValueKind::Temp) && v.index == ld.result {
                            reads = reads.wrapping_add(1);
                        }
                        Ok::<_, BadAlloc>(())
                    })
                    .expect("infallible observer");
                    i = r!(body, instructions, i).next;
                }
            }
            if reads != 1 {
                return false;
            }
            let induction_of = |mut address: Value| {
                let mut step = 0;
                while step < 4 && address.is(ValueKind::Temp) {
                    for (k, iv_entry) in ivs.iter().enumerate() {
                        if iv_entry.value == address.index {
                            return k as u32;
                        }
                    }
                    let def = r!(body, temps, address.index).def;
                    if def == kNoId || r!(body, instructions, def).op != Opcode::Copy {
                        return kNoId;
                    }
                    address = r!(body, instructions, def).ops[0];
                    step += 1;
                }
                kNoId
            };
            *src = induction_of(ld.ops[0]);
            *dst = induction_of(st.ops[1]);
            let size = storage_bytes(st.r#type) as i64;
            *src != kNoId
                && *dst != kNoId
                && *src != *dst
                && ivs[*src as usize].pointer
                && ivs[*dst as usize].pointer
                && ivs[*src as usize].step_bytes == size
                && ivs[*dst as usize].step_bytes == size
                && test.compared.is(ValueKind::Temp)
                && test.compared.index == ivs[*src as usize].value
        }
    }
    pub(super) fn used_outside_only(&self, lp: u32, a: Value, b: Value) -> bool {
        let body = self.body();
        let instructions = InstructionWindow::new(body);
        let invariance = LoopInvariance::new(body, &self.c.block_of, &self.forest, lp);
        let mut ok = true;
        // The callback performs no mutation and retains no operand references.
        {
            for &bl in &body.layout {
                if invariance.filter.contains(bl) {
                    continue;
                }
                let mut i = r!(body, blocks, bl).first;
                while ok {
                    let Some(inst) = instructions.link(i) else {
                        break;
                    };
                    for_each_operand_const(body, inst, |v| {
                        if v.is(ValueKind::Temp)
                            && !invariance.is_invariant_temp(v.index)
                            && *v != a
                            && *v != b
                        {
                            ok = false;
                        }
                        Ok::<_, BadAlloc>(())
                    })
                    .expect("infallible observer");
                    i = inst.next;
                }
            }
        }
        ok
    }
    pub(super) fn emit_copy(
        &mut self,
        lp: u32,
        src: &Induction,
        dst: &Induction,
        test: &ExitTest,
    ) -> Result<(), BadAlloc> {
        let pre = self.forest.loops[lp as usize].preheader;
        let header = self.forest.loops[lp as usize].header;
        // Snapshots survive growth; the emitters take the body as an argument
        // and callbacks access only their slot. Argument and pair buffers stay
        // alive until copied, and no element reference spans an append.
        {
            let body = self.body_mut();
            let mut at = previous_in_block(body, pre, r!(body, blocks, pre).last);
            let emit_in = move |b: BlockId,
                                after: &mut InstId,
                                inst: Instruction,
                                result: Type,
                                body: &mut FunctionBody|
                  -> Result<Value, BadAlloc> {
                let id = crate::compat::cpp_try!(append_instruction(body, inst));
                if !result.is_void() {
                    let fresh = crate::compat::cpp_try!(append_temp(body, result, id));
                    w!(body, instructions, id).result = fresh;
                }
                insert_after(body, b, *after, id);
                *after = id;
                Ok(if result.is_void() {
                    Value::none()
                } else {
                    Value::temp(r!(body, instructions, id).result)
                })
            };
            let i64 = Type::scalar(TypeKind::I64);
            let ptr = body.pointer_type();
            let i8 = Type::scalar(TypeKind::I8);
            let as_i64 = |v: Value, at: &mut InstId, body: &mut FunctionBody| {
                let mut copy = make_instruction(Opcode::Copy, i64);
                copy.ops[0] = v;
                emit_in(pre, at, copy, i64, body)
            };
            let mut sub = make_instruction(Opcode::Binary, i64);
            sub.sub = BinaryOp::Sub.0;
            sub.ops[0] = crate::compat::cpp_try!(as_i64(test.bound, &mut at, body));
            sub.ops[1] = crate::compat::cpp_try!(as_i64(src.init, &mut at, body));
            let bytes = crate::compat::cpp_try!(emit_in(pre, &mut at, sub, i64, body));
            let mut end = make_instruction(Opcode::Index, i8);
            end.ops[0] = dst.init;
            end.ops[1] = bytes;
            let dst_end = crate::compat::cpp_try!(emit_in(pre, &mut at, end, ptr, body));
            let mut distance = make_instruction(Opcode::Binary, i64);
            distance.sub = BinaryOp::Sub.0;
            distance.ops[0] = crate::compat::cpp_try!(as_i64(dst.init, &mut at, body));
            distance.ops[1] = crate::compat::cpp_try!(as_i64(src.init, &mut at, body));
            let mut apart = make_instruction(Opcode::Compare, i64);
            apart.sub = ComparePredicate::Uge.0;
            apart.ops[0] = crate::compat::cpp_try!(emit_in(pre, &mut at, distance, i64, body));
            apart.ops[1] = bytes;
            let whole = crate::compat::cpp_try!(emit_in(pre, &mut at, apart, i64, body));
            let copy = crate::compat::cpp_try!(append_block(body, BlockKind::LoopCopy));
            let mut in_copy = kNoId;
            let size = Type::scalar(if body.pointer_bytes == 4 {
                TypeKind::I32
            } else {
                TypeKind::I64
            });
            let types = [ptr, ptr, size];
            let mut call = make_instruction(Opcode::Call, ptr);
            call.ops[0] = Value::symbol(crate::compat::cpp_try!(self.builtin_symbol(
                b"__cppgm_builtin_memmove",
                b"cppgm_builtin_memmove",
                &types,
                3,
            )));
            let body = &mut *self.c.body;
            let args = [dst.init, src.init, bytes];
            let called = append_operands(body, &args, 3);
            call.extra_first = crate::compat::cpp_try!(called);
            call.extra_count = 3;
            crate::compat::cpp_try!(emit_in(copy, &mut in_copy, call, ptr, body));
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(test.exit);
            crate::compat::cpp_try!(emit_in(
                copy,
                &mut in_copy,
                jump,
                Type::scalar(TypeKind::Void),
                body,
            ));
            let branch = r!(body, blocks, pre).last;
            w!(body, instructions, branch).op = Opcode::Branch;
            w!(body, instructions, branch).ops = [whole, Value::block(copy), Value::block(header)];
            let mut layout = Vec::new();
            for &b in &body.layout {
                crate::compat::cpp_try!(vector::push(&mut layout, b));
                if b == pre {
                    crate::compat::cpp_try!(vector::push(&mut layout, copy));
                }
            }
            mem::swap(&mut body.layout, &mut layout);
            let src_value = Value::temp(src.value);
            let dst_value = Value::temp(dst.value);
            let leaving = |v: Value| {
                if v == src_value {
                    test.bound
                } else if v == dst_value {
                    dst_end
                } else {
                    v
                }
            };
            let mut i = r!(body, blocks, test.exit).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                let phi = r!(body, instructions, i);
                let mut pairs = crate::compat::cpp_try!(sequence::copy(
                    &body.operands
                        [phi.extra_first as usize..(phi.extra_first + phi.extra_count) as usize],
                ));
                crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(copy)));
                let incoming = leaving(phi_incoming(body, &phi, test.exiting));
                let input = crate::compat::cpp_try!(phi_input(body, phi.r#type, incoming));
                crate::compat::cpp_try!(vector::push(&mut pairs, input));
                let called = append_operands(body, &pairs, pairs.len() as u32);
                let first = crate::compat::cpp_try!(called);
                w!(body, instructions, i).extra_first = first;
                w!(body, instructions, i).extra_count = pairs.len() as u32;
                i = r!(body, instructions, i).next;
            }
            for bi in 0..body.layout.len() {
                let b = r!(body, layout, bi);
                if !in_loop(&self.forest, lp, b) && b != copy {
                    let mut i = r!(body, blocks, b).first;
                    while i != kNoId {
                        let inst = r!(body, instructions, i);
                        if inst.op == Opcode::Phi && b == test.exit {
                            let mut k = 0;
                            while k + 1 < inst.extra_count {
                                if r!(body, operands, inst.extra_first + k)
                                    != Value::block(test.exiting)
                                {
                                    let v = leaving(r!(body, operands, inst.extra_first + k + 1));
                                    w!(body, operands, inst.extra_first + k + 1) = v;
                                }
                                k += 2;
                            }
                        } else {
                            let called = for_each_operand_mut(
                                &mut body.operands,
                                &mut body.instructions[i as usize],
                                |v| {
                                    *v = leaving(*v);
                                    Ok::<_, BadAlloc>(())
                                },
                            );
                            crate::compat::cpp_try!(called);
                        }
                        i = r!(body, instructions, i).next;
                    }
                }
            }
            Ok(())
        }
    }
    pub(super) fn fill_pattern(
        &self,
        lp: u32,
        iv: &Induction,
        store: &mut InstId,
        load: &mut InstId,
    ) -> bool {
        let body = self.body();
        let c = &*self.c;
        let cfg = &self.c.cfg;
        // All graph reads are temporary; output ids are independent locals.
        {
            *store = kNoId;
            *load = kNoId;
            for &b in &self.forest.loops[lp as usize].blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Store {
                        if *store != kNoId || inst.flags & IF_VOLATILE.0 != 0 {
                            return false;
                        }
                        *store = i;
                    } else if inst.op == Opcode::Load {
                        if *load != kNoId
                            || inst.flags & IF_VOLATILE.0 != 0
                            || !self.invariant(lp, inst.ops[0])
                        {
                            return false;
                        }
                        *load = i;
                    } else if !is_pure(&inst)
                        && inst.op != Opcode::Jump
                        && inst.op != Opcode::Branch
                    {
                        return false;
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            if *store == kNoId || !iv.pointer {
                return false;
            }
            let l = &self.forest.loops[lp as usize];
            let at = r!(c, block_of, *store);
            if at == l.header || !(*cfg).dominates(at, l.latches[0]) {
                return false;
            }
            let st = r!(body, instructions, *store);
            let size = storage_bytes(st.r#type);
            if !st.r#type.is_integer() || size == 0 || iv.step_bytes != size as i64 {
                return false;
            }
            let mut address = st.ops[1];
            let mut step = 0;
            while step < 4 && address.is(ValueKind::Temp) && address.index != iv.value {
                let def = r!(body, temps, address.index).def;
                if def == kNoId || r!(body, instructions, def).op != Opcode::Copy {
                    return false;
                }
                address = r!(body, instructions, def).ops[0];
                step += 1;
            }
            if !(address.is(ValueKind::Temp) && address.index == iv.value) {
                return false;
            }
            let v = st.ops[0];
            if v.is(ValueKind::Integer) {
                let bits = normalize_integer(st.r#type, r!(body, literals, v.index));
                let byte = bits.low & 0xff;
                for k in 1..size {
                    if ((if k < 8 { bits.low } else { bits.high })
                        .wrapping_shr((8 * (k & 7)) as u32)
                        & 0xff)
                        != byte
                    {
                        return false;
                    }
                }
                return *load == kNoId;
            }
            if size != 1 || !v.is(ValueKind::Temp) {
                return false;
            }
            if *load != kNoId {
                return r!(body, instructions, *load).result == v.index
                    && r!(body, instructions, *load).r#type == st.r#type;
            }
            self.invariant(lp, v)
        }
    }
    pub(super) fn emit_fill(
        &mut self,
        lp: u32,
        iv: &Induction,
        test: &ExitTest,
        store: InstId,
        load: InstId,
    ) -> Result<(), BadAlloc> {
        let pre = self.forest.loops[lp as usize].preheader;
        // Copied instructions survive vector growth, local operands remain live
        // through append, and no element borrow escapes.
        {
            let body = self.body_mut();
            let mut at = previous_in_block(body, pre, r!(body, blocks, pre).last);
            let mut emit = move |inst: Instruction,
                                 result: Type,
                                 body: &mut FunctionBody|
                  -> Result<Value, BadAlloc> {
                let id = crate::compat::cpp_try!(append_instruction(body, inst));
                if !result.is_void() {
                    let fresh = crate::compat::cpp_try!(append_temp(body, result, id));
                    w!(body, instructions, id).result = fresh;
                }
                insert_after(body, pre, at, id);
                at = id;
                Ok(Value::temp(r!(body, instructions, id).result))
            };
            let i64 = Type::scalar(TypeKind::I64);
            let ptr = body.pointer_type();
            let mut bytes = Value::none();
            if test.bound.is(ValueKind::Temp) && r!(body, temps, test.bound.index).def != kNoId {
                let def = r!(body, instructions, r!(body, temps, test.bound.index).def);
                if def.op == Opcode::Index
                    && def.ops[0] == iv.init
                    && storage_bytes(def.r#type) == 1
                {
                    bytes = def.ops[1];
                }
            }
            if bytes.is(ValueKind::None) {
                let mut end = make_instruction(Opcode::Copy, i64);
                let mut begin = make_instruction(Opcode::Copy, i64);
                end.ops[0] = test.bound;
                begin.ops[0] = iv.init;
                let mut sub = make_instruction(Opcode::Binary, i64);
                sub.sub = BinaryOp::Sub.0;
                sub.ops[0] = crate::compat::cpp_try!(emit(end, i64, body));
                sub.ops[1] = crate::compat::cpp_try!(emit(begin, i64, body));
                bytes = crate::compat::cpp_try!(emit(sub, i64, body));
            }
            let st = r!(body, instructions, store);

            let byte = if st.ops[0].is(ValueKind::Integer) {
                let v = (r!(body, literals, st.ops[0].index).low & 0xff) as i64;
                crate::compat::cpp_try!(integer_value(body, integer_literal(v)))
            } else {
                let mut v = st.ops[0];
                if load != kNoId {
                    let mut hoisted = make_instruction(Opcode::Load, st.r#type);
                    hoisted.ops[0] = r!(body, instructions, load).ops[0];
                    v = crate::compat::cpp_try!(emit(hoisted, st.r#type, body));
                }
                let mut widen = make_instruction(Opcode::Convert, Type::scalar(TypeKind::I32));
                widen.sub = ConvertOp::ZExt.0;
                set_convert_source_type(&mut widen, st.r#type);
                widen.ops[0] = v;
                crate::compat::cpp_try!(emit(widen, Type::scalar(TypeKind::I32), body))
            };
            let memset = crate::compat::cpp_try!(self.fill_symbol());
            let body = self.body_mut();
            let mut call = make_instruction(Opcode::Call, ptr);
            call.ops[0] = Value::symbol(memset);
            let args = [iv.init, byte, bytes];
            let called = append_operands(body, &args, 3);
            call.extra_first = crate::compat::cpp_try!(called);
            call.extra_count = 3;
            call.location = st.location;
            crate::compat::cpp_try!(emit(call, ptr, body));
            Ok(())
        }
    }
    pub(super) fn wide_fill_pattern(
        &self,
        lp: u32,
        test: &ExitTest,
        iv: &Induction,
        store: &mut InstId,
    ) -> bool {
        let body = self.body();
        let c = &*self.c;
        let cfg = &self.c.cfg;
        // Only temporary reads; the output id lives independently.
        {
            let l = &self.forest.loops[lp as usize];
            if c.level < 2
                || l.preheader == kNoId
                || test.exiting != l.header
                || !iv.pointer
                || !(test.compared.is(ValueKind::Temp) && test.compared.index == iv.value)
                || (iv.step_bytes != 2 && iv.step_bytes != 4 && iv.step_bytes != 8)
            {
                return false;
            }
            let mut phis = 0u32;
            let mut i = r!(body, blocks, l.header).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                phis = phis.wrapping_add(1);
                i = r!(body, instructions, i).next;
            }
            if phis != 1 {
                return false;
            }
            if iv.init.is(ValueKind::Temp) && r!(body, temps, iv.init.index).def != kNoId {
                let start = r!(body, instructions, r!(body, temps, iv.init.index).def);
                if start.op == Opcode::Index
                    && start.ops[1].is(ValueKind::Temp)
                    && r!(body, temps, start.ops[1].index).def != kNoId
                {
                    let chunk = r!(body, instructions, r!(body, temps, start.ops[1].index).def);
                    if chunk.op == Opcode::Binary
                        && BinaryOp(chunk.sub) == BinaryOp::And
                        && chunk.ops[1].is(ValueKind::Integer)
                        && r!(body, literals, chunk.ops[1].index).low == (-16i64) as u64
                    {
                        return false;
                    }
                }
            }
            *store = kNoId;
            for &b in &l.blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Store {
                        if *store != kNoId || inst.flags & IF_VOLATILE.0 != 0 {
                            return false;
                        }
                        *store = i;
                    } else if !is_pure(&inst)
                        && inst.op != Opcode::Jump
                        && inst.op != Opcode::Branch
                    {
                        return false;
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            if *store == kNoId {
                return false;
            }
            let at = r!(c, block_of, *store);
            if at == l.header || !(*cfg).dominates(at, l.latches[0]) {
                return false;
            }
            let st = r!(body, instructions, *store);
            if !(st.r#type.is_integer() || st.r#type.is_pointer())
                || st.r#type.kind() == TypeKind::I128
                || storage_bytes(st.r#type) != iv.step_bytes as u64
            {
                return false;
            }
            let mut address = st.ops[1];
            let mut step = 0;
            while step < 4 && address.is(ValueKind::Temp) && address.index != iv.value {
                let def = r!(body, temps, address.index).def;
                if def == kNoId || r!(body, instructions, def).op != Opcode::Copy {
                    return false;
                }
                address = r!(body, instructions, def).ops[0];
                step += 1;
            }
            if !(address.is(ValueKind::Temp) && address.index == iv.value) {
                return false;
            }
            let v = st.ops[0];
            v.is(ValueKind::Integer) || (v.is(ValueKind::Temp) && self.invariant(lp, v))
        }
    }
    pub(super) fn widen_fill(
        &mut self,
        lp: u32,
        test: &ExitTest,
        ivs: &[Induction],
    ) -> Result<bool, BadAlloc> {
        // Loop and induction snapshots cannot alias body edits; ids, not
        // references, survive append.
        {
            let l = &self.forest.loops[lp as usize];
            let mut iv = None;
            let mut store = kNoId;
            for candidate in ivs {
                if self.wide_fill_pattern(lp, test, candidate, &mut store) {
                    iv = Some(candidate);
                    break;
                }
            }
            let Some(iv) = iv else { return Ok(false) };
            let body = &mut *self.c.body;
            let st = r!(body, instructions, store);
            let size = iv.step_bytes as u64;
            let i64 = Type::scalar(TypeKind::I64);
            let ptr = body.pointer_type();
            let pre = l.preheader;
            let header = l.header;
            let wide = crate::compat::cpp_try!(append_block(body, BlockKind::WideLoop));
            let tail = crate::compat::cpp_try!(append_block(body, BlockKind::WideTail));
            let emit = move |b: BlockId,
                             after: &mut InstId,
                             mut inst: Instruction,
                             result: Type,
                             body: &mut FunctionBody|
                  -> Result<Value, BadAlloc> {
                inst.location = st.location;
                let id = crate::compat::cpp_try!(append_instruction(body, inst));
                if !result.is_void() {
                    let fresh = crate::compat::cpp_try!(append_temp(body, result, id));
                    w!(body, instructions, id).result = fresh;
                }
                insert_after(body, b, *after, id);
                *after = id;
                Ok(Value::temp(r!(body, instructions, id).result))
            };
            let binary = move |op: BinaryOp, a: Value, b: Value| {
                let mut inst = make_instruction(Opcode::Binary, i64);
                inst.sub = op.0;
                inst.ops[0] = a;
                inst.ops[1] = b;
                inst
            };
            let index = |base: Value, bytes: Value| {
                let mut inst = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
                inst.ops[0] = base;
                inst.ops[1] = bytes;
                inst
            };
            let differs = |a: Value, b: Value| {
                let mut inst = make_instruction(Opcode::Compare, ptr);
                inst.sub = ComparePredicate::Ne.0;
                inst.ops[0] = a;
                inst.ops[1] = b;
                inst
            };
            let mut at = previous_in_block(body, pre, r!(body, blocks, pre).last);
            let mut end = make_instruction(Opcode::Copy, i64);
            let mut begin = make_instruction(Opcode::Copy, i64);
            end.ops[0] = test.bound;
            begin.ops[0] = iv.init;
            let begin_bytes = crate::compat::cpp_try!(emit(pre, &mut at, begin, i64, body));
            let end_bytes = crate::compat::cpp_try!(emit(pre, &mut at, end, i64, body));
            let bytes = crate::compat::cpp_try!(emit(
                pre,
                &mut at,
                binary(BinaryOp::Sub, end_bytes, begin_bytes),
                i64,
                body,
            ));
            let chunk_bytes = crate::compat::cpp_try!(emit(
                pre,
                &mut at,
                binary(
                    BinaryOp::And,
                    bytes,
                    crate::compat::cpp_try!(integer_value(body, integer_literal(-16),)),
                ),
                i64,
                body,
            ));
            let end16 =
                crate::compat::cpp_try!(emit(pre, &mut at, index(iv.init, chunk_bytes), ptr, body));
            let replicator = if size == 8 {
                1u64
            } else if size == 4 {
                0x0000000100000001
            } else {
                0x0001000100010001
            };

            let v64 = if st.ops[0].is(ValueKind::Integer) {
                let bits = normalize_integer(st.r#type, r!(body, literals, st.ops[0].index));
                let mask = if size == 8 {
                    u64::MAX
                } else {
                    (1u64 << (8 * size)) - 1
                };
                crate::compat::cpp_try!(integer_value(
                    body,
                    integer_literal((bits.low & mask).wrapping_mul(replicator) as i64),
                ))
            } else if size == 8 {
                let mut copy = make_instruction(Opcode::Copy, i64);
                copy.ops[0] = st.ops[0];
                if st.r#type.is_pointer() {
                    crate::compat::cpp_try!(emit(pre, &mut at, copy, i64, body))
                } else {
                    st.ops[0]
                }
            } else {
                let mut widen = make_instruction(Opcode::Convert, i64);
                widen.sub = ConvertOp::ZExt.0;
                set_convert_source_type(&mut widen, st.r#type);
                widen.ops[0] = st.ops[0];
                let wide_value = crate::compat::cpp_try!(emit(pre, &mut at, widen, i64, body));
                let replicate = crate::compat::cpp_try!(integer_value(
                    body,
                    integer_literal(replicator as i64),
                ));
                crate::compat::cpp_try!(emit(
                    pre,
                    &mut at,
                    binary(BinaryOp::Mul, wide_value, replicate),
                    i64,
                    body,
                ))
            };
            let enter =
                crate::compat::cpp_try!(emit(pre, &mut at, differs(iv.init, end16), i64, body));
            let entry = r!(body, blocks, pre).last;
            w!(body, instructions, entry).op = Opcode::Branch;
            w!(body, instructions, entry).r#type = Type::scalar(TypeKind::Void);
            w!(body, instructions, entry).ops = [enter, Value::block(wide), Value::block(tail)];
            let mut w = kNoId;
            let phi = make_instruction(Opcode::Phi, ptr);
            let phi_id = crate::compat::cpp_try!(append_instruction(body, phi));
            let fresh = crate::compat::cpp_try!(append_temp(body, ptr, phi_id));
            w!(body, instructions, phi_id).result = fresh;
            let q = Value::temp(fresh);
            insert_after(body, wide, w, phi_id);
            w = phi_id;
            let mut first = make_instruction(Opcode::Store, i64);
            let mut second = make_instruction(Opcode::Store, i64);
            first.ops[0] = v64;
            first.ops[1] = q;
            crate::compat::cpp_try!(emit(
                wide,
                &mut w,
                first,
                Type::scalar(TypeKind::Void),
                body,
            ));
            second.ops[0] = v64;
            second.ops[1] = crate::compat::cpp_try!(emit(
                wide,
                &mut w,
                index(
                    q,
                    crate::compat::cpp_try!(integer_value(body, integer_literal(8))),
                ),
                ptr,
                body,
            ));
            crate::compat::cpp_try!(emit(
                wide,
                &mut w,
                second,
                Type::scalar(TypeKind::Void),
                body,
            ));
            let q2 = crate::compat::cpp_try!(emit(
                wide,
                &mut w,
                index(
                    q,
                    crate::compat::cpp_try!(integer_value(body, integer_literal(16),)),
                ),
                ptr,
                body,
            ));
            let again = crate::compat::cpp_try!(emit(wide, &mut w, differs(q2, end16), i64, body));
            let mut loop_branch = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
            loop_branch.ops = [again, Value::block(wide), Value::block(tail)];
            crate::compat::cpp_try!(emit(
                wide,
                &mut w,
                loop_branch,
                Type::scalar(TypeKind::Void),
                body,
            ));
            let pairs = [Value::block(pre), iv.init, Value::block(wide), q2];
            let called = append_operands(body, &pairs, 4);
            let first = crate::compat::cpp_try!(called);
            w!(body, instructions, phi_id).extra_first = first;
            w!(body, instructions, phi_id).extra_count = 4;
            let mut t = kNoId;
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(header);
            crate::compat::cpp_try!(emit(tail, &mut t, jump, Type::scalar(TypeKind::Void), body,));
            rename_phi_incoming(body, header, pre, tail);
            let start = r!(body, instructions, iv.phi);
            for k in (0..start.extra_count).step_by(2) {
                if r!(body, operands, start.extra_first + k) == Value::block(tail) {
                    w!(body, operands, start.extra_first + k + 1) = end16;
                }
            }
            let mut layout = Vec::new();
            for &b in &body.layout {
                crate::compat::cpp_try!(vector::push(&mut layout, b));
                if b == pre {
                    crate::compat::cpp_try!(vector::push(&mut layout, wide));
                    crate::compat::cpp_try!(vector::push(&mut layout, tail));
                }
            }
            mem::swap(&mut body.layout, &mut layout);
            let c = &mut *self.c;
            crate::compat::cpp_try!(map_instruction_blocks(&c.body, &mut c.block_of));
            c.invalidate_block_of();
            #[cfg(not(feature = "telemetry-off"))]
            {
                c.stats.loops_removed = c.stats.loops_removed.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            c.stats.loops_removed.pre_increment();
            Ok(true)
        }
    }
    pub(super) fn version_fills(&mut self) -> Result<bool, BadAlloc> {
        let mut changed = false;
        // Sequence/phi/start records are Copy snapshots; local buffers own
        // their storage. The layout bound is re-read after insertion. No
        // borrowed element spans growth.
        {
            let mut k = 0;
            while k < self.body().layout.len() {
                let body = self.body();
                let wide = r!(body, layout, k);
                k += 1;
                let mut i = r!(body, blocks, wide).first;
                // The source keeps seven record pointers. Snapshot the
                // records only for a block of exactly seven instructions:
                // nothing is edited between this walk and the snapshot.
                let instructions = InstructionWindow::new(body);
                let mut ids = [kNoId; 7];
                let mut n = 0;
                while n < 7 {
                    let Some(inst) = instructions.link(i) else {
                        break;
                    };
                    ids[n] = i;
                    n += 1;
                    i = inst.next;
                }
                if n != 7 || i != kNoId {
                    continue;
                }
                let seq: [Instruction; 7] = std::array::from_fn(|j| r!(body, instructions, ids[j]));
                if seq[0].op != Opcode::Phi
                    || seq[0].extra_count != 4
                    || seq[1].op != Opcode::Store
                    || seq[2].op != Opcode::Index
                    || seq[3].op != Opcode::Store
                    || seq[4].op != Opcode::Index
                    || seq[5].op != Opcode::Compare
                    || seq[6].op != Opcode::Branch
                {
                    continue;
                }
                let phi = seq[0];
                let q = Value::temp(phi.result);
                let v64 = seq[1].ops[0];
                let literal = move |v: Value, want: u64| {
                    v.is(ValueKind::Integer) && r!(body, literals, v.index).low == want
                };
                if !v64.is(ValueKind::Temp)
                    || seq[1].r#type.kind() != TypeKind::I64
                    || seq[1].ops[1] != q
                    || seq[2].ops[0] != q
                    || !literal(seq[2].ops[1], 8)
                    || seq[3].ops[0] != v64
                    || seq[3].ops[1] != Value::temp(seq[2].result)
                    || seq[4].ops[0] != q
                    || !literal(seq[4].ops[1], 16)
                    || ComparePredicate(seq[5].sub) != ComparePredicate::Ne
                    || seq[6].ops[0] != Value::temp(seq[5].result)
                    || seq[6].ops[1] != Value::block(wide)
                {
                    continue;
                }
                let bound_at = if seq[5].ops[0] == Value::temp(seq[4].result) {
                    1
                } else {
                    0
                };
                let end16 = seq[5].ops[bound_at];
                if seq[5].ops[1 - bound_at] != Value::temp(seq[4].result) {
                    continue;
                }
                let pairs = std::array::from_fn::<Value, 4, _>(|j| {
                    r!(body, operands, phi.extra_first + j as u32)
                });
                let from = if pairs[0] == Value::block(wide) { 2 } else { 0 };
                if pairs[2 - from] != Value::block(wide)
                    || pairs[3 - from] != Value::temp(seq[4].result)
                    || !pairs[from].is(ValueKind::Block)
                {
                    continue;
                }
                let pre = pairs[from].index;
                let tail = seq[6].ops[2].index;
                let init = pairs[from + 1];
                let entry = r!(body, instructions, r!(body, blocks, pre).last);
                if !end16.is(ValueKind::Temp)
                    || r!(body, temps, end16.index).def == kNoId
                    || entry.op != Opcode::Branch
                    || entry.ops[1] != Value::block(wide)
                    || entry.ops[2] != Value::block(tail)
                    || !entry.ops[0].is(ValueKind::Temp)
                    || r!(body, temps, entry.ops[0].index).def == kNoId
                {
                    continue;
                }
                let enter = r!(body, instructions, r!(body, temps, entry.ops[0].index).def);
                let start = r!(body, instructions, r!(body, temps, end16.index).def);
                if enter.op != Opcode::Compare
                    || ComparePredicate(enter.sub) != ComparePredicate::Ne
                    || !((enter.ops[0] == init && enter.ops[1] == end16)
                        || (enter.ops[0] == end16 && enter.ops[1] == init))
                    || start.op != Opcode::Index
                    || start.ops[0] != init
                    || !start.ops[1].is(ValueKind::Temp)
                    || r!(body, temps, start.ops[1].index).def == kNoId
                {
                    continue;
                }
                let chunk = r!(body, instructions, r!(body, temps, start.ops[1].index).def);
                if chunk.op != Opcode::Binary
                    || BinaryOp(chunk.sub) != BinaryOp::And
                    || !literal(chunk.ops[1], (-16i64) as u64)
                {
                    continue;
                }
                let mut joined = Vec::new();
                let mut agree = true;
                let mut p = r!(body, blocks, tail).first;
                while p != kNoId && r!(body, instructions, p).op == Opcode::Phi && agree {
                    let join = r!(body, instructions, p);
                    let mut from_pre = Value::none();
                    let mut from_wide = Value::none();
                    for e in (0..join.extra_count).step_by(2) {
                        let label = r!(body, operands, join.extra_first + e);
                        if label == Value::block(pre) {
                            from_pre = r!(body, operands, join.extra_first + e + 1);
                        } else if label == Value::block(wide) {
                            from_wide = r!(body, operands, join.extra_first + e + 1);
                        }
                    }
                    agree = !from_pre.is(ValueKind::None) && from_pre == from_wide;
                    crate::compat::cpp_try!(vector::push(&mut joined, (p, from_pre)));
                    p = r!(body, instructions, p).next;
                }
                if !agree {
                    continue;
                }
                let memset = crate::compat::cpp_try!(self.fill_symbol());
                if memset == kNoId {
                    return Ok(changed);
                }
                let body = self.body_mut();
                let chunk_bytes = start.ops[1];
                let q2 = Value::temp(seq[4].result);
                crate::compat::cpp_try!(Self::emit_versioned_fill(
                    body,
                    (pre, wide, tail),
                    memset,
                    (chunk_bytes, q2, v64, init),
                    &joined
                ));
                changed = true;
            }
            if changed {
                let c = &mut *self.c;
                crate::compat::cpp_try!(map_instruction_blocks(&c.body, &mut c.block_of,));
            }
            self.c.invalidate_block_of();
            Ok(changed)
        }
    }

    fn emit_versioned_fill(
        body: &mut FunctionBody,
        (pre, wide, tail): (BlockId, BlockId, BlockId),
        memset: SymbolId,
        (chunk_bytes, q2, v64, init): (Value, Value, Value, Value),
        joined: &[(u32, Value)],
    ) -> Result<(), BadAlloc> {
        let i64 = Type::scalar(TypeKind::I64);
        let ptr = body.pointer_type();
        let none = Type::scalar(TypeKind::Void);
        let sized = crate::compat::cpp_try!(append_block(body, BlockKind::FillSized,));
        let same = crate::compat::cpp_try!(append_block(body, BlockKind::FillSame));
        let fill = crate::compat::cpp_try!(append_block(body, BlockKind::FillFast));
        let emit = move |b: BlockId,
                         after: &mut InstId,
                         mut inst: Instruction,
                         result: Type,
                         body: &mut FunctionBody|
              -> Result<Value, BadAlloc> {
            inst.location = r!(body, instructions, r!(body, blocks, wide).first).location;
            let id = crate::compat::cpp_try!(append_instruction(body, inst));
            if !result.is_void() {
                let fresh = crate::compat::cpp_try!(append_temp(body, result, id));
                w!(body, instructions, id).result = fresh;
            }
            insert_after(body, b, *after, id);
            *after = id;
            Ok(if result.is_void() {
                Value::none()
            } else {
                Value::temp(r!(body, instructions, id).result)
            })
        };
        let binary = move |op: BinaryOp,
                           a: Value,
                           b: i64,
                           body: &mut FunctionBody|
              -> Result<Instruction, BadAlloc> {
            let mut inst = make_instruction(Opcode::Binary, i64);
            inst.sub = op.0;
            inst.ops[0] = a;
            inst.ops[1] = crate::compat::cpp_try!(integer_value(body, integer_literal(b),));
            Ok(inst)
        };
        let compare = |p: ComparePredicate, a: Value, b: Value| {
            let mut inst = make_instruction(Opcode::Compare, i64);
            inst.sub = p.0;
            inst.ops[0] = a;
            inst.ops[1] = b;
            inst
        };
        let branch = |b: BlockId,
                      after: &mut InstId,
                      cond: Value,
                      taken: BlockId,
                      other: BlockId,
                      body: &mut FunctionBody|
         -> Result<(), BadAlloc> {
            let mut inst = make_instruction(Opcode::Branch, none);
            inst.ops = [cond, Value::block(taken), Value::block(other)];
            crate::compat::cpp_try!(emit(b, after, inst, none, body));
            Ok(())
        };
        let mut s = kNoId;
        let mut u = kNoId;
        let mut f = kNoId;
        let longer = crate::compat::cpp_try!(emit(
            sized,
            &mut s,
            compare(
                ComparePredicate::Uge,
                chunk_bytes,
                crate::compat::cpp_try!(integer_value(
                    body,
                    integer_literal(kMemsetChunkBytes as i64),
                )),
            ),
            i64,
            body,
        ));
        crate::compat::cpp_try!(branch(sized, &mut s, longer, same, wide, body));
        let low = crate::compat::cpp_try!(emit(
            same,
            &mut u,
            crate::compat::cpp_try!(binary(BinaryOp::And, v64, 0xff, body)),
            i64,
            body,
        ));
        let spread = crate::compat::cpp_try!(emit(
            same,
            &mut u,
            crate::compat::cpp_try!(binary(BinaryOp::Mul, low, 0x0101010101010101, body)),
            i64,
            body,
        ));
        let cond = crate::compat::cpp_try!(emit(
            same,
            &mut u,
            compare(ComparePredicate::Eq, spread, v64),
            i64,
            body,
        ));
        crate::compat::cpp_try!(branch(same, &mut u, cond, fill, wide, body));
        let mut narrow = make_instruction(Opcode::Convert, Type::scalar(TypeKind::I32));
        narrow.sub = ConvertOp::Trunc.0;
        set_convert_source_type(&mut narrow, i64);
        narrow.ops[0] = low;
        let byte = crate::compat::cpp_try!(emit(
            fill,
            &mut f,
            narrow,
            Type::scalar(TypeKind::I32),
            body,
        ));
        let mut call = make_instruction(Opcode::Call, ptr);
        call.ops[0] = Value::symbol(memset);
        let args = [init, byte, chunk_bytes];
        let called = append_operands(body, &args, 3);
        call.extra_first = crate::compat::cpp_try!(called);
        call.extra_count = 3;
        crate::compat::cpp_try!(emit(fill, &mut f, call, ptr, body));
        let mut done = make_instruction(Opcode::Jump, none);
        done.ops[0] = Value::block(tail);
        crate::compat::cpp_try!(emit(fill, &mut f, done, none, body));
        let id = r!(body, blocks, pre).last;
        w!(body, instructions, id).ops[1] = Value::block(sized);
        let loop_phi = r!(body, blocks, wide).first;
        let entered = [
            Value::block(sized),
            init,
            Value::block(same),
            init,
            Value::block(wide),
            q2,
        ];
        let called = append_operands(body, &entered, 6);
        let first = crate::compat::cpp_try!(called);
        w!(body, instructions, loop_phi).extra_first = first;
        w!(body, instructions, loop_phi).extra_count = 6;
        for j in joined {
            let join = r!(body, instructions, j.0);
            let mut pairs = crate::compat::cpp_try!(sequence::copy(
                &body.operands
                    [join.extra_first as usize..(join.extra_first + join.extra_count) as usize],
            ));
            crate::compat::cpp_try!(sequence::insert(&mut pairs, &[Value::block(fill), j.1],));
            let called = append_operands(body, &pairs, pairs.len() as u32);
            let first = crate::compat::cpp_try!(called);
            w!(body, instructions, j.0).extra_first = first;
            w!(body, instructions, j.0).extra_count = pairs.len() as u32;
        }
        let mut layout = Vec::new();
        for &b in &body.layout {
            if b == wide {
                crate::compat::cpp_try!(sequence::insert(&mut layout, &[sized, same, fill],));
            }
            crate::compat::cpp_try!(vector::push(&mut layout, b));
        }
        mem::swap(&mut body.layout, &mut layout);

        Ok(())
    }
}
