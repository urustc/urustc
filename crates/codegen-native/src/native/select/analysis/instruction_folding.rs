use super::*;

struct FoldUse<'i, 't, 'a> {
    inst: &'a Instruction,
    user: &'a Instruction,
    user_id: ValidIdx<'i>,
    res: ValidIdx<'t>,
    myself: Value,
    b: u32,
    user_pos: i32,
    left: bool,
    right: bool,
}

#[inline]
fn record_folded_load(stats: &mut SelectStats) {
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.folded_loads = stats.folded_loads.wrapping_add(1);
    }
    #[cfg(feature = "telemetry-off")]
    {
        stats.folded_loads.pre_increment();
    }
}
#[inline]
fn mark_fused_compare(result: &mut TempInfo, stats: &mut SelectStats) {
    result.flags |= TF_FUSED;
    #[cfg(not(feature = "telemetry-off"))]
    {
        stats.fused_compares = stats.fused_compares.wrapping_add(1);
    }
    #[cfg(feature = "telemetry-off")]
    {
        stats.fused_compares.pre_increment();
    }
}
struct FoldCtx<'i, 't, 'a> {
    body: &'a FunctionBody,
    insts: IndexSpace<'i>,
    temps: IndexSpace<'t>,
    body_insts: DenseSlice<'i, 'a, Instruction>,
    body_temps: DenseSlice<'t, 'a, super::super::lowir_program_h::Temp>,
    marks: DenseSlice<'i, 'a, u8>,
    pos: DenseSlice<'i, 'a, i32>,
    inst_block: DenseSlice<'i, 'a, u32>,
    alias: DenseSlice<'t, 'a, Value>,
    fits: DenseSlice<'t, 'a, u8>,
    extra_literals: &'a [Literal],
    level: i32,
}
impl<'i, 't, 'a> FoldCtx<'i, 't, 'a> {
    #[inline(always)]
    fn resolve(&self, v: Value) -> Value {
        resolve_dense(self.temps, self.alias, v)
    }
    #[inline(always)]
    fn literal(&self, v: Value) -> Literal {
        Selecting::literal_from(self.body, self.extra_literals, v)
    }
    #[inline(never)]
    fn sunk_compare(&self, temp_info: &DenseSliceMut<'t, '_, TempInfo>, id: ValidIdx<'i>) -> bool {
        let inst = &self.body_insts[id];
        let Some(res) = self.temps.next_link(inst.result) else {
            return false;
        };
        if !(inst.r#type.is_integer() || inst.r#type.is_pointer())
            || inst.r#type.kind() == TypeKind::I128
        {
            return false;
        }
        if inst.op != Opcode::Compare
            && !(inst.op == Opcode::Unary && UnaryOp(inst.sub) == UnaryOp::Not)
        {
            return false;
        }
        let t = &temp_info[res];
        if t.flags & (TF_ALIAS | TF_GLOBAL) != 0 || t.uses != 1 {
            return false;
        }
        let Some(user_id) = self.insts.next_link(t.user) else {
            return false;
        };
        let user = &self.body_insts[user_id];
        let myself = Value::temp(res.raw());
        (user.op == Opcode::Branch
            || (user.op == Opcode::Select
                && self.resolve(user.ops[1]) != myself
                && self.resolve(user.ops[2]) != myself))
            && self.inst_block[user_id] == self.inst_block[id]
            && self.pos[user_id] > self.pos[id] + 1
            && self.resolve(user.ops[0]) == myself
    }
    fn fold_mask_load(
        &self,
        temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
        stats: &mut SelectStats,
        v: Value,
        mask: Value,
        and_id: ValidIdx<'i>,
    ) -> bool {
        if mask.kind != ValueKind::Integer || v.index < self.body.parameter_count {
            return false;
        }
        let vi = self.temps.expect(v.index);
        let Some(id) = self.insts.next_link(self.body_temps[vi].def) else {
            return false;
        };
        let load = &self.body_insts[id];
        let t = temp_info[vi];
        if load.op != Opcode::Load
            || load.flags & IF_VOLATILE != 0
            || !(load.r#type.is_integer() || load.r#type.is_pointer())
            || load.r#type.kind() == TypeKind::I1
            || load.r#type.kind() == TypeKind::I128
            || t.flags & (TF_GLOBAL | TF_ALIAS | TF_LAZY) != 0
            || t.uses != 1
            || t.user != and_id.raw()
            || self.inst_block[id] != self.inst_block[and_id]
        {
            return false;
        }
        let bits = if load.r#type.is_pointer() {
            64
        } else {
            integer_bits(load.r#type.kind())
        };
        let ty = self.body_insts[and_id].r#type;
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
        if self.pos[and_id] <= self.pos[id] || self.pos[and_id] - self.pos[id] > kFoldDistance {
            return false;
        }
        let mut i = load.next;
        while i != and_id.raw() {
            let Some(cur) = self.insts.next_link(i) else {
                return false;
            };
            let between = &self.body_insts[cur];
            let alias_only = match self.temps.next_link(between.result) {
                Some(r) => temp_info[r].flags & TF_ALIAS != 0,
                None => false,
            };
            if self.marks[cur] & IM_DEAD == 0 && between.op != Opcode::Const && !alias_only {
                return false;
            }
            i = between.next;
        }
        temp_info[vi].flags |= TF_FOLDED;
        record_folded_load(stats);
        true
    }
    #[inline(always)]
    fn test_fold_single(
        &self,
        temp_info: &DenseSliceMut<'t, '_, TempInfo>,
        ty: Type,
        branch_block: u32,
        v: Value,
        op: BinaryOp,
    ) -> Option<(ValidIdx<'i>, &'a Instruction)> {
        if v.kind != ValueKind::Temp || v.index < self.body.parameter_count {
            return None;
        }
        let vi = self.temps.expect(v.index);
        let def = self.insts.next_link(self.body_temps[vi].def)?;
        let t = temp_info[vi];
        let d = self.body_insts.get_ref(def);
        if d.op != Opcode::Binary
            || BinaryOp(d.sub) != op
            || d.r#type != ty
            || t.flags & (TF_GLOBAL | TF_ALIAS | TF_FOLDED | TF_LAZY) != 0
            || t.uses != 1
            || self.marks[def] & IM_DEAD != 0
            || self.inst_block[def] != branch_block
        {
            return None;
        }
        Some((def, d))
    }
    #[inline(always)]
    fn next_work_until(
        &self,
        temp_info: &DenseSliceMut<'t, '_, TempInfo>,
        mut next: u32,
        stop: Option<ValidIdx<'i>>,
    ) -> Option<ValidIdx<'i>> {
        while let Some(cur) = self.insts.next_link(next) {
            if stop == Some(cur) {
                return Some(cur);
            }
            let step = &self.body_insts[cur];
            if self.marks[cur] & IM_DEAD == 0
                && self
                    .temps
                    .next_link(step.result)
                    .is_none_or(|r| temp_info[r].flags & TF_ALIAS == 0)
            {
                return Some(cur);
            }
            next = step.next;
        }
        None
    }
    #[inline(always)]
    fn test_fold_one_bit(
        &self,
        temp_info: &DenseSliceMut<'t, '_, TempInfo>,
        ty: Type,
        branch_block: u32,
        v: Value,
    ) -> Result<Option<&'a Instruction>, Error> {
        let bit = if ty.is_integer() && crate::compat::cpp_try!(value_bytes(ty)) >= 4 {
            self.test_fold_single(temp_info, ty, branch_block, v, BinaryOp::Shl)
                .map(|(_, d)| d)
        } else {
            None
        };
        let one = if let Some(bit) = bit {
            self.resolve(bit.ops[0])
        } else {
            Value::none()
        };
        if one.kind == ValueKind::Integer {
            let lit = self.literal(one);
            if lit.low == 1 && lit.high == 0 {
                return Ok(bit);
            }
        }
        Ok(None)
    }
    #[inline(always)]
    fn test_fold_extend(
        &self,
        temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
        branch_block: u32,
        at: i32,
        v: Value,
    ) {
        let Some(vi) = resolve_temp(self.temps, self.alias, v) else {
            return;
        };
        let c = &mut temp_info[vi];
        if c.block == branch_block && c.flags & TF_GLOBAL == 0 && c.last < at {
            c.last = at;
        }
        if c.flags & TF_FOLDED != 0 {
            let load = &self.body_insts[self.insts.expect(self.body_temps[vi].def)];
            if let Some(ai) = resolve_temp(self.temps, self.alias, load.ops[0]) {
                let a = &mut temp_info[ai];
                if a.block == branch_block && a.last < at {
                    a.last = at;
                }
            }
        }
    }
    fn test_fold(
        &self,
        temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
        stats: &mut SelectStats,
        x: Value,
        branch_id: ValidIdx<'i>,
        read: Type,
    ) -> Result<(), Error> {
        if self.level < 1 || x.kind != ValueKind::Temp || x.index < self.body.parameter_count {
            return Ok(());
        }
        let xi = self.temps.expect(x.index);
        let ty = self.body_temps[xi].r#type;
        if !(ty.is_integer() || ty.is_pointer())
            || ty.kind() == TypeKind::I128
            || ty.kind() == TypeKind::I1
        {
            return Ok(());
        }
        let read_bits = if read.is_pointer() || read.kind() == TypeKind::I128 {
            64
        } else {
            width_bits(read.kind())
        };
        if read_bits
            < (if ty.is_pointer() {
                64
            } else {
                width_bits(ty.kind())
            })
            && u32::from(self.fits[xi]) > read_bits
        {
            return Ok(());
        }
        let branch_block = self.inst_block[branch_id];
        let Some((conj_id, conj)) =
            self.test_fold_single(temp_info, ty, branch_block, x, BinaryOp::And)
        else {
            return Ok(());
        };
        let mut next = self.next_work_until(temp_info, conj.next, Some(branch_id));
        // Independent integer arithmetic often computes a select arm
        // between the mask and the condition. It cannot change the load.
        while let Some(n) = next {
            if n == branch_id || self.pos[n] - self.pos[conj_id] > kFoldDistance {
                break;
            }
            let op = &self.body_insts[n];
            if op.op != Opcode::Binary
                || !op.r#type.is_integer()
                || op.r#type.kind() == TypeKind::I128
                || !matches!(
                    BinaryOp(op.sub),
                    BinaryOp::Add | BinaryOp::Sub | BinaryOp::And | BinaryOp::Or | BinaryOp::Xor
                )
            {
                break;
            }
            next = self.next_work_until(temp_info, op.next, Some(branch_id));
        }
        let adjacent = if next == Some(branch_id) {
            true
        } else if let Some(n) = next {
            let ni = &self.body_insts[n];
            ni.op == Opcode::Compare
                && self.next_work_until(temp_info, ni.next, Some(branch_id)) == Some(branch_id)
        } else {
            false
        };
        for k in 0..2 {
            let v = self.resolve(conj.ops[k]);
            if v.kind != ValueKind::Temp {
                continue;
            }
            let vi = self.temps.expect(v.index);
            let folded = temp_info[vi].flags & TF_FOLDED != 0;
            // bt needs the tested value in a register.
            if folded
                && let Some(vdef) = self.insts.next_link(self.body_temps[vi].def)
                && self.body_insts[vdef].op == Opcode::Load
                && crate::compat::cpp_try!(self.test_fold_one_bit(
                    temp_info,
                    ty,
                    branch_block,
                    self.resolve(conj.ops[1 - k])
                ))
                .is_some()
            {
                temp_info[vi].flags &= !TF_FOLDED;
                #[cfg(not(feature = "telemetry-off"))]
                {
                    stats.folded_loads = stats.folded_loads.wrapping_sub(1);
                }
                #[cfg(feature = "telemetry-off")]
                {
                    stats.folded_loads.pre_decrement();
                }
                continue;
            }
            if !adjacent {
                if folded {
                    return Ok(());
                }
                continue;
            }
            let memory =
                self.fold_mask_load(temp_info, stats, v, self.resolve(conj.ops[1 - k]), conj_id);
            if folded && !memory {
                return Ok(());
            }
        }
        temp_info[xi].flags |= TF_TESTED;
        let at = self.pos[branch_id];
        for k in 0..2 {
            let v = self.resolve(conj.ops[k]);
            if let Some(bit) =
                crate::compat::cpp_try!(self.test_fold_one_bit(temp_info, ty, branch_block, v))
            {
                temp_info[self.temps.expect(v.index)].flags |= TF_TESTED;
                self.test_fold_extend(temp_info, branch_block, at, bit.ops[1]);
                self.test_fold_extend(temp_info, branch_block, at, conj.ops[1 - k]);
                return Ok(());
            }
        }
        self.test_fold_extend(temp_info, branch_block, at, conj.ops[0]);
        self.test_fold_extend(temp_info, branch_block, at, conj.ops[1]);
        Ok(())
    }
    fn fuse_atomic(
        &self,
        temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
        id: ValidIdx<'i>,
        res: ValidIdx<'t>,
    ) {
        let inst = &self.body_insts[id];
        let t = temp_info[res];
        if self.level < 1 || inst.r#type.kind() == TypeKind::I128 {
            return;
        }
        let Some(reader) = self.next_work_until(temp_info, inst.next, None) else {
            return;
        };
        if reader.raw() != t.user {
            return;
        }
        let user = &self.body_insts[reader];
        let own = Value::temp(res.raw());
        if user.op == Opcode::Branch {
            if self.resolve(user.ops[0]) == own {
                temp_info[res].flags |= TF_FUSED;
            }
            return;
        }
        let pred = ComparePredicate(user.sub);
        let Some(user_res) = self.temps.next_link(user.result) else {
            return;
        };
        if user.op != Opcode::Compare
            || (pred != ComparePredicate::Eq && pred != ComparePredicate::Ne)
            || self.resolve(user.ops[0]) != own
            || (inst.op == Opcode::AtomicAddFetch && user.r#type != inst.r#type)
        {
            return;
        }
        let zero = self.resolve(user.ops[1]);
        let c = temp_info[user_res];
        if zero.kind != ValueKind::Integer
            || (self.literal(zero).low | self.literal(zero).high) != 0
            || c.flags & (TF_ALIAS | TF_GLOBAL) != 0
            || c.uses != 1
            || c.user == kNoId
            || self
                .next_work_until(temp_info, user.next, None)
                .map(ValidIdx::raw)
                != Some(c.user)
        {
            return;
        }
        let branch = &self.body_insts[self.insts.expect(c.user)];
        if branch.op != Opcode::Branch || self.resolve(branch.ops[0]) != Value::temp(user_res.raw())
        {
            return;
        }
        temp_info[res].flags |= TF_TESTED;
        temp_info[user_res].flags |= TF_FUSED;
    }
    fn absorb_count(
        &self,
        temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
        select: &Instruction,
        block: u32,
    ) {
        let kind = select.r#type.kind();
        if self.level < 2
            || (kind != TypeKind::I32 && kind != TypeKind::U32 && kind != TypeKind::I64)
        {
            return;
        }
        let taken = TF_GLOBAL
            | TF_ALIAS
            | TF_DEAD
            | TF_LAZY
            | TF_FOLDED
            | TF_FUSED
            | TF_TESTED
            | TF_ROTATED
            | TF_RMW;
        for k in 1..3 {
            let step = self.resolve(select.ops[k]);
            let base = self.resolve(select.ops[3 - k]);
            if step.kind != ValueKind::Temp || base.kind != ValueKind::Temp {
                continue;
            }
            let si = self.temps.expect(step.index);
            let Some(def) = self.insts.next_link(self.body_temps[si].def) else {
                continue;
            };
            let s = temp_info[si];
            let add = &self.body_insts[def];
            if s.uses != 1
                || s.flags & taken != 0
                || self.inst_block[def] != block
                || add.op != Opcode::Binary
                || add.r#type.kind() != kind
            {
                continue;
            }
            let op = BinaryOp(add.sub);
            if (op != BinaryOp::Add && op != BinaryOp::Sub) || self.resolve(add.ops[0]) != base {
                continue;
            }
            let by = self.resolve(add.ops[1]);
            if by.kind != ValueKind::Integer {
                continue;
            }
            let lit = self.literal(by);
            if lit.high != 0 || lit.low != 1 {
                continue;
            }
            temp_info[si].flags |= TF_FUSED;
            return;
        }
    }

    #[inline]
    fn fold_masked_access(
        &self,
        temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
        stats: &mut SelectStats,
        candidate: &FoldUse<'i, 't, '_>,
        id: ValidIdx<'i>,
    ) -> bool {
        let FoldUse {
            inst,
            user,
            user_id,
            res,
            myself,
            b,
            user_pos,
            left,
            right,
        } = *candidate;
        let temps = self.temps;
        if self.level >= 1
            && inst.op == Opcode::Load
            && user.op == Opcode::Binary
            && BinaryOp(user.sub) == BinaryOp::And
            && left != right
        {
            let mask = self.resolve(user.ops[usize::from(left)]);
            let bits = if mask.kind == ValueKind::Integer {
                self.literal(mask)
            } else {
                Literal { low: 0, high: 0 }
            };
            let kind = user.r#type.kind();
            let normalized = kind == TypeKind::I64
                || kind == TypeKind::U32
                || (kind == TypeKind::I32 && bits.low < 0xffff_ffff);
            if mask.kind == ValueKind::Integer
                && bits.high == 0
                && normalized
                && matches!(bits.low, 0xff | 0xffff | 0xffff_ffff)
                && self.fold_mask_load(temp_info, stats, myself, mask, user_id)
            {
                if let Some(ai) = resolve_temp(temps, self.alias, inst.ops[0]) {
                    let t = &mut temp_info[ai];
                    if t.block == b && t.last < user_pos {
                        t.last = user_pos;
                    }
                }
                return true;
            }
        }
        if self.level >= 1
            && inst.op == Opcode::Convert
            && user.op == Opcode::Binary
            && BinaryOp(user.sub) == BinaryOp::And
            && inst.r#type == user.r#type
            && matches!(ConvertOp(inst.sub), ConvertOp::SExt | ConvertOp::ZExt)
        {
            let mask = self.resolve(user.ops[usize::from(left)]);
            let value = self.resolve(inst.ops[0]);
            if left != right
                && mask.kind == ValueKind::Integer
                && value.kind == ValueKind::Temp
                && value.index >= self.body.parameter_count
            {
                let vi = temps.expect(value.index);
                if let Some(load_id) = self.insts.next_link(self.body_temps[vi].def) {
                    let bits = self.literal(mask);
                    let bytes = match (bits.high, bits.low) {
                        (0, 0xff) => 1,
                        (0, 0xffff) => 2,
                        (0, 0xffff_ffff) => 4,
                        _ => 0,
                    };
                    let kind = user.r#type.kind();
                    let normalized = kind == TypeKind::I64
                        || kind == TypeKind::U32
                        || (kind == TypeKind::I32 && bytes < 4);
                    let load = &self.body_insts[load_id];
                    let loaded = temp_info[vi];
                    if bytes != 0
                        && normalized
                        && load.op == Opcode::Load
                        && load.r#type.is_integer()
                        && load.r#type.kind() != TypeKind::I1
                        && load.flags & IF_VOLATILE == 0
                        && load.r#type == convert_source_type(inst)
                        && register_bytes(load.r#type.kind()) >= bytes
                        && loaded.uses == 1
                        && loaded.user == id.raw()
                        && loaded.flags & (TF_GLOBAL | TF_ALIAS | TF_LAZY) == 0
                        && self.inst_block[load_id] == b
                        && load.next == id.raw()
                        && inst.next == user_id.raw()
                    {
                        temp_info[res].flags |= TF_FOLDED;
                        temp_info[vi].flags |= TF_FOLDED;
                        record_folded_load(stats);
                        if let Some(ai) = resolve_temp(temps, self.alias, load.ops[0]) {
                            let t = &mut temp_info[ai];
                            if t.block == b && t.last < user_pos {
                                t.last = user_pos;
                            }
                        }
                        return true;
                    }
                }
            }
        }

        false
    }
    #[inline]
    fn fold_condition_or_load(
        &self,
        temp_info: &mut DenseSliceMut<'t, '_, TempInfo>,
        stats: &mut SelectStats,
        candidate: &FoldUse<'i, 't, '_>,
        cls: VClass,
    ) -> Result<(), Error> {
        let FoldUse {
            inst,
            user,
            user_id,
            res,
            myself,
            b,
            user_pos,
            left,
            right,
        } = *candidate;
        let temps = self.temps;
        let logical_not = inst.op == Opcode::Unary
            && UnaryOp(inst.sub) == UnaryOp::Not
            && (inst.r#type.is_integer() || inst.r#type.is_pointer())
            && inst.r#type.kind() != TypeKind::I128;
        let one_condition = inst.r#type.is_integer()
            || inst.r#type.is_pointer()
            || (inst.op == Opcode::Compare
                && inst.r#type.is_float()
                && inst.r#type.kind() != TypeKind::F80
                && ComparePredicate(inst.sub) != ComparePredicate::Eq
                && ComparePredicate(inst.sub) != ComparePredicate::Ne);
        let select = user.op == Opcode::Select
            && left
            && (inst.op == Opcode::Compare || logical_not)
            && self.resolve(user.ops[1]) != myself
            && self.resolve(user.ops[2]) != myself
            && inst.r#type.kind() != TypeKind::I128
            && one_condition;
        if select
            || (user.op == Opcode::Branch && left && (inst.op == Opcode::Compare || logical_not))
        {
            let k = inst.r#type.kind();
            if k != TypeKind::F80 {
                mark_fused_compare(&mut temp_info[res], stats);
                if select && inst.op == Opcode::Compare {
                    self.absorb_count(temp_info, user, b);
                }
                let cmp = inst;
                let zero = if cmp.op == Opcode::Compare {
                    self.resolve(cmp.ops[1])
                } else {
                    Value::none()
                };
                let pred = ComparePredicate(cmp.sub);
                if zero.kind == ValueKind::Integer
                    && (self.literal(zero).low | self.literal(zero).high) == 0
                    && (pred == ComparePredicate::Eq || pred == ComparePredicate::Ne)
                {
                    let x = self.resolve(cmp.ops[0]);
                    self.test_fold(temp_info, stats, x, user_id, cmp.r#type)?;
                    // Record the successful fold on the fused condition.
                    // Other selects need no second lookup of the input.
                    if select
                        && x.kind == ValueKind::Temp
                        && temp_info[temps.expect(x.index)].flags & TF_TESTED != 0
                    {
                        temp_info[res].flags |= TF_TESTED;
                    }
                }
            }
            return Ok(());
        }
        if inst.op == Opcode::Binary
            && BinaryOp(inst.sub) == BinaryOp::And
            && user.op == Opcode::Branch
            && left
        {
            crate::compat::cpp_try!(self.test_fold(
                temp_info,
                stats,
                myself,
                user_id,
                self.body_temps[temps.expect(user.ops[0].index)].r#type
            ));
            return Ok(());
        }
        let branch_test = (user.op == Opcode::Branch && left)
            || (self.level >= 1
                && user.op == Opcode::Select
                && left
                && self.resolve(user.ops[2]) != myself);
        let retyped = self.level >= 1
            && ((user.r#type.kind() == TypeKind::I64 && inst.r#type.is_pointer())
                || (user.r#type.is_pointer() && inst.r#type.kind() == TypeKind::I64));
        let floating = self.level >= 1
            && cls == VClass::Xmm
            && user.r#type == inst.r#type
            && (inst.r#type.kind() == TypeKind::F32 || inst.r#type.kind() == TypeKind::F64);
        let jump_target =
            self.level >= 1 && user.op == Opcode::IndirectJump && left && inst.r#type.is_pointer();
        if inst.op != Opcode::Load
            || inst.flags & IF_VOLATILE != 0
            || (cls != VClass::Gpr && !floating)
            || left == right
            || (user.r#type != inst.r#type && !branch_test && !retyped && !jump_target)
        {
            return Ok(());
        }
        let k = inst.r#type.kind();
        // Only a direct branch can test a raw boolean byte in memory.
        // Other users need the normalized one-bit value.
        if k == TypeKind::I1 && (user.op != Opcode::Branch || user.ops[0] != myself) {
            return Ok(());
        }
        let mut ok = (branch_test && k != TypeKind::I128 && !floating) || jump_target;
        if floating {
            let pred = ComparePredicate(user.sub);
            let swapped = pred == ComparePredicate::Lt
                || pred == ComparePredicate::Le
                || pred == ComparePredicate::Ugt
                || pred == ComparePredicate::Uge;
            let op = BinaryOp(user.sub);
            if user.op == Opcode::Compare {
                ok = (if swapped { left } else { right }) && !self.sunk_compare(temp_info, user_id);
            } else if user.op == Opcode::Binary {
                ok = op == BinaryOp::Add
                    || op == BinaryOp::Mul
                    || op == BinaryOp::Sub
                    || op == BinaryOp::Div;
            }
        } else if user.op == Opcode::Compare {
            ok = !self.sunk_compare(temp_info, user_id);
        } else if user.op == Opcode::Binary {
            let op = BinaryOp(user.sub);
            let wide = k == TypeKind::I64
                || k == TypeKind::Ptr
                || k == TypeKind::I32
                || k == TypeKind::U32;
            let commutative = op == BinaryOp::Add
                || op == BinaryOp::And
                || op == BinaryOp::Or
                || op == BinaryOp::Xor
                || op == BinaryOp::Mul;
            ok = wide && (commutative || (op == BinaryOp::Sub && right));
        }
        if !ok {
            return Ok(());
        }
        temp_info[res].flags |= TF_FOLDED;
        record_folded_load(stats);
        if let Some(ai) = resolve_temp(temps, self.alias, inst.ops[0]) {
            let a = &mut temp_info[ai];
            if a.block == b && a.last < user_pos {
                a.last = user_pos;
            }
        }

        Ok(())
    }
}

impl<'q> Selecting<'q> {
    pub fn find_folds(&mut self) -> Result<(), Error> {
        let body = self.body();
        let (stats, s) = self.stats_state();
        IndexSpace::with3(
            body.instructions.len(),
            s.temps_.len(),
            body.blocks.len(),
            |insts, temps, body_blks| -> Result<(), Error> {
                let body_blocks = body_blks.slice(&body.blocks);
                let ctx = FoldCtx {
                    body,
                    insts,
                    temps,
                    body_insts: insts.slice(&body.instructions),
                    body_temps: temps.slice(&body.temps),
                    marks: insts.slice(&s.marks_),
                    pos: insts.slice(&s.pos_),
                    inst_block: insts.slice(&s.inst_block_),
                    alias: temps.slice(&s.alias_),
                    fits: temps.slice(&s.fits_),
                    extra_literals: &s.extra_literals_,
                    level: s.level_,
                };
                let blocks = &s.blocks_;
                let mut temp_info = temps.slice_mut(&mut s.temps_);
                for (b_idx, block) in blocks.iter().enumerate() {
                    if !block.reachable {
                        continue;
                    }
                    let b = b_idx as u32;
                    let mut cur_i = body_blocks[body_blks.expect(block.id)].first;
                    while let Some(id) = insts.next_link(cur_i) {
                        let inst = &ctx.body_insts[id];
                        cur_i = inst.next;
                        // Only these producers have folding rules. An AND feeding
                        // a comparison is handled when visiting the comparison.
                        match inst.op {
                            Opcode::Load
                            | Opcode::Compare
                            | Opcode::AtomicCompareExchange
                            | Opcode::AtomicAddFetch => {}
                            Opcode::Binary if BinaryOp(inst.sub) == BinaryOp::And => {}
                            Opcode::Unary if UnaryOp(inst.sub) == UnaryOp::Not => {}
                            Opcode::Convert
                                if matches!(
                                    ConvertOp(inst.sub),
                                    ConvertOp::SExt | ConvertOp::ZExt
                                ) => {}
                            _ => continue,
                        }
                        if ctx.marks[id] & IM_DEAD != 0 {
                            continue;
                        }
                        let Some(res) = temps.next_link(inst.result) else {
                            continue;
                        };
                        let tr = temp_info[res];
                        if tr.flags & (TF_ALIAS | TF_GLOBAL) != 0 || tr.uses != 1 {
                            continue;
                        }
                        let Some(user_id) = insts.next_link(tr.user) else {
                            continue;
                        };
                        if inst.op == Opcode::AtomicCompareExchange
                            || inst.op == Opcode::AtomicAddFetch
                        {
                            ctx.fuse_atomic(&mut temp_info, id, res);
                            continue;
                        }
                        let user = &ctx.body_insts[user_id];
                        if inst.op == Opcode::Binary
                            && !matches!(user.op, Opcode::Branch | Opcode::Select)
                        {
                            continue;
                        }
                        // Adjacent consumers need no sinking. Reuse the
                        // positions below before resolving any aliases.
                        let user_pos = ctx.pos[user_id];
                        let id_pos = ctx.pos[id];
                        if matches!(inst.op, Opcode::Compare | Opcode::Unary)
                            && user_pos > id_pos + 1
                            && ctx.sunk_compare(&temp_info, id)
                        {
                            mark_fused_compare(&mut temp_info[res], stats);
                            for k in 0..2 {
                                if inst.ops[k].kind == ValueKind::None {
                                    continue;
                                }
                                let Some(vi) = resolve_temp(temps, ctx.alias, inst.ops[k]) else {
                                    continue;
                                };
                                let c = &mut temp_info[vi];
                                if c.block == b && c.flags & TF_GLOBAL == 0 && c.last < user_pos {
                                    c.last = user_pos;
                                }
                            }
                            continue;
                        }
                        if ctx.level >= 1
                            && inst.op == Opcode::Compare
                            && inst.r#type.is_integer()
                            && inst.r#type.kind() != TypeKind::I128
                        {
                            let reader = &ctx.body_insts[user_id];
                            let pred = ComparePredicate(inst.sub);
                            let zero = ctx.resolve(inst.ops[1]);
                            let flags_read = ctx.inst_block[user_id] == b
                                && (reader.op == Opcode::Branch || reader.op == Opcode::Select)
                                && ctx.resolve(reader.ops[0]) == Value::temp(res.raw());
                            if !flags_read
                                && (pred == ComparePredicate::Eq || pred == ComparePredicate::Ne)
                                && zero.kind == ValueKind::Integer
                                && (ctx.literal(zero).low | ctx.literal(zero).high) == 0
                            {
                                crate::compat::cpp_try!(ctx.test_fold(
                                    &mut temp_info,
                                    stats,
                                    ctx.resolve(inst.ops[0]),
                                    id,
                                    inst.r#type
                                ));
                                continue;
                            }
                        }
                        if ctx.inst_block[user_id] != b || user_pos <= id_pos {
                            continue;
                        }
                        let myself = Value::temp(res.raw());
                        if ctx.level >= 2
                            && inst.op == Opcode::Binary
                            && BinaryOp(inst.sub) == BinaryOp::And
                            && user.op == Opcode::Select
                            && ctx.resolve(user.ops[0]) == myself
                            && ctx.resolve(user.ops[1]) != myself
                            && ctx.resolve(user.ops[2]) != myself
                        {
                            crate::compat::cpp_try!(ctx.test_fold(
                                &mut temp_info,
                                stats,
                                myself,
                                user_id,
                                ctx.body_temps[temps.expect(user.ops[0].index)].r#type
                            ));
                            if temp_info[res].flags & TF_TESTED != 0 {
                                continue;
                            }
                        }
                        if user_pos != id_pos + 1 {
                            if ctx.level < 1
                                || inst.op != Opcode::Load
                                || user_pos - id_pos > kFoldDistance
                            {
                                continue;
                            }
                            let mut i = inst.next;
                            let mut blocked = false;
                            while i != user_id.raw() {
                                let Some(cur) = insts.next_link(i) else {
                                    break;
                                };
                                let between = &ctx.body_insts[cur];
                                if ctx.marks[cur] & IM_DEAD != 0 {
                                    i = between.next;
                                    continue;
                                }
                                let quiet = between.op == Opcode::Binary
                                    || between.op == Opcode::Unary
                                    || between.op == Opcode::Convert
                                    || between.op == Opcode::Compare
                                    || between.op == Opcode::Copy
                                    || between.op == Opcode::Const
                                    || between.op == Opcode::Index
                                    || between.op == Opcode::Addr
                                    || between.op == Opcode::Select
                                    || (between.op == Opcode::Load
                                        && between.flags & IF_VOLATILE == 0);
                                if !quiet
                                    || (between.op == Opcode::Binary
                                        && (BinaryOp(between.sub) == BinaryOp::Div
                                            || BinaryOp(between.sub) == BinaryOp::UDiv
                                            || BinaryOp(between.sub) == BinaryOp::Mod
                                            || BinaryOp(between.sub) == BinaryOp::UMod))
                                {
                                    blocked = true;
                                    break;
                                }
                                i = between.next;
                            }
                            if blocked {
                                continue;
                            }
                        }
                        let left = ctx.resolve(user.ops[0]) == myself;
                        let right = ctx.resolve(user.ops[1]) == myself;

                        let candidate = FoldUse {
                            inst,
                            user,
                            user_id,
                            res,
                            myself,
                            b,
                            user_pos,
                            left,
                            right,
                        };
                        if ctx.fold_masked_access(&mut temp_info, stats, &candidate, id) {
                            continue;
                        }
                        crate::compat::cpp_try!(ctx.fold_condition_or_load(
                            &mut temp_info,
                            stats,
                            &candidate,
                            tr.cls
                        ));
                    }
                }
                Ok(())
            },
        )
    }
    pub fn absorb_count(&mut self, select: &Instruction, block: u32) {
        {
            let kind = select.r#type.kind();
            if self.state_.level_ < 2
                || (kind != TypeKind::I32 && kind != TypeKind::U32 && kind != TypeKind::I64)
            {
                return;
            }
            let body = self.body();
            let taken = TF_GLOBAL
                | TF_ALIAS
                | TF_DEAD
                | TF_LAZY
                | TF_FOLDED
                | TF_FUSED
                | TF_TESTED
                | TF_ROTATED
                | TF_RMW;
            for k in 1..3 {
                let step = self.resolve(select.ops[k]);
                let base = self.resolve(select.ops[3 - k]);
                if step.kind != ValueKind::Temp
                    || base.kind != ValueKind::Temp
                    || body.temps[step.index as usize].def == kNoId
                {
                    continue;
                }
                let def = body.temps[step.index as usize].def;
                let s = self.state_.temps_[step.index as usize];
                let add = &body.instructions[def as usize];
                if s.uses != 1
                    || s.flags & taken != 0
                    || self.state_.inst_block_[def as usize] != block
                    || add.op != Opcode::Binary
                    || add.r#type.kind() != kind
                    || self.count_step(add, base) == 0
                {
                    continue;
                }
                self.state_.temps_[step.index as usize].flags |= TF_FUSED;
                return;
            }
        }
    }
    pub fn find_rmw(&mut self) -> Result<(), Error> {
        let body = self.body();
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.rotate_,
            if self.state_.level_ >= 1 {
                self.state_.temps_.len()
            } else {
                0
            },
            0u8,
        ));
        if self.state_.level_ < 1 {
            return Ok(());
        }
        IndexSpace::with(body.instructions.len(), |insts| -> Result<(), Error> {
            let body_insts = insts.slice(&body.instructions);
            let taken = TF_GLOBAL
                | TF_ALIAS
                | TF_DEAD
                | TF_LAZY
                | TF_FUSED
                | TF_TESTED
                | TF_ROTATED
                | TF_RMW;
            let single = |this: &Self, v: Value, b: u32, also: u16| -> u32 {
                if v.kind != ValueKind::Temp || v.index < body.parameter_count {
                    return kNoId;
                }
                let def = body.temps[v.index as usize].def;
                let t = this.state_.temps_[v.index as usize];
                if def == kNoId
                    || this.state_.marks_[def as usize] & IM_DEAD != 0
                    || this.state_.inst_block_[def as usize] != b
                    || t.uses != 1
                    || t.flags & (taken | also) != 0
                    || t.cls != VClass::Gpr
                {
                    return kNoId;
                }
                def
            };
            crate::compat::cpp_try!(self.find_memory_updates(body, insts, &body_insts, single));
            // Variable i64 rotates use x86's modulo-64 counts. Only OR
            // retains its result when a zero count makes both shifts overlap.
            crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, b| {
                let inst = &body_insts[id];
                if this.state_.marks_[id.usize()] & IM_DEAD != 0
                    || inst.op != Opcode::Binary
                    || inst.result == kNoId
                    || BinaryOp(inst.sub) != BinaryOp::Or
                    || inst.r#type.kind() != TypeKind::I64
                    || this.state_.temps_[inst.result as usize].flags & (TF_ALIAS | TF_DEAD) != 0
                {
                    return Ok::<_, Error>(());
                }
                for k in 0..2 {
                    let l = this.resolve(inst.ops[k]);
                    let r = this.resolve(inst.ops[1 - k]);
                    let li = single(this, l, b, TF_FOLDED);
                    let ri = single(this, r, b, TF_FOLDED);
                    if li == kNoId || ri == kNoId {
                        continue;
                    }
                    let ls = &body.instructions[li as usize];
                    let rs = &body.instructions[ri as usize];
                    if ls.op != Opcode::Binary
                        || rs.op != Opcode::Binary
                        || ls.r#type != inst.r#type
                        || rs.r#type != inst.r#type
                        || BinaryOp(ls.sub) != BinaryOp::Shl
                        || BinaryOp(rs.sub) != BinaryOp::UShr
                        || this.resolve(ls.ops[0]) != this.resolve(rs.ops[0])
                    {
                        continue;
                    }
                    let counts = [this.resolve(ls.ops[1]), this.resolve(rs.ops[1])];
                    for side in 0..2 {
                        let ci = single(this, counts[side], b, TF_FOLDED);
                        if ci == kNoId
                            || body.instructions[ci as usize].r#type.kind() != TypeKind::I64
                        {
                            continue;
                        }
                        let sub = &body.instructions[ci as usize];
                        let width = this.resolve(sub.ops[0]);
                        if sub.op != Opcode::Binary
                            || BinaryOp(sub.sub) != BinaryOp::Sub
                            || width.kind != ValueKind::Integer
                            || this.literal(width).high != 0
                            || this.literal(width).low != 64
                            || this.resolve(sub.ops[1]) != counts[1 - side]
                            || counts[1 - side].kind == ValueKind::Integer
                        {
                            continue;
                        }
                        this.state_.temps_[l.index as usize].flags |= TF_ROTATED;
                        this.state_.temps_[r.index as usize].flags |= TF_ROTATED;
                        this.state_.temps_[counts[side].index as usize].flags |= TF_ROTATED;
                        this.state_.rotate_[inst.result as usize] =
                            if side == 0 { 254 } else { 255 };
                        let pos = this.state_.pos_[id.usize()];
                        for v in [this.resolve(ls.ops[0]), counts[1 - side]] {
                            if v.kind == ValueKind::Temp {
                                let temp = &mut this.state_.temps_[v.index as usize];
                                if temp.block == b && temp.last < pos {
                                    temp.last = pos;
                                }
                            }
                        }
                        return Ok(());
                    }
                }
                Ok(())
            }));
            let folded = taken | TF_FOLDED;
            let shift = |this: &Self,
                         v: Value,
                         user: u32,
                         b: u32,
                         ty: Type,
                         op: BinaryOp,
                         x: &mut Value|
             -> Result<u64, Error> {
                if v.kind != ValueKind::Temp || v.index < body.parameter_count {
                    return Ok(0);
                }
                let def = body.temps[v.index as usize].def;
                let t = this.state_.temps_[v.index as usize];
                if def == kNoId
                    || this.state_.marks_[def as usize] & IM_DEAD != 0
                    || this.state_.inst_block_[def as usize] != b
                    || t.uses != 1
                    || t.user != user
                    || t.flags & folded != 0
                    || t.cls != VClass::Gpr
                {
                    return Ok(0);
                }
                let d = &body.instructions[def as usize];
                if d.op != Opcode::Binary || BinaryOp(d.sub) != op || d.r#type != ty {
                    return Ok(0);
                }
                let k = this.resolve(d.ops[1]);
                if k.kind != ValueKind::Integer
                    || this.literal(k).high != 0
                    || this.literal(k).low
                        >= crate::compat::cpp_try!(value_bytes(ty)).wrapping_mul(8) as u64
                {
                    return Ok(0);
                }
                *x = this.resolve(d.ops[0]);
                Ok(this.literal(k).low)
            };
            crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, b| {
                let inst = &body_insts[id];
                if this.state_.marks_[id.usize()] & IM_DEAD != 0
                    || inst.op != Opcode::Binary
                    || inst.result == kNoId
                    || this.state_.temps_[inst.result as usize].flags & (TF_ALIAS | TF_DEAD) != 0
                {
                    return Ok::<_, Error>(());
                }
                let op = BinaryOp(inst.sub);
                let kind = inst.r#type.kind();
                if (op != BinaryOp::Or && op != BinaryOp::Xor && op != BinaryOp::Add)
                    || (kind != TypeKind::I64 && kind != TypeKind::U32)
                {
                    return Ok(());
                }
                if this.state_.rotate_[inst.result as usize] != 0 {
                    return Ok(());
                }
                let width =
                    crate::compat::cpp_try!(value_bytes(inst.r#type)).wrapping_mul(8) as u64;
                for k in 0..2 {
                    let l = this.resolve(inst.ops[k]);
                    let r = this.resolve(inst.ops[1 - k]);
                    let mut xl = Value::none();
                    let mut xr = Value::none();
                    let left = crate::compat::cpp_try!(shift(
                        this,
                        l,
                        id.raw(),
                        b,
                        inst.r#type,
                        BinaryOp::Shl,
                        &mut xl,
                    ));
                    let right = if left != 0 {
                        crate::compat::cpp_try!(shift(
                            this,
                            r,
                            id.raw(),
                            b,
                            inst.r#type,
                            BinaryOp::UShr,
                            &mut xr,
                        ))
                    } else {
                        0
                    };
                    if right == 0 || left.wrapping_add(right) != width || xl != xr {
                        continue;
                    }
                    this.state_.temps_[l.index as usize].flags |= TF_ROTATED;
                    this.state_.temps_[r.index as usize].flags |= TF_ROTATED;
                    this.state_.rotate_[inst.result as usize] = left as u8;
                    if xl.kind == ValueKind::Temp {
                        let c = &mut this.state_.temps_[xl.index as usize];
                        if c.block == b
                            && c.flags & TF_GLOBAL == 0
                            && c.last < this.state_.pos_[id.usize()]
                        {
                            c.last = this.state_.pos_[id.usize()];
                        }
                    }
                    return Ok(());
                }
                Ok(())
            }));
            Ok(())
        })
    }

    fn find_memory_updates<'i>(
        &mut self,
        body: &FunctionBody,
        insts: IndexSpace<'i>,
        body_insts: &DenseSlice<'i, '_, Instruction>,
        single: impl Fn(&Self, Value, u32, u16) -> u32,
    ) -> Result<(), Error> {
        let convert = |inst: &Instruction, a: ConvertOp, c: ConvertOp| {
            let op = ConvertOp(inst.sub);
            inst.op == Opcode::Convert
                && (op == a || op == c)
                && inst.r#type.is_integer()
                && convert_source_type(inst).is_integer()
                && inst.r#type.kind() != TypeKind::I128
                && convert_source_type(inst).kind() != TypeKind::I128
        };
        crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, b| {
            let store = &body_insts[id];
            if store.op != Opcode::Store
                || this.state_.marks_[id.usize()] & IM_DEAD != 0
                || store.flags & IF_VOLATILE != 0
            {
                return Ok::<_, Error>(());
            }
            let kind = store.r#type.kind();
            if !(store.r#type.is_integer() || store.r#type.is_pointer())
                || kind == TypeKind::I128
                || kind == TypeKind::I1
            {
                return Ok(());
            }
            let bytes = crate::compat::cpp_try!(value_bytes(store.r#type));
            let same_width = |ty: Type| -> Result<bool, Error> {
                Ok(ty.kind() == kind
                    || (ty.is_integer()
                        && store.r#type.is_integer()
                        && ty.kind() != TypeKind::I1
                        && crate::compat::cpp_try!(value_bytes(ty)) == bytes))
            };
            let v = this.resolve(store.ops[0]);
            let mut op_id = single(this, v, b, TF_FOLDED);
            if op_id == kNoId {
                return Ok(());
            }
            let mut trunc_id = kNoId;
            if convert(
                &body.instructions[op_id as usize],
                ConvertOp::Trunc,
                ConvertOp::Trunc,
            ) && bytes < 8
                && crate::compat::cpp_try!(same_width(body.instructions[op_id as usize].r#type))
            {
                trunc_id = op_id;
                op_id = single(
                    this,
                    this.resolve(body.instructions[trunc_id as usize].ops[0]),
                    b,
                    TF_FOLDED,
                );
                if op_id == kNoId {
                    return Ok(());
                }
            }
            let op = &body.instructions[op_id as usize];
            let narrow = store.r#type.is_integer()
                && op.op == Opcode::Binary
                && op.r#type.is_integer()
                && crate::compat::cpp_try!(value_bytes(op.r#type)) > bytes;
            if !narrow
                && (trunc_id != kNoId
                    || !crate::compat::cpp_try!(same_width(body.temps[op.result as usize].r#type)))
            {
                return Ok(());
            }
            let mut ext_id = kNoId;
            let mut load_of = |x: Value| -> Result<u32, Error> {
                ext_id = kNoId;
                let mut d = single(this, x, b, 0);
                if d != kNoId
                    && narrow
                    && convert(
                        &body.instructions[d as usize],
                        ConvertOp::ZExt,
                        ConvertOp::SExt,
                    )
                {
                    if crate::compat::cpp_try!(value_bytes(convert_source_type(
                        &body.instructions[d as usize],
                    ))) != bytes
                    {
                        return Ok(kNoId);
                    }
                    ext_id = d;
                    d = single(
                        this,
                        this.resolve(body.instructions[d as usize].ops[0]),
                        b,
                        0,
                    );
                }
                if d == kNoId {
                    return Ok(kNoId);
                }
                let load = &body.instructions[d as usize];
                if load.op != Opcode::Load
                    || load.flags & IF_VOLATILE != 0
                    || !crate::compat::cpp_try!(same_width(load.r#type))
                    || this.resolve(load.ops[0]) != this.resolve(store.ops[1])
                {
                    return Ok(kNoId);
                }
                Ok(d)
            };
            let mut load_id = kNoId;
            let mut other = Value::none();
            if op.op == Opcode::Binary
                && !op.r#type.is_float()
                && op.r#type.kind() != TypeKind::I128
                && crate::compat::cpp_try!(value_bytes(op.r#type)) >= bytes
            {
                let bop = BinaryOp(op.sub);
                if bop != BinaryOp::Add
                    && bop != BinaryOp::Sub
                    && bop != BinaryOp::And
                    && bop != BinaryOp::Or
                    && bop != BinaryOp::Xor
                {
                    return Ok(());
                }
                let a = this.resolve(op.ops[0]);
                let c = this.resolve(op.ops[1]);
                if a == c {
                    return Ok(());
                }
                load_id = crate::compat::cpp_try!(load_of(a));
                other = c;
                if load_id == kNoId && bop != BinaryOp::Sub {
                    load_id = crate::compat::cpp_try!(load_of(c));
                    other = a;
                }
                if other.kind == ValueKind::Integer {
                    if bytes == 8
                        && !this
                            .fits_imm32(&crate::compat::cpp_try!(this.imm_for(other, store.r#type)))
                    {
                        return Ok(());
                    }
                } else if other.kind != ValueKind::Temp
                    || this.state_.temps_[other.index as usize].flags & (TF_FOLDED | TF_RMW) != 0
                    || this.state_.temps_[other.index as usize].cls != VClass::Gpr
                {
                    return Ok(());
                }
            } else if op.op == Opcode::Index && kind == TypeKind::Ptr && trunc_id == kNoId {
                let c = this.resolve(op.ops[1]);
                if c.kind != ValueKind::Integer
                    || this.literal(c).high != 0
                    || this.literal(c).low > 0x7fffffff
                    || this
                        .literal(c)
                        .low
                        .wrapping_mul(crate::compat::cpp_try!(value_bytes(op.r#type)) as u64)
                        > 0x7fffffff
                {
                    return Ok(());
                }
                load_id = crate::compat::cpp_try!(load_of(this.resolve(op.ops[0])));
            }
            if load_id == kNoId {
                return Ok(());
            }
            let mut i = body.instructions[load_id as usize].next;
            while i != id.raw() && i != kNoId {
                if this.state_.marks_[i as usize] & IM_DEAD != 0 {
                    i = body.instructions[i as usize].next;
                    continue;
                }
                match body.instructions[i as usize].op {
                    Opcode::Binary
                    | Opcode::Unary
                    | Opcode::Convert
                    | Opcode::Compare
                    | Opcode::Select
                    | Opcode::Index
                    | Opcode::Addr
                    | Opcode::Copy
                    | Opcode::Const => {}
                    Opcode::Load if body.instructions[i as usize].flags & IF_VOLATILE == 0 => {}
                    _ => return Ok(()),
                }
                i = body.instructions[i as usize].next;
            }
            this.state_.temps_[body.instructions[load_id as usize].result as usize].flags |=
                TF_FOLDED;
            this.state_.temps_[op.result as usize].flags |= TF_RMW;
            if ext_id != kNoId {
                this.state_.temps_[body.instructions[ext_id as usize].result as usize].flags |=
                    TF_RMW;
            }
            if trunc_id != kNoId {
                this.state_.temps_[body.instructions[trunc_id as usize].result as usize].flags |=
                    TF_RMW;
            }
            #[cfg(not(feature = "telemetry-off"))]
            {
                this.stats().folded_loads = this.stats().folded_loads.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                this.stats().folded_loads.pre_increment();
            }
            if other.kind == ValueKind::Temp {
                let x = &mut this.state_.temps_[other.index as usize];
                if x.block == b && x.flags & TF_GLOBAL == 0 && x.last < this.state_.pos_[id.usize()]
                {
                    x.last = this.state_.pos_[id.usize()];
                }
            }
            Ok(())
        }));

        Ok(())
    }

    pub fn find_high_products(&mut self) -> Result<(), Error> {
        let body = self.body();
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.high_product_,
            if self.state_.level_ >= 1 {
                self.state_.temps_.len()
            } else {
                0
            },
            0u8,
        ));
        if self.state_.level_ < 1 {
            return Ok(());
        }
        IndexSpace::with(body.instructions.len(), |insts| -> Result<(), Error> {
            let body_insts = insts.slice(&body.instructions);
            let taken = TF_GLOBAL
                | TF_ALIAS
                | TF_DEAD
                | TF_LAZY
                | TF_FOLDED
                | TF_FUSED
                | TF_TESTED
                | TF_ROTATED
                | TF_RMW;
            let only = |this: &Self, v: Value, user: u32, b: u32, uses: u32| {
                if v.kind != ValueKind::Temp || v.index < body.parameter_count {
                    return kNoId;
                }
                let def = body.temps[v.index as usize].def;
                let t = this.state_.temps_[v.index as usize];
                if def == kNoId
                    || this.state_.marks_[def as usize] & IM_DEAD != 0
                    || this.state_.inst_block_[def as usize] != b
                    || t.uses != uses
                    || t.user != user
                    || t.flags & taken != 0
                {
                    return kNoId;
                }
                def
            };
            let kinds = |this: &Self, v: Value| -> u32 {
                if v.kind == ValueKind::Integer {
                    let bits = this.literal(v);
                    let sign = if bits.low >> 63 != 0 { u64::MAX } else { 0 };
                    return (if bits.high == 0 { 1 } else { 0 })
                        | (if bits.high == sign { 2 } else { 0 });
                }
                if v.kind != ValueKind::Temp
                    || v.index < body.parameter_count
                    || body.temps[v.index as usize].def == kNoId
                {
                    return 0;
                }
                let def = body.temps[v.index as usize].def;
                let e = &body.instructions[def as usize];
                if this.state_.marks_[def as usize] & IM_DEAD != 0
                    || e.op != Opcode::Convert
                    || convert_source_type(e).kind() != TypeKind::I64
                {
                    return 0;
                }
                let op = ConvertOp(e.sub);
                if op == ConvertOp::ZExt {
                    1
                } else if op == ConvertOp::SExt {
                    2
                } else {
                    0
                }
            };
            crate::compat::cpp_try!(self.for_each_inst_idx(insts, |this, id, b| {
                let inst = &body_insts[id];
                if this.state_.marks_[id.usize()] & IM_DEAD != 0
                    || inst.op != Opcode::Convert
                    || inst.result == kNoId
                    || ConvertOp(inst.sub) != ConvertOp::Trunc
                    || inst.r#type.kind() != TypeKind::I64
                    || convert_source_type(inst).kind() != TypeKind::I128
                    || this.state_.temps_[inst.result as usize].flags & (TF_ALIAS | TF_DEAD) != 0
                {
                    return Ok::<_, Error>(());
                }
                let high = this.resolve(inst.ops[0]);
                let shift = only(this, high, id.raw(), b, 1);
                if shift == kNoId {
                    return Ok(());
                }
                let s = &body.instructions[shift as usize];
                let sop = BinaryOp(s.sub);
                let count = this.resolve(s.ops[1]);
                if s.op != Opcode::Binary
                    || (sop != BinaryOp::UShr && sop != BinaryOp::Shr)
                    || count.kind != ValueKind::Integer
                    || this.literal(count).low != 64
                    || this.literal(count).high != 0
                {
                    return Ok(());
                }
                let full = this.resolve(s.ops[0]);
                let product = only(this, full, shift, b, 1);
                if product == kNoId {
                    return Ok(());
                }
                let m = &body.instructions[product as usize];
                if m.op != Opcode::Binary || BinaryOp(m.sub) != BinaryOp::Mul {
                    return Ok(());
                }
                let x = this.resolve(m.ops[0]);
                let y = this.resolve(m.ops[1]);
                let both = kinds(this, x) & kinds(this, y);
                if both == 0 || (x.kind == ValueKind::Integer && y.kind == ValueKind::Integer) {
                    return Ok(());
                }
                this.state_.temps_[full.index as usize].flags |= TF_ROTATED;
                this.state_.temps_[high.index as usize].flags |= TF_ROTATED;
                this.state_.high_product_[inst.result as usize] = if both & 1 != 0 { 1 } else { 2 };
                let square = x == y;
                for v in [x, y] {
                    if v.kind != ValueKind::Temp {
                        continue;
                    }
                    let ext = only(this, v, product, b, if square { 2 } else { 1 });
                    if ext == kNoId {
                        continue;
                    }
                    this.state_.temps_[v.index as usize].flags |= TF_ROTATED;
                    let source = this.resolve(body.instructions[ext as usize].ops[0]);
                    if source.kind != ValueKind::Temp {
                        continue;
                    }
                    let c = &mut this.state_.temps_[source.index as usize];
                    // The truncation reads this factor after loading RAX, even
                    // when the factor has a frame home.
                    if c.block == b && c.last < this.state_.pos_[id.usize()] {
                        c.last = this.state_.pos_[id.usize()];
                    }
                }
                Ok(())
            }));
            Ok(())
        })
    }
    pub fn sunk_compare(&self, id: u32) -> bool {
        let body = self.body();
        let inst = &body.instructions[id as usize];
        if inst.result == kNoId
            || !(inst.r#type.is_integer() || inst.r#type.is_pointer())
            || inst.r#type.kind() == TypeKind::I128
        {
            return false;
        }
        if inst.op != Opcode::Compare
            && !(inst.op == Opcode::Unary && UnaryOp(inst.sub) == UnaryOp::Not)
        {
            return false;
        }
        let t = &self.state_.temps_[inst.result as usize];
        if t.flags & (TF_ALIAS | TF_GLOBAL) != 0 || t.uses != 1 || t.user == kNoId {
            return false;
        }
        let user = &body.instructions[t.user as usize];
        let myself = Value::temp(inst.result);
        (user.op == Opcode::Branch
            || (user.op == Opcode::Select
                && self.resolve(user.ops[1]) != myself
                && self.resolve(user.ops[2]) != myself))
            && self.state_.inst_block_[t.user as usize] == self.state_.inst_block_[id as usize]
            && self.state_.pos_[t.user as usize] > self.state_.pos_[id as usize] + 1
            && self.resolve(user.ops[0]) == myself
    }
    pub fn read_pos(&self, id: u32) -> i32 {
        let inst = &self.body().instructions[id as usize];
        if inst.result != kNoId {
            let t = &self.state_.temps_[inst.result as usize];
            if t.flags & (TF_FOLDED | TF_FUSED | TF_TESTED | TF_ROTATED | TF_RMW) != 0
                && t.user != kNoId
                && self.state_.inst_block_[t.user as usize] == self.state_.inst_block_[id as usize]
            {
                return self.read_pos(t.user);
            }
        }
        self.state_.pos_[id as usize]
    }
    pub fn extend_lifetimes(&mut self) {
        let s = &mut *self.state_;
        IndexSpace::with(s.temps_.len(), |temps| {
            let mut temp_info = temps.slice_mut(&mut s.temps_);
            let addrs = &s.addrs_;
            for ti in temps.iter().rev() {
                let t = temp_info[ti];
                if t.flags & TF_LAZY == 0 || t.addr == kNoId {
                    continue;
                }
                let expr = addrs[t.addr as usize];
                let parts = [
                    if expr.kind == AddrKind::Temp {
                        expr.base
                    } else {
                        kNoId
                    },
                    expr.index,
                ];
                for part in parts {
                    if let Some(pi) = temps.next_link(part) {
                        let c = &mut temp_info[pi];
                        if c.block == t.block && c.last < t.last {
                            c.last = t.last;
                        }
                    }
                }
            }
        });
    }
}
#[inline(always)]
pub(super) fn mark_wide_use<'tmp>(
    temps: IndexSpace<'tmp>,
    alias: DenseSlice<'tmp, '_, Value>,
    wide_parts: &[WordPair],
    wide: &mut DenseSliceMut<'tmp, '_, u8>,
    grown: &mut bool,
    v: Value,
    safe: bool,
) {
    if safe {
        return;
    }
    let mut mark = |value: Value| {
        if let Some(ti) = resolve_temp(temps, alias, value)
            && wide[ti] == 0
        {
            wide[ti] = 1;
            *grown = true;
        }
    };
    if let Some(pair) = wide_parts_from(alias.as_slice(), wide_parts, v) {
        mark(pair.lo);
        mark(pair.hi);
    } else {
        mark(v);
    }
}
