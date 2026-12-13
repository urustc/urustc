//! Translation of dev/src/wasm/selector.cpp.
use super::{
    lowir_instruction_h::{BlockId, Literal, SymbolId, Value, kNoId},
    lowir_literals_h::integer_as_float,
    lowir_program_h::{Program, is_function_kind},
    lowir_types_h::{ExceptionAbi, Opcode, Type, TypeKind, ValueKind, integer_bits, is_unsigned},
    wasm_abi_h::memory_value,
    wasm_exceptions_h::ExceptionPlan,
    wasm_mir_h::{
        Error, Function, Op, RelocationKind, ValueType, WasmError, block_type, value_type,
    },
    wasm_module_h::Module,
    wasm_selector_h::Selector,
};
use crate::compat::{BadAlloc, byte_string::ByteString, vector};

impl<'a> Selector<'a> {
    pub fn new(
        program: &'a Program,
        module: &'a Module<'a>,
        symbol: SymbolId,
        output: &'a mut Function,
        exceptions: Option<&'a ExceptionPlan>,
        minimize_size: bool,
    ) -> Self {
        let definition = &program.functions[program.symbols[symbol as usize].detail as usize];
        let body = definition.body.get().unwrap();
        Self {
            program_: program,
            module_: module,
            body_: body,
            signature_: &program.signatures[definition.signature as usize],
            boundary_: &module.boundaries[definition.signature as usize],
            out_: output,
            exceptions_: exceptions,
            minimize_size_: minimize_size,
            exception_pointer_: kNoId,
            exception_high_: kNoId,
            exception_reference_: kNoId,
            exception_filter_: kNoId,
            exception_selector_: kNoId,
            exception_stack_: kNoId,
            variadic_parameter_: kNoId,
            hidden_result_: kNoId,
            frame_: kNoId,
            saved_stack_: kNoId,
            keeps_stack_: false,
            jump_result_: kNoId,
            jump_payload_: kNoId,
            jump_environment_: kNoId,
            jump_reference_: kNoId,
            wide_low_: kNoId,
            wide_high_: kNoId,
            current_inst_: kNoId,
            pc_: kNoId,
            pc_cases_: Vec::new(),
            nesting_: 0,
            dispatch_depth_: 0,
            current_block_: 0,
            region_locals_: Vec::new(),
            dispatch_labels_: Vec::new(),
            labels_: Vec::new(),
            leaving_work_: Vec::new(),
            leaving_seen_: Vec::new(),
            leaving_: Default::default(),
            carried_reads_: Vec::new(),
            escaped_: Vec::new(),
            loop_last_: Vec::new(),
            loop_first_: Vec::new(),
            position_: Vec::new(),
            phi_inputs_: Default::default(),
            control_: Default::default(),
            nonlocal_sites_: Vec::new(),
            nonlocal_fragments_: Vec::new(),
            variadic_plans_: Default::default(),
            argument_types_: Vec::new(),
            variadic_copies_: Vec::new(),
            variadic_areas_: Vec::new(),
            call_areas_: Vec::new(),
            incoming_: Vec::new(),
            temp_order_: Vec::new(),
            objects_: Vec::new(),
            wide_locals_: Vec::new(),
            locals_: Vec::new(),
            places_: Default::default(),
            slot_locals_: Vec::new(),
            slots_: Vec::new(),
            exception_contexts_: Vec::new(),
        }
    }

    pub(super) fn add_local(&mut self, ty: ValueType) -> Result<u32, BadAlloc> {
        let id = self.out_.locals.len() as u32;
        vector::push(&mut self.out_.locals, ty)?;
        Ok(id)
    }

    pub(super) fn operand_type(&self, operand: Value, fallback: Type) -> Type {
        if operand.is(ValueKind::Symbol) {
            return self.program_.pointer_type();
        }
        if operand.is(ValueKind::Slot) {
            return self.body_.slots[operand.index as usize].r#type;
        }
        if operand.is(ValueKind::Temp) {
            self.body_.temps[operand.index as usize].r#type
        } else {
            fallback
        }
    }

    pub(super) fn address_integer(&self) -> Type {
        Type::scalar(if self.module_.wide_addresses() {
            TypeKind::I64
        } else {
            TypeKind::U32
        })
    }

    pub(super) fn address_constant(&mut self, bits: u64) -> Result<(), Error> {
        self.constant(Literal { low: bits, high: 0 }, self.address_integer())
    }

    pub(super) fn constant(&mut self, bits: Literal, ty: Type) -> Result<(), Error> {
        match value_type(ty)? {
            ValueType::V128 => self.vector_constant(bits)?,
            ValueType::I32 => self
                .out_
                .emit(Op::I32Const, &[bits.low as i32 as i64 as u64])?,
            ValueType::I64 => self.out_.emit(Op::I64Const, &[bits.low])?,
            ValueType::F32 => self.out_.emit(Op::F32Const, &[bits.low])?,
            ValueType::F64 => self.out_.emit(Op::F64Const, &[bits.low])?,
            _ => return Err(WasmError::from_literal(b"unsupported Wasm scalar literal")?.into()),
        }
        Ok(())
    }

    pub(super) fn value(&mut self, operand: Value, ty: Type) -> Result<(), Error> {
        if ty.is_object() {
            return self.address(operand);
        }
        let index = operand.index as usize;
        match operand.kind {
            ValueKind::Temp => {
                if self.wide_locals_[index] != kNoId {
                    self.out_
                        .emit(Op::LocalGet, &[self.wide_locals_[index].into()])?;
                    if value_type(ty)? == ValueType::I32 {
                        self.out_.emit(Op::I32WrapI64, &[])?;
                    }
                    return Ok(());
                }
                self.out_
                    .emit(Op::LocalGet, &[self.locals_[index].into()])?;
                let actual = self.body_.temps[index].r#type;
                if memory_value(actual) {
                    if !ty.is_pointer() || actual.kind() == TypeKind::I128 {
                        self.out_.emit(self.memory_op(ty, false)?, &[0, 0])?;
                    }
                    return Ok(());
                }
                let from = value_type(actual)?;
                let to = value_type(ty)?;
                if from == ValueType::I32 && to == ValueType::I64 {
                    self.out_.emit(
                        if actual.is_pointer() || is_unsigned(actual.kind()) {
                            Op::I64ExtendI32U
                        } else {
                            Op::I64ExtendI32S
                        },
                        &[],
                    )?;
                } else if from == ValueType::I64 && to == ValueType::I32 {
                    self.out_.emit(Op::I32WrapI64, &[])?;
                }
            }
            ValueKind::Integer => {
                let mut literal = if ty.is_float() {
                    integer_as_float(ty.kind(), &self.body_.literals[index], false)?
                } else {
                    self.body_.literals[index]
                };
                let bits = integer_bits(ty.kind());
                if bits != 0 && bits < 32 {
                    let mask = (1u64 << bits) - 1;
                    let negative = (bits == 8 || bits == 16)
                        && !is_unsigned(ty.kind())
                        && (literal.low >> (bits - 1)) & 1 != 0;
                    literal.low = if negative {
                        literal.low | !mask
                    } else {
                        literal.low & mask
                    };
                }
                self.constant(literal, ty)?;
            }
            ValueKind::Float => self.constant(self.body_.literals[index], ty)?,
            ValueKind::Slot => {
                let place = self.slot_place(operand.index);
                self.place_base(&place)?;
                self.out_
                    .emit(self.memory_op(ty, false)?, &[0, place.offset.into()])?;
            }
            ValueKind::Symbol => {
                let function = is_function_kind(self.program_.symbols[index].kind);
                let mut address = if function {
                    self.module_.function_indices[index]
                } else {
                    self.module_.addresses[index]
                };
                if address == kNoId && !self.module_.relocatable {
                    let name = self
                        .program_
                        .spelling_cstr(self.program_.symbols[index].name);
                    let mut message = ByteString::from_bytes(name.to_bytes())?;
                    message.insert_prefix(b"undefined Wasm symbol: ")?;
                    return Err(WasmError::new(&message)?.into());
                }
                if self.module_.relocatable {
                    address = if function { address.wrapping_add(1) } else { 0 };
                } else if function {
                    address = address.wrapping_add(1);
                }
                self.address_constant(address.into())?;
                let relocation = match (self.module_.wide_addresses(), function) {
                    (true, true) => RelocationKind::TableIndex64,
                    (true, false) => RelocationKind::MemoryAddressSigned64,
                    (false, true) => RelocationKind::TableIndex,
                    (false, false) => RelocationKind::MemoryAddressSigned,
                };
                self.out_.relocate(relocation, operand.index, 0, 0)?;
            }
            _ => return Err(WasmError::from_literal(b"invalid Wasm value operand")?.into()),
        }
        Ok(())
    }

    pub(super) fn address(&mut self, operand: Value) -> Result<(), Error> {
        if operand.is(ValueKind::Temp) && self.wide_locals_[operand.index as usize] != kNoId {
            return Err(WasmError::from_literal(
                b"Wasm wide local requires explicit memory materialization",
            )?
            .into());
        }
        if operand.is(ValueKind::Temp)
            && memory_value(self.body_.temps[operand.index as usize].r#type)
        {
            self.out_
                .emit(Op::LocalGet, &[self.locals_[operand.index as usize].into()])?;
            return Ok(());
        }
        if !operand.is(ValueKind::Slot) {
            return self.value(operand, self.program_.pointer_type());
        }
        self.place_address(&self.slot_place(operand.index))
    }

    pub(super) fn normalize(&mut self, ty: Type) -> Result<(), Error> {
        match ty.kind() {
            TypeKind::I8 => self.out_.emit(Op::I32Extend8S, &[])?,
            TypeKind::I16 => self.out_.emit(Op::I32Extend16S, &[])?,
            TypeKind::I1 | TypeKind::U8 | TypeKind::U16 => {
                self.out_
                    .emit(Op::I32Const, &[(1u64 << integer_bits(ty.kind())) - 1])?;
                self.out_.emit(Op::I32And, &[])?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn condition(&mut self, operand: Value) -> Result<(), Error> {
        let ty = self.operand_type(operand, Type::scalar(TypeKind::I64));
        if ty.kind() == TypeKind::I128 {
            self.wide_part(operand, 0)?;
            self.wide_part(operand, 1)?;
            self.out_.emit(Op::I64Or, &[])?;
            self.out_.emit(Op::I64Eqz, &[])?;
            self.out_.emit(Op::I32Eqz, &[])?;
            return Ok(());
        }
        self.value(operand, ty)?;
        if value_type(ty)? == ValueType::I64 {
            self.out_.emit(Op::I64Eqz, &[])?;
            self.out_.emit(Op::I32Eqz, &[])?;
        }
        Ok(())
    }

    pub(super) fn memory_op(&self, ty: Type, store: bool) -> Result<Op, Error> {
        let (write, load) = match ty.kind() {
            TypeKind::I1 | TypeKind::U8 => (Op::I32Store8, Op::I32Load8U),
            TypeKind::I8 => (Op::I32Store8, Op::I32Load8S),
            TypeKind::U16 => (Op::I32Store16, Op::I32Load16U),
            TypeKind::I16 => (Op::I32Store16, Op::I32Load16S),
            TypeKind::I32 | TypeKind::U32 => (Op::I32Store, Op::I32Load),
            TypeKind::Ptr => {
                if ty.pointer_bytes() == 8 {
                    (Op::I64Store, Op::I64Load)
                } else {
                    (Op::I32Store, Op::I32Load)
                }
            }
            TypeKind::I64 => (Op::I64Store, Op::I64Load),
            TypeKind::F32 => (Op::F32Store, Op::F32Load),
            TypeKind::F64 => (Op::F64Store, Op::F64Load),
            TypeKind::V128 => (Op::V128Store, Op::V128Load),
            _ => {
                return Err(
                    WasmError::from_literal(b"Wasm memory value requires legalization")?.into(),
                );
            }
        };
        Ok(if store { write } else { load })
    }

    pub(super) fn restore_stack(&mut self) -> Result<(), Error> {
        if self.saved_stack_ != kNoId && !self.keeps_stack_ {
            self.out_.emit(Op::LocalGet, &[self.saved_stack_.into()])?;
            self.out_.emit(Op::GlobalSet, &[0])?;
            self.out_
                .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
        }
        Ok(())
    }

    pub fn run(&mut self) -> Result<(), Error> {
        self.phi_inputs_.reset(self.body_.instructions.len())?;
        self.prepare_locals()?;
        if let Some(exceptions) = self.exceptions_.filter(|plan| plan.active) {
            let cxx = self.module_.exception_abi == ExceptionAbi::Cxx;
            self.exception_pointer_ =
                self.add_local(if cxx { ValueType::I32 } else { ValueType::I64 })?;
            if !cxx {
                self.exception_high_ = self.add_local(ValueType::I64)?;
            }
            self.exception_reference_ = self.add_local(ValueType::ExnRef)?;
            self.exception_filter_ = self.add_local(ValueType::I32)?;
            self.exception_selector_ = self.add_local(ValueType::I32)?;
            self.exception_stack_ = self.add_local(ValueType::I32)?;
            for _ in &exceptions.layout.tables.landings {
                let local = self.add_local(ValueType::ExnRef)?;
                vector::push(&mut self.exception_contexts_, local)?;
                self.add_local(if cxx { ValueType::I32 } else { ValueType::I64 })?;
                self.add_local(ValueType::I32)?;
                self.add_local(ValueType::I32)?;
                if !cxx {
                    self.add_local(ValueType::I64)?;
                }
            }
        }
        self.plan_nonlocal_jumps()?;
        self.prepare_frame()?;
        let last = self.body_.instructions
            [self.body_.blocks[self.body_.layout[0] as usize].last as usize]
            .op;
        if !self.nonlocal_fragments_.is_empty() {
            self.nonlocal_dispatch()?;
        } else if self.exceptions_.is_none_or(|plan| !plan.active)
            && self.body_.layout.len() == 1
            && matches!(last, Opcode::Return | Opcode::Unreachable)
        {
            self.simple()?;
        } else if !self.structured()? {
            self.dispatch()?;
        }
        self.out_.emit(Op::End, &[])?;
        Ok(())
    }

    fn simple(&mut self) -> Result<(), Error> {
        self.block(self.body_.layout[0])
    }

    pub(super) fn number_pc_cases(&mut self) -> Result<(), BadAlloc> {
        vector::assign(&mut self.pc_cases_, self.body_.blocks.len(), kNoId)?;
        for (k, &block) in self.body_.layout.iter().enumerate() {
            self.pc_cases_[block as usize] = k as u32;
        }
        Ok(())
    }

    fn dispatch(&mut self) -> Result<(), Error> {
        self.number_pc_cases()?;
        self.pc_ = self.add_local(ValueType::I32)?;
        self.out_.emit(Op::I32Const, &[0])?;
        self.out_.emit(Op::LocalSet, &[self.pc_.into()])?;
        self.out_.emit(Op::Loop, &[block_type(ValueType::Void)])?;
        let mut blocks = Vec::new();
        for &id in &self.body_.layout {
            if self.exceptions_.is_some_and(|plan| {
                plan.active
                    && plan.layout.analysis.live_sites()
                        [plan.layout.layout_of[id as usize] as usize]
                        == 0
            }) {
                continue;
            }
            vector::push(&mut blocks, id)?;
        }
        let count = blocks.len() as u32;
        let mut depths = Vec::new();
        vector::resize(&mut depths, self.body_.layout.len() + 1, count)?;
        for (i, &block) in blocks.iter().enumerate() {
            depths[self.pc_cases_[block as usize] as usize] = i as u32;
        }
        for _ in 0..=count {
            self.out_.emit(Op::Block, &[block_type(ValueType::Void)])?;
        }
        self.nesting_ = count + 2;
        self.out_.emit(Op::LocalGet, &[self.pc_.into()])?;
        self.out_.emit(Op::BrTable, &[])?;
        for &depth in &depths {
            vector::push(&mut self.out_.operands, depth.into())?;
        }
        self.out_.instructions.last_mut().unwrap().operands.count = depths.len() as u32;
        // Keep both vectors alive through the dispatch tail. The depth table
        // is released before the block list on return and on failure.
        for &id in &blocks {
            self.out_.emit(Op::End, &[])?;
            self.nesting_ -= 1;
            self.block(id)?;
        }
        self.out_.emit(Op::End, &[])?;
        self.out_.emit(Op::Unreachable, &[])?;
        self.out_.emit(Op::End, &[])?;
        self.out_.emit(Op::Unreachable, &[])?;
        self.nesting_ = 0;
        Ok(())
    }

    pub(super) fn block(&mut self, id: BlockId) -> Result<(), Error> {
        self.current_block_ = id;
        let group_calls = self.minimize_size_ && self.exceptions_.is_some_and(|plan| plan.active);
        let mut i = self.body_.blocks[id as usize].first;
        while i != kNoId {
            if group_calls && self.body_.instructions[i as usize].op == Opcode::Call {
                let next = self.grouped_exception_calls(i)?;
                if next != i {
                    i = next;
                    continue;
                }
            }
            self.current_inst_ = i;
            let inst = &self.body_.instructions[i as usize];
            self.out_.location = inst.location;
            self.instruction(inst)?;
            i = inst.next;
        }
        Ok(())
    }

    pub(super) fn phi_copies(&mut self, from: BlockId, to: BlockId) -> Result<(), Error> {
        let mut destinations = Vec::new();
        let mut i = self.body_.blocks[to as usize].first;
        while i != kNoId {
            let phi = &self.body_.instructions[i as usize];
            if phi.op != Opcode::Phi {
                break;
            }
            let incoming = self.phi_inputs_.incoming(self.body_, i, from)?;
            if phi.r#type.kind() == TypeKind::I128 {
                self.wide_part(incoming, 0)?;
                self.wide_part(incoming, 1)?;
            } else {
                self.value(incoming, phi.r#type)?;
            }
            vector::push(&mut destinations, phi.result)?;
            i = phi.next;
        }
        // All readers precede every write, including cycles and overlapping moves.
        for &temp in destinations.iter().rev() {
            if self.body_.temps[temp as usize].r#type.kind() == TypeKind::I128 {
                self.store_wide(Value::temp(temp))?;
            } else {
                self.out_
                    .emit(Op::LocalSet, &[self.locals_[temp as usize].into()])?;
            }
        }
        Ok(())
    }

    pub(super) fn edge(&mut self, from: BlockId, to: BlockId) -> Result<(), Error> {
        if let Some(plan) = self.exceptions_.filter(|plan| plan.active) {
            let selector = plan.layout.entry_selectors[to as usize];
            if selector != 0 {
                self.out_.emit(Op::I32Const, &[selector as u64])?;
                self.out_
                    .emit(Op::LocalGet, &[self.exception_selector_.into()])?;
                self.out_
                    .emit(Op::LocalGet, &[self.exception_selector_.into()])?;
                self.out_.emit(Op::I32Eqz, &[])?;
                self.out_.emit(Op::Select, &[])?;
                self.out_
                    .emit(Op::LocalSet, &[self.exception_selector_.into()])?;
            }
        }
        self.phi_copies(from, to)?;
        if self.pc_ == kNoId {
            // A natural loop inside a dispatch case keeps its direct backedge.
            if self.branch_label(to)? {
                return Ok(());
            }
            let region = if self.control_.dispatch_region.is_empty() {
                kNoId
            } else {
                self.control_.dispatch_region[to as usize]
            };
            if region != kNoId {
                self.out_.emit(
                    Op::I32Const,
                    &[self.control_.dispatch_case[to as usize].into()],
                )?;
                self.out_
                    .emit(Op::LocalSet, &[self.region_locals_[region as usize].into()])?;
                for label in self.dispatch_labels_.iter().rev() {
                    if label.target == region {
                        self.out_
                            .emit(Op::Br, &[(self.nesting_ - 1 - label.depth).into()])?;
                        return Ok(());
                    }
                }
                if self.branch_label(self.control_.block_count + region - 1)? {
                    return Ok(());
                }
            }
            return Err(WasmError::from_literal(
                b"Wasm structured branch has no active destination",
            )?
            .into());
        }
        self.out_
            .emit(Op::I32Const, &[self.pc_cases_[to as usize].into()])?;
        self.out_.emit(Op::LocalSet, &[self.pc_.into()])?;
        self.out_.emit(Op::Br, &[(self.nesting_ - 1).into()])?;
        Ok(())
    }
}
