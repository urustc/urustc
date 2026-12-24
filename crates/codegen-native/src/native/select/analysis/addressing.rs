use super::*;
impl<'q> Selecting<'q> {
    pub fn place_uses(&mut self) -> Result<(), Error> {
        let program = self.program();
        let body = self.body();
        IndexSpace::with4(
            body.instructions.len(),
            self.state_.temps_.len(),
            body.blocks.len(),
            self.state_.blocks_.len(),
            |insts, temps, body_blks, blks| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                let body_temps = temps.slice(&body.temps);
                let body_blocks = body_blks.slice(&body.blocks);
                let entry_loops =
                    !self.state_.blocks_.is_empty() && self.state_.blocks_[0].preds != 0;
                for t in &mut self.state_.temps_[..body.parameter_count as usize] {
                    t.block = 0;
                    t.def = -1;
                    t.flags |= TF_PARAM | TF_DEFINED;
                    if entry_loops {
                        t.flags |= TF_GLOBAL;
                    }
                }
                {
                    let s = &mut *self.state_;
                    let marks = insts.slice(&s.marks_);
                    let pos_arr = insts.slice(&s.pos_);
                    let blocks = &s.blocks_;
                    let mut temp_info = temps.slice_mut(&mut s.temps_);
                    for (b_idx, block) in blocks.iter().enumerate() {
                        if !block.reachable {
                            continue;
                        }
                        let b = b_idx as u32;
                        let mut i = body_blocks[body_blks.expect(block.id)].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &body_insts[id];
                            if marks[id] & IM_DEAD == 0
                                && let Some(res) = temps.next_link(inst.result)
                            {
                                let t = &mut temp_info[res];
                                if t.flags & TF_ALIAS == 0 {
                                    t.block = b;
                                    t.def = if inst.op == Opcode::Phi {
                                        -1
                                    } else {
                                        pos_arr[id]
                                    };
                                    t.flags |= TF_DEFINED;
                                    if inst.op == Opcode::Phi {
                                        t.flags |= TF_GLOBAL;
                                    }
                                }
                            }
                            i = inst.next;
                        }
                    }
                }
                self.place_incoming_words();
                for t in &mut self.state_.temps_ {
                    t.uses = 0;
                    t.user = kNoId;
                }
                {
                    let s = &mut *self.state_;
                    let i386 = s.i386_;
                    let marks = insts.slice(&s.marks_);
                    let pos_arr = insts.slice(&s.pos_);
                    let alias = temps.slice(&s.alias_);
                    let wide_parts = &s.wide_parts_;
                    let layout_of = body_blks.slice(&s.layout_of_);
                    let blocks = blks.slice(&s.blocks_);
                    let mut temp_info = temps.slice_mut(&mut s.temps_);
                    for b in blks.iter() {
                        let block = &blocks[b];
                        if !block.reachable {
                            continue;
                        }
                        let mut i = body_blocks[body_blks.expect(block.id)].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &body_insts[id];
                            if marks[id] & IM_DEAD != 0
                                || temps
                                    .next_link(inst.result)
                                    .is_some_and(|res| temp_info[res].flags & TF_ALIAS != 0)
                            {
                                i = inst.next;
                                continue;
                            }
                            if inst.op == Opcode::Phi {
                                if inst.extra_count >= 2 {
                                    let start = inst.extra_first as usize;
                                    let pairs =
                                        &body.operands[start..start + inst.extra_count as usize];
                                    for pair in pairs.as_chunks::<2>().0 {
                                        let pred = layout_of[body_blks.expect(pair[0].index)];
                                        if let Some(pred_idx) = blks.next_link(pred) {
                                            let pred_block = &blocks[pred_idx];
                                            if pred_block.reachable {
                                                note_use_dense(
                                                    temps,
                                                    alias,
                                                    &mut temp_info,
                                                    pair[1],
                                                    id.raw(),
                                                    pred,
                                                    (pred_block.count as i32).wrapping_sub(1),
                                                    true,
                                                );
                                            }
                                        }
                                    }
                                }
                                i = inst.next;
                                continue;
                            }
                            let pos = pos_arr[id];
                            visit_resolved_operands(
                                program,
                                body,
                                alias.as_slice(),
                                wide_parts,
                                inst,
                                |v, role| {
                                    note_use_dense(
                                        temps,
                                        alias,
                                        &mut temp_info,
                                        v,
                                        id.raw(),
                                        b.raw(),
                                        pos,
                                        role == OperandRole::Value,
                                    );
                                    Ok::<_, Error>(())
                                },
                            )?;
                            i = inst.next;
                        }
                    }
                    for ti in temps.iter() {
                        let bt = &body_temps[ti];
                        let ty = bt.r#type;
                        let def = bt.def;
                        let pair = (i386 && ty.kind() == TypeKind::I64)
                            && match insts.next_link(def) {
                                None => true,
                                Some(def_id) => {
                                    let def_op = body_insts[def_id].op;
                                    !super::super::lowir_model_h::is_compare(def_op)
                                        && def_op != Opcode::AtomicCompareExchange
                                }
                            };
                        let t = &mut temp_info[ti];
                        if ty.is_object()
                            || ty.kind() == TypeKind::F80
                            || ty.kind() == TypeKind::I128
                            || pair
                        {
                            t.cls = VClass::Memory;
                        } else if ty.is_float() || ty.is_vector() {
                            t.cls = VClass::Xmm;
                        } else if !ty.is_void() {
                            t.cls = VClass::Gpr;
                        }
                        if t.flags & TF_DEFINED == 0 && t.uses > 0 {
                            t.flags |= TF_GLOBAL;
                        }
                    }
                }
                Ok(())
            },
        )
    }
}
#[inline(always)]
#[allow(clippy::too_many_arguments)]
pub(super) fn note_use_dense<'t>(
    temps: IndexSpace<'t>,
    alias: DenseSlice<'t, '_, Value>,
    temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
    value: Value,
    inst_id: u32,
    block: u32,
    pos: i32,
    value_use: bool,
) {
    let Some(ti) = resolve_temp(temps, alias, value) else {
        return;
    };
    let t = &mut temp_info[ti];
    t.uses = t.uses.wrapping_add(1);
    t.user = inst_id;
    if value_use {
        t.flags |= TF_VALUE_USE;
    }
    if t.block == block && pos >= t.def && t.flags & TF_GLOBAL == 0 {
        if pos > t.last {
            t.last = pos;
        }
    } else {
        t.flags |= TF_GLOBAL;
    }
}
pub(super) fn is_pure(inst: &Instruction) -> bool {
    match inst.op {
        Opcode::Copy
        | Opcode::Phi
        | Opcode::Addr
        | Opcode::FrameAddress
        | Opcode::Index
        | Opcode::Unary
        | Opcode::Binary
        | Opcode::Compare
        | Opcode::Select
        | Opcode::Convert
        | Opcode::ExceptionSelector
        | Opcode::StackAlloc => true,
        Opcode::Exception => false,
        Opcode::Load => inst.flags & IF_VOLATILE == 0,
        _ => false,
    }
}
impl<'q> Selecting<'q> {
    pub fn index_shift(&self, index: &Instruction) -> i32 {
        let raw = index.ops[1];
        if raw.kind == ValueKind::Temp && (raw.index as usize) < self.state_.shift_of_.len() {
            self.state_.shift_of_[raw.index as usize]
        } else {
            0
        }
    }
    pub fn address_expr(&self, id: u32, expr: &mut AddrExpr) -> Result<bool, Error> {
        {
            let body = self.body();
            let inst = &body.instructions[id as usize];
            if inst.op == Opcode::Addr {
                *expr = AddrExpr::default();
                expr.kind = if inst.ops[0].kind == ValueKind::Slot {
                    AddrKind::Frame
                } else {
                    AddrKind::Symbol
                };
                expr.base = inst.ops[0].index;
                return Ok(true);
            }
            if inst.op != Opcode::Index {
                return Ok(false);
            }
            let size = crate::compat::cpp_try!(value_bytes(inst.r#type));
            let base = self.resolve(inst.ops[0]);
            *expr = AddrExpr::default();
            match base.kind {
                ValueKind::Slot => {
                    expr.kind = AddrKind::Frame;
                    expr.base = base.index;
                }
                ValueKind::Symbol => {
                    expr.kind = AddrKind::Symbol;
                    expr.base = base.index;
                }
                ValueKind::Temp => {
                    if self.state_.temps_[base.index as usize].cls == VClass::Memory {
                        expr.kind = AddrKind::Home;
                        expr.base = base.index;
                    } else if self.state_.temps_[base.index as usize].flags & TF_LAZY != 0
                        && self.state_.temps_[base.index as usize].addr != kNoId
                    {
                        *expr = self.state_.addrs_
                            [self.state_.temps_[base.index as usize].addr as usize];
                    } else {
                        expr.kind = AddrKind::Temp;
                        expr.base = base.index;
                    }
                }
                ValueKind::Integer => {
                    expr.kind = AddrKind::Absolute;
                    expr.disp = self.literal(base).low as i64;
                }
                _ => return Ok(false),
            }
            let off = self.resolve(inst.ops[1]);
            if off.kind == ValueKind::Integer {
                let k = self.literal(off).low as i64;
                let limit = 1i64 << 30;
                if k > limit
                    || k < -limit
                    || (size as i64) * k > limit
                    || (size as i64) * k < -limit
                {
                    return Ok(false);
                }
                expr.disp = expr.disp.wrapping_add(k.wrapping_mul(size as i64));
                if expr.disp > limit || expr.disp < -limit {
                    return Ok(false);
                }
                return Ok(true);
            }
            if off.kind != ValueKind::Temp {
                return Ok(false);
            }
            if expr.index != kNoId
                || !(size == 1 || size == 2 || size == 4 || size == 8)
                || (expr.kind == AddrKind::Symbol
                    && (!self.state_.kernel_model_
                        || !super::super::lowir_program_h::is_global_kind(
                            (&self.program().symbols)[expr.base as usize].kind,
                        )
                        || self.symbol_access(expr.base) != SymbolAccess::Direct))
            {
                return Ok(false);
            }
            if expr.kind == AddrKind::Temp
                && register_bytes(body.temps[expr.base as usize].r#type.kind()) != 8
            {
                return Ok(false);
            }
            expr.index = off.index;
            expr.scale = size as u8;
            let raw = inst.ops[1];
            if size == 1
                && raw.kind == ValueKind::Temp
                && (raw.index as usize) < self.state_.scale_of_.len()
                && self.state_.scale_of_[raw.index as usize] != 0
            {
                expr.scale = self.state_.scale_of_[raw.index as usize];
            }
            expr.disp = expr
                .disp
                .wrapping_add((self.index_shift(inst) as i64).wrapping_mul(size as i64));
            Ok(true)
        }
    }
    pub fn find_addresses(&mut self) -> Result<(), Error> {
        let program = self.program();
        let body = self.body();
        IndexSpace::with2(
            body.instructions.len(),
            self.state_.temps_.len(),
            |insts, temps| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                let mut other_value_use = Vec::new();
                if self.state_.level_ >= 1 {
                    crate::compat::cpp_try!(
                        vector::assign(&mut other_value_use, temps.len(), 0u8,)
                    );
                    let s = &*self.state_;
                    let marks = insts.slice(&s.marks_);
                    let temp_info = temps.slice(&s.temps_);
                    let alias = temps.slice(&s.alias_);
                    let wide_parts = &s.wide_parts_;
                    let mut other_use = temps.slice_mut(&mut other_value_use);
                    for block in &s.blocks_ {
                        if !block.reachable {
                            continue;
                        }
                        let mut i = body.blocks[block.id as usize].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &body_insts[id];
                            if marks[id] & IM_DEAD != 0
                                || temps
                                    .next_link(inst.result)
                                    .is_some_and(|res| temp_info[res].flags & TF_ALIAS != 0)
                            {
                                i = inst.next;
                                continue;
                            }
                            let mut mark = |v: Value| {
                                if let Some(ti) = resolve_temp(temps, alias, v) {
                                    other_use[ti] = 1;
                                }
                            };
                            if inst.op == Opcode::Phi {
                                let mut k = 1u32;
                                while k < inst.extra_count {
                                    mark(body.operands[inst.extra_first.wrapping_add(k) as usize]);
                                    k = k.wrapping_add(2);
                                }
                                i = inst.next;
                                continue;
                            }
                            if inst.op == Opcode::Call {
                                mark(inst.ops[0]);
                                i = inst.next;
                                continue;
                            }
                            // A block stores its results at such addresses.
                            if inst.op == Opcode::Asm {
                                i = inst.next;
                                continue;
                            }
                            visit_resolved_operands(
                                program,
                                body,
                                alias.as_slice(),
                                wide_parts,
                                inst,
                                |v, role| {
                                    if role == OperandRole::Value {
                                        mark(v);
                                    }
                                    Ok::<_, Error>(())
                                },
                            )?;
                            i = inst.next;
                        }
                    }
                }
                let mut eager = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut eager, temps.len(), 0u8,));
                let mut again = true;
                while again {
                    again = false;
                    self.state_.addrs_.clear();
                    {
                        let (stats, s) = self.stats_state();
                        let mut temp_info = temps.slice_mut(&mut s.temps_);
                        for block in &s.blocks_ {
                            if !block.reachable {
                                continue;
                            }
                            let mut i = body.blocks[block.id as usize].first;
                            while let Some(id) = insts.next_link(i) {
                                let inst = &body_insts[id];
                                if (inst.op == Opcode::Addr || inst.op == Opcode::Index)
                                    && let Some(res) = temps.next_link(inst.result)
                                {
                                    let t = &mut temp_info[res];
                                    t.addr = kNoId;
                                    if t.flags & TF_LAZY != 0 {
                                        t.flags &= !TF_LAZY;
                                        #[cfg(not(feature = "telemetry-off"))]
                                        {
                                            stats.lazy_addresses =
                                                stats.lazy_addresses.wrapping_sub(1);
                                        }
                                        #[cfg(feature = "telemetry-off")]
                                        {
                                            stats.lazy_addresses.pre_decrement();
                                        }
                                    }
                                }
                                i = inst.next;
                            }
                        }
                    }
                    crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, _| {
                        let inst = &body_insts[id];
                        if (inst.op != Opcode::Addr && inst.op != Opcode::Index)
                            || this.state_.marks_[id.usize()] & IM_DEAD != 0
                            || this.state_.temps_[inst.result as usize].flags & TF_ALIAS != 0
                        {
                            return Ok::<_, Error>(());
                        }
                        let mut expr = AddrExpr::default();
                        if !crate::compat::cpp_try!(this.address_expr(id.raw(), &mut expr)) {
                            let base = this.resolve(inst.ops[0]);
                            if inst.op != Opcode::Index
                                || base.kind != ValueKind::Temp
                                || this.state_.temps_[base.index as usize].flags & TF_LAZY == 0
                            {
                                return Ok(());
                            }
                            this.state_.temps_[base.index as usize].flags &= !TF_LAZY;
                            #[cfg(not(feature = "telemetry-off"))]
                            {
                                this.stats().lazy_addresses =
                                    this.stats().lazy_addresses.wrapping_sub(1);
                            }
                            #[cfg(feature = "telemetry-off")]
                            {
                                this.stats().lazy_addresses.pre_decrement();
                            }
                            eager[base.index as usize] = 1;
                            again = this.state_.level_ >= 1;
                            if !crate::compat::cpp_try!(this.address_expr(id.raw(), &mut expr)) {
                                return Ok(());
                            }
                        }
                        this.state_.temps_[inst.result as usize].addr =
                            this.state_.addrs_.len() as u32;
                        crate::compat::cpp_try!(vector::push(&mut this.state_.addrs_, expr));
                        let t = this.state_.temps_[inst.result as usize];
                        let user = if t.uses == 1 && t.user != kNoId {
                            Some(&body.instructions[t.user as usize])
                        } else {
                            None
                        };
                        let copy_address = user.is_some_and(|user| {
                            user.op == Opcode::Call
                                && this.unused_fixed_memcpy_bytes(user) != kNoId
                                && (this.resolve(body.operands[user.extra_first as usize])
                                    == Value::temp(inst.result)
                                    || this.resolve(
                                        body.operands[user.extra_first.wrapping_add(1) as usize],
                                    ) == Value::temp(inst.result))
                        });
                        let remat = (this.state_.level_ >= 1 || copy_address)
                            && (expr.kind == AddrKind::Frame
                                || expr.kind == AddrKind::Temp
                                || (expr.kind == AddrKind::Symbol
                                    && this.symbol_access(expr.base) == SymbolAccess::Direct))
                            && expr.index == kNoId
                            && (copy_address || other_value_use[inst.result as usize] == 0);
                        if (t.flags & TF_VALUE_USE != 0 && !remat) || t.uses == 0 {
                            return Ok(());
                        }
                        // The address of a thread's own storage takes a few
                        // instructions: one register serves every use.
                        if this.state_.level_ >= 1
                            && t.uses > 1
                            && expr.kind == AddrKind::Symbol
                            && this.symbol_access(expr.base).is_thread_local()
                        {
                            return Ok(());
                        }
                        let registers = expr.kind == AddrKind::Temp || expr.index != kNoId;
                        let global_part = |part: u32| {
                            part == kNoId
                                || (this.state_.temps_[part as usize].flags & TF_GLOBAL != 0
                                    && this.state_.temps_[part as usize].cls == VClass::Gpr)
                        };
                        if (registers
                            && t.flags & TF_GLOBAL != 0
                            && !(this.state_.level_ >= 1
                                && global_part(if expr.kind == AddrKind::Temp {
                                    expr.base
                                } else {
                                    kNoId
                                })
                                && global_part(expr.index)))
                            || eager[inst.result as usize] != 0
                        {
                            return Ok(());
                        }
                        this.state_.temps_[inst.result as usize].flags |= TF_LAZY;
                        #[cfg(not(feature = "telemetry-off"))]
                        {
                            this.stats().lazy_addresses =
                                this.stats().lazy_addresses.wrapping_add(1);
                        }
                        #[cfg(feature = "telemetry-off")]
                        {
                            this.stats().lazy_addresses.pre_increment();
                        }
                        Ok(())
                    }));
                }
                Ok(())
            },
        )
    }
    pub fn canonical_step(&self, v: Value) -> bool {
        {
            let body = self.body();
            if self.state_.level_ < 1
                || v.kind != ValueKind::Temp
                || v.index < body.parameter_count
                || self.low_read(v.index)
                || body.temps[v.index as usize].def == kNoId
            {
                return false;
            }
            let def = &body.instructions[body.temps[v.index as usize].def as usize];
            let op = BinaryOp(def.sub);
            def.op == Opcode::Binary
                && def.flags & IF_NO_WRAP != 0
                && def.r#type.kind() == TypeKind::I32
                && (op == BinaryOp::Add || op == BinaryOp::Sub)
        }
    }
    pub fn compare_width(&self, compare: &Instruction, left: &Operand) -> TypeKind {
        {
            let kind = if compare.r#type.is_pointer() {
                TypeKind::Ptr
            } else {
                compare.r#type.kind()
            };
            let pred = ComparePredicate(compare.sub);
            if self.state_.level_ < 1
                || compare.op != Opcode::Compare
                || !compare.r#type.is_integer()
                || kind == TypeKind::I128
                || register_bytes(kind) == 1
                || (pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
            {
                return kind;
            }
            let against = self.resolve(compare.ops[1]);
            if kind == TypeKind::I32
                && left.kind == OperandKind::Reg
                && against.kind == ValueKind::Integer
                && self.literal(against).high == 0
                && self.literal(against).low == 0
                && self.canonical_step(self.resolve(compare.ops[0]))
            {
                return TypeKind::I64;
            }
            for k in 0..2 {
                let v = self.resolve(compare.ops[k]);
                let o = self.resolve(compare.ops[1 - k]);
                if v.kind == ValueKind::Temp
                    && self.known_boolean(v.index, 0)
                    && o.kind == ValueKind::Integer
                    && self.literal(o).high == 0
                    && self.literal(o).low <= 1
                {
                    return TypeKind::U8;
                }
            }
            kind
        }
    }
    pub fn find_byte_booleans(&mut self) -> Result<(), Error> {
        let body = self.body();
        if self.state_.level_ < 1 {
            return Ok(());
        }
        IndexSpace::with2(
            body.instructions.len(),
            self.state_.temps_.len(),
            |insts, temps| -> Result<(), Error> {
                let body_insts = insts.slice(&body.instructions);
                crate::compat::cpp_try!(vector::assign(
                    &mut self.state_.byte_only_,
                    temps.len(),
                    0u8,
                ));
                let mut any = false;
                {
                    let s = &*self.state_;
                    let marks = insts.slice(&s.marks_);
                    for block in &s.blocks_ {
                        if !block.reachable {
                            continue;
                        }
                        let mut i = body.blocks[block.id as usize].first;
                        while let Some(id) = insts.next_link(i) {
                            let inst = &body_insts[id];
                            let op = inst.op;
                            any = any
                                || ((op == Opcode::Compare || op == Opcode::Call)
                                    && marks[id] & IM_DEAD == 0);
                            i = inst.next;
                        }
                    }
                }
                if !any {
                    return Ok(());
                }
                let mut wide = Vec::new();
                crate::compat::cpp_try!(vector::assign(&mut wide, temps.len(), 0u8,));
                let mut wide_slice = temps.slice_mut(&mut wide);
                let mut grown = false;
                let mut again_buf = Vec::new();
                let mut again = insts.bounded_vec(&mut again_buf);
                {
                    let this: &Self = self;
                    let s = &*this.state_;
                    let marks = insts.slice(&s.marks_);
                    let temp_info = temps.slice(&s.temps_);
                    let alias = temps.slice(&s.alias_);
                    for block in &s.blocks_ {
                        if !block.reachable {
                            continue;
                        }
                        let mut i = body.blocks[block.id as usize].first;
                        while let Some(id) = insts.next_link(i) {
                            crate::compat::cpp_try!(visit_byte_boolean(
                                this,
                                body,
                                temps,
                                body_insts,
                                marks,
                                temp_info,
                                alias,
                                id,
                                &mut wide_slice,
                                &mut grown,
                                Some(&mut again),
                            ));
                            i = body_insts[id].next;
                        }
                    }
                    while grown {
                        grown = false;
                        for &id in again.as_slice() {
                            crate::compat::cpp_try!(visit_byte_boolean(
                                this,
                                body,
                                temps,
                                body_insts,
                                marks,
                                temp_info,
                                alias,
                                id,
                                &mut wide_slice,
                                &mut grown,
                                None,
                            ));
                        }
                    }
                }
                crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, _| {
                    let inst = &body_insts[id];
                    if this.state_.marks_[id.usize()] & IM_DEAD != 0 {
                        return Ok::<_, Error>(());
                    }
                    let Some(res) = temps.next_link(inst.result) else {
                        return Ok(());
                    };
                    if inst.op == Opcode::Compare
                        || (inst.op == Opcode::Call
                            && inst.r#type.is_integer()
                            && register_bytes(inst.r#type.kind()) == 1)
                        || (inst.op == Opcode::Binary
                            && this.state_.temps_[res.usize()].flags & TF_ALIAS == 0
                            && this.known_boolean(res.raw(), 0))
                    {
                        this.state_.byte_only_[res.usize()] = u8::from(wide_slice[res] == 0);
                    }
                    Ok(())
                }));
                Ok(())
            },
        )
    }
    pub fn fold_mask_load(&mut self, v: Value, mask: Value, and_id: u32) -> bool {
        {
            let body = self.body();
            if mask.kind != ValueKind::Integer
                || v.index < body.parameter_count
                || body.temps[v.index as usize].def == kNoId
            {
                return false;
            }
            let id = body.temps[v.index as usize].def;
            let load = &body.instructions[id as usize];
            let t = self.state_.temps_[v.index as usize];
            if load.op != Opcode::Load
                || load.flags & IF_VOLATILE != 0
                || !(load.r#type.is_integer() || load.r#type.is_pointer())
                || load.r#type.kind() == TypeKind::I1
                || load.r#type.kind() == TypeKind::I128
                || t.flags & (TF_GLOBAL | TF_ALIAS | TF_LAZY) != 0
                || t.uses != 1
                || t.user != and_id
                || self.state_.inst_block_[id as usize] != self.state_.inst_block_[and_id as usize]
            {
                return false;
            }
            let bits = if load.r#type.is_pointer() {
                64
            } else {
                integer_bits(load.r#type.kind())
            };
            let ty = body.instructions[and_id as usize].r#type;
            let tested = if ty.is_pointer() {
                64
            } else {
                integer_bits(ty.kind())
            };
            let observed = self.literal(mask).low
                & if tested == 64 {
                    u64::MAX
                } else {
                    (1u64 << tested) - 1
                };
            if bits < 64 && observed >= (1u64 << bits) {
                return false;
            }
            if t.flags & TF_FOLDED != 0 {
                return true;
            }
            if self.state_.pos_[and_id as usize] <= self.state_.pos_[id as usize]
                || self.state_.pos_[and_id as usize] - self.state_.pos_[id as usize] > kFoldDistance
            {
                return false;
            }
            let mut i = load.next;
            while i != and_id {
                if i == kNoId {
                    return false;
                }
                let between = &body.instructions[i as usize];
                if self.state_.marks_[i as usize] & IM_DEAD == 0
                    && between.op != Opcode::Const
                    && (between.result == kNoId
                        || self.state_.temps_[between.result as usize].flags & TF_ALIAS == 0)
                {
                    return false;
                }
                i = body.instructions[i as usize].next;
            }
            self.state_.temps_[v.index as usize].flags |= TF_FOLDED;
            #[cfg(not(feature = "telemetry-off"))]
            {
                self.stats().folded_loads = self.stats().folded_loads.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                self.stats().folded_loads.pre_increment();
            }
            true
        }
    }
}
