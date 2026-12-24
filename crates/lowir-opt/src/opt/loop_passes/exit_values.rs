use super::*;
#[repr(C)]
#[derive(Clone, Copy)]
struct IndexedFill {
    store: InstId,
    base: Value,
    source: Value,
    bytes: u64,
}

enum SearchExits {
    None,
    Single(BlockId),
    Multiple,
}

impl<'a, 'ctx> LoopPass<'a, 'ctx> {
    pub(super) fn fold_exit_values(
        &mut self,
        lp: u32,
        test: &mut ExitTest,
        ivs: &[Induction],
    ) -> Result<bool, BadAlloc> {
        let mut read = crate::compat::cpp_try!(sequence::copy(ivs));
        crate::compat::cpp_try!(self.add_narrow_accumulators(lp, &mut read));
        if self.forest.loops[lp as usize].preheader == kNoId {
            let mut reads = Vec::new();
            let mut tested = None;
            return Ok(crate::compat::cpp_try!(self.exit_reads(
                lp,
                test,
                &read,
                &mut reads,
                &mut tested,
            )) && crate::compat::cpp_try!(self.make_preheader(lp)));
        }
        if !crate::compat::cpp_try!(self.final_values(lp, test, &read))
            || !crate::compat::cpp_try!(self.bypass(lp, test))
        {
            return Ok(false);
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.c.stats.loops_removed = self.c.stats.loops_removed.wrapping_add(1);
        }
        #[cfg(feature = "telemetry-off")]
        self.c.stats.loops_removed.pre_increment();
        Ok(true)
    }
    pub(super) fn try_loop(&mut self, lp: u32) -> Result<bool, BadAlloc> {
        let pre = self.forest.loops[lp as usize].preheader;
        let header = self.forest.loops[lp as usize].header;
        if self.forest.loops[lp as usize].latches.len() != 1 {
            return Ok(false);
        }
        let mut test = ExitTest::default();
        let mut ivs = Vec::new();
        if !crate::compat::cpp_try!(self.exit_test(lp, &mut test, &mut ivs, false)) {
            if !test.ordered {
                return Ok(false);
            }
            if self.effect_free(lp) {
                return self.fold_exit_values(lp, &mut test, &ivs);
            }
            return self.counted_fill(lp, &mut test, &ivs);
        }
        // Nested transforms borrow no context reference from this scope.
        {
            if !self.private_values(lp, &test, &ivs) {
                if self.effect_free(lp)
                    && crate::compat::cpp_try!(self.fold_exit_values(lp, &mut test, &ivs))
                {
                    return Ok(true);
                }
                let mut src = 0;
                let mut dst = 0;
                if self.c.level >= 2
                    && pre != kNoId
                    && test.exiting == header
                    && self.builtin_available(b"__cppgm_builtin_memmove", b"cppgm_builtin_memmove")
                    && self.copy_pattern(lp, &ivs, &test, &mut src, &mut dst)
                    && self.used_outside_only(
                        lp,
                        Value::temp(ivs[src as usize].value),
                        Value::temp(ivs[dst as usize].value),
                    )
                {
                    crate::compat::cpp_try!(self.emit_copy(
                        lp,
                        &ivs[src as usize],
                        &ivs[dst as usize],
                        &test,
                    ));
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.c.stats.loops_removed = self.c.stats.loops_removed.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    self.c.stats.loops_removed.pre_increment();
                    return Ok(true);
                }
                return self.widen_fill(lp, &test, &ivs);
            }
            if self.effect_free(lp) {
                if !crate::compat::cpp_try!(self.bypass(lp, &test)) {
                    return Ok(false);
                }
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.c.stats.loops_removed = self.c.stats.loops_removed.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                self.c.stats.loops_removed.pre_increment();
                return Ok(true);
            }
            if self.c.level >= 2
                && crate::compat::cpp_try!(self.indexed_stores(lp, &test, &ivs, false))
            {
                if pre == kNoId {
                    return self.make_preheader(lp);
                }
                crate::compat::cpp_try!(self.indexed_stores(lp, &test, &ivs, true));
                if !crate::compat::cpp_try!(self.bypass(lp, &test)) {
                    return Ok(false);
                }
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.c.stats.loops_removed = self.c.stats.loops_removed.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                self.c.stats.loops_removed.pre_increment();
                return Ok(true);
            }
            if pre == kNoId || test.exiting != header {
                return Ok(false);
            }
            if self.fill_available() {
                for iv in &ivs {
                    let mut store = 0;
                    let mut load = 0;
                    if test.compared.index != iv.value
                        || iv.step_bytes < 0
                        || !self.fill_pattern(lp, iv, &mut store, &mut load)
                    {
                        continue;
                    }
                    crate::compat::cpp_try!(self.emit_fill(lp, iv, &test, store, load));
                    if !crate::compat::cpp_try!(self.bypass(lp, &test)) {
                        return Ok(false);
                    }
                    #[cfg(not(feature = "telemetry-off"))]
                    {
                        self.c.stats.loops_removed = self.c.stats.loops_removed.wrapping_add(1);
                    }
                    #[cfg(feature = "telemetry-off")]
                    self.c.stats.loops_removed.pre_increment();
                    return Ok(true);
                }
            }
            let mut src = 0;
            let mut dst = 0;
            if self.c.level >= 2
                && self.builtin_available(b"__cppgm_builtin_memmove", b"cppgm_builtin_memmove")
                && self.copy_pattern(lp, &ivs, &test, &mut src, &mut dst)
            {
                crate::compat::cpp_try!(self.emit_copy(
                    lp,
                    &ivs[src as usize],
                    &ivs[dst as usize],
                    &test,
                ));
                #[cfg(not(feature = "telemetry-off"))]
                {
                    self.c.stats.loops_removed = self.c.stats.loops_removed.wrapping_add(1);
                }
                #[cfg(feature = "telemetry-off")]
                self.c.stats.loops_removed.pre_increment();
                return Ok(true);
            }
            self.widen_fill(lp, &test, &ivs)
        }
    }
    pub(super) fn indexed_stores(
        &mut self,
        lp: u32,
        test: &ExitTest,
        ivs: &[Induction],
        rewrite: bool,
    ) -> Result<bool, BadAlloc> {
        // Temporary projections and independent fill/load buffers. The
        // rewrite's closures take the body as an argument, and no reference
        // spans emission or growth.
        {
            let l = &self.forest.loops[lp as usize];
            if test.trips <= 0
                || test.trips > kIndexedTrips
                || test.exiting != l.header
                || (rewrite && l.preheader == kNoId)
            {
                return Ok(false);
            }
            let mut iv = None;
            for candidate in ivs {
                if test.compared.is(ValueKind::Temp)
                    && test.compared.index == candidate.value
                    && !candidate.pointer
                    && candidate.step_bytes == 1
                    && candidate.init.is(ValueKind::Integer)
                {
                    iv = Some(candidate);
                }
            }
            let Some(iv) = iv else { return Ok(false) };
            let first = r!(self.body(), literals, iv.init.index).low as i64;
            if !(0..=kIndexedTrips).contains(&first) {
                return Ok(false);
            }
            let c = &mut *self.c;
            crate::compat::cpp_try!(count_uses(&c.body, &mut c.uses));
            c.invalidate_uses();
            let c = &*self.c;
            let body = &*c.body;
            let cfg = &c.cfg;
            let is_iv = |mut v: Value| {
                let mut step = 0;
                while step < 3 && v.is(ValueKind::Temp) {
                    if v.index == iv.value {
                        return true;
                    }
                    let def = r!(body, temps, v.index).def;
                    if def == kNoId {
                        return false;
                    }
                    let d = r!(body, instructions, def);
                    let widen = d.op == Opcode::Convert
                        && (ConvertOp(d.sub) == ConvertOp::ZExt
                            || ConvertOp(d.sub) == ConvertOp::SExt);
                    if d.op != Opcode::Copy && !widen {
                        return false;
                    }
                    v = d.ops[0];
                    step += 1;
                }
                false
            };
            let object_of = move |v: Value, body: &FunctionBody| {
                if v.is(ValueKind::Temp) && r!(body, temps, v.index).def != kNoId {
                    let d = r!(body, instructions, r!(body, temps, v.index).def);
                    if d.op == Opcode::Addr {
                        return d.ops[0];
                    }
                }
                if v.is(ValueKind::Slot) || v.is(ValueKind::Symbol) {
                    v
                } else {
                    Value::none()
                }
            };
            let element_base = |address: Value, bytes: u64, base: &mut Value| {
                if !address.is(ValueKind::Temp) || r!(body, temps, address.index).def == kNoId {
                    return false;
                }
                let d = r!(body, instructions, r!(body, temps, address.index).def);
                if d.op != Opcode::Index
                    || storage_bytes(d.r#type) != bytes
                    || !is_iv(d.ops[1])
                    || (!self.invariant(lp, d.ops[0])
                        && object_of(d.ops[0], body).is(ValueKind::None))
                {
                    return false;
                }
                *base = d.ops[0];
                true
            };
            let mut fills = Vec::new();
            let mut loads = Vec::new();
            for &b in &l.blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Store {
                        let bytes = storage_bytes(inst.r#type);
                        let mut f = IndexedFill {
                            store: i,
                            base: Value::none(),
                            source: Value::none(),
                            bytes,
                        };
                        if inst.flags & IF_VOLATILE.0 != 0
                            || !inst.r#type.is_integer()
                            || bytes == 0
                            || bytes > 8
                            || b == l.header
                            || !(*cfg).dominates(b, l.latches[0])
                            || !element_base(inst.ops[1], bytes, &mut f.base)
                        {
                            return Ok(false);
                        }
                        if !inst.ops[0].is(ValueKind::Integer) {
                            let v = inst.ops[0];
                            if !v.is(ValueKind::Temp) || r!(body, temps, v.index).def == kNoId {
                                return Ok(false);
                            }
                            let load = r!(body, instructions, r!(body, temps, v.index).def);
                            if load.op != Opcode::Load
                                || load.flags & IF_VOLATILE.0 != 0
                                || load.r#type != inst.r#type
                                || r!(c, uses, v.index) != 1
                                || !element_base(load.ops[0], bytes, &mut f.source)
                                || object_of(f.source, body).is(ValueKind::None)
                            {
                                return Ok(false);
                            }
                        }
                        crate::compat::cpp_try!(vector::push(&mut fills, f));
                    } else if inst.op == Opcode::Load {
                        crate::compat::cpp_try!(vector::push(&mut loads, i));
                    } else if !is_pure(&inst)
                        && inst.op != Opcode::Jump
                        && inst.op != Opcode::Branch
                    {
                        return Ok(false);
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            if fills.is_empty() {
                return Ok(false);
            }
            // C++ retains this local vector through rewriting and scope exit.
            for &i in &loads {
                let mut feeds = false;
                for f in &fills {
                    feeds = feeds
                        || (r!(body, instructions, f.store).ops[0].is(ValueKind::Temp)
                            && r!(body, temps, r!(body, instructions, f.store).ops[0].index).def
                                == i);
                }
                if !feeds {
                    return Ok(false);
                }
            }
            for (fi, f) in fills.iter().enumerate() {
                if (test.trips as u64).wrapping_mul(f.bytes) > kIndexedBytes {
                    return Ok(false);
                }
                for (gi, g) in fills.iter().enumerate() {
                    if fi != gi
                        && (object_of(f.base, body).is(ValueKind::None)
                            || object_of(f.base, body) == object_of(g.base, body))
                    {
                        return Ok(false);
                    }
                    if !g.source.is(ValueKind::None) {
                        let dst = object_of(f.base, body);
                        let src = object_of(g.source, body);
                        if dst.is(ValueKind::None) || dst == src {
                            return Ok(false);
                        }
                    }
                }
            }
            if !rewrite {
                return Ok(true);
            }
            crate::compat::cpp_try!(self.emit_indexed_stores(
                lp,
                l.preheader,
                test,
                first,
                &fills,
                object_of
            ));
            Ok(true)
        }
    }

    fn emit_indexed_stores(
        &mut self,
        lp: u32,
        pre: BlockId,
        test: &ExitTest,
        first: i64,
        fills: &[IndexedFill],
        object_of: impl Fn(Value, &FunctionBody) -> Value,
    ) -> Result<(), BadAlloc> {
        let body = self.body_mut();
        let mut at = previous_in_block(body, pre, r!(body, blocks, pre).last);
        let first_store = fills[0].store;
        let mut emit = move |mut inst: Instruction,
                             result: Type,
                             body: &mut FunctionBody|
              -> Result<Value, BadAlloc> {
            inst.location = r!(body, instructions, first_store).location;
            let id = crate::compat::cpp_try!(append_instruction(body, inst));
            if !result.is_void() {
                let fresh = crate::compat::cpp_try!(append_temp(body, result, id));
                w!(body, instructions, id).result = fresh;
            }
            insert_after(body, pre, at, id);
            at = id;
            Ok(if result.is_void() {
                Value::none()
            } else {
                Value::temp(r!(body, instructions, id).result)
            })
        };
        let ptr = body.pointer_type();
        let i8 = Type::scalar(TypeKind::I8);
        // The pass is an argument: invariant reads the body and the
        // emitter grows it, one after the other.
        let start = move |mut base: Value,
                          bytes: u64,
                          emit: &mut dyn FnMut(
            Instruction,
            Type,
            &mut FunctionBody,
        ) -> Result<Value, BadAlloc>,
                          pass: &mut Self|
              -> Result<Value, BadAlloc> {
            if !pass.invariant(lp, base) {
                let mut addr = make_instruction(Opcode::Addr, ptr);
                addr.ops[0] = object_of(base, &pass.c.body);
                base = crate::compat::cpp_try!(emit(addr, ptr, &mut pass.c.body));
            }
            if first == 0 {
                return Ok(base);
            }
            let mut index = make_instruction(Opcode::Index, i8);
            index.ops[0] = base;
            index.ops[1] = crate::compat::cpp_try!(integer_value(
                &mut pass.c.body,
                integer_literal(first.wrapping_mul(bytes as i64)),
            ));
            emit(index, ptr, &mut pass.c.body)
        };
        for f in fills {
            let st = r!(self.body(), instructions, f.store);
            let total = (test.trips as u64).wrapping_mul(f.bytes);
            let dst = crate::compat::cpp_try!(start(f.base, f.bytes, &mut emit, self));
            if !f.source.is(ValueKind::None) {
                let mut copy = make_instruction(Opcode::CopyObject, Type::scalar(TypeKind::Void));
                copy.ops[0] = crate::compat::cpp_try!(start(f.source, f.bytes, &mut emit, self));
                copy.ops[1] = dst;
                copy.immediate = total as i64;
                crate::compat::cpp_try!(emit(copy, Type::scalar(TypeKind::Void), self.body_mut(),));
                continue;
            }
            let body = self.body_mut();
            let bits = normalize_integer(st.r#type, r!(body, literals, st.ops[0].index));
            if bits.low == 0 {
                let mut zero = make_instruction(Opcode::ZeroInit, Type::scalar(TypeKind::Void));
                zero.ops[0] = dst;
                zero.immediate = total as i64;
                crate::compat::cpp_try!(emit(zero, Type::scalar(TypeKind::Void), body));
                continue;
            }
            let mut pattern = 0u64;
            let mask = if f.bytes == 8 {
                u64::MAX
            } else {
                (1u64 << (8 * f.bytes)) - 1
            };
            let mut k = 0;
            while k < 8 {
                pattern |= (bits.low & mask) << (8 * k);
                k += f.bytes;
            }
            let mut offset = 0;
            while offset < total {
                let wide = offset + 8 <= total;
                let mut address = dst;
                if offset != 0 {
                    let mut index = make_instruction(Opcode::Index, i8);
                    index.ops[0] = dst;
                    index.ops[1] = crate::compat::cpp_try!(integer_value(
                        body,
                        integer_literal(offset as i64),
                    ));
                    address = crate::compat::cpp_try!(emit(index, ptr, body));
                }
                let mut store = make_instruction(
                    Opcode::Store,
                    if wide {
                        Type::scalar(TypeKind::I64)
                    } else {
                        st.r#type
                    },
                );
                store.ops[0] = if wide {
                    crate::compat::cpp_try!(integer_value(
                        body,
                        Literal {
                            low: pattern,
                            high: 0,
                        },
                    ))
                } else {
                    st.ops[0]
                };
                store.ops[1] = address;
                crate::compat::cpp_try!(emit(store, Type::scalar(TypeKind::Void), body));
                offset += if offset + 8 <= total { 8 } else { f.bytes };
            }
        }

        Ok(())
    }

    pub(super) fn make_preheader(&mut self, lp: u32) -> Result<bool, BadAlloc> {
        let c = &mut *self.c;
        make_loop_preheader(&mut c.body, &c.cfg, &self.forest, lp)
    }
    pub(super) fn builtin_available(&self, name: &[u8], object: &[u8]) -> bool {
        let program = self.c.program();
        {
            let id = program.names().find_bytes(name);
            let runtime = program.names().find_bytes(object);
            let symbol = if id != 0 {
                program.find_symbol(id)
            } else {
                kNoId
            };
            if symbol != kNoId
                && program.symbols[symbol as usize].kind != SymbolKind::Unresolved
                && (!is_function_kind(program.symbols[symbol as usize].kind)
                    || runtime == 0
                    || program.symbols[symbol as usize].metadata.object != runtime)
            {
                return false;
            }
            true
        }
    }
    pub(super) fn fill_available(&self) -> bool {
        self.builtin_available(b"__cppgm_builtin_memset", b"cppgm_builtin_memset")
    }
    pub(super) fn constant_reduction(&self, lp: &Loop, trips: i64) -> bool {
        if lp.blocks.len() != 2 || trips > 8 {
            return false;
        }
        let body = self.body();
        let program = self.c.program();
        {
            let mut loads = false;
            let mut size = 0u32;
            for &block in &lp.blocks {
                let mut id = r!(body, blocks, block).first;
                while id != kNoId {
                    let inst = r!(body, instructions, id);
                    size += 1;
                    if size > 20 {
                        return false;
                    }
                    match inst.op {
                        Opcode::Load => {
                            if inst.flags & IF_VOLATILE.0 != 0
                                || !inst.r#type.is_integer()
                                || !inst.ops[0].is(ValueKind::Temp)
                            {
                                return false;
                            }
                            let def = r!(body, temps, inst.ops[0].index).def;
                            if def == kNoId || r!(body, instructions, def).op != Opcode::Index {
                                return false;
                            }
                            let base = locate(body, r!(body, instructions, def).ops[0]);
                            if !base.known
                                || !base.root.is(ValueKind::Symbol)
                                || !constant_contents(
                                    program,
                                    base.root.index,
                                    self.c.unwritten().map(Vec::as_slice),
                                )
                            {
                                return false;
                            }
                            loads = true;
                        }
                        Opcode::Phi
                        | Opcode::Addr
                        | Opcode::Index
                        | Opcode::Copy
                        | Opcode::Convert
                        | Opcode::Compare
                        | Opcode::Binary
                        | Opcode::Branch
                        | Opcode::Jump => {}
                        _ => return false,
                    }
                    id = inst.next;
                }
            }
            loads
        }
    }
    pub(super) fn try_unroll(
        &mut self,
        lp: u32,
        constant_loops_only: bool,
    ) -> Result<bool, BadAlloc> {
        // Loop snapshots, maps and clone buffers own independent storage, and
        // no borrow of the body crosses its growth.
        {
            let l = &self.forest.loops[lp as usize];
            let header = l.header;
            let pre = l.preheader;
            if l.latches.len() != 1 {
                return Ok(false);
            }
            let mut test = ExitTest::default();
            let mut ivs = Vec::new();
            let call_free_trips =
                if l.parent != kNoId && !target_model_h::is_wasm(self.c.program().target) {
                    kNestedReductionTrips
                } else {
                    kUnrollCallFreeTrips
                };
            if !crate::compat::cpp_try!(self.exit_test(lp, &mut test, &mut ivs, true))
                || test.trips < 0
                || test.trips > call_free_trips
                || test.exiting != header
            {
                return Ok(false);
            }
            let l = &self.forest.loops[lp as usize];
            let body = self.body();
            let cfg = &self.c.cfg;
            let mut chain = Vec::new();
            let head_term = r!(body, instructions, r!(body, blocks, header).last);
            let mut at = if head_term.ops[1].index == test.exit {
                head_term.ops[2].index
            } else {
                head_term.ops[1].index
            };
            while at != header {
                if !in_loop(&self.forest, lp, at)
                    || chain.len() > l.blocks.len()
                    || cfg.pred_count(at) != 1
                {
                    return Ok(false);
                }
                let term = r!(body, instructions, r!(body, blocks, at).last);
                if term.op != Opcode::Jump {
                    return Ok(false);
                }
                crate::compat::cpp_try!(vector::push(&mut chain, at));
                at = term.ops[0].index;
            }
            if chain.len() + 1 != l.blocks.len() {
                return Ok(false);
            }
            let mut size = 0u32;
            let mut header_size = 0u32;
            let mut calls = false;
            for &b in &l.blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if is_eh_instruction(inst.op)
                        || is_stack_instruction(inst.op)
                        || inst.op == Opcode::VaStart
                    {
                        return Ok(false);
                    }
                    if inst.op != Opcode::Phi && !is_terminator(inst.op) {
                        size = size.wrapping_add(1);
                        header_size = header_size.wrapping_add(u32::from(b == l.header));
                    }
                    calls = calls || inst.op == Opcode::Call;
                    i = r!(body, instructions, i).next;
                }
            }
            if test.trips > kUnrollCallFreeTrips && !indirect_word_reduction(body, l) {
                return Ok(false);
            }
            if test.trips > (if calls { kUnrollTrips } else { call_free_trips })
                || (size as u64)
                    .wrapping_mul(test.trips as u64)
                    .wrapping_add(header_size as u64)
                    > (if calls {
                        kUnrollBody
                    } else {
                        kUnrollCallFreeBody
                    }) as u64
            {
                return Ok(false);
            }
            if constant_loops_only && !self.constant_reduction(l, test.trips) {
                return Ok(false);
            }
            if pre == kNoId {
                return self.make_preheader(lp);
            }
            let body = &mut *self.c.body;
            let unrolled = crate::compat::cpp_try!(append_block(body, BlockKind::Unrolled));
            let mut map = {
                let mut v = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut v, body.temps.len(), Value::none(),));
                v
            };
            let mapped = |v: Value, map: &[Value]| {
                if v.is(ValueKind::Temp)
                    && (v.index as usize) < map.len()
                    && !map[v.index as usize].is(ValueKind::None)
                {
                    map[v.index as usize]
                } else {
                    v
                }
            };
            let mut phis = Vec::new();
            let mut i = r!(body, blocks, header).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                let phi = r!(body, instructions, i);
                let mut init = Value::none();
                let mut back = Value::none();
                for k in (0..phi.extra_count).step_by(2) {
                    if r!(body, operands, phi.extra_first + k).index == l.latches[0] {
                        back = r!(body, operands, phi.extra_first + k + 1);
                    } else {
                        init = r!(body, operands, phi.extra_first + k + 1);
                    }
                }
                map[phi.result as usize] = init;
                crate::compat::cpp_try!(vector::push(&mut phis, (phi.result, back)));
                i = r!(body, instructions, i).next;
            }
            let mut copy_block = |b: BlockId, map: &mut Vec<Value>| -> Result<(), BadAlloc> {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let mut inst = r!(body, instructions, i);
                    if inst.op != Opcode::Phi && !is_terminator(inst.op) {
                        for v in &mut inst.ops {
                            *v = mapped(*v, map);
                        }
                        let mut extra = Vec::new();
                        for k in 0..inst.extra_count {
                            crate::compat::cpp_try!(vector::push(
                                &mut extra,
                                mapped(r!(body, operands, inst.extra_first + k), map),
                            ));
                        }
                        inst.extra_first = if inst.extra_count != 0 {
                            let called = append_operands(body, &extra, inst.extra_count);
                            crate::compat::cpp_try!(called)
                        } else {
                            0
                        };
                        let old_result = inst.result;
                        let called = append_copy(body, ArgumentFactsSource::SameBody, i, &inst);
                        let id = crate::compat::cpp_try!(called);
                        if old_result != kNoId {
                            let ty = r!(body, temps, old_result).r#type;
                            let fresh = crate::compat::cpp_try!(append_temp(body, ty, id));
                            w!(body, instructions, id).result = fresh;
                            crate::compat::cpp_try!(vector::resize(
                                map,
                                body.temps.len(),
                                Value::none(),
                            ));
                            map[old_result as usize] = Value::temp(fresh);
                        }
                        let last = r!(body, blocks, unrolled).last;
                        insert_after(body, unrolled, last, id);
                    }
                    i = r!(body, instructions, i).next;
                }
                Ok(())
            };
            for _pass in 0..test.trips {
                crate::compat::cpp_try!(copy_block(header, &mut map));
                for &b in &chain {
                    crate::compat::cpp_try!(copy_block(b, &mut map));
                }
                let mut next = Vec::new();
                for p in &phis {
                    crate::compat::cpp_try!(vector::push(&mut next, mapped(p.1, &map)));
                }
                for k in 0..phis.len() {
                    map[phis[k].0 as usize] = next[k];
                }
            }
            crate::compat::cpp_try!(copy_block(header, &mut map));
            let mut jump = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            jump.ops[0] = Value::block(test.exit);
            let id = crate::compat::cpp_try!(append_instruction(body, jump));
            let last = r!(body, blocks, unrolled).last;
            insert_after(body, unrolled, last, id);
            let term = r!(body, blocks, pre).last;
            redirect_successors(body, term, header, unrolled);
            rename_phi_incoming(body, test.exit, header, unrolled);
            let loop_filter = self.forest.innermost.filter(lp);
            for bi in 0..self.c.body.layout.len() {
                let b = self.c.body.layout[bi];
                if !loop_filter.contains(b) {
                    let mut i = self.c.body.blocks[b as usize].first;
                    while i != kNoId {
                        let block_of = &self.c.block_of;
                        crate::compat::cpp_try!(for_each_operand_edit(
                            &mut self.c.body,
                            i,
                            |body, value| {
                                if !value.is(ValueKind::Temp) {
                                    return Ok::<_, BadAlloc>(None);
                                }
                                let invariant =
                                    Self::invariant_with_filter(body, block_of, loop_filter, value);
                                Ok((!invariant).then(|| mapped(value, &map)))
                            },
                        ));
                        i = self.c.body.instructions[i as usize].next;
                    }
                }
            }
            let body = &mut *self.c.body;
            let mut layout = Vec::new();
            for &b in &body.layout {
                if b == header {
                    crate::compat::cpp_try!(vector::push(&mut layout, unrolled));
                }
                if !loop_filter.contains(b) {
                    crate::compat::cpp_try!(vector::push(&mut layout, b));
                }
            }
            mem::swap(&mut body.layout, &mut layout);
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.c.stats.loops_unrolled = self.c.stats.loops_unrolled.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            self.c.stats.loops_unrolled.pre_increment();
            Ok(true)
        }
    }
    fn unroll_search_shape(
        &mut self,
        lp: u32,
        trips: i64,
        iv: TempId,
        member: &mut Vec<u8>,
        owned: &mut Vec<u8>,
        through: &mut SearchExits,
    ) -> Result<bool, BadAlloc> {
        let c = &*self.c;
        let body = &*c.body;
        let cfg = &c.cfg;
        // All traversals are temporary reads; no callback mutates graph
        // storage or retains references.
        {
            let l = &self.forest.loops[lp as usize];
            let short_nest = trips <= kShortTrips
                && c.level >= 3
                && !target_model_h::is_wasm(c.program().target);
            let mut child = kNoId;
            crate::compat::cpp_try!(vector::assign(member, body.blocks.len(), 0));
            for &b in &l.blocks {
                if r!(cfg, flags, b) & BF_HANDLER != 0 {
                    return Ok(false);
                }
                let inner = self.forest.innermost[b as usize];
                if inner != lp {
                    if !short_nest
                        || inner == kNoId
                        || self.forest.loops[inner as usize].parent != lp
                        || (child != kNoId && child != inner)
                    {
                        return Ok(false);
                    }
                    child = inner;
                }
                member[b as usize] = 1;
            }
            let nested = child != kNoId;
            let mut table = false;
            let mut size = 0u32;
            let mut calling = {
                let mut v = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut v, body.blocks.len(), 0u8));
                v
            };
            let readonly_base = move |mut v: Value| {
                let mut step = 0;
                while step < 8 && v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                    let def = r!(body, temps, v.index).def;
                    if def == kNoId {
                        return false;
                    }
                    let d = r!(body, instructions, def);
                    if d.op == Opcode::Addr && d.ops[0].is(ValueKind::Symbol) {
                        return constant_contents(
                            c.program(),
                            d.ops[0].index,
                            c.unwritten().map(Vec::as_slice),
                        );
                    }
                    if d.op != Opcode::Index && d.op != Opcode::Copy {
                        return false;
                    }
                    v = d.ops[0];
                    step += 1;
                }
                false
            };
            let slot_base = move |mut v: Value| {
                let mut step = 0;
                while step < 8 && v.is(ValueKind::Temp) && v.index >= body.parameter_count {
                    let def = r!(body, temps, v.index).def;
                    if def == kNoId {
                        return false;
                    }
                    let d = r!(body, instructions, def);
                    if d.op == Opcode::Addr {
                        return d.ops[0].is(ValueKind::Slot);
                    }
                    if d.op != Opcode::Index && d.op != Opcode::Copy {
                        return false;
                    }
                    v = d.ops[0];
                    step += 1;
                }
                v.is(ValueKind::Slot)
            };
            let mut slots = false;
            let head_test = r!(body, blocks, l.header).last;
            for &b in &l.blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if nested
                        && if inst.op == Opcode::Store {
                            !slot_base(inst.ops[1])
                        } else {
                            inst.op == Opcode::Call || may_write_memory(c.program(), &inst)
                        }
                    {
                        return Ok(false);
                    }
                    if is_eh_instruction(inst.op)
                        || is_stack_instruction(inst.op)
                        || inst.op == Opcode::VaStart
                    {
                        return Ok(false);
                    }
                    slots = slots
                        || (inst.op == Opcode::Load && slot_base(inst.ops[0]))
                        || (inst.op == Opcode::Store && slot_base(inst.ops[1]));
                    size = size.wrapping_add(if inst.op == Opcode::Phi || is_terminator(inst.op) {
                        0
                    } else {
                        1
                    });
                    calling[b as usize] =
                        u8::from(calling[b as usize] != 0 || inst.op == Opcode::Call);
                    table = table
                        || (inst.op == Opcode::Load
                            && inst.flags & IF_VOLATILE.0 == 0
                            && readonly_base(inst.ops[0]));
                    table = table
                        || (inst.op == Opcode::Branch
                            && i != head_test
                            && iv != kNoId
                            && from_induction(body, &c.block_of, member, iv, inst.ops[0], 6));
                    i = r!(body, instructions, i).next;
                }
            }
            let call_free_pass = || -> Result<bool, BadAlloc> {
                let mut seen = {
                    let mut v = Vec::new();
                    crate::compat::cpp_try!(vector::assign(&mut v, body.blocks.len(), 0u8,));
                    v
                };
                let mut stack = Vec::new();
                if calling[l.header as usize] != 0 {
                    return Ok(false);
                }
                seen[l.header as usize] = 1;
                crate::compat::cpp_try!(vector::push(&mut stack, l.header));
                while let Some(b) = stack.pop() {
                    if l.latches.contains(&b) {
                        return Ok(true);
                    }
                    for k in r!(cfg, succ_first, b)..r!(cfg, succ_first, b + 1) {
                        let s = r!(cfg, succs, k);
                        if member[s as usize] != 0
                            && seen[s as usize] == 0
                            && calling[s as usize] == 0
                        {
                            seen[s as usize] = 1;
                            crate::compat::cpp_try!(vector::push(&mut stack, s));
                        }
                    }
                }
                Ok(false)
            };
            let mut call_free = !slots;
            for &b in &l.blocks {
                call_free = call_free && calling[b as usize] == 0;
            }
            if nested {
                if !slots {
                    return Ok(false);
                }
                let mut specializes_child = false;
                let header = self.forest.loops[child as usize].header;
                let mut i = r!(body, blocks, header).first;
                while i != kNoId
                    && r!(body, instructions, i).op == Opcode::Phi
                    && !specializes_child
                {
                    let mut inner = Induction::default();
                    specializes_child = self.induction(child, i, &mut inner, false)
                        && !inner.init.is_literal()
                        && from_induction(body, &c.block_of, member, iv, inner.init, 6);
                    i = r!(body, instructions, i).next;
                }
                if !specializes_child {
                    return Ok(false);
                }
            }
            let long_pass = table || call_free;
            if !table
                && (trips > if call_free { kSearchTrips } else { kShortTrips }
                    || !crate::compat::cpp_try!(call_free_pass()))
            {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::assign(owned, body.blocks.len(), 0));
            let Some(size_with_exits) =
                crate::compat::cpp_try!(self.search_loop_exits(lp, member, owned, through, size))
            else {
                return Ok(false);
            };
            size = size_with_exits;
            let mut header_size = 0u32;
            let mut i = r!(body, blocks, l.header).first;
            while i != kNoId {
                let op = r!(body, instructions, i).op;
                header_size = header_size.wrapping_add(if op == Opcode::Phi || is_terminator(op) {
                    0
                } else {
                    1
                });
                i = r!(body, instructions, i).next;
            }
            let mut cloned = (size as u64)
                .wrapping_mul(trips as u64)
                .wrapping_add(if table { size } else { header_size } as u64);
            if table && cloned > kSearchBody as u64 && cloned <= kUnrollCopies as u64 {
                cloned = cloned.min(crate::compat::cpp_try!(unrolled_size(
                    c, cfg, l, member, owned, iv, trips
                )));
            }
            if cloned
                > if nested || indexes_local_array(body, l, iv) {
                    kUnrollArrayBody
                } else if long_pass {
                    kSearchBody
                } else {
                    kUnrollBranchBody
                } as u64
            {
                return Ok(false);
            }
            for &b in &l.blocks {
                for k in r!(cfg, succ_first, b)..r!(cfg, succ_first, b + 1) {
                    if member[r!(cfg, succs, k) as usize] == 0
                        && r!(cfg, flags, r!(cfg, succs, k)) & BF_HANDLER != 0
                    {
                        return Ok(false);
                    }
                }
            }
            Ok(true)
        }
    }

    fn search_loop_exits(
        &self,
        lp: u32,
        member: &[u8],
        owned: &mut [u8],
        through: &mut SearchExits,
        mut size: u32,
    ) -> Result<Option<u32>, BadAlloc> {
        let c = &*self.c;
        let body = &*c.body;
        let cfg = &c.cfg;
        let l = &self.forest.loops[lp as usize];

        let loop_value = |v: Value| {
            if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                return false;
            }
            let def = r!(body, temps, v.index).def;
            def != kNoId
                && (def as usize) < c.block_of.len()
                && r!(c, block_of, def) != kNoId
                && member[r!(c, block_of, def) as usize] != 0
        };
        let mut live_through = false;
        let mut reader = Vec::new();
        crate::compat::cpp_try!(vector::assign(&mut reader, body.blocks.len(), 0u8));
        for &b in &body.layout {
            if member[b as usize] != 0 {
                continue;
            }
            let mut reads = false;
            let mut phi_reads = false;
            let mut i = r!(body, blocks, b).first;
            while i != kNoId && !reads {
                let inst = r!(body, instructions, i);
                if inst.op == Opcode::Phi {
                    for k in (0..inst.extra_count).step_by(2) {
                        phi_reads = phi_reads
                            || (member[r!(body, operands, inst.extra_first + k).index as usize]
                                == 0
                                && loop_value(r!(body, operands, inst.extra_first + k + 1)));
                    }
                } else {
                    crate::compat::cpp_try!(for_each_operand_const(body, &inst, |v| {
                        reads = reads || loop_value(*v);
                        Ok::<_, BadAlloc>(())
                    },));
                }
                i = r!(body, instructions, i).next;
            }
            if !reads && !phi_reads {
                continue;
            }
            reader[b as usize] = 1;
            let last = r!(body, blocks, b).last;
            let first = r!(body, blocks, b).first;
            if reads
                && (*cfg).pred_count(b) == 1
                && member[r!(cfg, preds, r!(cfg, pred_first, b)) as usize] != 0
                && (*cfg).succ_count(b) == 0
                && last != kNoId
                && r!(body, instructions, first).op != Opcode::Phi
                && r!(cfg, flags, b) & BF_HANDLER == 0
                // Its handler reads what the block made and stays one block.
                && cfg.handler.row_len(b) == 0
                && (r!(body, instructions, last).op == Opcode::Return
                    || r!(body, instructions, last).op == Opcode::Unreachable)
            {
                owned[b as usize] = 1;
                let mut i = first;
                while i != kNoId {
                    size = size.wrapping_add(if is_terminator(r!(body, instructions, i).op) {
                        0
                    } else {
                        1
                    });
                    i = r!(body, instructions, i).next;
                }
                continue;
            }
            live_through = true;
        }
        if live_through {
            for &b in &l.blocks {
                for k in r!(cfg, succ_first, b)..r!(cfg, succ_first, b + 1) {
                    let s = r!(cfg, succs, k);
                    if member[s as usize] != 0
                        || owned[s as usize] != 0
                        || ((*cfg).succ_count(s) == 0 && reader[s as usize] == 0)
                    {
                        continue;
                    }
                    if cfg.flags[s as usize] & BF_HANDLER != 0 {
                        return Ok(None);
                    }
                    match *through {
                        SearchExits::None => *through = SearchExits::Single(s),
                        SearchExits::Single(exit) if exit != s => {
                            *through = SearchExits::Multiple;
                            break;
                        }
                        _ => {}
                    }
                }
            }
            if matches!(*through, SearchExits::None) {
                return Ok(None);
            }
        }

        Ok(Some(size))
    }

    fn add_exit_phis(
        &mut self,
        member: &[u8],
        owned: &[u8],
        exits: SearchExits,
    ) -> Result<bool, BadAlloc> {
        let c = &mut *self.c;
        let cfg = &c.cfg;
        let block_of = &c.block_of;
        let body = &mut *c.body;
        // Reader ids/positions and local pairs remain valid through append. An
        // operand slot is reacquired after growth and never retained across a
        // structural edit.
        {
            let reader = |inst: Instruction, k: u32| {
                if inst.op == Opcode::Phi {
                    k % 2 == 1
                        && member[r!(body, operands, inst.extra_first + k - 1).index as usize] == 0
                } else {
                    true
                }
            };
            let loop_value = |v: Value| {
                if !v.is(ValueKind::Temp) || v.index < body.parameter_count {
                    return false;
                }
                let def = r!(body, temps, v.index).def;
                def != kNoId
                    && (def as usize) < block_of.len()
                    && block_of[def as usize] != kNoId
                    && member[block_of[def as usize] as usize] != 0
            };
            let mut reads = Vec::new();
            for &b in &body.layout {
                if member[b as usize] != 0 || owned[b as usize] != 0 {
                    continue;
                }
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Phi {
                        for k in (1..inst.extra_count).step_by(2) {
                            if loop_value(r!(body, operands, inst.extra_first + k))
                                && reader(inst, k)
                            {
                                crate::compat::cpp_try!(vector::push(&mut reads, (i, 3 + k),));
                            }
                        }
                    } else {
                        for k in 0..3 {
                            if loop_value(inst.ops[k]) {
                                crate::compat::cpp_try!(vector::push(&mut reads, (i, k as u32),));
                            }
                        }
                        for k in 0..inst.extra_count {
                            if loop_value(r!(body, operands, inst.extra_first + k)) {
                                crate::compat::cpp_try!(vector::push(&mut reads, (i, 3 + k),));
                            }
                        }
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            let SearchExits::Single(exit) = exits else {
                return Self::add_path_phis(body, cfg, block_of, member, &reads);
            };
            let mut exit_value = Vec::new();
            vector::assign(&mut exit_value, body.temps.len(), Value::none())?;
            for &r in &reads {
                let v = *Self::exit_operand(body, r);
                if !exit_value[v.index as usize].is(ValueKind::None) {
                    continue;
                }
                let ty = r!(body, temps, v.index).r#type;
                let phi = make_instruction(Opcode::Phi, ty);
                let id = crate::compat::cpp_try!(append_instruction(body, phi));
                let result = crate::compat::cpp_try!(append_temp(body, ty, id));
                w!(body, instructions, id).result = result;
                let mut pairs = Vec::new();
                for p in r!(cfg, pred_first, exit)..r!(cfg, pred_first, exit + 1) {
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        Value::block(r!(cfg, preds, p)),
                    ));
                    crate::compat::cpp_try!(vector::push(
                        &mut pairs,
                        if member[r!(cfg, preds, p) as usize] != 0 {
                            v
                        } else {
                            Value::temp(result)
                        },
                    ));
                }
                let called = append_operands(body, &pairs, pairs.len() as u32);
                let first = crate::compat::cpp_try!(called);
                w!(body, instructions, id).extra_first = first;
                w!(body, instructions, id).extra_count = pairs.len() as u32;
                let location = r!(body, instructions, r!(body, temps, v.index).def).location;
                w!(body, instructions, id).location = location;
                insert_after(body, exit, kNoId, id);
                exit_value[v.index as usize] = Value::temp(result);
            }
            for &r in &reads {
                let v = Self::exit_operand(body, r);
                *v = exit_value[v.index as usize];
            }
            Ok(true)
        }
    }

    fn exit_operand(body: &mut FunctionBody, r: (InstId, u32)) -> &mut Value {
        let inst = &mut body.instructions[r.0 as usize];
        if r.1 < 3 {
            &mut inst.ops[r.1 as usize]
        } else {
            &mut body.operands[(inst.extra_first + r.1 - 3) as usize]
        }
    }

    // Close SSA over all exits that can reach an external read. A phi
    // operand is read in its predecessor. Direct reads on edges out of the
    // loop are already handled by repair_unrolled_exit_phis.
    fn add_path_phis(
        body: &mut FunctionBody,
        cfg: &Cfg,
        block_of: &[BlockId],
        member: &[u8],
        reads: &[(InstId, u32)],
    ) -> Result<bool, BadAlloc> {
        let read_block = |body: &FunctionBody, (id, pos): (InstId, u32)| {
            let inst = &body.instructions[id as usize];
            if inst.op == Opcode::Phi {
                body.operands[(inst.extra_first + pos - 4) as usize].index
            } else {
                block_of[id as usize]
            }
        };
        // Bound the backward walk and finish all safety checks before
        // touching the IR. A pair is visited once, even on cyclic paths.
        let mut need = Vec::new();
        if reads.len() > kSearchBody as usize {
            return Ok(false);
        }
        for &r in reads {
            let b = read_block(body, r);
            let v = *Self::exit_operand(body, r);
            if !need.contains(&(b, v)) {
                vector::push(&mut need, (b, v))?;
            }
        }
        let mut i = 0;
        let mut edges = 0;
        while i < need.len() {
            if need.len() > kUnrollBody as usize {
                return Ok(false);
            }
            let (b, v) = need[i];
            i += 1;
            let def = block_of[body.temps[v.index as usize].def as usize];
            if b == kNoId
                || !cfg.reachable(b)
                || cfg.flags[b as usize] & BF_HANDLER != 0
                || cfg.pred_count(b) == 0
                || !cfg.dominates(def, b)
            {
                return Ok(false);
            }
            for &pred in cfg.pred.row_slice(b) {
                edges += 1;
                if edges > kSearchBody || !cfg.reachable(pred) {
                    return Ok(false);
                }
                if member[pred as usize] == 0 && !need.contains(&(pred, v)) {
                    vector::push(&mut need, (pred, v))?;
                }
            }
        }

        // Allocate results first so every predecessor has a name when
        // wiring the inputs. Single-input phis fold during cleanup.
        let mut values = Vec::new();
        for &(b, v) in &need {
            let temp = body.temps[v.index as usize];
            let id = append_instruction(body, make_instruction(Opcode::Phi, temp.r#type))?;
            let result = append_temp(body, temp.r#type, id)?;
            body.instructions[id as usize].result = result;
            body.instructions[id as usize].location = body.instructions[temp.def as usize].location;
            insert_after(body, b, kNoId, id);
            vector::push(&mut values, Value::temp(result))?;
        }
        let merged = |b, v| values[need.iter().position(|&pair| pair == (b, v)).unwrap()];
        let mut pairs = Vec::new();
        for (&(b, v), result) in need.iter().zip(&values) {
            pairs.clear();
            for &pred in cfg.pred.row_slice(b) {
                let from = if member[pred as usize] != 0 {
                    v
                } else {
                    merged(pred, v)
                };
                vector::push(&mut pairs, Value::block(pred))?;
                vector::push(&mut pairs, from)?;
            }
            let first = append_operands(body, &pairs, pairs.len() as u32)?;
            let id = body.temps[result.index as usize].def;
            body.instructions[id as usize].extra_first = first;
            body.instructions[id as usize].extra_count = pairs.len() as u32;
        }
        for &r in reads {
            let b = read_block(body, r);
            let v = Self::exit_operand(body, r);
            *v = merged(b, *v);
        }
        Ok(true)
    }

    pub(super) fn unroll_guard(&self, lp: u32) -> CountedUnrollGuard {
        let body = self.body();
        let cfg = &self.c.cfg;
        let c = &*self.c;
        let l = &self.forest.loops[lp as usize];
        // The pass only reads the original graph.
        {
            let head = r!(body, instructions, r!(body, blocks, l.header).last);
            let first_inside = in_loop(&self.forest, lp, head.ops[1].index);
            let check = head.ops[if first_inside { 1 } else { 2 }].index;
            let exit = head.ops[if first_inside { 2 } else { 1 }].index;
            if check == l.header
                || (*cfg).pred_count(check) != 1
                || r!(body, blocks, check).first == kNoId
            {
                return CountedUnrollGuard::default();
            }
            let test = r!(body, instructions, r!(body, blocks, check).first);
            let end = r!(body, blocks, check).last;
            let branch = r!(body, instructions, end);
            if test.op != Opcode::Compare
                || test.next != end
                || test.r#type.kind() != TypeKind::I32
                || ComparePredicate(test.sub) != ComparePredicate::Lt
                || branch.op != Opcode::Branch
                || branch.ops[0] != Value::temp(test.result)
                || branch.ops[2].index != exit
                || !in_loop(&self.forest, lp, branch.ops[1].index)
                || !self.invariant(lp, test.ops[1])
                || !test.ops[0].is(ValueKind::Temp)
            {
                return CountedUnrollGuard::default();
            }
            let counter = r!(body, temps, test.ops[0].index).def;
            let mut iv = Induction::default();
            if counter == kNoId
                || r!(c, block_of, counter) != l.header
                || !self.induction(lp, counter, &mut iv, false)
                || iv.step_bytes != 1
            {
                return CountedUnrollGuard::default();
            }
            CountedUnrollGuard {
                block: check,
                exit,
                start: iv.init,
                bound: test.ops[1],
            }
        }
    }
    pub(super) fn try_unroll_search(&mut self, lp: u32) -> Result<bool, BadAlloc> {
        // Independent block/map buffers keep clone identities; Copy records
        // avoid references across append.
        {
            let header = self.forest.loops[lp as usize].header;
            let pre = self.forest.loops[lp as usize].preheader;
            if self.forest.loops[lp as usize].latches.is_empty() {
                return Ok(false);
            }
            let several = self.forest.loops[lp as usize].latches.len() != 1;
            let mut iv_temp = kNoId;
            let mut trips = self.unroll_bound(lp, header, &mut iv_temp);
            let header_counted = trips > 0;
            if trips < 0 && !several && self.forest.loops[lp as usize].latches[0] != header {
                trips =
                    self.unroll_bound(lp, self.forest.loops[lp as usize].latches[0], &mut iv_temp);
            }
            // A test in the body also bounds a search if every back edge
            // passes it. Keep early exits (including bounds checks) in
            // each clone and count the iteration containing the final test.
            let mut interior = false;
            if trips < 0
                && !several
                && self.c.level >= 3
                && !target_model_h::is_wasm(self.c.program().target)
            {
                let l = &self.forest.loops[lp as usize];
                let latch = l.latches[0];
                if l.blocks.len() <= kUnrollBody as usize
                    && l.blocks
                        .iter()
                        .all(|&b| self.forest.innermost[b as usize] == lp)
                {
                    for &b in &l.blocks {
                        if b == header || b == latch || !self.c.cfg.dominates(b, latch) {
                            continue;
                        }
                        let bound = self.unroll_bound(lp, b, &mut iv_temp);
                        if (2..=kShortTrips).contains(&bound) {
                            trips = bound;
                            interior = true;
                            break;
                        }
                    }
                }
            }
            if trips < 0
                && !several
                && self.c.level >= 3
                && !target_model_h::is_wasm(self.c.program().target)
                && self.forest.loops[lp as usize].blocks.len() <= kUnrollBody as usize
                && let Some(walked) = recurrence_bound(self.c, &self.forest, lp, kSearchTrips)?
            {
                (trips, iv_temp, interior) = walked;
            }
            if !(1..=kSearchTrips).contains(&trips) {
                return Ok(false);
            }
            let mut member = Vec::new();
            let mut owned = Vec::new();
            let mut through = SearchExits::None;
            if !crate::compat::cpp_try!(self.unroll_search_shape(
                lp,
                trips,
                iv_temp,
                &mut member,
                &mut owned,
                &mut through,
            )) {
                return Ok(false);
            }
            if !interior && matches!(through, SearchExits::Multiple) {
                return Ok(false);
            }
            if several {
                let c = &mut *self.c;
                if !crate::compat::cpp_try!(make_loop_latch(&mut c.body, &c.cfg, &self.forest, lp))
                {
                    return Ok(false);
                }
                crate::compat::cpp_try!(vector::push(
                    &mut self.latches_made,
                    self.c.body.blocks.len() as u32 - 1
                ));
                return Ok(true);
            }
            if pre == kNoId {
                return self.make_preheader(lp);
            }
            let mut guard = CountedUnrollGuard::default();
            if self.c.level >= 3
                && !target_model_h::is_wasm(self.c.program().target)
                && header_counted
                && self.forest.loops[lp as usize].parent != kNoId
                && (4..=kShortTrips).contains(&trips)
                && !owned.iter().any(|&own| own != 0)
            {
                guard = self.unroll_guard(lp);
            }
            if !matches!(through, SearchExits::None)
                && !self.add_exit_phis(&member, &owned, through)?
            {
                return Ok(false);
            }
            let l = &self.forest.loops[lp as usize];
            let exact_header = header_counted
                && self.c.level >= 3
                && self.c.program().target == target_model_h::Target::Linux
                && r!(self.c.body, temps, iv_temp).r#type.is_pointer();
            let cloned =
                clone_counted_loop(self.c, l, trips, &member, &owned, &guard, exact_header);
            crate::compat::cpp_try!(cloned);
            Ok(true)
        }
    }
    pub(super) fn unroll(
        &mut self,
        vector_loops_only: bool,
        constant_loops_only: bool,
    ) -> Result<bool, BadAlloc> {
        // No interior reference survives a whole-context demand or
        // invalidation.
        {
            crate::compat::cpp_try!(self.c.ensure_cfg());
            crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
            let pass = if vector_loops_only {
                &UNROLL_VECTOR_LOOPS
            } else {
                &UNROLL_LOOPS
            };
            crate::compat::cpp_try!(self.c.entry_block_of(Some(pass), true));
            let defer_array_unroll = !vector_loops_only
                && self.c.level >= 3
                && super::super::passes_h::unrolls_vector_loops(self.c.program());
            let mut any = false;
            let first_copy = self.body().blocks.len();
            for _round in 0..kUnrollRounds {
                let mut one = false;
                let mut k = self.forest.loops.len() as u32;
                loop {
                    let previous = k;
                    k = k.wrapping_sub(1);
                    if previous == 0 || one {
                        break;
                    }
                    let mut copies = false;
                    for &b in &self.forest.loops[k as usize].blocks {
                        copies =
                            copies || (b as usize >= first_copy && !self.latches_made.contains(&b));
                    }
                    let lp = &self.forest.loops[k as usize];
                    if copies
                        || (vector_loops_only && !loop_uses_vectors(self.body(), lp))
                        || (defer_array_unroll && has_contiguous_float_work(self.body(), lp))
                    {
                        continue;
                    }
                    one = crate::compat::cpp_try!(self.try_unroll(k, constant_loops_only))
                        || (!constant_loops_only
                            && crate::compat::cpp_try!(self.try_unroll_search(k)));
                }
                if !one {
                    break;
                }
                any = true;
                self.c.invalidate_cfg();
                crate::compat::cpp_try!(self.c.ensure_cfg());
                crate::compat::cpp_try!(find_loops(&self.c.body, &self.c.cfg, &mut self.forest));
                let c = &mut *self.c;
                crate::compat::cpp_try!(map_instruction_blocks(&c.body, &mut c.block_of,));
                c.invalidate_block_of();
            }
            Ok(any)
        }
    }
    pub(super) fn count_to_pointer(&mut self, lp: u32) -> Result<bool, BadAlloc> {
        // term is a Copy snapshot: its source location remains available
        // across append without a stale reference. Callbacks only read
        // operands and never retain them.
        {
            let body = self.body();
            let l = &self.forest.loops[lp as usize];
            if self.c.level < 2 || l.latches.len() != 1 || l.preheader == kNoId {
                return Ok(false);
            }
            let h = l.header;
            let t = r!(body, blocks, h).last;
            if t == kNoId {
                return Ok(false);
            }
            let term = r!(body, instructions, t);
            if term.op != Opcode::Branch
                || !term.ops[0].is(ValueKind::Temp)
                || term.ops[1].index == term.ops[2].index
                || in_loop(&self.forest, lp, term.ops[1].index)
                    == in_loop(&self.forest, lp, term.ops[2].index)
            {
                return Ok(false);
            }
            let mut c = term.ops[0];
            let mut compare = kNoId;
            let mut nonzero_true = true;
            if c.index >= body.parameter_count
                && r!(body, temps, c.index).def != kNoId
                && r!(body, instructions, r!(body, temps, c.index).def).op == Opcode::Compare
            {
                compare = r!(body, temps, c.index).def;
                let cmp = r!(body, instructions, compare);
                let pred = ComparePredicate(cmp.sub);
                let mut a = cmp.ops[0];
                let mut k = cmp.ops[1];
                if !a.is(ValueKind::Temp) {
                    mem::swap(&mut a, &mut k);
                }
                if !k.is(ValueKind::Integer)
                    || r!(body, literals, k.index).low != 0
                    || r!(body, literals, k.index).high != 0
                    || (pred != ComparePredicate::Ne && pred != ComparePredicate::Eq)
                    || !a.is(ValueKind::Temp)
                {
                    return Ok(false);
                }
                nonzero_true = pred == ComparePredicate::Ne;
                c = a;
            }
            let count_type = r!(body, temps, c.index).r#type;
            if count_type.kind() != TypeKind::I64
                && count_type.kind() != TypeKind::I32
                && count_type.kind() != TypeKind::U32
            {
                return Ok(false);
            }
            let mut counter = Induction::default();
            let mut pointer = Induction::default();
            let mut have_counter = false;
            let mut have_pointer = false;
            let mut i = r!(body, blocks, h).first;
            while i != kNoId && r!(body, instructions, i).op == Opcode::Phi {
                let mut iv = Induction::default();
                if self.induction(lp, i, &mut iv, false) {
                    if !iv.pointer && iv.value == c.index && iv.step_bytes == -1 {
                        counter = iv;
                        have_counter = true;
                    } else if iv.pointer && !have_pointer {
                        pointer = iv;
                        have_pointer = true;
                    }
                }
                i = r!(body, instructions, i).next;
            }
            if !have_counter
                || !have_pointer
                || (nonzero_true != in_loop(&self.forest, lp, term.ops[1].index))
            {
                return Ok(false);
            }
            if count_type.kind() != TypeKind::I64 {
                for &b in &l.blocks {
                    let mut i = r!(body, blocks, b).first;
                    while i != kNoId {
                        if r!(body, instructions, i).op == Opcode::Load
                            && self.invariant(lp, r!(body, instructions, i).ops[0])
                        {
                            return Ok(false);
                        }
                        i = r!(body, instructions, i).next;
                    }
                }
            }
            let mut counter_uses = 0u32;
            let mut next_uses = 0u32;
            for &b in &body.layout {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    crate::compat::cpp_try!(for_each_operand_const(
                        body,
                        &r!(body, instructions, i),
                        |v| {
                            if v.is(ValueKind::Temp) && v.index == counter.value {
                                counter_uses = counter_uses.wrapping_add(1);
                            }
                            if v.is(ValueKind::Temp) && v.index == counter.next {
                                next_uses = next_uses.wrapping_add(1);
                            }
                            Ok::<_, BadAlloc>(())
                        },
                    ));
                    i = r!(body, instructions, i).next;
                }
            }
            if counter_uses != 2 || next_uses != 1 {
                return Ok(false);
            }
            let pre = l.preheader;
            let body = self.body_mut();
            let mut at = previous_in_block(body, pre, r!(body, blocks, pre).last);
            let emit = move |b: BlockId,
                             after: &mut InstId,
                             mut inst: Instruction,
                             result: Type,
                             body: &mut FunctionBody|
                  -> Result<Value, BadAlloc> {
                inst.location = term.location;
                let id = crate::compat::cpp_try!(append_instruction(body, inst));
                let fresh = crate::compat::cpp_try!(append_temp(body, result, id));
                w!(body, instructions, id).result = fresh;
                insert_after(body, b, *after, id);
                *after = id;
                Ok(Value::temp(r!(body, instructions, id).result))
            };
            let i64 = Type::scalar(TypeKind::I64);
            let ptr = body.pointer_type();
            let mut count = counter.init;
            if count_type.kind() != TypeKind::I64 {
                let mut widen = make_instruction(Opcode::Convert, i64);
                widen.sub = ConvertOp::ZExt.0;
                set_convert_source_type(&mut widen, count_type);
                widen.ops[0] = count;
                count = crate::compat::cpp_try!(emit(pre, &mut at, widen, i64, body));
            }
            let mut scale = make_instruction(Opcode::Binary, i64);
            scale.sub = BinaryOp::Mul.0;
            scale.ops[0] = count;
            scale.ops[1] =
                crate::compat::cpp_try!(integer_value(body, integer_literal(pointer.step_bytes),));
            let bytes = crate::compat::cpp_try!(emit(pre, &mut at, scale, i64, body));
            let mut end = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
            end.ops[0] = pointer.init;
            end.ops[1] = bytes;
            let bound = crate::compat::cpp_try!(emit(pre, &mut at, end, ptr, body));
            let mut before = previous_in_block(body, h, t);
            let mut test = make_instruction(Opcode::Compare, ptr);
            test.sub = ComparePredicate::Ne.0;
            test.ops[0] = Value::temp(pointer.value);
            test.ops[1] = bound;
            let differs = crate::compat::cpp_try!(emit(h, &mut before, test, i64, body));
            w!(body, instructions, t).ops[0] = differs;
            if !nonzero_true {
                w!(body, instructions, t).ops.swap(1, 2);
                w!(body, instructions, t).sub =
                    inverted_BranchPrediction(BranchPrediction(r!(body, instructions, t).sub)).0;
            }
            let _ = compare;
            let ctx = &mut *self.c;
            crate::compat::cpp_try!(map_instruction_blocks(&ctx.body, &mut ctx.block_of));
            ctx.invalidate_block_of();
            #[cfg(not(feature = "telemetry-off"))]
            {
                ctx.stats.loops_removed = ctx.stats.loops_removed.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            ctx.stats.loops_removed.pre_increment();
            Ok(true)
        }
    }
    pub(super) fn hoist_stored_load(&mut self, lp: u32) -> Result<bool, BadAlloc> {
        // Copy snapshots and scalar parameter metadata survive later edits. No
        // body or program reference remains across analysis demands,
        // relocation or context invalidation.
        {
            let c = &*self.c;
            let body = &*c.body;
            let cfg = &c.cfg;
            let l = &self.forest.loops[lp as usize];
            if c.level < 2 || l.latches.len() != 1 || l.preheader == kNoId {
                return Ok(false);
            }
            let pre = l.preheader;
            let mut load = kNoId;
            let mut store = kNoId;
            for &b in &l.blocks {
                let mut i = r!(body, blocks, b).first;
                while i != kNoId {
                    let inst = r!(body, instructions, i);
                    if inst.op == Opcode::Load {
                        if load != kNoId {
                            return Ok(false);
                        }
                        load = i;
                    } else if inst.op == Opcode::Store {
                        if store != kNoId {
                            return Ok(false);
                        }
                        store = i;
                    } else if !is_pure(&inst)
                        && inst.op != Opcode::Jump
                        && inst.op != Opcode::Branch
                    {
                        return Ok(false);
                    }
                    i = r!(body, instructions, i).next;
                }
            }
            if load == kNoId || store == kNoId {
                return Ok(false);
            }
            let ld = r!(body, instructions, load);
            let st = r!(body, instructions, store);
            if ld.flags & IF_VOLATILE.0 != 0
                || st.flags & IF_VOLATILE.0 != 0
                || st.ops[0] != Value::temp(ld.result)
                || ld.r#type != st.r#type
                || !(ld.r#type.is_integer() || ld.r#type.is_pointer())
                || ld.r#type.kind() == TypeKind::I128
                || !self.invariant(lp, ld.ops[0])
            {
                return Ok(false);
            }
            let lb = r!(c, block_of, load);
            let sb = r!(c, block_of, store);
            if lb == sb {
                let mut before = false;
                let mut i = r!(body, blocks, lb).first;
                while i != kNoId && i != store {
                    before = before || i == load;
                    i = r!(body, instructions, i).next;
                }
                if !before {
                    return Ok(false);
                }
            } else if !(*cfg).dominates(lb, sb) {
                return Ok(false);
            }
            let mut a = ld.ops[0];
            let mut offset = 0u64;
            let mut step = 0;
            while step < 4 && a.is(ValueKind::Temp) && a.index >= body.parameter_count {
                let d = r!(body, temps, a.index).def;
                if d == kNoId {
                    return Ok(false);
                }
                let def = r!(body, instructions, d);
                if def.op == Opcode::Addr
                    && (def.ops[0].is(ValueKind::Slot) || def.ops[0].is(ValueKind::Symbol))
                {
                    a = def.ops[0];
                    break;
                }
                if def.op != Opcode::Index
                    || !def.ops[1].is(ValueKind::Integer)
                    || r!(body, literals, def.ops[1].index).high != 0
                {
                    return Ok(false);
                }
                offset = offset.wrapping_add(
                    r!(body, literals, def.ops[1].index)
                        .low
                        .wrapping_mul(storage_bytes(def.r#type)),
                );
                a = def.ops[0];
                step += 1;
            }
            let mut readable = a.is(ValueKind::Slot) || a.is(ValueKind::Symbol);
            if a.is(ValueKind::Temp) && a.index < body.parameter_count {
                let program = c.program();
                let function =
                    &program.functions[program.symbols[c.symbol as usize].detail as usize];
                let sig = &program.signatures[function.signature as usize];
                let param = program.parameters[sig.first_parameter as usize + a.index as usize];
                readable = param.metadata.pass == ir_model::PPM_BY_ADDRESS
                    && offset.wrapping_add(storage_bytes(ld.r#type)) <= param.metadata.object_bytes
                    && crate::compat::cpp_try!(self.entry_objects_kept(lp, a.index));
            }
            if !readable {
                return Ok(false);
            }
            let body = self.body_mut();
            let previous = previous_in_block(body, lb, load);
            unlink_after(body, lb, previous, load);
            let previous = previous_in_block(body, pre, r!(body, blocks, pre).last);
            insert_after(body, pre, previous, load);
            w!(body, instructions, load).flags &= !IF_TYPED.0;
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
}
