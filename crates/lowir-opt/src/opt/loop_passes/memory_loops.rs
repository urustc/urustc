use super::*;
struct ConstantFill {
    pre: BlockId,
    wide: BlockId,
    tail: BlockId,
    init: Value,
    end16: Value,
    total_bytes: Value,
    q2: Value,
    byte: u8,
}
struct FillLoop {
    header: BlockId,
    body_blk: BlockId,
    exit: BlockId,
    p_temp: TempId,
    end: Value,
}
struct FillPlan {
    collapsed_blocks: [BlockId; 4],
    collapsed_count: usize,
    needs_end_in_pre: bool,
    end_index_inst: Option<Instruction>,
    exit_phis: Vec<(InstId, Value)>,
}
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
                || !(st.r#type.is_integer()
                    || st.r#type.is_pointer()
                    || st.r#type.kind() == TypeKind::F32
                    || st.r#type.kind() == TypeKind::F64
                    || st.r#type.is_vector())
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
                && (test.compared.index == ivs[*src as usize].value
                    || test.compared.index == ivs[*dst as usize].value)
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
            let compared_src = test.compared.index == src.value;
            let compared_init = if compared_src { src.init } else { dst.init };
            let mut sub = make_instruction(Opcode::Binary, i64);
            sub.sub = BinaryOp::Sub.0;
            sub.ops[0] = crate::compat::cpp_try!(as_i64(test.bound, &mut at, body));
            sub.ops[1] = crate::compat::cpp_try!(as_i64(compared_init, &mut at, body));
            let bytes = crate::compat::cpp_try!(emit_in(pre, &mut at, sub, i64, body));
            let (src_end, dst_end) = if compared_src {
                let mut end = make_instruction(Opcode::Index, i8);
                end.ops[0] = dst.init;
                end.ops[1] = bytes;
                (
                    test.bound,
                    crate::compat::cpp_try!(emit_in(pre, &mut at, end, ptr, body)),
                )
            } else {
                let mut end = make_instruction(Opcode::Index, i8);
                end.ops[0] = src.init;
                end.ops[1] = bytes;
                (
                    crate::compat::cpp_try!(emit_in(pre, &mut at, end, ptr, body)),
                    test.bound,
                )
            };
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
                    src_end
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
    /// A loop that stores one repeated byte at every step of a counted run
    /// becomes a single fill of the run in front of it. The store's address
    /// is the counter's element of a base the loop does not change, or a
    /// pointer that advances by the stored size beside the counter. The
    /// count is the one the exit values are computed from, so a loop left
    /// by an ordered test (`i < n`) fills as one left by an equality does.
    pub(super) fn counted_fill(
        &mut self,
        lp: u32,
        test: &mut ExitTest,
        ivs: &[Induction],
    ) -> Result<bool, BadAlloc> {
        let pre = self.forest.loops[lp as usize].preheader;
        let header = self.forest.loops[lp as usize].header;
        if self.c.level < 2 || pre == kNoId || test.exiting != header || !self.fill_available() {
            return Ok(false);
        }
        let mut read = Vec::new();
        let mut tested = None;
        if !crate::compat::cpp_try!(self.exit_reads(lp, test, ivs, &mut read, &mut tested)) {
            return Ok(false);
        }
        let counter = ivs[tested.expect("exit_reads found tested induction")];
        if counter.pointer || (counter.step_bytes != 1 && counter.step_bytes != -1) {
            return Ok(false);
        }
        let mut store = kNoId;
        let mut start = Value::none();
        let mut base = Value::none();
        let mut element = Type::scalar(TypeKind::Void);
        // The scan and the address walk only read; the ids they leave are
        // independent of the body.
        {
            let body = self.body();
            let c = &*self.c;
            let cfg = &self.c.cfg;
            let l = &self.forest.loops[lp as usize];
            for &b in &l.blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Store {
                        if store != kNoId || inst.flags & IF_VOLATILE.0 != 0 {
                            return Ok(false);
                        }
                        store = i;
                    } else if inst.op != Opcode::Jump && inst.op != Opcode::Branch {
                        if inst.op == Opcode::Load || !is_pure(&inst) {
                            return Ok(false);
                        }
                        if inst.op == Opcode::Binary {
                            let op = BinaryOp(inst.sub);
                            if op == BinaryOp::Div
                                || op == BinaryOp::Mod
                                || op == BinaryOp::UDiv
                                || op == BinaryOp::UMod
                            {
                                return Ok(false);
                            }
                        }
                    }
                    i = inst.next;
                }
            }
            if store == kNoId {
                return Ok(false);
            }
            let at = r!(c, block_of, store);
            if at == header || !(*cfg).dominates(at, l.latches[0]) {
                return Ok(false);
            }
            let st = r!(body, instructions, store);
            let size = storage_bytes(st.r#type);
            if !st.r#type.is_integer() || size == 0 || size > 8 {
                return Ok(false);
            }
            if st.ops[0].is(ValueKind::Integer) {
                if repeated_byte_literal(body, st.r#type, st.ops[0]).is_none() {
                    return Ok(false);
                }
            } else if size != 1 || !st.ops[0].is(ValueKind::Temp) || !self.invariant(lp, st.ops[0])
            {
                return Ok(false);
            }
            let counts = |mut v: Value| {
                let mut step = 0;
                while step < 4 && v.is(ValueKind::Temp) {
                    if v.index == counter.value {
                        return true;
                    }
                    let def = r!(body, temps, v.index).def;
                    if def == kNoId || r!(body, instructions, def).op != Opcode::Copy {
                        return false;
                    }
                    v = r!(body, instructions, def).ops[0];
                    step += 1;
                }
                false
            };
            let mut address = st.ops[1];
            let mut step = 0;
            while step < 4 && address.is(ValueKind::Temp) {
                let mut stepped = None;
                for iv in ivs {
                    if iv.pointer && iv.value == address.index {
                        stepped = Some(iv);
                    }
                }
                if let Some(iv) = stepped {
                    if iv.step_bytes == size as i64 {
                        start = iv.init;
                    }
                    break;
                }
                let def = r!(body, temps, address.index).def;
                if def == kNoId {
                    break;
                }
                let d = r!(body, instructions, def);
                if d.op == Opcode::Copy {
                    address = d.ops[0];
                    step += 1;
                    continue;
                }
                if d.op == Opcode::Index
                    && storage_bytes(d.r#type) == size
                    && counter.step_bytes == 1
                    && r!(body, temps, counter.value).r#type.kind() == TypeKind::I64
                    && counts(d.ops[1])
                    && self.invariant(lp, d.ops[0])
                {
                    base = d.ops[0];
                    element = d.r#type;
                }
                break;
            }
            if start.is(ValueKind::None) && base.is(ValueKind::None) {
                return Ok(false);
            }
        }
        let memset = crate::compat::cpp_try!(self.fill_symbol());
        if memset == kNoId {
            return Ok(false);
        }
        // Copied instructions survive vector growth, and the emitter takes
        // the body as an argument.
        {
            let body = self.body_mut();
            let st = r!(body, instructions, store);
            let size = storage_bytes(st.r#type);
            let location = st.location;
            let mut at = previous_in_block(body, pre, r!(body, blocks, pre).last);
            let mut emit = move |mut inst: Instruction,
                                 result: Type,
                                 body: &mut FunctionBody|
                  -> Result<Value, BadAlloc> {
                inst.location = location;
                let id = crate::compat::cpp_try!(append_instruction(body, inst));
                let fresh = crate::compat::cpp_try!(append_temp(body, result, id));
                w!(body, instructions, id).result = fresh;
                insert_after(body, pre, at, id);
                at = id;
                Ok(Value::temp(fresh))
            };
            let i64 = Type::scalar(TypeKind::I64);
            let ptr = body.pointer_type();
            let trips = if test.trips >= 0 {
                crate::compat::cpp_try!(integer_value(body, integer_literal(test.trips)))
            } else {
                let ty = r!(body, temps, counter.value).r#type;
                let mut sub = make_instruction(Opcode::Binary, ty);
                sub.sub = BinaryOp::Sub.0;
                if counter.step_bytes == 1 {
                    sub.ops[0] = test.bound;
                    sub.ops[1] = counter.init;
                } else {
                    sub.ops[0] = counter.init;
                    sub.ops[1] = test.bound;
                }
                let mut count = crate::compat::cpp_try!(emit(sub, ty, body));
                if test.ordered {
                    let mut entered = make_instruction(Opcode::Compare, ty);
                    entered.sub = test.entered.0;
                    entered.ops[0] = counter.init;
                    entered.ops[1] = test.bound;
                    let runs = crate::compat::cpp_try!(emit(entered, i64, body));
                    let mut choose = make_instruction(Opcode::Select, ty);
                    choose.ops[0] = runs;
                    choose.ops[1] = count;
                    choose.ops[2] =
                        crate::compat::cpp_try!(integer_value(body, integer_literal(0)));
                    count = crate::compat::cpp_try!(emit(choose, ty, body));
                }
                if ty.kind() != TypeKind::I64 {
                    let mut widen = make_instruction(Opcode::Convert, i64);
                    widen.sub = ConvertOp::ZExt.0;
                    set_convert_source_type(&mut widen, ty);
                    widen.ops[0] = count;
                    count = crate::compat::cpp_try!(emit(widen, i64, body));
                }
                count
            };
            let bytes = if size == 1 {
                trips
            } else {
                let mut scale = make_instruction(Opcode::Binary, i64);
                scale.sub = BinaryOp::Mul.0;
                scale.ops[0] = trips;
                scale.ops[1] =
                    crate::compat::cpp_try!(integer_value(body, integer_literal(size as i64)));
                crate::compat::cpp_try!(emit(scale, i64, body))
            };
            if start.is(ValueKind::None) {
                let zero = counter.init.is(ValueKind::Integer)
                    && r!(body, literals, counter.init.index).low == 0
                    && r!(body, literals, counter.init.index).high == 0;
                start = if zero {
                    base
                } else {
                    let mut first = make_instruction(Opcode::Index, element);
                    first.ops[0] = base;
                    first.ops[1] = counter.init;
                    crate::compat::cpp_try!(emit(first, ptr, body))
                };
            }
            let byte = if st.ops[0].is(ValueKind::Integer) {
                let v = (r!(body, literals, st.ops[0].index).low & 0xff) as i64;
                crate::compat::cpp_try!(integer_value(body, integer_literal(v)))
            } else {
                let mut widen = make_instruction(Opcode::Convert, Type::scalar(TypeKind::I32));
                widen.sub = ConvertOp::ZExt.0;
                set_convert_source_type(&mut widen, st.r#type);
                widen.ops[0] = st.ops[0];
                crate::compat::cpp_try!(emit(widen, Type::scalar(TypeKind::I32), body))
            };
            let mut call = make_instruction(Opcode::Call, ptr);
            call.ops[0] = Value::symbol(memset);
            let args = [start, byte, bytes];
            let called = append_operands(body, &args, 3);
            call.extra_first = crate::compat::cpp_try!(called);
            call.extra_count = 3;
            crate::compat::cpp_try!(emit(call, ptr, body));
        }
        // The fill has stored everything the loop stores, so the loop is
        // left the way one with no effect is: its exit values computed and
        // the loop bypassed. Should that fail, the loop stores the same
        // bytes again.
        crate::compat::cpp_try!(self.fold_exit_values(lp, test, ivs));
        Ok(true)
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
    fn wide_fill_sequence(body: &FunctionBody, wide: BlockId) -> Option<[Instruction; 7]> {
        let mut i = r!(body, blocks, wide).first;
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
            return None;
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
            || (seq[1].flags | seq[3].flags) & IF_VOLATILE.0 != 0
            || storage_bytes(seq[2].r#type) != 1
            || storage_bytes(seq[4].r#type) != 1
        {
            return None;
        }

        Some(seq)
    }
    pub(super) fn version_fills(&mut self, allow_versioning: bool) -> Result<bool, BadAlloc> {
        let mut changed = false;
        let mut cfg_ready = false;
        // Sequence/phi/start records are Copy snapshots; local buffers own
        // their storage. The layout bound is re-read after insertion. No
        // borrowed element spans growth.
        {
            let mut k = 0;
            while k < self.body().layout.len() {
                let wide = r!(self.body(), layout, k);
                k += 1;
                let (
                    pre,
                    tail,
                    wide_on_true,
                    init,
                    end16,
                    chunk_bytes,
                    total_bytes,
                    q2,
                    v64,
                    constant_byte,
                ) = {
                    let body = self.body();
                    let Some(seq) = Self::wide_fill_sequence(body, wide) else {
                        continue;
                    };
                    let phi = seq[0];
                    let q = Value::temp(phi.result);
                    let v64 = seq[1].ops[0];
                    let constant_byte = if v64.is(ValueKind::Temp) {
                        None
                    } else if v64.is(ValueKind::Integer) {
                        let Some(byte) =
                            repeated_byte_literal(body, Type::scalar(TypeKind::I64), v64)
                        else {
                            continue;
                        };
                        Some(byte)
                    } else {
                        continue;
                    };
                    if !allow_versioning && constant_byte.is_none() {
                        continue;
                    }
                    let literal = move |v: Value, want: u64| {
                        v.is(ValueKind::Integer) && r!(body, literals, v.index).low == want
                    };
                    let same_v64 = if let Some(byte) = constant_byte {
                        repeated_byte_literal(body, Type::scalar(TypeKind::I64), seq[3].ops[0])
                            == Some(byte)
                    } else {
                        strip_copies(body, seq[3].ops[0]) == strip_copies(body, v64)
                    };
                    if seq[1].r#type.kind() != TypeKind::I64
                        || seq[1].ops[1] != q
                        || seq[2].ops[0] != q
                        || !literal(seq[2].ops[1], 8)
                        || !same_v64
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
                    if pre == wide || pre == tail || wide == tail {
                        continue;
                    }
                    let entry = r!(body, instructions, r!(body, blocks, pre).last);
                    let wide_on_true =
                        entry.ops[1] == Value::block(wide) && entry.ops[2] == Value::block(tail);
                    let wide_on_false =
                        entry.ops[2] == Value::block(wide) && entry.ops[1] == Value::block(tail);
                    if !end16.is(ValueKind::Temp)
                        || r!(body, temps, end16.index).def == kNoId
                        || entry.op != Opcode::Branch
                        || !(wide_on_true || wide_on_false)
                        || !entry.ops[0].is(ValueKind::Temp)
                    {
                        continue;
                    }
                    let start = r!(body, instructions, r!(body, temps, end16.index).def);
                    if start.op != Opcode::Index
                        || storage_bytes(start.r#type) != 1
                        || strip_copies(body, start.ops[0]) != strip_copies(body, init)
                        || !start.ops[1].is(ValueKind::Temp)
                        || r!(body, temps, start.ops[1].index).def == kNoId
                    {
                        continue;
                    }
                    let chunk_bytes = start.ops[1];
                    let chunk = r!(body, instructions, r!(body, temps, chunk_bytes.index).def);
                    if chunk.op != Opcode::Binary || BinaryOp(chunk.sub) != BinaryOp::And {
                        continue;
                    }
                    let total_bytes = if literal(chunk.ops[1], (-16i64) as u64) {
                        chunk.ops[0]
                    } else if literal(chunk.ops[0], (-16i64) as u64) {
                        chunk.ops[1]
                    } else {
                        continue;
                    };
                    if !matches_wide_entry_guard(
                        body,
                        entry.ops[0],
                        wide_on_true,
                        init,
                        end16,
                        chunk_bytes,
                        total_bytes,
                    ) {
                        continue;
                    }
                    (
                        pre,
                        tail,
                        wide_on_true,
                        init,
                        end16,
                        chunk_bytes,
                        total_bytes,
                        Value::temp(seq[4].result),
                        v64,
                        constant_byte,
                    )
                };
                if !cfg_ready {
                    crate::compat::cpp_try!(self.c.ensure_cfg());
                    crate::compat::cpp_try!(map_instruction_blocks(
                        &self.c.body,
                        &mut self.c.block_of
                    ));
                    cfg_ready = true;
                }
                if self.c.cfg.pred_count(wide) != 2 {
                    continue;
                }
                if let Some(byte) = constant_byte
                    && self.try_collapse_constant_fill(ConstantFill {
                        pre,
                        wide,
                        tail,
                        init,
                        end16,
                        total_bytes,
                        q2,
                        byte,
                    })?
                {
                    changed = true;
                    cfg_ready = false;
                    self.c.invalidate_cfg();
                    k = 0;
                    continue;
                }
                if !allow_versioning {
                    continue;
                }
                let mut joined = Vec::new();
                let mut agree = true;
                {
                    let body = self.body();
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
                        let join_val = if !from_pre.is(ValueKind::None)
                            && same_value(body, from_pre, from_wide)
                        {
                            from_pre
                        } else if (from_pre == init || from_pre == end16)
                            && (from_wide == q2 || from_wide == end16)
                        {
                            end16
                        } else {
                            Value::none()
                        };
                        agree = !join_val.is(ValueKind::None);
                        crate::compat::cpp_try!(vector::push(&mut joined, (p, join_val)));
                        p = r!(body, instructions, p).next;
                    }
                }
                if !agree {
                    continue;
                }
                let memset = crate::compat::cpp_try!(self.fill_symbol());
                if memset == kNoId {
                    return Ok(changed);
                }
                let body = self.body_mut();
                crate::compat::cpp_try!(Self::emit_versioned_fill(
                    body,
                    (pre, wide, tail, wide_on_true),
                    memset,
                    (chunk_bytes, q2, v64, init, constant_byte),
                    &joined
                ));
                changed = true;
                cfg_ready = false;
                self.c.invalidate_cfg();
            }
            if changed {
                let c = &mut *self.c;
                crate::compat::cpp_try!(map_instruction_blocks(&c.body, &mut c.block_of,));
            }
            self.c.invalidate_block_of();
            Ok(changed)
        }
    }

    fn constant_fill_loop(&self, fill: &ConstantFill) -> Option<FillLoop> {
        let ConstantFill {
            pre,
            wide,
            tail,
            init,
            end16,
            total_bytes,
            q2,
            byte,
        } = *fill;
        let body = self.body();
        let cfg = &self.c.cfg;
        // Verify total_bytes is a valid integer value dominating pre.
        if total_bytes.is(ValueKind::Temp) {
            let ty = r!(body, temps, total_bytes.index).r#type;
            if !ty.is_integer() || ty.kind() == TypeKind::I128 {
                return None;
            }
        } else if !total_bytes.is(ValueKind::Integer) {
            return None;
        }
        // Check Case 1 (tail == header) vs Case 2 (tail is pure jump-only block -> header).
        let (header, tail_phi_end16) = if cfg.pred_count(tail) == 3 {
            (tail, kNoId)
        } else if cfg.pred_count(tail) == 2 {
            // Verify tail only contains phis (agreeing or end16) + pure non-trapping ops
            // + unconditional Jump(header).
            let last_id = r!(body, blocks, tail).last;
            if last_id == kNoId {
                return None;
            }
            let term = r!(body, instructions, last_id);
            if term.op != Opcode::Jump || !term.ops[0].is(ValueKind::Block) {
                return None;
            }
            let next_hdr = term.ops[0].index;
            if next_hdr == pre || next_hdr == wide || next_hdr == tail {
                return None;
            }
            if cfg.pred_count(next_hdr) != 2 {
                return None;
            }
            let mut phi_end = kNoId;
            let mut i = r!(body, blocks, tail).first;
            while i != last_id {
                let inst = r!(body, instructions, i);
                if inst.op == Opcode::Phi {
                    let mut from_pre = Value::none();
                    let mut from_wide = Value::none();
                    for e in (0..inst.extra_count).step_by(2) {
                        let label = r!(body, operands, inst.extra_first + e);
                        if label == Value::block(pre) {
                            from_pre = r!(body, operands, inst.extra_first + e + 1);
                        } else if label == Value::block(wide) {
                            from_wide = r!(body, operands, inst.extra_first + e + 1);
                        }
                    }
                    if (from_pre == init || from_pre == end16)
                        && (from_wide == q2 || from_wide == end16)
                    {
                        phi_end = inst.result;
                    } else if from_pre.is(ValueKind::None) || !same_value(body, from_pre, from_wide)
                    {
                        return None;
                    }
                } else if !is_pure_non_trapping(&inst) {
                    return None;
                }
                i = inst.next;
            }
            (next_hdr, phi_end)
        } else {
            return None;
        };
        // Inspect header: single phi `p`, pure non-trapping ops, Branch on `p != end` or `p == end`.
        let p_id = r!(body, blocks, header).first;
        if p_id == kNoId || r!(body, instructions, p_id).op != Opcode::Phi {
            return None;
        }
        let p_phi = r!(body, instructions, p_id);
        let p_temp = p_phi.result;
        let p_val = Value::temp(p_temp);
        let header_last = r!(body, blocks, header).last;
        if header_last == kNoId || header_last == p_id {
            return None;
        }
        let mut i = p_phi.next;
        while i != header_last {
            let inst = r!(body, instructions, i);
            if inst.op == Opcode::Phi || !is_pure_non_trapping(&inst) {
                return None;
            }
            i = inst.next;
        }
        let hbranch = r!(body, instructions, header_last);
        if hbranch.op != Opcode::Branch
            || !hbranch.ops[0].is(ValueKind::Temp)
            || !hbranch.ops[1].is(ValueKind::Block)
            || !hbranch.ops[2].is(ValueKind::Block)
        {
            return None;
        }
        let hcond = strip_copies(body, hbranch.ops[0]);
        if !hcond.is(ValueKind::Temp) || r!(body, temps, hcond.index).def == kNoId {
            return None;
        }
        let hcmp = r!(body, instructions, r!(body, temps, hcond.index).def);
        if hcmp.op != Opcode::Compare {
            return None;
        }
        let pred = ComparePredicate(hcmp.sub);
        let (body_blk, exit) = if pred == ComparePredicate::Ne {
            (hbranch.ops[1].index, hbranch.ops[2].index)
        } else if pred == ComparePredicate::Eq {
            (hbranch.ops[2].index, hbranch.ops[1].index)
        } else {
            return None;
        };
        let end = if strip_copies(body, hcmp.ops[0]) == p_val {
            hcmp.ops[1]
        } else if strip_copies(body, hcmp.ops[1]) == p_val {
            hcmp.ops[0]
        } else {
            return None;
        };
        if body_blk == header
            || body_blk == pre
            || body_blk == wide
            || body_blk == tail
            || exit == header
            || exit == body_blk
            || exit == pre
            || exit == wide
            || exit == tail
            || cfg.pred_count(body_blk) != 1
        {
            return None;
        }
        // Verify p_phi incoming edges match entry (end16/init/q2/tail_phi) and backedge (p_next).
        let mut p_next = Value::none();
        let mut saw_back = false;
        for e in (0..p_phi.extra_count).step_by(2) {
            let lbl = r!(body, operands, p_phi.extra_first + e);
            let val = r!(body, operands, p_phi.extra_first + e + 1);
            if lbl == Value::block(body_blk) {
                p_next = val;
                saw_back = true;
            } else if tail == header && lbl == Value::block(pre) {
                if val != end16 && val != init {
                    return None;
                }
            } else if tail == header && lbl == Value::block(wide) {
                if val != end16 && val != q2 {
                    return None;
                }
            } else if tail != header && lbl == Value::block(tail) {
                let matches_tail =
                    val == end16 || (tail_phi_end16 != kNoId && val == Value::temp(tail_phi_end16));
                if !matches_tail {
                    return None;
                }
            } else {
                return None;
            }
        }
        if !saw_back {
            return None;
        }
        // Inspect body_blk: no phis, single non-volatile integer constant store of `byte`,
        // step by elem_size, pure ops, terminating in Jump(header).
        let blast = r!(body, blocks, body_blk).last;
        if blast == kNoId {
            return None;
        }
        let bterm = r!(body, instructions, blast);
        if bterm.op != Opcode::Jump || bterm.ops[0] != Value::block(header) {
            return None;
        }
        let mut store_id = kNoId;
        let mut bi = r!(body, blocks, body_blk).first;
        while bi != blast {
            let inst = r!(body, instructions, bi);
            if inst.op == Opcode::Store {
                if store_id != kNoId || (inst.flags & IF_VOLATILE.0) != 0 {
                    return None;
                }
                store_id = bi;
            } else if inst.op == Opcode::Phi || !is_pure_non_trapping(&inst) {
                return None;
            }
            bi = inst.next;
        }
        if store_id == kNoId {
            return None;
        }
        let st = r!(body, instructions, store_id);
        let elem_size = storage_bytes(st.r#type);
        if !st.r#type.is_integer()
            || !matches!(elem_size, 1 | 2 | 4 | 8)
            || strip_copies(body, st.ops[1]) != p_val
            || repeated_byte_literal(body, st.r#type, st.ops[0]) != Some(byte)
        {
            return None;
        }
        // Verify p_next = index(p, +elem_size bytes).
        let p_next_s = strip_copies(body, p_next);
        if !p_next_s.is(ValueKind::Temp) || r!(body, temps, p_next_s.index).def == kNoId {
            return None;
        }
        let step_inst = r!(body, instructions, r!(body, temps, p_next_s.index).def);
        if step_inst.op != Opcode::Index
            || strip_copies(body, step_inst.ops[0]) != p_val
            || !step_inst.ops[1].is(ValueKind::Integer)
        {
            return None;
        }
        let step_scale = storage_bytes(step_inst.r#type);
        let step_count = r!(body, literals, step_inst.ops[1].index).low;
        if step_scale == 0 || step_scale.wrapping_mul(step_count) != elem_size {
            return None;
        }
        // Verify end == init + total_bytes.
        if !end_matches_init_plus_bytes(body, init, total_bytes, end) {
            return None;
        }

        Some(FillLoop {
            header,
            body_blk,
            exit,
            p_temp,
            end,
        })
    }
    fn plan_constant_fill(
        &self,
        fill: &ConstantFill,
        loop_info: &FillLoop,
    ) -> Result<Option<FillPlan>, BadAlloc> {
        let ConstantFill {
            pre, wide, tail, ..
        } = *fill;
        let FillLoop {
            header,
            body_blk,
            exit,
            p_temp,
            end,
        } = *loop_info;
        let p_val = Value::temp(p_temp);
        let mut collapsed_blocks = [kNoId; 4];
        let mut collapsed_count = 0usize;
        let body = self.body();
        let cfg = &self.c.cfg;
        let block_of = &self.c.block_of;
        // Record the exact collapsed block set.
        collapsed_blocks[collapsed_count] = wide;
        collapsed_count += 1;
        if tail != header {
            collapsed_blocks[collapsed_count] = tail;
            collapsed_count += 1;
        }
        collapsed_blocks[collapsed_count] = header;
        collapsed_count += 1;
        collapsed_blocks[collapsed_count] = body_blk;
        collapsed_count += 1;
        let in_collapsed = |b: BlockId| collapsed_blocks[..collapsed_count].contains(&b);
        let def_in_collapsed = |v: Value| -> bool {
            if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                return false;
            }
            let def = r!(body, temps, v.index).def;
            def != kNoId && (def as usize) < block_of.len() && in_collapsed(block_of[def as usize])
        };
        // Check whether `end` dominates `pre` or can be cloned cleanly into `pre`.
        let mut end_index_inst = None;
        let end_in_collapsed = def_in_collapsed(end);
        let end_usable_in_pre = if !end_in_collapsed {
            !end.is(ValueKind::Temp) || end.index < body.parameter_count || {
                let d = r!(body, temps, end.index).def;
                d != kNoId
                    && (d as usize) < block_of.len()
                    && cfg.dominates(block_of[d as usize], pre)
            }
        } else {
            let es = strip_copies(body, end);
            if es.is(ValueKind::Temp) && r!(body, temps, es.index).def != kNoId {
                let ein = r!(body, instructions, r!(body, temps, es.index).def);
                if ein.op == Opcode::Index
                    && !def_in_collapsed(ein.ops[0])
                    && !def_in_collapsed(ein.ops[1])
                {
                    end_index_inst = Some(ein);
                    true
                } else {
                    false
                }
            } else {
                false
            }
        };
        // Verify exit phis have no existing incoming edge from `pre` and record header incoming values.
        let mut exit_phis = Vec::new();
        let mut needs_end_in_pre = false;
        let mut ep = r!(body, blocks, exit).first;
        while ep != kNoId && r!(body, instructions, ep).op == Opcode::Phi {
            let phi = r!(body, instructions, ep);
            if !phi_incoming(body, &phi, pre).is(ValueKind::None) {
                return Ok(None);
            }
            let from_h = phi_incoming(body, &phi, header);
            if from_h.is(ValueKind::None) {
                return Ok(None);
            }
            if from_h == p_val || (end_in_collapsed && from_h == end) {
                if !end_usable_in_pre {
                    return Ok(None);
                }
                needs_end_in_pre = true;
            } else if def_in_collapsed(from_h) {
                return Ok(None);
            }
            crate::compat::cpp_try!(vector::push(&mut exit_phis, (ep, from_h)));
            ep = phi.next;
        }
        // Verify no other instruction outside collapsed blocks reads a value defined in collapsed blocks.
        let instructions = InstructionWindow::new(body);
        for &b in &body.layout {
            if in_collapsed(b) {
                continue;
            }
            let mut ii = r!(body, blocks, b).first;
            while let Some(inst) = instructions.link(ii) {
                let mut ok = true;
                if inst.op == Opcode::Phi && b == exit {
                    for e in (0..inst.extra_count).step_by(2) {
                        let lbl = r!(body, operands, inst.extra_first + e);
                        if lbl != Value::block(header) {
                            let v = r!(body, operands, inst.extra_first + e + 1);
                            if def_in_collapsed(v) {
                                ok = false;
                            }
                        }
                    }
                } else {
                    for_each_operand_const(body, inst, |v| {
                        if def_in_collapsed(*v) {
                            if *v == p_val || (end_in_collapsed && *v == end) {
                                if end_usable_in_pre {
                                    needs_end_in_pre = true;
                                } else {
                                    ok = false;
                                }
                            } else {
                                ok = false;
                            }
                        }
                        Ok::<_, BadAlloc>(())
                    })
                    .expect("infallible observer");
                }
                if !ok {
                    return Ok(None);
                }
                ii = inst.next;
            }
        }

        Ok(Some(FillPlan {
            collapsed_blocks,
            collapsed_count,
            needs_end_in_pre,
            end_index_inst,
            exit_phis,
        }))
    }
    fn try_collapse_constant_fill(&mut self, fill: ConstantFill) -> Result<bool, BadAlloc> {
        let Some(loop_info) = self.constant_fill_loop(&fill) else {
            return Ok(false);
        };
        let Some(FillPlan {
            collapsed_blocks,
            collapsed_count,
            needs_end_in_pre,
            end_index_inst,
            exit_phis,
        }) = self.plan_constant_fill(&fill, &loop_info)?
        else {
            return Ok(false);
        };
        let ConstantFill {
            pre,
            wide,
            init,
            total_bytes,
            byte,
            ..
        } = fill;
        let FillLoop {
            header,
            exit,
            p_temp,
            end,
            ..
        } = loop_info;
        let memset = crate::compat::cpp_try!(self.fill_symbol());
        if memset == kNoId {
            return Ok(false);
        }
        let body = self.body_mut();
        let ptr = body.pointer_type();
        let none = Type::scalar(TypeKind::Void);
        let size_ty = Type::scalar(if body.pointer_bytes == 4 {
            TypeKind::I32
        } else {
            TypeKind::I64
        });
        let loc = r!(body, instructions, r!(body, blocks, wide).first).location;
        let emit = move |b: BlockId,
                         after: &mut InstId,
                         mut inst: Instruction,
                         result: Type,
                         body: &mut FunctionBody|
              -> Result<Value, BadAlloc> {
            inst.location = loc;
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
        let mut pre_at = previous_in_block(body, pre, r!(body, blocks, pre).last);
        let end_in_pre = if needs_end_in_pre {
            if let Some(ein) = end_index_inst {
                let mut cloned = make_instruction(Opcode::Index, ein.r#type);
                cloned.ops[0] = ein.ops[0];
                cloned.ops[1] = ein.ops[1];
                crate::compat::cpp_try!(emit(pre, &mut pre_at, cloned, ptr, body))
            } else {
                end
            }
        } else {
            end
        };
        let byte_val = crate::compat::cpp_try!(integer_value(body, integer_literal(byte as i64)));
        let constant_len = if total_bytes.is(ValueKind::Integer) {
            Some(r!(body, literals, total_bytes.index).low)
        } else {
            None
        };
        let make_call_bytes = |blk: BlockId,
                               after: &mut InstId,
                               body: &mut FunctionBody|
         -> Result<Value, BadAlloc> {
            if total_bytes.is(ValueKind::Temp) {
                let src_ty = r!(body, temps, total_bytes.index).r#type;
                if src_ty.kind() != size_ty.kind() {
                    let mut conv = make_instruction(Opcode::Convert, size_ty);
                    conv.sub = if storage_bytes(size_ty) < storage_bytes(src_ty) {
                        ConvertOp::Trunc.0
                    } else {
                        ConvertOp::ZExt.0
                    };
                    set_convert_source_type(&mut conv, src_ty);
                    conv.ops[0] = total_bytes;
                    return emit(blk, after, conv, size_ty, body);
                }
            }
            Ok(total_bytes)
        };
        let mut fill_blk = kNoId;
        if let Some(n) = constant_len {
            if n != 0 {
                let call_len = crate::compat::cpp_try!(make_call_bytes(pre, &mut pre_at, body));
                let mut call = make_instruction(Opcode::Call, ptr);
                call.ops[0] = Value::symbol(memset);
                let args = [init, byte_val, call_len];
                let first = crate::compat::cpp_try!(append_operands(body, &args, 3));
                call.extra_first = first;
                call.extra_count = 3;
                crate::compat::cpp_try!(emit(pre, &mut pre_at, call, ptr, body));
            }
            let pre_last = r!(body, blocks, pre).last;
            w!(body, instructions, pre_last).op = Opcode::Jump;
            w!(body, instructions, pre_last).r#type = none;
            w!(body, instructions, pre_last).ops =
                [Value::block(exit), Value::none(), Value::none()];
        } else {
            fill_blk = crate::compat::cpp_try!(append_block(body, BlockKind::FillFast));
            let mut f = kNoId;
            let call_len = crate::compat::cpp_try!(make_call_bytes(fill_blk, &mut f, body));
            let mut call = make_instruction(Opcode::Call, ptr);
            call.ops[0] = Value::symbol(memset);
            let args = [init, byte_val, call_len];
            let first = crate::compat::cpp_try!(append_operands(body, &args, 3));
            call.extra_first = first;
            call.extra_count = 3;
            crate::compat::cpp_try!(emit(fill_blk, &mut f, call, ptr, body));
            let mut done = make_instruction(Opcode::Jump, none);
            done.ops[0] = Value::block(exit);
            crate::compat::cpp_try!(emit(fill_blk, &mut f, done, none, body));
            let pre_last = r!(body, blocks, pre).last;
            w!(body, instructions, pre_last).op = Opcode::Branch;
            w!(body, instructions, pre_last).r#type = none;
            w!(body, instructions, pre_last).ops =
                [total_bytes, Value::block(fill_blk), Value::block(exit)];
        }
        let p_val = Value::temp(p_temp);
        let replace_val = |v: Value| -> Value {
            if v == p_val || (needs_end_in_pre && v == end) {
                end_in_pre
            } else {
                v
            }
        };
        for &(ep, from_h) in &exit_phis {
            let mapped = replace_val(from_h);
            let phi = r!(body, instructions, ep);
            let mut pairs = Vec::new();
            for e in (0..phi.extra_count).step_by(2) {
                let lbl = r!(body, operands, phi.extra_first + e);
                let val = r!(body, operands, phi.extra_first + e + 1);
                if lbl == Value::block(header) {
                    crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(pre)));
                    crate::compat::cpp_try!(vector::push(&mut pairs, mapped));
                    if fill_blk != kNoId {
                        crate::compat::cpp_try!(vector::push(&mut pairs, Value::block(fill_blk)));
                        crate::compat::cpp_try!(vector::push(&mut pairs, mapped));
                    }
                } else {
                    crate::compat::cpp_try!(vector::push(&mut pairs, lbl));
                    crate::compat::cpp_try!(vector::push(&mut pairs, val));
                }
            }
            let first = crate::compat::cpp_try!(append_operands(body, &pairs, pairs.len() as u32));
            w!(body, instructions, ep).extra_first = first;
            w!(body, instructions, ep).extra_count = pairs.len() as u32;
        }
        let mut layout = Vec::new();
        for &b in &body.layout {
            if collapsed_blocks[..collapsed_count].contains(&b) {
                continue;
            }
            crate::compat::cpp_try!(vector::push(&mut layout, b));
            if b == pre && fill_blk != kNoId {
                crate::compat::cpp_try!(vector::push(&mut layout, fill_blk));
            }
        }
        mem::swap(&mut body.layout, &mut layout);
        if needs_end_in_pre {
            for bi in 0..body.layout.len() {
                let b = r!(body, layout, bi);
                if b == fill_blk {
                    continue;
                }
                let mut ii = r!(body, blocks, b).first;
                while ii != kNoId {
                    let is_exit_phi = b == exit && r!(body, instructions, ii).op == Opcode::Phi;
                    if !is_exit_phi {
                        crate::compat::cpp_try!(for_each_operand_mut(
                            &mut body.operands,
                            &mut body.instructions[ii as usize],
                            |v| {
                                *v = replace_val(*v);
                                Ok::<_, BadAlloc>(())
                            },
                        ));
                    }
                    ii = r!(body, instructions, ii).next;
                }
            }
        }
        Ok(true)
    }

    fn emit_versioned_fill(
        body: &mut FunctionBody,
        (pre, wide, tail, wide_on_true): (BlockId, BlockId, BlockId, bool),
        memset: SymbolId,
        (chunk_bytes, q2, v64, init, constant_byte): (Value, Value, Value, Value, Option<u8>),
        joined: &[(u32, Value)],
    ) -> Result<(), BadAlloc> {
        let i64 = Type::scalar(TypeKind::I64);
        let ptr = body.pointer_type();
        let none = Type::scalar(TypeKind::Void);
        let size_ty = Type::scalar(if body.pointer_bytes == 4 {
            TypeKind::I32
        } else {
            TypeKind::I64
        });
        let sized = crate::compat::cpp_try!(append_block(body, BlockKind::FillSized,));
        let same = if constant_byte.is_none() {
            crate::compat::cpp_try!(append_block(body, BlockKind::FillSame))
        } else {
            kNoId
        };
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
        let byte = if let Some(cbyte) = constant_byte {
            crate::compat::cpp_try!(branch(sized, &mut s, longer, fill, wide, body));
            crate::compat::cpp_try!(integer_value(body, integer_literal(cbyte as i64)))
        } else {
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
            crate::compat::cpp_try!(emit(
                fill,
                &mut f,
                narrow,
                Type::scalar(TypeKind::I32),
                body,
            ))
        };
        let call_chunk = if chunk_bytes.is(ValueKind::Temp)
            && r!(body, temps, chunk_bytes.index).r#type.kind() != size_ty.kind()
        {
            let src_ty = r!(body, temps, chunk_bytes.index).r#type;
            let mut conv = make_instruction(Opcode::Convert, size_ty);
            conv.sub = if storage_bytes(size_ty) < storage_bytes(src_ty) {
                ConvertOp::Trunc.0
            } else {
                ConvertOp::ZExt.0
            };
            set_convert_source_type(&mut conv, src_ty);
            conv.ops[0] = chunk_bytes;
            crate::compat::cpp_try!(emit(fill, &mut f, conv, size_ty, body))
        } else {
            chunk_bytes
        };
        let mut call = make_instruction(Opcode::Call, ptr);
        call.ops[0] = Value::symbol(memset);
        let args = [init, byte, call_chunk];
        let called = append_operands(body, &args, 3);
        call.extra_first = crate::compat::cpp_try!(called);
        call.extra_count = 3;
        crate::compat::cpp_try!(emit(fill, &mut f, call, ptr, body));
        let mut done = make_instruction(Opcode::Jump, none);
        done.ops[0] = Value::block(tail);
        crate::compat::cpp_try!(emit(fill, &mut f, done, none, body));
        let id = r!(body, blocks, pre).last;
        w!(body, instructions, id).ops[if wide_on_true { 1 } else { 2 }] = Value::block(sized);
        let loop_phi = r!(body, blocks, wide).first;
        if same != kNoId {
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
        } else {
            let entered = [Value::block(sized), init, Value::block(wide), q2];
            let called = append_operands(body, &entered, 4);
            let first = crate::compat::cpp_try!(called);
            w!(body, instructions, loop_phi).extra_first = first;
            w!(body, instructions, loop_phi).extra_count = 4;
        }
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
                if same != kNoId {
                    crate::compat::cpp_try!(sequence::insert(&mut layout, &[sized, same, fill],));
                } else {
                    crate::compat::cpp_try!(sequence::insert(&mut layout, &[sized, fill],));
                }
            }
            crate::compat::cpp_try!(vector::push(&mut layout, b));
        }
        mem::swap(&mut body.layout, &mut layout);

        Ok(())
    }
}

fn strip_copies(body: &FunctionBody, mut v: Value) -> Value {
    for _ in 0..4 {
        if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
            break;
        }
        let def = r!(body, temps, v.index).def;
        if def == kNoId || r!(body, instructions, def).op != Opcode::Copy {
            break;
        }
        v = r!(body, instructions, def).ops[0];
    }
    v
}

fn same_value(body: &FunctionBody, a: Value, b: Value) -> bool {
    if a == b {
        return true;
    }
    if a.is(ValueKind::Integer) && b.is(ValueKind::Integer) {
        let la = r!(body, literals, a.index);
        let lb = r!(body, literals, b.index);
        return la.low == lb.low && la.high == lb.high;
    }
    false
}

fn is_pure_non_trapping(inst: &Instruction) -> bool {
    if !is_pure(inst) {
        return false;
    }
    if inst.op == Opcode::Binary {
        let op = BinaryOp(inst.sub);
        if matches!(
            op,
            BinaryOp::Div | BinaryOp::Mod | BinaryOp::UDiv | BinaryOp::UMod
        ) {
            return false;
        }
    }
    true
}

fn repeated_byte_literal(body: &FunctionBody, ty: Type, v: Value) -> Option<u8> {
    if !v.is(ValueKind::Integer) || !ty.is_integer() {
        return None;
    }
    let size = storage_bytes(ty);
    if size == 0 || size > 16 {
        return None;
    }
    let bits = normalize_integer(ty, r!(body, literals, v.index));
    let byte = bits.low & 0xff;
    for k in 1..size {
        let word = if k < 8 { bits.low } else { bits.high };
        if (word.wrapping_shr((8 * (k & 7)) as u32) & 0xff) != byte {
            return None;
        }
    }
    Some(byte as u8)
}

fn matches_wide_entry_guard(
    body: &FunctionBody,
    cond: Value,
    wide_on_true: bool,
    init: Value,
    end16: Value,
    chunk_bytes: Value,
    total_bytes: Value,
) -> bool {
    let cond = strip_copies(body, cond);
    let init_s = strip_copies(body, init);
    let end16_s = strip_copies(body, end16);
    let chunk_s = strip_copies(body, chunk_bytes);
    let total_s = strip_copies(body, total_bytes);
    if wide_on_true && cond == chunk_s {
        return true;
    }
    if !cond.is(ValueKind::Temp) || cond.index < body.parameter_count {
        return false;
    }
    let def = r!(body, temps, cond.index).def;
    if def == kNoId {
        return false;
    }
    let enter = r!(body, instructions, def);
    if enter.op != Opcode::Compare {
        return false;
    }
    let pred = ComparePredicate(enter.sub);
    let a = strip_copies(body, enter.ops[0]);
    let b = strip_copies(body, enter.ops[1]);
    let is_lit = |v: Value, want: u64| {
        v.is(ValueKind::Integer)
            && r!(body, literals, v.index).low == want
            && r!(body, literals, v.index).high == 0
    };
    let want_eq = if wide_on_true {
        ComparePredicate::Ne
    } else {
        ComparePredicate::Eq
    };
    if pred == want_eq
        && ((a == init_s && b == end16_s)
            || (a == end16_s && b == init_s)
            || (a == chunk_s && is_lit(b, 0))
            || (b == chunk_s && is_lit(a, 0)))
    {
        return true;
    }
    if wide_on_true {
        (pred == ComparePredicate::Ugt && a == chunk_s && is_lit(b, 0))
            || (pred == ComparePredicate::Ult && is_lit(a, 0) && b == chunk_s)
            || (pred == ComparePredicate::Uge && a == total_s && is_lit(b, 16))
            || (pred == ComparePredicate::Ule && is_lit(a, 16) && b == total_s)
            || (pred == ComparePredicate::Ugt && a == total_s && is_lit(b, 15))
            || (pred == ComparePredicate::Ult && is_lit(a, 15) && b == total_s)
    } else {
        (pred == ComparePredicate::Ule && a == chunk_s && is_lit(b, 0))
            || (pred == ComparePredicate::Uge && is_lit(a, 0) && b == chunk_s)
            || (pred == ComparePredicate::Ult && a == total_s && is_lit(b, 16))
            || (pred == ComparePredicate::Ugt && is_lit(a, 16) && b == total_s)
            || (pred == ComparePredicate::Ule && a == total_s && is_lit(b, 15))
            || (pred == ComparePredicate::Uge && is_lit(a, 15) && b == total_s)
    }
}

pub(crate) fn end_matches_init_plus_bytes(
    body: &FunctionBody,
    init: Value,
    total_bytes: Value,
    end: Value,
) -> bool {
    let init_s = strip_copies(body, init);
    let total_s = strip_copies(body, total_bytes);
    let end_s = strip_copies(body, end);
    let is_lit = |v: Value, want: u64| {
        v.is(ValueKind::Integer)
            && r!(body, literals, v.index).low == want
            && r!(body, literals, v.index).high == 0
    };
    if end_s.is(ValueKind::Temp) && end_s.index >= body.parameter_count {
        let edef = r!(body, temps, end_s.index).def;
        if edef != kNoId {
            let einst = r!(body, instructions, edef);
            if einst.op == Opcode::Index && strip_copies(body, einst.ops[0]) == init_s {
                let scale = storage_bytes(einst.r#type);
                let idx = strip_copies(body, einst.ops[1]);
                if scale == 1 && idx == total_s {
                    return true;
                }
                if scale > 1 && idx.is(ValueKind::Integer) && total_s.is(ValueKind::Integer) {
                    let il = r!(body, literals, idx.index).low;
                    let tl = r!(body, literals, total_s.index).low;
                    if il.wrapping_mul(scale) == tl {
                        return true;
                    }
                }
                if scale > 1 && total_s.is(ValueKind::Temp) && total_s.index >= body.parameter_count
                {
                    let tdef = r!(body, temps, total_s.index).def;
                    if tdef != kNoId {
                        let tinst = r!(body, instructions, tdef);
                        if tinst.op == Opcode::Binary {
                            let op = BinaryOp(tinst.sub);
                            let a = strip_copies(body, tinst.ops[0]);
                            let b = strip_copies(body, tinst.ops[1]);
                            if op == BinaryOp::Shl
                                && scale.is_power_of_two()
                                && a == idx
                                && is_lit(b, u64::from(scale.trailing_zeros()))
                            {
                                return true;
                            }
                            if op == BinaryOp::Mul
                                && ((a == idx && is_lit(b, scale))
                                    || (b == idx && is_lit(a, scale)))
                            {
                                return true;
                            }
                        }
                    }
                }
            }
        }
    }
    if total_s.is(ValueKind::Temp) && total_s.index >= body.parameter_count {
        let tdef = r!(body, temps, total_s.index).def;
        if tdef != kNoId {
            let tinst = r!(body, instructions, tdef);
            if tinst.op == Opcode::Binary
                && BinaryOp(tinst.sub) == BinaryOp::Sub
                && strip_copies(body, tinst.ops[0]) == end_s
                && strip_copies(body, tinst.ops[1]) == init_s
            {
                return true;
            }
        }
    }
    false
}

pub(crate) fn is_wide_fill_tail(body: &FunctionBody, start: Value, bound: Value) -> bool {
    let start_s = strip_copies(body, start);
    if !start_s.is(ValueKind::Temp) || start_s.index < body.parameter_count {
        return false;
    }
    let sdef = r!(body, temps, start_s.index).def;
    if sdef == kNoId {
        return false;
    }
    let sinst = r!(body, instructions, sdef);
    if sinst.op != Opcode::Index || storage_bytes(sinst.r#type) != 1 {
        return false;
    }
    let chunk = strip_copies(body, sinst.ops[1]);
    if !chunk.is(ValueKind::Temp) || chunk.index < body.parameter_count {
        return false;
    }
    let cdef = r!(body, temps, chunk.index).def;
    if cdef == kNoId {
        return false;
    }
    let cinst = r!(body, instructions, cdef);
    if cinst.op != Opcode::Binary || BinaryOp(cinst.sub) != BinaryOp::And {
        return false;
    }
    let is_mask16 =
        |v: Value| v.is(ValueKind::Integer) && r!(body, literals, v.index).low == (-16i64) as u64;
    let total_bytes = if is_mask16(cinst.ops[1]) {
        cinst.ops[0]
    } else if is_mask16(cinst.ops[0]) {
        cinst.ops[1]
    } else {
        return false;
    };
    end_matches_init_plus_bytes(body, sinst.ops[0], total_bytes, bound)
}
