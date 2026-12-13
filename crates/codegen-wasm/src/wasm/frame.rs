//! Translation of dev/src/wasm/frame.cpp.
use super::{
    ir_symbol_model_h::CAM_VARIADIC,
    lowir_instruction_h::kNoId,
    lowir_types_h::{Opcode, Type, data_alignment, storage_bytes},
    machine_frame_lifetimes_h::sequential_copy_slots,
    machine_model_h::FrameObject as Storage,
    wasm_abi_h::{Passing, memory_value},
    wasm_mir_h::{
        Error, FrameObject, Function, Op, RelocationKind, ValueType, WasmError, block_type,
        value_type,
    },
    wasm_object_places_h::plan_object_places,
    wasm_selector_h::Selector,
};
use crate::compat::{BadAlloc, vector};

const kOneTestFrame: u32 = 1 << 30;

impl Selector<'_> {
    pub(super) fn prepare_locals(&mut self) -> Result<(), Error> {
        self.plan_wide_locals()?;
        if self.boundary_.result.passing == Passing::Indirect {
            self.hidden_result_ = self.add_local(self.module_.address_type)?;
        }
        for parameter in &self.boundary_.parameters {
            if parameter.passing != Passing::Ignore {
                self.add_local(value_type(parameter.scalar)?)?;
            }
            if parameter.passing == Passing::Expand {
                self.add_local(value_type(parameter.scalar)?)?;
            }
        }
        if self.signature_.boundary.arity == CAM_VARIADIC {
            self.variadic_parameter_ = self.add_local(self.module_.address_type)?;
        }
        self.out_.parameter_count = self.out_.locals.len() as u32;
        vector::resize(&mut self.locals_, self.body_.temps.len(), kNoId)?;
        vector::resize(
            &mut self.incoming_,
            self.body_.parameter_count as usize,
            kNoId,
        )?;
        self.temp_order_.clear();
        let mut listed = Vec::new();
        vector::resize(&mut listed, self.body_.temps.len(), 0u8)?;
        let mut list = |temp: u32| -> Result<(), BadAlloc> {
            if listed[temp as usize] == 0 {
                listed[temp as usize] = 1;
                vector::push(&mut self.temp_order_, temp)?;
            }
            Ok(())
        };
        for temp in 0..self.body_.parameter_count {
            list(temp)?;
        }
        for &block in &self.body_.layout {
            let mut i = self.body_.blocks[block as usize].first;
            while i != kNoId {
                let inst = &self.body_.instructions[i as usize];
                if inst.result != kNoId {
                    list(inst.result)?;
                }
                i = inst.next;
            }
        }
        let mut next = u32::from(self.hidden_result_ != kNoId);
        for order in 0..self.temp_order_.len() {
            let i = self.temp_order_[order] as usize;
            let temp = &self.body_.temps[i];
            if i < self.body_.parameter_count as usize {
                let passing = self.boundary_.parameters[i].passing;
                if passing == Passing::Direct || passing == Passing::Indirect {
                    self.locals_[i] = next;
                    next = next.wrapping_add(1);
                    continue;
                }
                if self.wide_locals_[i] != kNoId {
                    self.wide_locals_[i] = next;
                    next = next.wrapping_add(2);
                    continue;
                }
                if passing == Passing::Coerce {
                    self.incoming_[i] = next;
                    next = next.wrapping_add(1);
                } else if passing == Passing::Expand {
                    self.incoming_[i] = next;
                    next = next.wrapping_add(2);
                }
            }
            if self.wide_locals_[i] != kNoId {
                self.wide_locals_[i] = self.add_local(ValueType::I64)?;
                self.add_local(ValueType::I64)?;
                continue;
            }
            let ty = if memory_value(temp.r#type) {
                self.module_.address_type
            } else {
                value_type(temp.r#type)?
            };
            self.locals_[i] = self.add_local(ty)?;
        }
        Ok(())
    }

    pub(super) fn frame_address(&mut self, offset: u32) -> Result<(), Error> {
        self.out_.emit(Op::LocalGet, &[self.frame_.into()])?;
        if offset != 0 {
            self.address_constant(offset.into())?;
            self.out_
                .emit(self.module_.address_op(Op::I32Add, Op::I64Add), &[])?;
        }
        Ok(())
    }

    pub(super) fn prepare_frame(&mut self) -> Result<(), Error> {
        let mut bytes = if self.nonlocal_fragments_.is_empty() {
            0u64
        } else {
            16
        };
        let mut alignment = 16u32;
        let mut outgoing = false;
        // Borrow these captures at each reservation to allow the source's
        // intervening outgoing-area resets and separate selector demands.
        let reserve = |ty: Type,
                       bytes: &mut u64,
                       alignment: &mut u32,
                       outgoing: bool,
                       out: &mut Function|
         -> Result<u32, Error> {
            let object = Storage {
                bytes: storage_bytes(ty),
                alignment: data_alignment(ty),
                identity: out.frame_objects.len() as u32,
            };
            let align = object.alignment;
            *alignment = (*alignment).max(align);
            *bytes = bytes.wrapping_add(u64::from(align - 1)) & !u64::from(align - 1);
            let offset = *bytes;
            *bytes = bytes.wrapping_add(object.bytes);
            if bytes.wrapping_add(u64::from(*alignment)) > 1024 * 1024 {
                return Err(WasmError::from_literal(
                    b"Wasm frame exceeds the configured stack reserve",
                )?
                .into());
            }
            if !outgoing {
                vector::push(
                    &mut out.frame_objects,
                    FrameObject {
                        storage: object,
                        offset: offset as u32,
                    },
                )?;
            }
            Ok(offset as u32)
        };
        vector::resize(&mut self.slots_, self.body_.slots.len(), 0)?;
        vector::assign(&mut self.slot_locals_, self.body_.slots.len(), kNoId)?;
        self.places_ = plan_object_places(
            self.program_,
            self.body_,
            self.signature_,
            self.boundary_,
            self.exceptions_
                .filter(|plan| plan.active)
                .map(|plan| plan.layout.analysis.eh_sites_.as_slice()),
        )?;
        let owners = if self.nonlocal_fragments_.is_empty() {
            sequential_copy_slots(self.program_, self.body_)?
        } else {
            Vec::new()
        };
        for (i, slot) in self.body_.slots.iter().enumerate() {
            let parameter = self.places_.parameter_of[i];
            if parameter != kNoId || i as u32 == self.places_.result {
                self.slot_locals_[i] = if i as u32 == self.places_.result {
                    self.hidden_result_
                } else {
                    self.locals_[parameter as usize]
                };
                self.slots_[i] = 0;
                continue;
            }
            let follows = !owners.is_empty()
                && owners[i] != kNoId
                && owners[i] != i as u32
                && !self.places_.shared(i as u32)
                && !self.places_.shared(owners[i]);
            self.slots_[i] = if follows {
                self.slots_[owners[i] as usize]
            } else {
                reserve(slot.r#type, &mut bytes, &mut alignment, outgoing, self.out_)?
            };
        }
        vector::resize(&mut self.objects_, self.body_.temps.len(), kNoId)?;
        for &temp in &self.temp_order_ {
            let i = temp as usize;
            let temp = &self.body_.temps[i];
            if memory_value(temp.r#type)
                && self.wide_locals_[i] == kNoId
                && self.places_.slot_of[i] == kNoId
                && !(i < self.body_.parameter_count as usize
                    && self.boundary_.parameters[i].passing == Passing::Indirect)
            {
                self.objects_[i] =
                    reserve(temp.r#type, &mut bytes, &mut alignment, outgoing, self.out_)?;
            }
        }
        let outgoing_base = bytes;
        let mut outgoing_peak = bytes;
        let reuse_calls = self.exceptions_.is_none_or(|plan| !plan.active);
        vector::resize(&mut self.call_areas_, self.body_.operands.len(), kNoId)?;
        let mut dynamic = false;
        let mut reads_stack = self.exceptions_.is_some_and(|plan| plan.active);
        for &block in &self.body_.layout {
            let mut i = self.body_.blocks[block as usize].first;
            while i != kNoId {
                let id = i as usize;
                let inst = &self.body_.instructions[id];
                i = inst.next;
                dynamic = dynamic || inst.op == Opcode::StackAlloc;
                reads_stack = reads_stack
                    || inst.op == Opcode::Call
                    || inst.op == Opcode::StackAlloc
                    || inst.op == Opcode::StackSave
                    || inst.op == Opcode::StackRestore;
                if inst.op != Opcode::Call {
                    continue;
                }
                if reuse_calls {
                    outgoing_peak = outgoing_peak.max(bytes);
                    bytes = outgoing_base;
                    outgoing = true;
                }
                let Some((index, signature)) = self.program_.indexed_call_signature(inst) else {
                    return Err(
                        WasmError::from_literal(b"Wasm call requires a typed boundary")?.into(),
                    );
                };
                let boundary = &self.module_.boundaries[index];
                for p in 0..signature.parameter_count {
                    let operand = inst.extra_first.wrapping_add(p) as usize;
                    if boundary.parameters[p as usize].passing == Passing::Indirect
                        && self.argument_slot(self.body_.operands[operand]) == kNoId
                    {
                        self.call_areas_[operand] = reserve(
                            self.program_.parameters
                                [signature.first_parameter.wrapping_add(p) as usize]
                                .r#type,
                            &mut bytes,
                            &mut alignment,
                            outgoing,
                            self.out_,
                        )?;
                    }
                }
                if signature.boundary.arity == CAM_VARIADIC
                    && inst.extra_count > signature.parameter_count
                {
                    if self.variadic_areas_.is_empty() {
                        vector::resize(
                            &mut self.variadic_areas_,
                            self.body_.instructions.len(),
                            kNoId,
                        )?;
                        vector::resize(
                            &mut self.variadic_copies_,
                            self.body_.operands.len(),
                            kNoId,
                        )?;
                    }
                    let plan = Self::variadic_plan(
                        self.program_,
                        self.body_,
                        &mut self.variadic_plans_,
                        &mut self.argument_types_,
                        inst,
                        signature,
                    )?;
                    let plan = self.variadic_plans_.at(plan);
                    for p in signature.parameter_count..inst.extra_count {
                        let argument = &plan.arguments[(p - signature.parameter_count) as usize];
                        if argument.passing.passing == Passing::Indirect {
                            self.variadic_copies_[inst.extra_first.wrapping_add(p) as usize] =
                                reserve(
                                    argument.r#type,
                                    &mut bytes,
                                    &mut alignment,
                                    outgoing,
                                    self.out_,
                                )?;
                        }
                    }
                    for p in signature.parameter_count..inst.extra_count {
                        let argument = &plan.arguments[(p - signature.parameter_count) as usize];
                        if argument.passing.passing == Passing::Ignore {
                            continue;
                        }
                        let storage = argument.storage;
                        let first = self.variadic_areas_[id] == kNoId;
                        let offset = reserve(
                            if first {
                                Type::object(storage.bytes(), plan.alignment_log)
                            } else {
                                storage
                            },
                            &mut bytes,
                            &mut alignment,
                            outgoing,
                            self.out_,
                        )?;
                        self.call_areas_[inst.extra_first.wrapping_add(p) as usize] = offset;
                        if first {
                            self.variadic_areas_[id] = offset;
                        }
                    }
                }
            }
        }
        if reuse_calls && outgoing {
            bytes = outgoing_peak.max(bytes);
            if bytes > outgoing_base {
                let identity = self.out_.frame_objects.len() as u32;
                vector::push(
                    &mut self.out_.frame_objects,
                    FrameObject {
                        storage: Storage {
                            bytes: bytes - outgoing_base,
                            alignment: 1,
                            identity,
                        },
                        offset: outgoing_base as u32,
                    },
                )?;
            }
        }
        self.out_.frame_bytes = (bytes.wrapping_add(15) & !15u64) as u32;
        if self.out_.frame_bytes == 0 && !dynamic {
            self.reserve_objects()?;
            return Ok(());
        }
        self.saved_stack_ = self.add_local(self.module_.address_type)?;
        self.frame_ = self.add_local(self.module_.address_type)?;
        self.keeps_stack_ = !reads_stack;
        self.reserve_stack_frame(alignment)
    }

    fn reserve_stack_frame(&mut self, alignment: u32) -> Result<(), Error> {
        self.out_.emit(Op::GlobalGet, &[0])?;
        self.out_
            .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
        self.out_.emit(Op::LocalTee, &[self.saved_stack_.into()])?;
        if self.module_.wide_addresses() {
            self.address_constant(self.out_.frame_bytes.into())?;
            self.out_.emit(Op::I64Sub, &[])?;
            if alignment > 16 {
                self.address_constant(0u64.wrapping_sub(alignment.into()))?;
                self.out_.emit(Op::I64And, &[])?;
            }
        } else if alignment <= 16 && self.out_.frame_bytes < kOneTestFrame {
            self.out_
                .emit(Op::I32Const, &[self.module_.stack_floor.into()])?;
            self.out_.relocate(
                RelocationKind::MemoryAddressSigned,
                self.module_.stack_low_symbol,
                0,
                0,
            )?;
            self.out_.emit(Op::I32Sub, &[])?;
            self.out_
                .emit(Op::I32Const, &[self.out_.frame_bytes.into()])?;
            self.out_.emit(Op::I32LtS, &[])?;
            self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
            self.out_.emit(Op::Unreachable, &[])?;
            self.out_.emit(Op::End, &[])?;
            self.out_.emit(Op::LocalGet, &[self.saved_stack_.into()])?;
            self.out_
                .emit(Op::I32Const, &[self.out_.frame_bytes.into()])?;
            self.out_.emit(Op::I32Sub, &[])?;
        } else {
            self.out_
                .emit(Op::I32Const, &[self.out_.frame_bytes.into()])?;
            self.out_.emit(Op::I32Sub, &[])?;
            if alignment > 16 {
                self.out_
                    .emit(Op::I32Const, &[(-(alignment as i64)) as u64])?;
                self.out_.emit(Op::I32And, &[])?;
            }
            self.out_.emit(Op::LocalTee, &[self.frame_.into()])?;
            self.out_
                .emit(Op::I32Const, &[self.module_.stack_floor.into()])?;
            self.out_.relocate(
                RelocationKind::MemoryAddressSigned,
                self.module_.stack_low_symbol,
                0,
                0,
            )?;
            self.out_.emit(Op::I32LtU, &[])?;
            self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
            self.out_.emit(Op::Unreachable, &[])?;
            self.out_.emit(Op::End, &[])?;
            self.out_.emit(Op::LocalGet, &[self.frame_.into()])?;
            self.out_.emit(Op::LocalGet, &[self.saved_stack_.into()])?;
            self.out_.emit(Op::I32GtU, &[])?;
            self.out_.emit(Op::If, &[block_type(ValueType::Void)])?;
            self.out_.emit(Op::Unreachable, &[])?;
            self.out_.emit(Op::End, &[])?;
            self.out_.emit(Op::LocalGet, &[self.frame_.into()])?;
        }
        if self.keeps_stack_ {
            self.out_.emit(Op::LocalSet, &[self.frame_.into()])?;
        } else {
            self.out_.emit(Op::LocalTee, &[self.frame_.into()])?;
            self.out_.emit(Op::GlobalSet, &[0])?;
            self.out_
                .relocate(RelocationKind::GlobalIndex, self.module_.stack_symbol, 0, 0)?;
        }
        self.reserve_objects()
    }

    pub(super) fn reserve_objects(&mut self) -> Result<(), Error> {
        for order in 0..self.temp_order_.len() {
            let i = self.temp_order_[order] as usize;
            if self.places_.slot_of[i] != kNoId {
                self.place_address(&self.slot_place(self.places_.slot_of[i]))?;
                self.out_.emit(Op::LocalSet, &[self.locals_[i].into()])?;
                continue;
            }
            if self.objects_[i] == kNoId {
                continue;
            }
            self.frame_address(self.objects_[i])?;
            self.out_.emit(Op::LocalSet, &[self.locals_[i].into()])?;
            if i < self.incoming_.len() && self.incoming_[i] != kNoId {
                self.out_.emit(Op::LocalGet, &[self.locals_[i].into()])?;
                self.out_.emit(Op::LocalGet, &[self.incoming_[i].into()])?;
                self.out_.emit(
                    self.memory_op(self.boundary_.parameters[i].scalar, true)?,
                    &[0, 0],
                )?;
                if self.boundary_.parameters[i].passing == Passing::Expand {
                    self.out_.emit(Op::LocalGet, &[self.locals_[i].into()])?;
                    self.out_
                        .emit(Op::LocalGet, &[self.incoming_[i].wrapping_add(1).into()])?;
                    self.out_.emit(Op::I64Store, &[0, 8])?;
                }
            }
        }
        Ok(())
    }
}
