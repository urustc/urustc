use super::{
    asm_model_h,
    loops_cpp::locate,
    lowir_instruction_h::{Instruction, Value, kNoId},
    lowir_program_h::is_global_kind,
    lowir_types_h::{
        BinaryOp, IndexBounds, Opcode, Type, TypeKind, ValueKind, integer_bits, storage_bytes,
    },
    wasm_abi_h::memory_value,
    wasm_mir_h::{Error, Op, RelocationKind, ValueType, WasmError, block_type, value_type},
    wasm_selector_h::{Access, Place, Selector},
};

impl Selector<'_> {
    pub(super) fn place_of(&self, mut operand: Value) -> Place {
        let mut offset = 0;
        let mut promised = operand;
        let mut promised_offset = 0;
        let mut plain = false;
        for _ in 0..16 {
            if !operand.is(ValueKind::Temp) {
                break;
            }
            let id = self.body_.temps[operand.index as usize].def;
            if id == kNoId {
                break;
            }
            let def = &self.body_.instructions[id as usize];
            if def.op == Opcode::Copy
                && def.r#type.is_pointer()
                && def.ops[0].is(ValueKind::Temp)
                && self.body_.temps[def.ops[0].index as usize]
                    .r#type
                    .is_pointer()
            {
                operand = def.ops[0];
                continue;
            }
            if def.op == Opcode::Addr && def.ops[0].is(ValueKind::Slot) {
                operand = def.ops[0];
                break;
            }
            if def.op != Opcode::Index || !def.ops[1].is(ValueKind::Integer) {
                break;
            }
            let literal = &self.body_.literals[def.ops[1].index as usize];
            let scale = storage_bytes(def.r#type);
            if scale == 0 || literal.high != 0 || literal.low > u64::from(u32::MAX) / scale {
                break;
            }
            let bytes = literal.low * scale;
            if bytes > u64::from(u32::MAX) - offset {
                break;
            }
            // The upper half steps back in 32-bit memory. An access's own
            // offset does not wrap.
            if bytes > i32::MAX as u64 && !self.module_.wide_addresses() {
                break;
            }
            if def.index_bounds() != IndexBounds::InBounds && !plain {
                plain = true;
                promised = operand;
                promised_offset = offset;
            }
            offset += bytes;
            operand = def.ops[0];
        }
        let mut known = Place {
            base: Value::none(),
            local: kNoId,
            offset: 0,
        };
        let mut storage = 0;
        let i = operand.index as usize;
        if operand.is(ValueKind::Slot) {
            known = self.slot_place(operand.index);
            storage = storage_bytes(self.body_.slots[i].r#type);
        } else if operand.is(ValueKind::Temp)
            && memory_value(self.body_.temps[i].r#type)
            && self.wide_locals_[i] == kNoId
        {
            let id = self.body_.temps[i].def;
            if self.places_.slot_of[i] != kNoId {
                known = self.slot_place(self.places_.slot_of[i]);
            } else if self.objects_[i] != kNoId
                && (id == kNoId || self.body_.instructions[id as usize].op != Opcode::Phi)
            {
                known = self.frame_place(self.objects_[i]);
            } else if id == kNoId {
                known = Place {
                    base: Value::none(),
                    local: self.locals_[i],
                    offset: 0,
                };
            }
            storage = storage_bytes(self.body_.temps[i].r#type);
        } else if operand.is(ValueKind::Temp)
            && operand.index < self.body_.parameter_count
            && self.body_.temps[i].r#type.is_pointer()
        {
            storage = self.program_.parameters[self.signature_.first_parameter as usize + i]
                .metadata
                .object_bytes;
        }
        if plain && offset > storage {
            operand = promised;
            offset = promised_offset;
            known.local = kNoId;
        }
        if known.local != kNoId && offset <= (u32::MAX - known.offset).into() {
            return Place {
                base: Value::none(),
                local: known.local,
                offset: offset as u32 + known.offset,
            };
        }
        Place {
            base: operand,
            local: kNoId,
            offset: offset as u32,
        }
    }

    pub(super) fn frame_place(&self, offset: u32) -> Place {
        Place {
            base: Value::none(),
            local: self.frame_,
            offset,
        }
    }

    pub(super) fn slot_place(&self, slot: u32) -> Place {
        let local = self.slot_locals_[slot as usize];
        Place {
            base: Value::none(),
            local: if local != kNoId { local } else { self.frame_ },
            offset: self.slots_[slot as usize],
        }
    }

    pub(super) fn argument_slot(&self, source: Value) -> u32 {
        let address = locate(self.body_, source);
        if !address.root.is(ValueKind::Slot) || !address.known || address.offset != 0 {
            return kNoId;
        }
        if self.places_.argument[address.root.index as usize] != 0 {
            address.root.index
        } else {
            kNoId
        }
    }

    pub(super) fn place_base(&mut self, place: &Place) -> Result<(), Error> {
        if place.local != kNoId {
            self.out_.emit(Op::LocalGet, &[place.local.into()])?;
        } else {
            self.address(place.base)?;
        }
        Ok(())
    }

    pub(super) fn place_address(&mut self, place: &Place) -> Result<(), Error> {
        self.place_base(place)?;
        if place.offset != 0 {
            self.address_constant(place.offset.into())?;
            self.out_
                .emit(self.module_.address_op(Op::I32Add, Op::I64Add), &[])?;
        }
        Ok(())
    }

    pub(super) fn memory_address(&mut self, operand: Value) -> Result<u32, Error> {
        let place = self.place_of(operand);
        self.place_base(&place)?;
        Ok(place.offset)
    }

    fn global_element(
        &self,
        mut address: Value,
        symbol: &mut u32,
        index: &mut Value,
        scale: &mut u64,
        offset: &mut u64,
    ) -> bool {
        *offset = 0;
        *index = Value::none();
        for _ in 0..16 {
            if !address.is(ValueKind::Temp) {
                break;
            }
            let id = self.body_.temps[address.index as usize].def;
            if id == kNoId {
                return false;
            }
            let def = &self.body_.instructions[id as usize];
            if def.op == Opcode::Copy
                && def.r#type.is_pointer()
                && def.ops[0].is(ValueKind::Temp)
                && self.body_.temps[def.ops[0].index as usize]
                    .r#type
                    .is_pointer()
                || def.op == Opcode::Addr && def.ops[0].is(ValueKind::Symbol)
            {
                address = def.ops[0];
            } else if def.op == Opcode::Index
                && def.index_bounds() == IndexBounds::InBounds
                && !index.is(ValueKind::Temp)
            {
                let bytes = storage_bytes(def.r#type);
                if bytes == 0 || bytes > 65536 {
                    return false;
                }
                if def.ops[1].is(ValueKind::Integer) {
                    let literal = &self.body_.literals[def.ops[1].index as usize];
                    if index.is(ValueKind::Temp) && (literal.low != 0 || literal.high != 0) {
                        return false;
                    }
                    if literal.high != 0
                        || literal.low > (1u64 << 30) / bytes
                        || literal.low * bytes > (1u64 << 30) - *offset
                    {
                        return false;
                    }
                    *offset += literal.low * bytes;
                } else if def.ops[1].is(ValueKind::Temp)
                    && self.wide_locals_[def.ops[1].index as usize] == kNoId
                {
                    *index = def.ops[1];
                    *scale = bytes;
                    let made = self.body_.temps[index.index as usize].def;
                    let product = (made != kNoId).then(|| &self.body_.instructions[made as usize]);
                    if let Some(product) = product.filter(|product| {
                        product.op == Opcode::Binary
                            && product.r#type.kind() == TypeKind::I64
                            && product.ops[0].is(ValueKind::Temp)
                            && self.wide_locals_[product.ops[0].index as usize] == kNoId
                            && product.ops[1].is(ValueKind::Integer)
                            && self.body_.literals[product.ops[1].index as usize].high == 0
                    }) {
                        let literal = self.body_.literals[product.ops[1].index as usize].low;
                        let op = BinaryOp(product.sub);
                        let factor = if op == BinaryOp::Mul {
                            literal
                        } else if op == BinaryOp::Shl && literal <= 16 {
                            1 << literal
                        } else {
                            0
                        };
                        if factor != 0 && factor <= 65536 / bytes {
                            *index = product.ops[0];
                            *scale = bytes * factor;
                        }
                    }
                } else {
                    return false;
                }
                address = def.ops[0];
            } else {
                return false;
            }
        }
        if !address.is(ValueKind::Symbol)
            || !index.is(ValueKind::Temp)
            || !is_global_kind(self.program_.symbols[address.index as usize].kind)
        {
            return false;
        }
        *symbol = address.index;
        self.module_.relocatable || self.module_.addresses[*symbol as usize] != kNoId
    }

    pub(super) fn memory_access(&mut self, address: Value) -> Result<Access, Error> {
        let mut symbol = kNoId;
        let mut index = Value::none();
        let mut scale = 0;
        let mut offset = 0;
        if !self.global_element(address, &mut symbol, &mut index, &mut scale, &mut offset) {
            return Ok(Access {
                offset: self.memory_address(address)?,
                symbol: kNoId,
            });
        }
        self.value(index, self.address_integer())?;
        if scale & (scale - 1) == 0 {
            if scale != 1 {
                self.address_constant(scale.trailing_zeros().into())?;
                self.out_
                    .emit(self.module_.address_op(Op::I32Shl, Op::I64Shl), &[])?;
            }
        } else {
            self.address_constant(scale)?;
            self.out_
                .emit(self.module_.address_op(Op::I32Mul, Op::I64Mul), &[])?;
        }
        Ok(Access {
            offset: offset as u32,
            symbol,
        })
    }

    pub(super) fn access(&mut self, op: Op, access: &Access) -> Result<(), Error> {
        if access.symbol == kNoId {
            self.out_.emit(op, &[0, access.offset.into()])?;
            return Ok(());
        }
        let address = if self.module_.relocatable {
            0
        } else {
            self.module_.addresses[access.symbol as usize]
        };
        self.out_
            .emit(op, &[0, u64::from(address) + u64::from(access.offset)])?;
        self.out_.relocate(
            if self.module_.wide_addresses() {
                RelocationKind::MemoryAddress64
            } else {
                RelocationKind::MemoryAddress
            },
            access.symbol,
            1,
            i64::from(access.offset),
        )?;
        Ok(())
    }

    pub(super) fn instruction(&mut self, inst: &Instruction) -> Result<(), Error> {
        if self.exception_reference_ != kNoId && self.exception_instruction(inst)? {
            return Ok(());
        }
        if self.object_instruction(inst)? || self.wide_instruction(inst)? {
            return Ok(());
        }
        match inst.op {
            Opcode::Asm => {
                if self.module_.source_assembly.is_some() {
                    self.inline_assembly(inst)?;
                    return Ok(());
                }
                let assembly = self.program_.assembly.get().unwrap();
                let definition = &assembly.templates[inst.immediate as usize].base_;
                for i in 0..definition.operand_count {
                    let operand = &assembly.operands[(definition.first_operand + i) as usize];
                    if operand.base_.output == asm_model_h::kNoId {
                        continue;
                    }
                    let place = self.memory_access(
                        self.body_.operands[(inst.extra_first + operand.base_.output) as usize],
                    )?;
                    self.value(
                        self.body_.operands[(inst.extra_first + operand.base_.input) as usize],
                        operand.r#type,
                    )?;
                    self.access(self.memory_op(operand.r#type, true)?, &place)?;
                }
                return Ok(());
            }
            Opcode::Const | Opcode::Copy => {
                self.value(inst.ops[0], inst.r#type)?;
                let actual = self.operand_type(inst.ops[0], inst.r#type);
                let source = value_type(if memory_value(actual) {
                    inst.r#type
                } else {
                    actual
                })?;
                let result = value_type(inst.r#type)?;
                if inst.ops[0].is(ValueKind::Temp) && source != result {
                    let op = match (source, result) {
                        (ValueType::I32, ValueType::I64) | (ValueType::I64, ValueType::I32) => None,
                        (ValueType::I32, ValueType::F32) => Some(Op::F32ReinterpretI32),
                        (ValueType::F32, ValueType::I32) => Some(Op::I32ReinterpretF32),
                        (ValueType::I64, ValueType::F64) => Some(Op::F64ReinterpretI64),
                        (ValueType::F64, ValueType::I64) => Some(Op::I64ReinterpretF64),
                        _ => {
                            return Err(WasmError::from_literal(
                                b"invalid Wasm bit-copy representation",
                            )?
                            .into());
                        }
                    };
                    if let Some(op) = op {
                        self.out_.emit(op, &[])?;
                    }
                }
            }
            Opcode::Phi => return Ok(()),
            Opcode::Vector => return self.vector_instruction(inst),
            Opcode::AtomicLoad
            | Opcode::AtomicStore
            | Opcode::AtomicAddFetch
            | Opcode::AtomicExchange
            | Opcode::AtomicCompareExchange
            | Opcode::AtomicThreadFence
            | Opcode::AtomicSignalFence => return self.atomic_instruction(inst),
            Opcode::Addr => self.address(inst.ops[0])?,
            Opcode::Load => {
                let access = self.memory_access(inst.ops[0])?;
                let op = self.memory_op(inst.r#type, false)?;
                self.access(op, &access)?;
                let bits = integer_bits(inst.r#type.kind());
                if (bits == 8 || bits == 16)
                    && self.body_.temps[inst.result as usize].r#type == inst.r#type
                {
                    self.out_
                        .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
                    return Ok(());
                }
            }
            Opcode::Store => {
                let access = self.memory_access(inst.ops[1])?;
                self.value(inst.ops[0], inst.r#type)?;
                self.access(self.memory_op(inst.r#type, true)?, &access)?;
                return Ok(());
            }
            Opcode::Index => {
                self.address(inst.ops[0])?;
                let bytes = storage_bytes(inst.r#type);
                if inst.ops[1].is(ValueKind::Integer) {
                    let mut step = self.body_.literals[inst.ops[1].index as usize]
                        .low
                        .wrapping_mul(bytes);
                    if !self.module_.wide_addresses() {
                        step = u64::from(step as u32);
                    }
                    if step != 0 {
                        self.address_constant(step)?;
                        self.out_
                            .emit(self.module_.address_op(Op::I32Add, Op::I64Add), &[])?;
                    }
                } else {
                    self.value(inst.ops[1], self.address_integer())?;
                    if bytes != 1 {
                        self.address_constant(bytes)?;
                        self.out_
                            .emit(self.module_.address_op(Op::I32Mul, Op::I64Mul), &[])?;
                    }
                    self.out_
                        .emit(self.module_.address_op(Op::I32Add, Op::I64Add), &[])?;
                }
            }
            Opcode::Unary => self.unary(inst)?,
            Opcode::Binary | Opcode::FenvBinary => self.binary(inst)?,
            Opcode::Compare | Opcode::FenvCompare | Opcode::FenvCompareSignal => {
                self.compare(inst)?
            }
            Opcode::Convert | Opcode::FenvConvert => self.convert(inst)?,
            Opcode::Select => {
                self.value(inst.ops[1], inst.r#type)?;
                self.value(inst.ops[2], inst.r#type)?;
                self.condition(inst.ops[0])?;
                self.out_.emit(Op::Select, &[])?;
            }
            Opcode::Call => return self.call(inst, false),
            Opcode::VaStart => return self.variadic_start(inst),
            Opcode::VaArg => return self.variadic_argument(inst),
            Opcode::Jump => return self.edge(self.current_block_, inst.ops[0].index),
            Opcode::Branch => {
                if self.conditional_branch(inst)? {
                    return Ok(());
                }
                self.condition(inst.ops[0])?;
                self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
                self.nesting_ += 1;
                self.edge(self.current_block_, inst.ops[1].index)?;
                self.nesting_ -= 1;
                self.out_.emit(Op::End, &[])?;
                return self.edge(self.current_block_, inst.ops[2].index);
            }
            Opcode::Switch => {
                if self.select_switch(inst)? {
                    return Ok(());
                }
                let ty = self.operand_type(inst.ops[0], Type::scalar(TypeKind::I64));
                for i in (0..inst.extra_count).step_by(2) {
                    let at = (inst.extra_first + i) as usize;
                    self.value(inst.ops[0], ty)?;
                    self.value(self.body_.operands[at], ty)?;
                    self.out_.emit(
                        if value_type(ty)? == ValueType::I64 {
                            Op::I64Eq
                        } else {
                            Op::I32Eq
                        },
                        &[],
                    )?;
                    self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
                    self.nesting_ += 1;
                    self.edge(self.current_block_, self.body_.operands[at + 1].index)?;
                    self.nesting_ -= 1;
                    self.out_.emit(Op::End, &[])?;
                }
                return self.edge(self.current_block_, inst.ops[1].index);
            }
            Opcode::IndirectJump => return self.indirect_jump(inst),
            Opcode::Return => return self.return_value(inst),
            Opcode::Unreachable => {
                self.out_.emit(Op::Unreachable, &[])?;
                return Ok(());
            }
            Opcode::CopyObject => {
                return self.copy_bytes(
                    &self.place_of(inst.ops[1]),
                    &self.place_of(inst.ops[0]),
                    inst.immediate as u64,
                );
            }
            Opcode::ZeroInit => {
                return self.zero_bytes(&self.place_of(inst.ops[0]), inst.immediate as u64);
            }
            Opcode::StackSave => {
                self.out_.emit(Op::GlobalGet, &[0])?;
                self.out_
                    .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
            }
            Opcode::StackRestore => {
                self.value(inst.ops[0], self.program_.pointer_type())?;
                self.out_.emit(Op::GlobalSet, &[0])?;
                self.out_
                    .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
                return Ok(());
            }
            Opcode::StackAlloc => {
                self.out_.emit(Op::GlobalGet, &[0])?;
                self.out_
                    .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
                self.value(inst.ops[0], self.address_integer())?;
                self.out_
                    .emit(self.module_.address_op(Op::I32Sub, Op::I64Sub), &[])?;
                self.address_constant(0u64.wrapping_sub(16))?;
                self.out_
                    .emit(self.module_.address_op(Op::I32And, Op::I64And), &[])?;
                self.out_.emit(Op::GlobalSet, &[0])?;
                self.out_
                    .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
                self.out_.emit(Op::GlobalGet, &[0])?;
                self.out_
                    .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
            }
            Opcode::MemorySize => self.out_.emit(Op::MemorySize, &[0])?,
            Opcode::MemoryGrow => {
                self.value(inst.ops[0], self.address_integer())?;
                self.out_.emit(Op::MemoryGrow, &[0])?;
            }
            _ => {
                let mut msg = crate::compat::byte_string::ByteString::from_bytes(
                    super::lowir_types_h::spelling_Opcode(inst.op).to_bytes(),
                )?;
                msg.insert_prefix(b"unsupported operation in this Wasm profile: ")?;
                return Err(WasmError::new(&msg)?.into());
            }
        }
        self.normalize(self.body_.temps[inst.result as usize].r#type)?;
        self.out_
            .emit(Op::LocalSet, &[self.locals_[inst.result as usize].into()])?;
        Ok(())
    }
}
