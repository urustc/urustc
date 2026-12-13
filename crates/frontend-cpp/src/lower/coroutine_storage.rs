#![forbid(unsafe_code)]
//! Translation of dev/src/lower/coroutine_storage.cpp.
use super::{
    coroutine_frame_h::{CoroutineFrameLayout, FrameParameter},
    coroutine_records_h::CoroutineFacts,
    function_ir_h::{
        Cfg, build_cfg, for_each_detached_operand_edit, for_each_operand_const,
        map_instruction_blocks,
    },
    function_lowering_cpp::EmissionFailure,
    function_lowering_h::BodyBuilderSlot,
    function_records_h::FunctionEntity,
    ir_symbol_model_h::{IPK_ARRAY_ELEMENT, PPM_DIRECT},
    lowir_builder_cpp::make_instruction,
    lowir_builder_h::OwnedBodyBuilder,
    lowir_instruction_h::*,
    lowir_program_h::{FunctionBody, Program},
    lowir_types_h::{Opcode, Type, TypeKind, ValueKind, data_alignment, storage_bytes},
    optimizer_cpp::materialize_storage_arguments,
    program_lowering_h::{LoweringError, ProgramHandle, UnitLowering},
    semantic_graph_h::BindingKind,
    semantic_types_h::{Type as SemanticType, TypeKind as SemanticTypeKind},
    target_model_h::default_new_alignment,
    value_reads_cpp::materialize_slot_read,
};
use crate::compat::{node::Must as _, vector};

fn AlignFrameOffset(offset: u64, alignment: u64) -> u64 {
    offset.wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1)
}

impl<'u> CoroutineFrameLayout<'u> {
    #[inline(never)]
    pub(super) fn new(
        lowering: &UnitLowering<'_, '_, 'u>,
        function: Option<&'u FunctionEntity>,
        facts: &'u CoroutineFacts,
        location: u32,
    ) -> Result<Self, EmissionFailure> {
        let word = u64::from(lowering.program_.pointer_type().pointer_bytes());
        let limit_ = if word == 4 {
            i32::MAX as u64
        } else {
            i64::MAX as u64
        };
        let mut frame = Self {
            resume: 0,
            destroy: 0,
            promise: 0,
            raw_allocation: 0,
            state: 0,
            initial_resumed: 0,
            parameters: Vec::new(),
            location_: location,
            limit_,
            end_: 0,
            alignment_: 1,
        };
        frame.resume = frame.reserve(word, word)?;
        frame.destroy = frame.reserve(word, word)?;
        let ty = facts.promise.get().must().base.r#type.get().must();
        // The pinned host evaluates the alignment argument first.
        let alignment = lowering.alignment_of(ty, location)?;
        let size = lowering.size_of(ty, location)?;
        frame.promise = frame.reserve(size, alignment)?;
        frame.raw_allocation = frame.reserve(word, word)?;
        let state_type = Type::scalar(TypeKind::U32);
        frame.state = frame.reserve(
            storage_bytes(state_type),
            u64::from(data_alignment(state_type)),
        )?;
        if lowering.exceptions() {
            frame.initial_resumed = frame.reserve(1, 1)?;
        }
        if let Some(object) = facts.object.handle() {
            let offset = frame.reserve(word, word)?;
            vector::push(
                &mut frame.parameters,
                FrameParameter {
                    entity: object.upcast(),
                    r#type: object.get().base.r#type.get().must(),
                    offset,
                },
            )?;
        }
        let mut binding = function.must().scope.get().must().bindings.get();
        while let Some(current) = binding {
            if current.kind == BindingKind::Parameter {
                let mut ty = current.r#type.get().must();
                if ty.kind == SemanticTypeKind::Array || ty.kind == SemanticTypeKind::Function {
                    ty = lowering.unit_graph().types.adjusted_parameter(ty)?;
                }
                let offset = frame.reserve_type(lowering, ty)?;
                vector::push(
                    &mut frame.parameters,
                    FrameParameter {
                        entity: current.entity.handle().must(),
                        r#type: ty,
                        offset,
                    },
                )?;
            }
            binding = current.next.get();
        }
        Ok(frame)
    }

    fn reserve_type(
        &mut self,
        lowering: &UnitLowering<'_, '_, 'u>,
        ty: &'u SemanticType,
    ) -> Result<u64, EmissionFailure> {
        if ty.is_reference() {
            let word = u64::from(lowering.program_.pointer_type().pointer_bytes());
            return self.reserve(word, word);
        }
        let alignment = lowering.alignment_of(ty, self.location_)?;
        let size = lowering.size_of(ty, self.location_)?;
        self.reserve(size, alignment)
    }

    #[inline(never)]
    pub(super) fn reserve(&mut self, size: u64, alignment: u64) -> Result<u64, EmissionFailure> {
        if alignment > self.limit_
            || self.end_ > self.limit_.wrapping_sub(alignment.wrapping_sub(1))
        {
            let failure = LoweringError::new(
                self.location_,
                c"coroutine frame alignment exceeds PTRDIFF_MAX",
            )?;
            return Err(failure.into());
        }
        let offset = AlignFrameOffset(self.end_, alignment);
        if size > self.limit_.wrapping_sub(offset) {
            let failure =
                LoweringError::new(self.location_, c"coroutine frame size exceeds PTRDIFF_MAX")?;
            return Err(failure.into());
        }
        self.end_ = offset.wrapping_add(size);
        self.alignment_ = self.alignment_.max(alignment);
        Ok(offset)
    }

    pub(super) fn allocation_bytes(
        &self,
        lowering: &UnitLowering<'_, '_, 'u>,
    ) -> Result<u64, EmissionFailure> {
        let extra = if self.over_aligned(lowering) {
            self.alignment_ - 1
        } else {
            0
        };
        if extra > self.limit_ - self.end_ {
            let failure = LoweringError::new(
                self.location_,
                c"coroutine frame allocation exceeds PTRDIFF_MAX",
            )?;
            return Err(failure.into());
        }
        Ok(self.end_ + extra)
    }

    pub(super) fn over_aligned(&self, lowering: &UnitLowering<'_, '_, 'u>) -> bool {
        self.alignment_ > u64::from(default_new_alignment(lowering.program_.target()))
    }
}

struct CoroutineSpills<'a, 'u> {
    spills_: Vec<Value>,
    slots_: Vec<Value>,
    edge_insertion_: Vec<InstId>,
    entry_end_: InstId,
    frame_: &'a mut CoroutineFrameLayout<'u>,
    builder_: &'a mut OwnedBodyBuilder,
    program_: &'a Program,
}

impl<'a, 'u> CoroutineSpills<'a, 'u> {
    fn new(
        program: &'a Program,
        builder: &'a mut OwnedBodyBuilder,
        frame: &'a mut CoroutineFrameLayout<'u>,
    ) -> Self {
        Self {
            program_: program,
            builder_: builder,
            frame_: frame,
            entry_end_: kNoId,
            edge_insertion_: Vec::new(),
            slots_: Vec::new(),
            spills_: Vec::new(),
        }
    }

    fn collect_spills(&self, spill: &mut [u8]) -> Result<(), EmissionFailure> {
        let body = self.builder_.body_ref();
        let mut cfg = Cfg::default();
        build_cfg(self.program_, body, &mut cfg)?;
        let mut blocks = Vec::new();
        map_instruction_blocks(body, &mut blocks)?;
        let mut mark = |usage, value: Value| {
            if !value.is(ValueKind::Temp) || value.index < body.parameter_count {
                return;
            }
            let definition_index = body.temps[value.index as usize].def;
            let definition = if definition_index != kNoId {
                blocks[definition_index as usize]
            } else {
                kNoId
            };
            if definition != usage
                && cfg.reachable(usage)
                && (definition == kNoId
                    || !cfg.reachable(definition)
                    || !cfg.dominates(definition, usage))
            {
                spill[value.index as usize] = 1;
            }
        };
        for &block in &body.layout {
            let mut i = body.blocks[block as usize].first;
            while i != kNoId {
                let inst = &body.instructions[i as usize];
                if inst.op == Opcode::StackAlloc {
                    return Err(LoweringError::new(
                        self.frame_.location(),
                        c"dynamic stack allocation in a suspending coroutine",
                    )?
                    .into());
                }
                if inst.op == Opcode::Phi {
                    for j in (0..inst.extra_count).step_by(2) {
                        let at = inst.extra_first.wrapping_add(j) as usize;
                        mark(body.operands[at].index, body.operands[at + 1]);
                    }
                } else {
                    for_each_operand_const(body, inst, |value| {
                        mark(block, *value);
                        Ok::<_, EmissionFailure>(())
                    })?;
                }
                i = inst.next;
            }
        }
        Ok(())
    }

    fn reserve(&mut self, ty: Type) -> Result<Value, EmissionFailure> {
        let offset = self
            .frame_
            .reserve(storage_bytes(ty), u64::from(data_alignment(ty)))?;
        let mut index = make_instruction(Opcode::Index, Type::scalar(TypeKind::I8));
        index.sub = IPK_ARRAY_ELEMENT.0;
        index.ops[0] = Value::temp(self.builder_.parameter(0));
        index.ops[1] = self.builder_.integer(offset as i64)?;
        let entry = self.builder_.body_ref().layout[0];
        self.entry_end_ = self.builder_.insert_after(entry, self.entry_end_, index)?;
        let address = self.builder_.add_temp(0)?;
        let pointer = self.builder_.body_ref().pointer_type();
        self.builder_.bind(address, pointer, self.entry_end_);
        Ok(Value::temp(address))
    }

    fn relocate_call_arguments(
        &mut self,
        call: &Instruction,
        block: BlockId,
        previous: &mut InstId,
    ) -> Result<(), EmissionFailure> {
        let Some(signature) = self.program_.call_signature(call) else {
            return Ok(());
        };
        let first = signature.first_parameter as usize;
        let written = signature.parameter_count.min(call.extra_count);
        for i in 0..written {
            let at = call.extra_first.wrapping_add(i) as usize;
            let argument = self.builder_.body_ref().operands[at];
            let parameter = &self.program_.parameters[first + i as usize];
            if !argument.is(ValueKind::Slot)
                || !parameter.r#type.is_object()
                || parameter.metadata.pass != PPM_DIRECT
            {
                continue;
            }
            let loaded = materialize_slot_read(
                self.builder_.body_mut(),
                block,
                previous,
                self.slots_[argument.index as usize],
                parameter.r#type,
                call.location,
            )?;
            self.builder_.body_mut().operands[at] = loaded;
        }
        Ok(())
    }

    /// Demand the replacement after any reload has been inserted. The
    /// caller holds no reference to the operand slot during body growth.
    fn relocated_operand(
        body: &mut FunctionBody,
        slots: &[Value],
        spills: &[Value],
        instruction: InstId,
        block: BlockId,
        previous: &mut InstId,
        current: Value,
    ) -> Result<Option<Value>, EmissionFailure> {
        if current.is(ValueKind::Slot) {
            return Ok(Some(slots[current.index as usize]));
        }
        if !current.is(ValueKind::Temp)
            || current.index as usize >= spills.len()
            || spills[current.index as usize].is(ValueKind::None)
        {
            return Ok(None);
        }
        let ty = body.temps[current.index as usize].r#type;
        let location = body.instructions[instruction as usize].location;
        Ok(Some(materialize_slot_read(
            body,
            block,
            previous,
            spills[current.index as usize],
            ty,
            location,
        )?))
    }

    fn relocate_phi(&mut self, inst: &Instruction) -> Result<(), EmissionFailure> {
        let body = self.builder_.body_mut();
        for j in (0..inst.extra_count).step_by(2) {
            let at = inst.extra_first.wrapping_add(j) as usize;
            let from = body.operands[at].index;
            let last = body.blocks[from as usize].last;
            let current = body.operands[at + 1];
            if let Some(value) = Self::relocated_operand(
                body,
                &self.slots_,
                &self.spills_,
                last,
                from,
                &mut self.edge_insertion_[from as usize],
                current,
            )? {
                body.operands[at + 1] = value;
            }
        }
        Ok(())
    }

    fn store_spill(
        &mut self,
        block: BlockId,
        previous: InstId,
        temp: TempId,
    ) -> Result<InstId, EmissionFailure> {
        if temp == kNoId || self.spills_[temp as usize].is(ValueKind::None) {
            return Ok(previous);
        }
        let (ty, location) = {
            let body = self.builder_.body_ref();
            let source = body.temps[temp as usize];
            (
                source.r#type,
                body.instructions[source.def as usize].location,
            )
        };
        let mut store = make_instruction(Opcode::Store, ty);
        store.ops[0] = Value::temp(temp);
        store.ops[1] = self.spills_[temp as usize];
        store.location = location;
        Ok(self.builder_.insert_after(block, previous, store)?)
    }

    fn relocate(
        &mut self,
        block: BlockId,
        original_instructions: u32,
    ) -> Result<(), EmissionFailure> {
        let mut previous = kNoId;
        let mut phis = Vec::new();
        let mut id = self.builder_.body_ref().blocks[block as usize].first;
        while id != kNoId {
            let mut inst = self.builder_.body_ref().instructions[id as usize];
            let next = inst.next;
            if id >= original_instructions {
                previous = id;
                id = next;
                continue;
            }
            if inst.op == Opcode::Phi {
                self.relocate_phi(&inst)?;
                vector::push(&mut phis, inst.result)?;
                previous = id;
                id = next;
                continue;
            }
            for &phi in &phis {
                previous = self.store_spill(block, previous, phi)?;
            }
            phis.clear();
            if inst.op == Opcode::Addr && inst.ops[0].is(ValueKind::Slot) {
                inst.op = Opcode::Copy;
            }
            if inst.op == Opcode::Call {
                self.relocate_call_arguments(&inst, block, &mut previous)?;
            }
            for_each_detached_operand_edit(self.builder_.body_mut(), &mut inst, |body, value| {
                Self::relocated_operand(
                    body,
                    &self.slots_,
                    &self.spills_,
                    id,
                    block,
                    &mut previous,
                    value,
                )
            })?;
            {
                let body = self.builder_.body_mut();
                inst.next = body.instructions[id as usize].next;
                body.instructions[id as usize] = inst;
            }
            previous = self.store_spill(block, id, inst.result)?;
            id = next;
        }
        Ok(())
    }

    fn run(&mut self) -> Result<(), EmissionFailure> {
        materialize_storage_arguments(self.program_, self.builder_.body_mut())?;
        let mut spill = Vec::new();
        let temps_len = self.builder_.body_ref().temps.len();
        vector::resize(&mut spill, temps_len, 0)?;
        self.collect_spills(&mut spill)?;
        let original_instructions = self.builder_.body_ref().instructions.len() as u32;
        let slots_len = self.builder_.body_ref().slots.len();
        for i in 0..slots_len {
            let ty = self.builder_.body_ref().slots[i].r#type;
            let address = self.reserve(ty)?;
            vector::push(&mut self.slots_, address)?;
        }
        vector::resize(&mut self.spills_, spill.len(), Value::none())?;
        let parameter_count = self.builder_.body_ref().parameter_count as usize;
        for (i, &spilled) in spill.iter().enumerate().skip(parameter_count) {
            if spilled != 0 {
                let ty = self.builder_.body_ref().temps[i].r#type;
                self.spills_[i] = self.reserve(ty)?;
            }
        }

        let blocks_len = self.builder_.body_ref().blocks.len();
        vector::resize(&mut self.edge_insertion_, blocks_len, kNoId)?;
        {
            let body = self.builder_.body_ref();
            for &block in &body.layout {
                let block_body = body.blocks[block as usize];
                let mut i = block_body.first;
                while i != block_body.last && i != kNoId {
                    self.edge_insertion_[block as usize] = i;
                    i = body.instructions[i as usize].next;
                }
            }
        }
        let layout_len = self.builder_.body_ref().layout.len();
        for i in 0..layout_len {
            let block = self.builder_.body_ref().layout[i];
            self.relocate(block, original_instructions)?;
        }
        self.builder_.body_mut().slots.clear();
        Ok(())
    }
}

pub(super) fn relocate_coroutine_storage(
    program: &ProgramHandle<'_>,
    builder: &BodyBuilderSlot,
    frame: &mut CoroutineFrameLayout<'_>,
) -> Result<(), EmissionFailure> {
    program.with_program(|program| {
        builder.with_builder_mut(|builder| CoroutineSpills::new(program, builder, frame).run())
    })
}
