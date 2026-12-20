use super::*;

struct NarrowOperands<'t, 's, 'b> {
    temps: IndexSpace<'t>,
    body_temps: DenseSlice<'t, 'b, super::super::lowir_program_h::Temp>,
    alias_d: DenseSlice<'t, 's, Value>,
    narrow_from_d: &'s DenseSliceMut<'t, 'b, u64>,
}
impl NarrowOperands<'_, '_, '_> {
    #[inline]
    fn bits(&self, value: Value, safe: bool) -> u64 {
        let Self {
            temps,
            body_temps,
            alias_d,
            narrow_from_d,
        } = *self;
        let Some(ri) = resolve_temp(temps, alias_d, value) else {
            return 0;
        };
        let bits = narrow_from_d[ri];
        if bits == 0 {
            return 0;
        }
        if !safe
            || !(value.kind == ValueKind::Temp
                && body_temps[temps.expect(value.index)].r#type.kind()
                    == body_temps[ri].r#type.kind())
        {
            bits
        } else {
            0
        }
    }

    #[inline(never)]
    fn fallback(
        &self,
        program: &Program,
        body: &FunctionBody,
        wide_parts: &[super::super::selector_facts_h::WordPair],
        inst: &Instruction,
        safe: bool,
    ) -> u64 {
        let mut bits = 0u64;
        let Ok(()) = visit_resolved_operands(
            program,
            body,
            self.alias_d.as_slice(),
            wide_parts,
            inst,
            |value, _| {
                bits |= self.bits(value, safe);
                Ok::<_, std::convert::Infallible>(())
            },
        );
        bits
    }
}

impl<'q> Selecting<'q> {
    pub fn narrow_params_observed(
        &mut self,
        mut observed: Option<&mut Vec<u8>>,
    ) -> Result<(), EmitError> {
        let program = self.program();
        let body = self.body();
        let params = body.parameter_count;
        {
            let output = observed
                .as_deref_mut()
                .unwrap_or(&mut self.state_.narrow_observed_);
            crate::compat::cpp_try!(vector::assign(output, params as usize, 0));
        }
        crate::compat::cpp_try!(vector::assign(
            &mut self.state_.narrow_from_,
            body.temps.len(),
            0,
        ));
        IndexSpace::with3(
            body.instructions.len(),
            body.temps.len(),
            body.blocks.len(),
            |insts, temps, body_blks| -> Result<(), EmitError> {
                let body_insts = insts.slice(&body.instructions);
                let body_temps = temps.slice(&body.temps);
                let body_blocks = body_blks.slice(&body.blocks);
                let mut narrow_from_buf = std::mem::take(&mut self.state_.narrow_from_);
                let mut observed_mask = 0u64;
                {
                    let mut narrow_from_d = temps.slice_mut(&mut narrow_from_buf);
                    let output = observed
                        .as_deref_mut()
                        .unwrap_or(&mut self.state_.narrow_observed_);
                    let param_temps = &body.temps[..params as usize];
                    for (p, temp) in param_temps.iter().enumerate() {
                        if narrow_integer(temp.r#type.kind()) {
                            if p < 64 {
                                narrow_from_d[temps.expect(p as u32)] = 1u64 << p;
                            } else {
                                output[p] = 1;
                            }
                        }
                    }
                }
                let walk_res: Result<(), EmitError> = (|| {
                    let mut narrow_from_d = temps.slice_mut(&mut narrow_from_buf);
                    let mut grown = true;
                    while grown {
                        grown = false;
                        let mut block_idx = 0usize;
                        let mut cur_inst = kNoId;
                        let mut cur_b = 0u32;
                        loop {
                            let mut need_loop_depths = false;
                            {
                                let s = &*self.state_;
                                let marks_d = insts.slice(&s.marks_);
                                let temp_info = temps.slice(&s.temps_);
                                let alias_d = temps.slice(&s.alias_);
                                let low_read_d = (s.low_read_.len() >= temps.len())
                                    .then(|| temps.slice(&s.low_read_));
                                let wide_parts = &s.wide_parts_;
                                let level = s.level_;
                                let ra_depth = &s.ra_depth_;
                                let loop_facts_ready = s.loop_facts_ready_;
                                let blocks = &s.blocks_;
                                let low_read_of = |res: u32| -> bool {
                                    low_read_d.is_some_and(|lr| {
                                        temps.get(res).is_some_and(|ti| lr[ti] != 0)
                                    })
                                };
                                'scan: loop {
                                    while let Some(id) = insts.next_link(cur_inst) {
                                        let inst = &body_insts[id];
                                        if marks_d[id] & IM_DEAD != 0 {
                                            cur_inst = inst.next;
                                            continue;
                                        }
                                        if inst.op == Opcode::Switch
                                            && level >= 1
                                            && !loop_facts_ready
                                        {
                                            need_loop_depths = true;
                                            break 'scan;
                                        }
                                        cur_inst = inst.next;
                                        let operands = NarrowOperands {
                                            temps,
                                            body_temps,
                                            alias_d,
                                            narrow_from_d: &narrow_from_d,
                                        };
                                        if inst.op == Opcode::Phi {
                                            if inst.extra_count > 1 {
                                                let lr = low_read_of(inst.result);
                                                let start = inst.extra_first as usize;
                                                let extra = &body.operands
                                                    [start..start + inst.extra_count as usize];
                                                for &v in extra[1..].iter().step_by(2) {
                                                    observed_mask |= operands.bits(v, lr);
                                                }
                                            }
                                            continue;
                                        }
                                        let op = inst.sub;
                                        let mut safe = false;
                                        match inst.op {
                                            Opcode::Compare => {
                                                let bytes = if inst.r#type.is_integer() {
                                                    register_bytes(inst.r#type.kind())
                                                } else {
                                                    8
                                                };
                                                for &v in &inst.ops[..2] {
                                                    let Some(ri) = resolve_temp(temps, alias_d, v)
                                                    else {
                                                        continue;
                                                    };
                                                    let bits = narrow_from_d[ri];
                                                    if bits == 0 {
                                                        continue;
                                                    }
                                                    let same_and_wide = v.kind == ValueKind::Temp
                                                        && {
                                                            let vk = body_temps
                                                                [temps.expect(v.index)]
                                                            .r#type
                                                            .kind();
                                                            vk == body_temps[ri].r#type.kind()
                                                                && register_bytes(vk) >= bytes
                                                        };
                                                    if !same_and_wide {
                                                        observed_mask |= bits;
                                                    }
                                                }
                                                continue;
                                            }
                                            Opcode::Binary => {
                                                safe = (level >= 1
                                                    && inst.r#type.kind() == TypeKind::U32
                                                    && (op == BinaryOp::And.0
                                                        || op == BinaryOp::Or.0
                                                        || op == BinaryOp::Xor.0))
                                                    || ((op == BinaryOp::Add.0
                                                        || op == BinaryOp::Sub.0
                                                        || op == BinaryOp::Mul.0)
                                                        && (level < 1
                                                            || inst.flags
                                                                & super::super::lowir_model_h::IF_NO_WRAP.0
                                                                == 0
                                                            || low_read_of(inst.result)))
                                                    || (op == BinaryOp::And.0
                                                        && self.small_mask(inst));
                                                if (op == BinaryOp::Div.0
                                                    || op == BinaryOp::Mod.0
                                                    || op == BinaryOp::UDiv.0
                                                    || op == BinaryOp::UMod.0)
                                                    && self.word_divide_hardware(inst)
                                                {
                                                    let mut divisor = 0;
                                                    safe = self.divide_form(inst, &mut divisor)
                                                        == DivideForm::Hardware;
                                                }
                                                if op == BinaryOp::Shl.0
                                                    || op == BinaryOp::Shr.0
                                                    || op == BinaryOp::UShr.0
                                                {
                                                    let lhs_safe = self.word_shift(inst)
                                                        || (op == BinaryOp::Shl.0
                                                            && (level < 1
                                                                || inst.flags
                                                                    & super::super::lowir_model_h::IF_NO_WRAP.0
                                                                    == 0
                                                                || low_read_of(inst.result)));
                                                    observed_mask |=
                                                        operands.bits(inst.ops[0], lhs_safe);
                                                    observed_mask |=
                                                        operands.bits(inst.ops[1], true);
                                                    continue;
                                                }
                                                if !safe
                                                    && (op == BinaryOp::And.0
                                                        || op == BinaryOp::Or.0
                                                        || op == BinaryOp::Xor.0)
                                                    && narrow_integer(inst.r#type.kind())
                                                    && let Some(res) = temps.next_link(inst.result)
                                                {
                                                    let prev = narrow_from_d[res];
                                                    let mut bits = prev;
                                                    for &v in &inst.ops[..2] {
                                                        let Some(ri) =
                                                            resolve_temp(temps, alias_d, v)
                                                        else {
                                                            continue;
                                                        };
                                                        let rbits = narrow_from_d[ri];
                                                        if rbits == 0 {
                                                            continue;
                                                        }
                                                        if v.kind == ValueKind::Temp
                                                            && body_temps[temps.expect(v.index)]
                                                                .r#type
                                                                .kind()
                                                                == body_temps[ri].r#type.kind()
                                                        {
                                                            bits |= rbits;
                                                        } else {
                                                            observed_mask |= rbits;
                                                        }
                                                    }
                                                    grown = grown || bits != prev;
                                                    narrow_from_d[res] = bits;
                                                    continue;
                                                }
                                            }
                                            Opcode::Unary => {
                                                safe = op == UnaryOp::CountTrailingZeros.0
                                                    || op == UnaryOp::CountLeadingZeros.0
                                                    || op == UnaryOp::CountOnes.0
                                                    || op == UnaryOp::Neg.0
                                                    || (op == UnaryOp::BitNot.0
                                                        && low_read_of(inst.result));
                                            }
                                            Opcode::Select => {
                                                let lr = low_read_of(inst.result);
                                                observed_mask |=
                                                    operands.bits(inst.ops[0], level >= 1);
                                                observed_mask |= operands.bits(inst.ops[1], lr);
                                                observed_mask |= operands.bits(inst.ops[2], lr);
                                                continue;
                                            }
                                            Opcode::Convert => {
                                                if let Some(res) = temps.next_link(inst.result)
                                                    && temp_info[res].flags & TF_ALIAS != 0
                                                {
                                                    continue;
                                                }
                                                safe = op == ConvertOp::Trunc.0;
                                            }
                                            Opcode::Branch => {
                                                safe = level >= 1;
                                            }
                                            Opcode::Switch => {
                                                if level >= 1
                                                    && ra_depth
                                                        .get(cur_b as usize)
                                                        .is_some_and(|&d| d == 0)
                                                    && let Some(ri) =
                                                        resolve_temp(temps, alias_d, inst.ops[0])
                                                    && ri.raw() < params
                                                    && body_temps[ri].r#type.kind() != TypeKind::I1
                                                {
                                                    continue;
                                                }
                                            }
                                            Opcode::Store => {
                                                observed_mask |= operands.bits(inst.ops[0], true);
                                                observed_mask |= operands.bits(inst.ops[1], false);
                                                continue;
                                            }
                                            Opcode::Return => {
                                                safe = inst.ops[0].kind == ValueKind::Temp
                                                    && inst.r#type.is_integer()
                                                    && register_bytes(
                                                        body_temps[temps.expect(inst.ops[0].index)]
                                                            .r#type
                                                            .kind(),
                                                    ) == register_bytes(inst.r#type.kind());
                                            }
                                            Opcode::Call => {
                                                observed_mask |= operands.bits(inst.ops[0], false);
                                                if inst.extra_count != 0 {
                                                    let start = inst.extra_first as usize;
                                                    for &v in &body.operands
                                                        [start..start + inst.extra_count as usize]
                                                    {
                                                        observed_mask |= operands.bits(v, true);
                                                    }
                                                }
                                                continue;
                                            }
                                            _ => {}
                                        }
                                        observed_mask |= operands
                                            .fallback(program, body, wide_parts, inst, safe);
                                    }
                                    let mut found = false;
                                    for (offset, block) in blocks[block_idx..].iter().enumerate() {
                                        if block.reachable {
                                            cur_b = (block_idx + offset) as u32;
                                            block_idx += offset + 1;
                                            cur_inst =
                                                body_blocks[body_blks.expect(block.id)].first;
                                            found = true;
                                            break;
                                        }
                                    }
                                    if !found {
                                        block_idx = blocks.len();
                                        break 'scan;
                                    }
                                }
                            }
                            if !need_loop_depths {
                                break;
                            }
                            crate::compat::cpp_try!(self.loop_depths());
                        }
                    }
                    Ok(())
                })();
                self.state_.narrow_from_ = narrow_from_buf;
                if observed_mask != 0 {
                    let output = observed.unwrap_or(&mut self.state_.narrow_observed_);
                    mark_narrow_bits(output, observed_mask);
                }
                walk_res
            },
        )
    }
    pub fn fold_entry_extensions(&mut self, first: usize) {
        {
            let insts = &mut self.out().insts;
            for z in first..insts.len() {
                let ext = insts[z];
                if (ext.opcode() != Op::Zext && ext.opcode() != Op::Sext)
                    || ext.nops != 1
                    || ext.ops[0].kind != OperandKind::Reg
                {
                    continue;
                }
                let r = ext.ops[0].reg;
                let mut reader = insts.len();
                let mut readers = 0u32;
                for (i, inst_entry) in insts.iter().enumerate().skip(z + 1) {
                    let inst = *inst_entry;
                    let mut reads = false;
                    let mut writes = false;
                    for k in 0..inst.nops as usize {
                        let op = inst.ops[k];
                        if op.kind == OperandKind::Mem && (op.reg == r || op.index == r) {
                            reads = true;
                        } else if op.kind == OperandKind::Reg && op.reg == r {
                            let destination = k == 0
                                && inst.opcode() != Op::Store
                                && inst.opcode() != Op::Cmp
                                && inst.opcode() != Op::Test;
                            let pure_write = destination
                                && (inst.opcode() == Op::Mov
                                    || inst.opcode() == Op::Load
                                    || inst.opcode() == Op::Lea);
                            writes = writes || destination;
                            reads = reads || !pure_write;
                        }
                    }
                    if reads {
                        readers += 1;
                        reader = i;
                    }
                    if writes || readers > 1 {
                        break;
                    }
                }
                if readers != 1 {
                    continue;
                }
                let copy = insts[reader];
                if copy.opcode() != Op::Mov
                    || copy.nops != 2
                    || copy.ops[0].kind != OperandKind::Reg
                    || copy.ops[0].reg >= 16
                    || copy.ops[1].kind != OperandKind::Reg
                    || copy.ops[1].reg != r
                {
                    continue;
                }
                insts[reader].op = ext.opcode();
                insts[reader].r#type = ext.r#type;
                insts[z].op = Op::Nop;
                insts[z].nops = 0;
            }
        }
    }
    pub fn emit_entry(&mut self) -> Result<(), EmitError> {
        {
            let body = self.body();
            let signature = self.signature();
            // parameters_of(signature)[p], read as an index of the program's
            // parameter vector.
            let parameters = &self.program().parameters;
            let first = signature.first_parameter as usize;
            self.emit_entry_layout()?;
            if self.output().variadic && !self.state_.i386_ {
                crate::compat::cpp_try!(self.save_variadic_registers());
            }
            if self.state_.eh_model_ == EhModel::Host {
                crate::compat::cpp_try!(self.narrow_params_observed(None));
            }
            let normalized = self.output().insts.len();
            let mut incoming = 0u32;
            for p in 0..body.parameter_count as usize {
                let arg = self.state_.entry_layout_.args[p];
                if self.state_.temps_[p].uses != 0
                    && arg.part_count == 1
                    && self.state_.entry_layout_.parts[arg.first_part as usize].reg != kNoReg
                {
                    incoming |=
                        1u32 << self.state_.entry_layout_.parts[arg.first_part as usize].reg;
                    if self.state_.eh_model_ == EhModel::Host
                        && self.state_.temps_[p].cls == VClass::Gpr
                        && !parameters[first + p].r#type.is_object()
                        && narrow_integer(parameters[first + p].r#type.kind())
                        && self.state_.narrow_observed_[p] != 0
                    {
                        crate::compat::cpp_try!(self.normalize(
                            self.state_.entry_layout_.parts[arg.first_part as usize].reg,
                            parameters[first + p].r#type.kind(),
                        ));
                    }
                }
            }
            for p in 0..body
                .parameter_count
                .min(self.state_.incoming_words_.len() as u32) as usize
            {
                let pair = self.state_.incoming_words_[p];
                if pair.lo.kind == ValueKind::None && pair.hi.kind == ValueKind::None {
                    continue;
                }
                let arg = self.state_.entry_layout_.args[p];
                for k in 0..arg.part_count {
                    let reg = self.state_.entry_layout_.parts
                        [arg.first_part.wrapping_add(k) as usize]
                        .reg;
                    if reg != kNoReg {
                        incoming |= 1u32 << reg;
                    }
                }
            }
            for p in 0..body.parameter_count as usize {
                let t = self.state_.temps_[p];
                let arg = self.state_.entry_layout_.args[p];
                if t.uses == 0
                    || arg.part_count != 1
                    || t.greg != kNoReg
                    || !(t.cls == VClass::Gpr || (t.cls == VClass::Xmm && self.state_.level_ >= 1))
                {
                    continue;
                }
                let reg = self.state_.entry_layout_.parts[arg.first_part as usize].reg;
                if reg != kNoReg
                    && t.forbid & (1u32 << reg) == 0
                    && (self.state_.pinned_ | self.state_.occupied_) & (1u32 << reg) == 0
                    && t.last >= 0
                {
                    {
                        let tried = self.bind(p as u32, reg);
                        crate::compat::cpp_try!(tried)
                    };
                }
            }
            crate::compat::cpp_try!(self.bind_incoming_words());
            self.state_.moves_.clear();
            for p in 0..body.parameter_count as usize {
                let t = self.state_.temps_[p];
                let arg = self.state_.entry_layout_.args[p];
                crate::compat::cpp_try!(self.stage_incoming_words(p as u32, incoming));
                if t.uses == 0 {
                    continue;
                }
                let ty = parameters[first + p].r#type;
                if arg.part_count == 0 && arg.cls == ArgClass::None {
                    crate::compat::cpp_try!(self.home_of(p as u32));
                    continue;
                }
                if arg.part_count == 0
                    || self.state_.entry_layout_.parts[arg.first_part as usize].reg == kNoReg
                {
                    let at = (2 * self.stack_word() as i32).wrapping_add(
                        self.state_.entry_layout_.parts[arg.first_part as usize].stack,
                    );
                    if t.greg != kNoReg {
                        let load = Move {
                            dst: Operand::make_reg(t.greg),
                            src: Operand::make_frame(at),
                            r#type: move_type(ty),
                            ..Move::default()
                        };
                        crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, load,));
                        self.state_.temps_[p].home = at;
                    } else if t.cls == VClass::Gpr {
                        if !self.state_.i386_
                            && self.state_.level_ >= 3
                            && arg.part_count == 1
                            && !ty.is_object()
                            && ty.kind() != TypeKind::I128
                            && self.state_.temps_[p].home == 0
                        {
                            self.state_.temps_[p].home = at;
                            self.state_.temps_[p].flags |= TF_HOMED;
                            let name =
                                super::super::lowir_program_h::own_name_temp(&self.body().temps[p]);
                            crate::compat::cpp_try!(self.add_binding(
                                BindingKind::ParamSlot,
                                name,
                                at,
                                ty,
                            ));
                            continue;
                        }
                        let home = crate::compat::cpp_try!(self.home_of(p as u32));
                        let scratch = if self.state_.i386_ {
                            self.state_.select_scratch_
                        } else {
                            RAX
                        };
                        crate::compat::cpp_try!(self.emit2(
                            Op::Load,
                            move_type(ty),
                            Operand::make_reg(scratch),
                            Operand::make_frame(at),
                        ));
                        crate::compat::cpp_try!(self.emit2(
                            Op::Store,
                            move_type(ty),
                            self.frame_home_operand(home, 0),
                            Operand::make_reg(scratch),
                        ));
                        self.state_.temps_[p].flags |= TF_HOMED;
                        continue;
                    }
                    self.state_.temps_[p].home = at;
                    continue;
                }
                let mut m = Move::default();
                let reg = self.state_.entry_layout_.parts[arg.first_part as usize].reg;
                m.r#type = if is_xmm(reg) {
                    ty.kind()
                } else {
                    move_type(ty)
                };
                m.src = Operand::make_reg(reg);
                if t.cls == VClass::Memory {
                    let home = crate::compat::cpp_try!(self.home_of(p as u32));
                    for k in 0..arg.part_count {
                        let part = self.state_.entry_layout_.parts[(arg.first_part + k) as usize];
                        m.dst = self.frame_home_operand(home, i64::from(part.offset as i32));
                        if part.size > 16 {
                            crate::compat::cpp_try!(
                                self.assembly_transfer(part.reg, m.dst, true, part.size)
                            );
                            continue;
                        }
                        m.src = Operand::make_reg(part.reg);
                        m.r#type = part_type(&part);
                        crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, m));
                    }
                    continue;
                }
                if t.greg != kNoReg {
                    m.dst = Operand::make_reg(t.greg);
                } else if t.flags & TF_GLOBAL != 0 {
                    let home = crate::compat::cpp_try!(self.home_of(p as u32));
                    m.dst = self.frame_home_operand(home, 0);
                } else if t.cls == VClass::Xmm && self.state_.level_ == 0 {
                    let home = crate::compat::cpp_try!(self.home_of(p as u32));
                    m.dst = self.frame_home_operand(home, 0);
                    self.state_.temps_[p].flags |= TF_HOMED;
                } else if t.reg == reg {
                    continue;
                } else {
                    let target = self.allocate(p as u32, incoming, kNoReg, kNoReg);
                    if target != kNoReg {
                        {
                            let tried = self.bind(p as u32, target);
                            crate::compat::cpp_try!(tried)
                        };
                        m.dst = Operand::make_reg(target);
                    } else {
                        let home = crate::compat::cpp_try!(self.home_of(p as u32));
                        m.dst = self.frame_home_operand(home, 0);
                        self.state_.temps_[p].flags |= TF_HOMED;
                    }
                }
                crate::compat::cpp_try!(vector::push(&mut self.state_.moves_, m));
            }
            crate::compat::cpp_try!(self.parallel_moves(None));
            if self.state_.level_ >= 1 {
                self.fold_entry_extensions(normalized);
            }
            Ok(())
        }
    }
    fn emit_entry_layout(&mut self) -> Result<(), EmitError> {
        let body = self.body();
        let signature = self.signature();
        // parameters_of(signature)[p], read as an index of the program's
        // parameter vector.
        let parameters = &self.program().parameters;
        let first = signature.first_parameter as usize;

        self.out().variadic = signature.boundary.arity == CAM_VARIADIC;
        self.out().return_type = signature.result;
        for p in 0..body.parameter_count as usize {
            let defaults = AbiParam::default();
            let mut param = AbiParam {
                name: parameters[first + p].name,
                r#type: parameters[first + p].r#type,
                first_part: self.output().parts.len() as u32,
                ..defaults
            };
            let arg = self.state_.entry_layout_.args[p];
            param.part_count = arg.part_count;
            for k in 0..arg.part_count {
                let part = self.state_.entry_layout_.parts[(arg.first_part + k) as usize];
                let abi = AbiPart {
                    reg: part.reg,
                    stack: if part.reg == kNoReg {
                        (2 * self.stack_word() as i32).wrapping_add(part.stack)
                    } else {
                        0
                    },
                    r#type: if arg.part_count > 1 || parameters[first + p].r#type.is_object() {
                        part_type(&part)
                    } else {
                        parameters[first + p].r#type.kind()
                    },
                };
                crate::compat::cpp_try!(vector::push(&mut self.out().parts, abi,));
            }
            crate::compat::cpp_try!(vector::push(&mut self.out().params, param,));
        }
        if self.state_.entry_layout_.sret {
            self.state_.sret_home_ = crate::compat::cpp_try!(self.frame_alloc(8, 8));
            crate::compat::cpp_try!(self.emit2(
                Op::Store,
                TypeKind::Ptr,
                Operand::make_frame(self.state_.sret_home_),
                Operand::make_reg(RDI),
            ));
        }
        if self.output().variadic {
            self.state_.named_stack_ = self.state_.entry_layout_.stack_bytes;
        }

        Ok(())
    }

    fn save_variadic_registers(&mut self) -> Result<(), EmitError> {
        let save_bytes = if self.state_.sse2_ { 176 } else { 48 };
        let save_align = if self.state_.sse2_ { 4 } else { 3 };
        self.state_.va_save_area_ =
            crate::compat::cpp_try!(self.frame_alloc(save_bytes, 1 << save_align));
        let binding = FrameBinding {
            kind: BindingKind::Temp,
            name: 0,
            label: Some(crate::compat::byte_string::StaticCStr::new(
                c"va-register-save",
            )),
            offset: self.state_.va_save_area_,
            r#type: Type::object(save_bytes, save_align),
        };
        crate::compat::cpp_try!(vector::push(&mut self.out().bindings, binding,));
        for (k, arg_register) in kArgGprs.iter().enumerate() {
            crate::compat::cpp_try!(self.emit2(
                Op::Store,
                TypeKind::I64,
                Operand::make_frame(self.state_.va_save_area_.wrapping_add(8 * k as i32)),
                Operand::make_reg(*arg_register),
            ));
        }
        if self.state_.sse2_ {
            for k in 0..8 {
                crate::compat::cpp_try!(self.emit2(
                    Op::FMov,
                    TypeKind::I128,
                    Operand::make_frame(self.state_.va_save_area_.wrapping_add(48 + 16 * k),),
                    Operand::make_reg(XMM0 + k as Reg),
                ));
            }
        }
        self.state_.named_gprs_ = self.state_.entry_layout_.gprs;
        self.state_.named_xmms_ = if self.state_.sse2_ {
            self.state_.entry_layout_.xmms
        } else {
            8
        };

        Ok(())
    }
}
