//! Translation of dispatch_lowering.cpp: table stores and virtual call/destructor consumers.
#![forbid(unsafe_code)]

use super::entity_records_h::ClassEntity;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{FunctionLowering, Place, RValue};
use super::function_records_h::{FunctionEntity, UsesFunctionBody, pattern_view};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{SignatureId, TempId, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{ComparePredicate, Opcode, Type, TypeKind};
use super::member_pointer_representation_cpp::AbiWordType;
use super::program_lowering_h::EntryVariant;
use super::target_model_h::cxx_abi;
use super::vtable_records_h::{VirtualBaseCount, VtableSegment};
use crate::compat::node::Must as _;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn speculative_call(
        &self,
        result: Type,
        callee: Value,
        target: Value,
        base: usize,
        signature: SignatureId,
    ) -> Result<TempId, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let value = result.kind() != TypeKind::Void;
        let mut merged: Place = crate::compat::zeroed::zeroed();
        if value {
            merged.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Call, result)
            ));
        }
        let direct = crate::compat::cpp_try!(self.new_block(BlockKind::Plain));
        let other = crate::compat::cpp_try!(self.new_block(BlockKind::Plain));
        let done = crate::compat::cpp_try!(self.new_block(BlockKind::Plain));
        let have = RValue {
            value: callee,
            r#type: pointer,
        };
        let want = RValue {
            value: target,
            r#type: pointer,
        };
        // The original local finish lambda deliberately uses emit rather than
        // terminate: the open call region guards both arms without closing.
        let finish = |this: &Self,
                      inst: &super::lowir_instruction_h::Instruction|
         -> Result<(), EmissionFailure> {
            crate::compat::cpp_try!(this.emit(inst));
            this.terminated_.set(true);
            Ok(())
        };
        let mut test = make_instruction(Opcode::Branch, Type::scalar(TypeKind::Void));
        test.ops[0] =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, pointer, &have, &want,))
                .value;
        test.ops[1] = Value::block(direct);
        test.ops[2] = Value::block(other);
        crate::compat::cpp_try!(finish(self, &test));
        for arm in 0..2 {
            crate::compat::cpp_try!(self.place(if arm == 0 { direct } else { other }));
            let temp = crate::compat::cpp_try!(self.arguments_.with_range(base.., |args| {
                self.builder_.call(
                    result,
                    if arm == 0 { target } else { callee },
                    args,
                    if arm == 0 { kNoId } else { signature },
                    0,
                    0,
                )
            }));
            if value {
                let returned = RValue {
                    value: Value::temp(temp),
                    r#type: result,
                };
                crate::compat::cpp_try!(self.store(result, &returned, &merged));
            }
            let mut leave = make_instruction(Opcode::Jump, Type::scalar(TypeKind::Void));
            leave.ops[0] = Value::block(done);
            crate::compat::cpp_try!(finish(self, &leave));
        }
        crate::compat::cpp_try!(self.place(done));
        Ok(if value {
            crate::compat::cpp_try!(self.load(result, &merged))
                .value
                .index
        } else {
            kNoId
        })
    }

    #[inline(never)]
    pub fn store_vptr(&self, location: u32) -> Result<(), EmissionFailure> {
        let entity = self.function_owner_class();
        if !entity.dynamic.get() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.lowering_.vtable_symbol(entity));
        let group = entity.virtuals.get().must().group.get();
        let first_offset = if group.is_some() {
            Some(crate::compat::cpp_try!(
                self.lowering_.segment_offsets(entity)
            ))
        } else {
            None
        };
        let count = group.map_or(1, |group| group.segments_slice().len() as u32);
        let segment =
            |index: u32| -> &'u VtableSegment { &group.must().segments_slice()[index as usize] };
        let offset = |index: u32| -> u64 {
            self.lowering_
                .segment_offsets_
                .at(first_offset.must() + index as usize)
        };
        let from_vtt = self.base_entry_ && VirtualBaseCount(entity) != 0;
        let i8 = Type::scalar(TypeKind::I8);
        let i64 = AbiWordType(self.program_.target());
        let pointer = self.program_.pointer_type();
        let subobject = |i: u32| -> Result<Place, EmissionFailure> {
            let mut object: Place = crate::compat::zeroed::zeroed();
            let within = if i != 0 { segment(i).within } else { 0 };
            if within != 0 {
                let object_pointer = crate::compat::cpp_try!(self.this_pointer(location));
                let cls = segment(within).cls.get().must();
                let address =
                    crate::compat::cpp_try!(self.virtual_base_address(object_pointer, entity, cls));
                object.storage = if from_vtt && offset(i) == offset(within) {
                    address
                } else {
                    let displacement = crate::compat::cpp_try!(
                        self.integer(i64, offset(i).wrapping_sub(offset(within)))
                    );
                    crate::compat::cpp_try!(self.index(i8, 0, address, &displacement)).value
                };
            } else {
                object.storage = crate::compat::cpp_try!(self.this_pointer(location));
                if i != 0 {
                    let displacement = crate::compat::cpp_try!(self.integer(i64, offset(i)));
                    object.storage =
                        crate::compat::cpp_try!(self.index(i8, 0, object.storage, &displacement,))
                            .value;
                }
            }
            Ok(object)
        };
        let order = if from_vtt && group.is_some() {
            crate::compat::cpp_try!(self.lowering_.vtt_pointer_order(entity))
        } else {
            0
        };
        let secondary = if from_vtt && group.is_some() {
            self.lowering_.vtt_order_store_.at(order as usize)
        } else {
            0
        };
        let primary = crate::compat::cpp_try!(subobject(0));
        if from_vtt {
            let table = crate::compat::cpp_try!(self.construction_table());
            crate::compat::cpp_try!(self.store(pointer, &table, &primary));
        } else {
            crate::compat::cpp_try!(self.store_table(entity, &primary, 0));
        }
        for i in 1..count {
            if segment(i).shared {
                continue;
            }
            let mut listed = false;
            let mut k = 0;
            while k < secondary && !listed {
                listed = self
                    .lowering_
                    .vtt_order_store_
                    .at(order.wrapping_add(1).wrapping_add(k) as usize)
                    == i;
                k += 1;
            }
            if !listed {
                let object = crate::compat::cpp_try!(subobject(i));
                crate::compat::cpp_try!(self.store_table(entity, &object, i));
            }
        }
        for k in 0..secondary {
            let i = self
                .lowering_
                .vtt_order_store_
                .at(order.wrapping_add(1).wrapping_add(k) as usize);
            let object = crate::compat::cpp_try!(subobject(i));
            let slot = crate::compat::cpp_try!(self.lowering_.vtt_segment_index(entity, i));
            let mut entry: Place = crate::compat::zeroed::zeroed();
            let displacement = crate::compat::cpp_try!(self.integer(
                i64,
                u64::from(cxx_abi(self.program_.target()).word_bytes) * u64::from(slot)
            ));
            entry.storage =
                crate::compat::cpp_try!(self.index(i8, 0, self.vtt_param_.get(), &displacement,))
                    .value;
            let table = crate::compat::cpp_try!(self.load(pointer, &entry));
            crate::compat::cpp_try!(self.store(pointer, &table, &object));
        }
        Ok(())
    }

    fn store_table(
        &self,
        entity: &'u ClassEntity,
        object: &Place,
        segment: u32,
    ) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let table_address = crate::compat::cpp_try!(self.lowering_.table_address(entity, segment));
        let mut table: Place = crate::compat::zeroed::zeroed();
        table.storage = Value::symbol(table_address.symbol);
        // The pinned GNU compiler evaluates the integer argument first.
        let displacement = crate::compat::cpp_try!(self.integer(
            AbiWordType(self.program_.target()),
            table_address.addend as u64
        ));
        let base = crate::compat::cpp_try!(self.address_of(&table));
        let address = RValue {
            value: crate::compat::cpp_try!(self.index(
                Type::scalar(TypeKind::I8),
                0,
                base,
                &displacement,
            ))
            .value,
            r#type: pointer,
        };
        self.store(pointer, &address, object)
    }

    pub fn virtual_callee(&self, object: Value, slot: u32) -> Result<Value, EmissionFailure> {
        let (target, pointer) = (self.program_.target(), self.program_.pointer_type());
        let mut vptr: Place = crate::compat::zeroed::zeroed();
        let mut entry: Place = crate::compat::zeroed::zeroed();
        vptr.storage = object;
        entry.storage = crate::compat::cpp_try!(self.load(pointer, &vptr)).value;
        if slot != 0 {
            let displacement = crate::compat::cpp_try!(self.integer(
                AbiWordType(target),
                u64::from(slot) * u64::from(cxx_abi(target).word_bytes),
            ));
            entry.storage = crate::compat::cpp_try!(self.index(
                Type::scalar(TypeKind::I8),
                0,
                entry.storage,
                &displacement,
            ))
            .value;
        }
        Ok(crate::compat::cpp_try!(self.load(pointer, &entry)).value)
    }

    #[inline(never)]
    pub fn member_callee(
        &self,
        function: &'u FunctionEntity,
        object: Value,
        dispatch: bool,
        signature: &mut SignatureId,
    ) -> Result<Value, EmissionFailure> {
        if !dispatch
            || (self.lowering_.optimizing()
                && !function.pure.get()
                && !function.destructor.get()
                && (function.is_final.get()
                    || function
                        .base
                        .owner
                        .get()
                        .must()
                        .entity
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .must()
                        .is_final
                        .get()))
        {
            *signature = kNoId;
            let pattern = pattern_view(function);
            if function.always_inline().get()
                || function
                    .primary
                    .get()
                    .is_some_and(|primary| primary.always_inline().get())
                || pattern.is_some_and(|pattern| pattern.always_inline().get())
            {
                return Ok(Value::symbol(crate::compat::cpp_try!(
                    self.lowering_.inline_copy(function)
                )));
            }
            crate::compat::cpp_try!(self.lowering_.demand(function, EntryVariant::Complete));
            return Ok(Value::symbol(crate::compat::cpp_try!(
                self.lowering_.function_symbol(function)
            )));
        }
        *signature = crate::compat::cpp_try!(self.lowering_.virtual_call_signature(function));
        let callee = crate::compat::cpp_try!(self.virtual_callee(object, function.vtable_slot()));
        if self.lowering_.optimizing()
            && !function.has_overrider().get()
            && !function.pure.get()
            && function.defined.get()
            && !function.body.get().is_null()
            && !function.destructor.get()
            && !function.always_inline().get()
            && !function.unanalyzed_body().get()
            && !function.excluded_instantiation().get()
            && !function.base.r#type.get().must().canonical_type().variadic
        {
            crate::compat::cpp_try!(self.lowering_.demand(function, EntryVariant::Complete));
            self.speculated_callee_.set(callee);
            {
                let stored = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_.function_symbol(function)
                ));
                self.speculated_target_.set(stored);
            }
        }
        Ok(callee)
    }

    pub fn deleting_inlines_body(&self, location: u32) -> Result<bool, EmissionFailure> {
        let function = self.function().must();
        let body = function.body.borrow();
        if let Some(body) = body
            && UsesFunctionBody(function)
            && (!body.try_block.is_null() || !body.body.get().must().items.empty())
        {
            return Ok(false);
        }
        if VirtualBaseCount(self.function_owner_class()) != 0 {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.destructor_regions(location));
        for i in 0..self.subobjects_.len() {
            if self.subobjects_.at(i).base.is_none() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn call_complete_destructor(&self, location: u32) -> Result<(), EmissionFailure> {
        let base = self.arguments_.len();
        let object = crate::compat::cpp_try!(self.this_pointer(location));
        crate::compat::cpp_try!(self.arguments_.push(object));
        let function = self.function().must();
        crate::compat::cpp_try!(self.lowering_.demand_vtable_entries(function));
        let symbol = crate::compat::cpp_try!(
            self.lowering_
                .entry_symbol(function, EntryVariant::Complete)
        );
        crate::compat::cpp_try!(self.emit_call(
            Type::scalar(TypeKind::Void),
            Value::symbol(symbol),
            base,
            kNoId,
            false,
            false,
        ));
        Ok(())
    }

    pub(super) fn function_owner_class(&self) -> &'u ClassEntity {
        let function = self.function().must();
        let owner = function.base.owner.get().must();
        let entity = owner.entity.get().must();
        entity
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
            .must()
    }

    #[inline(never)]
    pub fn deallocate_object(&self, location: u32) -> Result<(), EmissionFailure> {
        let class = self.function_owner_class();
        let ty = class.base.r#type.get().must();
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
        let size =
            crate::compat::cpp_try!(self.integer(AbiWordType(self.program_.target()), bytes));
        // The GNU compiler evaluates the alignment argument first.
        let alignment = crate::compat::cpp_try!(self.lowering_.alignment_of(ty, location));
        let object = crate::compat::cpp_try!(self.this_pointer(location));
        let deallocator = class.virtuals.get().must().deleting_deallocator.get();
        self.free_storage(deallocator, object, &size, location, 0, alignment)
    }

    #[inline(never)]
    pub fn virtual_deletion(
        &self,
        entity: &'u ClassEntity,
        pointer: &RValue,
    ) -> Result<(), EmissionFailure> {
        let destructor = entity.destructor.get();
        let throws = crate::compat::cpp_try!(self.call_may_throw(destructor));
        crate::compat::cpp_try!(self.lowering_.vtable_symbol(entity));
        crate::compat::cpp_try!(self.begin_call(throws));
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(pointer.value));
        let destructor = destructor.must();
        let callee = crate::compat::cpp_try!(
            self.virtual_callee(pointer.value, destructor.vtable_slot().wrapping_add(1))
        );
        let mut signature =
            crate::compat::cpp_try!(self.lowering_.virtual_call_signature(destructor));
        if self
            .program_
            .signature(signature as usize)
            .boundary
            .this_return
        {
            let mut deleting = self.program_.signature(signature as usize);
            deleting.boundary.this_return = false;
            signature = crate::compat::cpp_try!(self.program_.add_signature(&deleting));
        }
        crate::compat::cpp_try!(self.emit_call(
            Type::scalar(TypeKind::Void),
            callee,
            base,
            signature,
            throws,
            false,
        ));
        self.end_call(throws);
        Ok(())
    }
}
