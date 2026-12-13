#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/copy_lowering.cpp.
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{BaseClass, ClassEntity, FactState, VariableEntity};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    ArrayBase, BitField, ConstructionAction, FunctionLowering, HiddenBase, OverlapScope, Place,
    RValue, Subobject,
};
use super::function_records_h::{CopyKind, FunctionEntity, SubobjectInit};
use super::ir_symbol_model_h::{IPK_ARRAY_ELEMENT, IPK_NONE};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, Opcode, Type, TypeKind, ValueKind, integer_bits,
};
use super::program_lowering_h::{EntryVariant, LoweringError, ProgramLowering};
use super::semantic_types_h::{Type as SemanticType, TypeKind as SK, kVolatile};
use super::token_kind_h::TokenKind;
use super::vtable_records_h::VirtualBaseCount;
use crate::compat::node::Must as _;
use crate::compat::zeroed::zeroed;

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn copy_span(
        &self,
        source: Value,
        destination: Value,
        size: u64,
        alignment: u64,
    ) -> Result<(), EmissionFailure> {
        let mut inst = make_instruction(Opcode::CopyObject, Type::scalar(TypeKind::Void));
        inst.ops[0] = source;
        inst.ops[1] = destination;
        inst.immediate = size as i64;
        let mut log2 = 0;
        while (1u64 << log2) < alignment {
            log2 += 1;
        }
        inst.sub = log2 as u8;
        crate::compat::cpp_try!(self.emit(&inst));
        Ok(())
    }
}

fn IsAssignment(kind: CopyKind) -> bool {
    kind == CopyKind::CopyAssignment || kind == CopyKind::MoveAssignment
}

fn MemberClass(mut ty: &SemanticType) -> Option<&ClassEntity> {
    if ty.is_reference() {
        return None;
    }
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ClassOfRef(ty)
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn trivial_subobject(&self, init: &'u SubobjectInit) -> bool {
        let ty = if let Some(base) = init.base.get() {
            base.entity().r#type.get().must()
        } else {
            init.member
                .get()
                .must()
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
        };
        if ty.is_reference() {
            return false;
        }
        let mut leaf = ty;
        while let Some(element) = leaf.array_element() {
            leaf = element;
        }
        if leaf.cv & kVolatile != 0 {
            return false;
        }
        let Some(cls) = MemberClass(ty) else {
            return true;
        };
        !cls.contains_volatile.get()
            && init
                .constructor
                .get()
                .is_none_or(|constructor| constructor.trivial.get())
    }

    pub fn subobject_offset(
        &self,
        init: &'u SubobjectInit,
        location: u32,
    ) -> Result<u64, EmissionFailure> {
        if let Some(base) = init.base.get() {
            return Ok(base.offset.get());
        }
        let member = init.member.get().must();
        let variable = member.variable.get_as::<VariableEntity>().must();
        Ok(if member.bit_field.get() {
            crate::compat::cpp_try!(self.lowering_.member_bit_offset(variable, location)) / 8
        } else {
            crate::compat::cpp_try!(self.lowering_.member_offset(variable, location))
        })
    }

    pub fn source_object(&self) -> Result<Value, EmissionFailure> {
        let mut slot: Place = zeroed();
        slot.storage = Value::slot(self.parameter_slots_.at(0));
        let pointer = self.program_.pointer_type();
        self.load(pointer, &slot).map(|v| v.value)
    }

    pub fn subobject_of(
        &self,
        object: Value,
        init: &'u SubobjectInit,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let i8 = Type::scalar(TypeKind::I8);
        let i64 = Type::scalar(TypeKind::I64);
        if let Some(base) = init.base.get() {
            let offset = crate::compat::cpp_try!(self.integer(i64, base.offset.get()));
            return Ok(crate::compat::cpp_try!(self.index(i8, IPK_NONE.0, object, &offset)).value);
        }
        let variable = init
            .member
            .get()
            .must()
            .variable
            .handle()
            .must()
            .downcast::<VariableEntity>()
            .must();
        let offset =
            crate::compat::cpp_try!(self.lowering_.member_offset(variable.get(), location));
        let address = crate::compat::cpp_try!(self.field_address(object, offset));
        if Self::union_member(Some(variable)) {
            crate::compat::cpp_try!(self.mark_untyped(address));
        }
        Ok(address)
    }

    #[inline(never)]
    pub fn copy_members_plan(&self, location: u32) -> Result<(), EmissionFailure> {
        let function = self.function().must();
        let ty = function
            .base
            .owner
            .get()
            .must()
            .entity
            .get()
            .must()
            .r#type
            .get()
            .must();
        let entity = ty.unqualified_type().class_entity().must();
        let assignment = IsAssignment(function.copy_kind.get());
        let count = function.init_count();
        if entity.key.get() == TokenKind::KW_UNION && entity.contains_volatile.get() {
            let destination = crate::compat::cpp_try!(self.this_pointer(location));
            let source = crate::compat::cpp_try!(self.source_object());
            let size = crate::compat::cpp_try!(
                self.lowering_
                    .size_of(entity.base.r#type.get().must(), location)
            );
            crate::compat::cpp_try!(self.copy_volatile_elements(
                Type::scalar(TypeKind::U8),
                (source, destination),
                (size, 1),
                (true, true),
            ));
            if assignment {
                let mut ret = make_instruction(Opcode::Return, self.program_.pointer_type());
                ret.ops[0] = crate::compat::cpp_try!(self.this_pointer(location));
                crate::compat::cpp_try!(self.terminate(&ret));
            }
            return Ok(());
        }
        let init_at = |index: u32| -> &'u SubobjectInit { &function.init_slice()[index as usize] };
        let mut first = 0;
        while first < count && self.trivial_subobject(init_at(first)) {
            first += 1;
        }
        if entity.dynamic.get() {
            first = 0;
        }
        let mut field_wise = !entity.bases.is_null() || entity.dynamic.get();
        let mut next_member = entity.members.get();
        while let Some(member) = next_member {
            if field_wise {
                break;
            }
            field_wise =
                member.bit_field.get() && !member.variable.get().must().name.get().is_null();
            next_member = member.next.get();
        }
        let pointer = self.program_.pointer_type();
        {
            let stored = self.subobject_bit_limit();
            self.bit_limit_.set(stored);
        }
        let table_stored = assignment;
        let mut guarded = 0;
        let mut i = count;
        while i > 0 && !assignment {
            i -= 1;
            if crate::compat::cpp_try!(self.copy_throws(init_at(i))) {
                guarded = i;
                break;
            }
        }
        self.construction_chain_.set(!assignment);
        self.construction_actions_.clear();
        self.construction_resume_.set(kNoId);
        if first == count && !field_wise {
            if !entity.empty.get() {
                let destination = crate::compat::cpp_try!(self.this_pointer(location));
                let entity_type = entity.base.r#type.get().must();
                if self.bit_limit_.get() < entity.size.get().wrapping_mul(8) {
                    let alignment =
                        crate::compat::cpp_try!(self.lowering_.alignment_of(entity_type, location));
                    let source = crate::compat::cpp_try!(self.source_object());
                    crate::compat::cpp_try!(self.copy_span(
                        source,
                        destination,
                        entity.nvsize.get(),
                        alignment,
                    ));
                } else {
                    let source = crate::compat::cpp_try!(self.source_object());
                    crate::compat::cpp_try!(self.copy_object(
                        Some(entity_type),
                        source,
                        destination,
                        location,
                    ));
                }
            }
        } else {
            let prefix = if first < count && !entity.dynamic.get() {
                crate::compat::cpp_try!(self.subobject_offset(init_at(first), location))
            } else {
                0
            };
            if first == count {
                first = 0;
            }
            if !assignment && !self.base_entry_ {
                crate::compat::cpp_try!(self.virtual_base_inits(entity));
                self.virtual_copies_.clear();
                crate::compat::cpp_try!(self.virtual_base_order(entity));
                let mut k = 0;
                while k < self.virtual_order_.len() {
                    let shared = self.virtual_order_.at(k);
                    let position = crate::compat::cpp_try!(
                        self.lowering_
                            .virtual_base_position(entity, shared.entity())
                    );
                    let i = self.virtual_inits_.at(position as usize);
                    if i != u32::MAX {
                        crate::compat::cpp_try!(self.virtual_copies_.push(i));
                    }
                    k += 1;
                }
                let mut later = false;
                let mut i = 0;
                while i < count && !later {
                    let init = init_at(i);
                    later = !init.base.get().is_some_and(|base| base.is_virtual.get())
                        && crate::compat::cpp_try!(self.copy_throws(init));
                    i += 1;
                }
                crate::compat::cpp_try!(
                    self.virtual_tracked_.assign(self.virtual_copies_.len(), 0)
                );
                for k in (0..self.virtual_copies_.len()).rev() {
                    {
                        let stored = u8::from(later || self.virtual_copies_.at(k) < guarded);
                        self.virtual_tracked_.set_at(k, stored);
                    }
                    later = later
                        || crate::compat::cpp_try!(
                            self.copy_throws(init_at(self.virtual_copies_.at(k)))
                        );
                }
                let mut k = 0;
                while k < self.virtual_copies_.len() {
                    self.copied_address_.set(Value::none());
                    crate::compat::cpp_try!(self.copy_subobject(
                        init_at(self.virtual_copies_.at(k)),
                        false,
                        location,
                    ));
                    if self.virtual_tracked_.at(k) != 0 {
                        crate::compat::cpp_try!(self.record_subobject_copy(
                            entity,
                            location,
                            init_at(self.virtual_copies_.at(k))
                        ));
                    }
                    k += 1;
                }
            }
            if prefix != 0 {
                let destination = crate::compat::cpp_try!(self.this_pointer(location));
                let source = crate::compat::cpp_try!(self.source_object());
                let alignment = crate::compat::cpp_try!(
                    self.lowering_
                        .alignment_of(entity.base.r#type.get().must(), location)
                );
                crate::compat::cpp_try!(self.copy_span(source, destination, prefix, alignment));
                self.copied_address_.set(Value::none());
                let mut i = 0;
                while i < first && i < guarded {
                    crate::compat::cpp_try!(self.record_subobject_copy(
                        entity,
                        location,
                        init_at(i)
                    ));
                    i += 1;
                }
            } else {
                first = 0;
            }
            let mut i = first;
            while i < count {
                let init = init_at(i);
                if !assignment && init.base.get().is_some_and(|base| base.is_virtual.get()) {
                    i += 1;
                    continue;
                }
                if let Some(member) = init.member.get().filter(|member| member.bit_field.get()) {
                    if !member.variable.get().must().name.get().is_null() {
                        i = crate::compat::cpp_try!(self.copy_bit_fields(i, location));
                    }
                    i += 1;
                    continue;
                }
                self.copied_address_.set(Value::none());
                crate::compat::cpp_try!(self.copy_subobject(init, assignment, location));
                if i < guarded {
                    crate::compat::cpp_try!(self.record_subobject_copy(entity, location, init));
                }
                i += 1;
            }
        }
        self.construction_chain_.set(false);
        self.construction_actions_.clear();
        if !table_stored {
            crate::compat::cpp_try!(self.store_vptr(location));
        }
        self.bit_limit_.set(u64::MAX);
        if assignment {
            let mut inst = make_instruction(Opcode::Return, pointer);
            inst.ops[0] = crate::compat::cpp_try!(self.this_pointer(location));
            crate::compat::cpp_try!(self.terminate(&inst));
        }
        Ok(())
    }
    fn copied_subobject_type(record: &'u SubobjectInit) -> &'u SemanticType {
        if let Some(base) = record.base.get() {
            base.entity().r#type.get().must()
        } else {
            record
                .member
                .get()
                .must()
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
        }
    }

    fn record_subobject_copy(
        &self,
        entity: &'u ClassEntity,
        location: u32,
        record: &'u SubobjectInit,
    ) -> Result<(), EmissionFailure> {
        let ty = Self::copied_subobject_type(record);
        let unnamed = if record.base.is_null()
            && record
                .member
                .get()
                .must()
                .variable
                .get()
                .must()
                .name
                .get()
                .is_null()
        {
            MemberClass(ty)
        } else {
            None
        };
        if entity.key.get() == TokenKind::KW_UNION
            || unnamed.is_some_and(|class| class.key.get() == TokenKind::KW_UNION)
            || !Self::needs_destruction(ty)
        {
            return Ok(());
        }
        if !self.construction_chain_.get() {
            crate::compat::cpp_try!(self.subobject_constructed(
                &Subobject {
                    base: record.base.get(),
                    member: if record.base.is_null() {
                        record.member.get()
                    } else {
                        None
                    },
                    element: -1,
                    deallocation: false,
                },
                location,
            ));
            return Ok(());
        }
        let address = if self.copied_address_.get().kind != ValueKind::None {
            self.copied_address_.get()
        } else {
            let object = crate::compat::cpp_try!(self.this_pointer(location));
            crate::compat::cpp_try!(self.subobject_of(object, record, location))
        };
        crate::compat::cpp_try!(self.construction_made(ty, address, record.base.get()));
        self.copied_address_.set(Value::none());
        Ok(())
    }

    fn copy_throws(&self, record: &'u SubobjectInit) -> Result<bool, EmissionFailure> {
        let constructor = record.constructor.get();
        let ty = Self::copied_subobject_type(record);
        if MemberClass(ty).is_none() {
            return Ok(false);
        }
        let Some(function) = constructor else {
            return Ok(false);
        };
        if function.trivial.get() {
            return Ok(false);
        }
        let mut throws = crate::compat::cpp_try!(self.call_may_throw(Some(function)));
        let signature = function.base.r#type.get().must().canonical_type();
        let mut k = 1;
        while k < signature.param_count() && !throws && !function.default_arguments.is_null() {
            throws = function
                .default_arguments_slice()
                .is_some_and(|defaults| !defaults[k as usize].is_null())
                && crate::compat::cpp_try!(self.may_throw(crate::compat::cpp_try!(
                    self.lowering_.default_argument(function, k)
                )));
            k += 1;
        }
        Ok(throws)
    }

    pub fn copy_subobject(
        &self,
        init: &'u SubobjectInit,
        assignment: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let ty = if let Some(base) = init.base.get() {
            base.entity().r#type.get().must()
        } else {
            init.member
                .get()
                .must()
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
        };
        let cls = MemberClass(ty);
        let pointer = self.program_.pointer_type();
        let _overlap = OverlapScope::new(
            &self.overlapping_empty_,
            if init.base.is_null() {
                init.member.get()
            } else {
                None
            },
        );
        if cls.is_none() && ty.kind != SK::Array {
            let reference = ty.is_reference();
            let storage = if reference {
                pointer
            } else {
                crate::compat::cpp_try!(self.lowering_.storage_type(ty))
            };
            let mut target: Place = zeroed();
            let mut from: Place = zeroed();
            Self::qualify(&mut target, ty);
            Self::qualify(&mut from, ty);
            let value;
            if assignment || reference {
                let object = crate::compat::cpp_try!(self.source_object());
                from.storage = crate::compat::cpp_try!(self.subobject_of(object, init, location));
                value = crate::compat::cpp_try!(self.load(storage, &from));
                let object = crate::compat::cpp_try!(self.this_pointer(location));
                target.storage = crate::compat::cpp_try!(self.subobject_of(object, init, location));
            } else {
                let object = crate::compat::cpp_try!(self.this_pointer(location));
                target.storage = crate::compat::cpp_try!(self.subobject_of(object, init, location));
                let object = crate::compat::cpp_try!(self.source_object());
                from.storage = crate::compat::cpp_try!(self.subobject_of(object, init, location));
                value = crate::compat::cpp_try!(self.load(storage, &from));
            }
            crate::compat::cpp_try!(self.store(storage, &value, &target));
            return Ok(());
        }
        if cls.is_none() || (ty.kind == SK::Array && !assignment && self.trivial_subobject(init)) {
            let (destination, source);
            if assignment {
                let object = crate::compat::cpp_try!(self.source_object());
                source = crate::compat::cpp_try!(self.subobject_of(object, init, location));
                let object = crate::compat::cpp_try!(self.this_pointer(location));
                destination = crate::compat::cpp_try!(self.subobject_of(object, init, location));
            } else {
                let object = crate::compat::cpp_try!(self.this_pointer(location));
                destination = crate::compat::cpp_try!(self.subobject_of(object, init, location));
                let object = crate::compat::cpp_try!(self.source_object());
                source = crate::compat::cpp_try!(self.subobject_of(object, init, location));
            }
            crate::compat::cpp_try!(self.copy_object(Some(ty), source, destination, location));
            return Ok(());
        }
        let cls = cls.must();
        if ty.kind == SK::Array {
            crate::compat::cpp_try!(self.copy_elements(init, ty, location));
            return Ok(());
        }
        if cls.empty.get()
            && init
                .constructor
                .get()
                .is_none_or(|constructor| constructor.trivial.get())
        {
            if self.construction_chain_.get() && Self::needs_destruction(ty) {
                let object = crate::compat::cpp_try!(self.this_pointer(location));
                self.copied_address_.set(crate::compat::cpp_try!(
                    self.subobject_of(object, init, location)
                ));
                let object = crate::compat::cpp_try!(self.source_object());
                crate::compat::cpp_try!(self.subobject_of(object, init, location));
            }
            return Ok(());
        }
        let entity = ClassOfRef(
            self.function()
                .must()
                .base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must(),
        )
        .must();
        let shared = init.base.get().is_some_and(|base| base.is_virtual.get());
        let object = crate::compat::cpp_try!(self.this_pointer(location));
        let destination = if shared && assignment {
            crate::compat::cpp_try!(self.virtual_base_address(object, entity, cls))
        } else {
            crate::compat::cpp_try!(self.subobject_of(object, init, location))
        };
        let object = crate::compat::cpp_try!(self.source_object());
        let source = if shared {
            crate::compat::cpp_try!(self.virtual_base_address(object, entity, cls))
        } else {
            crate::compat::cpp_try!(self.subobject_of(object, init, location))
        };
        if !assignment
            && match init.constructor.get() {
                None => true,
                Some(constructor) => crate::compat::cpp_try!(self.copies_storage(constructor)),
            }
        {
            if !shared
                && let Some(base) = init.base.get()
                && base
                    .offset
                    .get()
                    .wrapping_add(crate::compat::cpp_try!(
                        self.lowering_.size_of(ty, location)
                    ))
                    .wrapping_mul(8)
                    > self.bit_limit_.get()
            {
                let alignment = crate::compat::cpp_try!(self.lowering_.alignment_of(ty, location));
                crate::compat::cpp_try!(self.copy_span(
                    source,
                    destination,
                    cls.nvsize.get(),
                    alignment,
                ));
            } else if !cls.empty.get() {
                crate::compat::cpp_try!(self.copy_object(Some(ty), source, destination, location));
            }
            self.copied_address_.set(destination);
            return Ok(());
        }
        if !assignment && !init.base.is_null() && VirtualBaseCount(cls) != 0 {
            self.hidden_base_.set(HiddenBase {
                active: true,
                vtt_index: if shared {
                    crate::compat::cpp_try!(self.lowering_.vtt_virtual_index(entity, cls))
                } else {
                    crate::compat::cpp_try!(self.lowering_.vtt_base_index(entity, init.base.get()))
                },
                vtt_pushed: false,
            });
        }
        crate::compat::cpp_try!(self.copy_call(init, destination, source, location));
        self.copied_address_.set(destination);
        {
            let mut value = self.hidden_base_.get();
            value.active = false;
            self.hidden_base_.set(value);
        }
        Ok(())
    }

    pub fn copy_call(
        &self,
        init: &'u SubobjectInit,
        destination: Value,
        mut source: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let Some(function) = init.constructor.get() else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a class subobject copy without its selected function",
            ))
            .into());
        };
        let variant = if function.constructor.get() && !init.base.is_null() {
            EntryVariant::Base
        } else {
            EntryVariant::Complete
        };
        let parameter = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_list()[0];
        if crate::compat::cpp_try!(self.caller_destroyed(Some(parameter))) {
            let region =
                !self.full_expression_.get() && crate::compat::cpp_try!(self.begin_segment());
            let first = self.cleanups_.len();
            crate::compat::cpp_try!(self.temporary_region(false, false));
            source = crate::compat::cpp_try!(self.copied_parameter(
                init.parameter_copy.get(),
                parameter,
                source,
                location,
            ));
            crate::compat::cpp_try!(self.temporary_alive(source, parameter, 0));
            crate::compat::cpp_try!(self.call_copy(
                function,
                variant,
                destination,
                source,
                crate::compat::cpp_try!(self.call_may_throw(Some(function))),
                location,
            ));
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
            return Ok(());
        }
        if !parameter.is_reference() {
            source = crate::compat::cpp_try!(self.copied_parameter(
                init.parameter_copy.get(),
                parameter,
                source,
                location,
            ));
        }
        self.call_copy(
            function,
            variant,
            destination,
            source,
            crate::compat::cpp_try!(self.call_may_throw(Some(function))),
            location,
        )
    }

    pub fn copied_parameter(
        &self,
        constructor: Option<&'u FunctionEntity>,
        parameter: &'u SemanticType,
        source: Value,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let Some(constructor) = constructor else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a by-value assignment parameter without its constructor",
            ))
            .into());
        };
        let cls = ClassOfRef(parameter).must();
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(parameter));
        let slot = crate::compat::cpp_try!(self.generated_slot(SlotKind::Argobj, storage));
        let mut temporary: Place = zeroed();
        temporary.storage = Value::slot(slot);
        let object = crate::compat::cpp_try!(self.address_of(&temporary));
        if !crate::compat::cpp_try!(self.copies_storage(constructor)) {
            crate::compat::cpp_try!(self.call_copy(
                constructor,
                EntryVariant::Complete,
                object,
                source,
                crate::compat::cpp_try!(self.call_may_throw(Some(constructor))),
                location,
            ));
        } else if !cls.empty.get() {
            crate::compat::cpp_try!(self.copy_object(
                cls.base.r#type.get(),
                source,
                object,
                location,
            ));
        }
        Ok(
            if crate::compat::cpp_try!(self.lowering_.passed_directly(cls)) {
                Value::slot(slot)
            } else {
                object
            },
        )
    }

    pub fn copy_assignment(
        &self,
        function: &'u FunctionEntity,
        destination: Value,
        source: Value,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        if (function.copy_kind.get() != CopyKind::CopyAssignment
            && function.copy_kind.get() != CopyKind::MoveAssignment)
            || !function.trivial.get()
            || function.no_inline.get()
        {
            return Ok(false);
        }
        let ty = function.base.r#type.get().must().canonical_type();
        if ty.param_count() != 1
            || !ty.param_list()[0].is_reference()
            || !ty.element_type().must().is_reference()
            || ty.function_cv & kVolatile != 0
            || ty.param_list()[0].element_type().must().cv & kVolatile != 0
        {
            return Ok(false);
        }
        let owner = ClassOfRef(
            function
                .base
                .owner
                .get()
                .must()
                .entity
                .get()
                .must()
                .r#type
                .get()
                .must(),
        )
        .must();
        let owner_type = owner.base.r#type.get().must();
        if owner.layout.get() != FactState::Done {
            crate::compat::cpp_try!(self.lowering_.size_of(owner_type, location));
        }
        if owner.contains_volatile.get() {
            return Ok(false);
        }
        if !owner.empty.get() {
            crate::compat::cpp_try!(self.copy_object(
                Some(owner_type),
                source,
                destination,
                location,
            ));
        }
        Ok(true)
    }

    pub fn call_copy(
        &self,
        function: &'u FunctionEntity,
        variant: EntryVariant,
        destination: Value,
        source: Value,
        throws: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if crate::compat::cpp_try!(self.copy_assignment(function, destination, source, location)) {
            return Ok(());
        }
        let ty = function.base.r#type.get().must().canonical_type();
        let returned = ty.element_type().must();
        let indirect = !function.constructor.get()
            && crate::compat::cpp_try!(self.lowering_.indirect_result_function(function));
        let destroyed = !function.constructor.get()
            && !returned.is_reference()
            && Self::destroyed_temporary(returned);
        let result_throws =
            destroyed && crate::compat::cpp_try!(self.destructor_may_throw(returned));
        let mut temporaries = !self.cleanups_.is_empty() || destroyed;
        let mut defaults_throw = false;
        for i in 1..ty.param_count() {
            if function
                .default_arguments_slice()
                .is_none_or(|defaults| defaults[i as usize].is_null())
            {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a copy without an argument for a parameter",
                ))
                .into());
            }
            let argument = crate::compat::cpp_try!(self.lowering_.default_argument(function, i));
            temporaries = temporaries
                || crate::compat::cpp_try!(self.creates_temporaries(argument, None, false, None));
            defaults_throw = defaults_throw || crate::compat::cpp_try!(self.may_throw(argument));
        }
        let chained = self.construction_chain_.get()
            && (throws || defaults_throw)
            && !self.construction_actions_.is_empty();
        let defaults = chained && ty.param_count() > 1;
        if defaults {
            let handler = crate::compat::cpp_try!(self.construction_handler());
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, handler));
        }
        let active =
            defaults && crate::compat::cpp_try!(self.element_temporaries(Some(function), None));
        let scope = crate::compat::cpp_try!(self.begin_element_temporaries(active, false));
        let region = (ty.param_count() > 1 || destroyed)
            && !self.full_expression_.get()
            && temporaries
            && (throws || defaults_throw || result_throws)
            && crate::compat::cpp_try!(self.begin_segment());
        let first = self.cleanups_.len();
        let mut discarded = Value::none();
        if indirect || destroyed {
            if destroyed {
                crate::compat::cpp_try!(self.temporary_region(false, false));
            }
            let mut storage: Place = zeroed();
            storage.storage =
                crate::compat::cpp_try!(self.temporary_storage(returned, false, SlotKind::Arg));
            discarded = crate::compat::cpp_try!(self.address_of(&storage));
        }
        let base = self.arguments_.len();
        if indirect {
            crate::compat::cpp_try!(self.arguments_.push(discarded));
        }
        crate::compat::cpp_try!(self.arguments_.push(destination));
        crate::compat::cpp_try!(self.arguments_.push(source));
        for i in 1..ty.param_count() {
            crate::compat::cpp_try!(self.push_default_argument(
                Some(function),
                i,
                ty.param_list()[i as usize],
                location,
            ));
        }
        if ProgramLowering::HiddenBaseParameters(function, variant) {
            crate::compat::cpp_try!(self.hidden_base_arguments(base, location));
        }
        crate::compat::cpp_try!(self.lowering_.demand(function, variant));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.entry_symbol(function, variant)
        ));
        let result_type = if function.constructor.get() {
            Type::scalar(TypeKind::Void)
        } else {
            crate::compat::cpp_try!(self.result_type_function(function))
        };
        if chained && !defaults {
            let handler = crate::compat::cpp_try!(self.construction_handler());
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, handler));
        }
        let result = RValue {
            r#type: result_type,
            value: crate::compat::cpp_try!(self.emit_call(
                result_type,
                callee,
                base,
                kNoId,
                throws,
                false,
            )),
        };
        if destroyed {
            if result.r#type.kind() == TypeKind::Obj {
                crate::compat::cpp_try!(self.copy_result(&result, returned, discarded, location));
            }
            crate::compat::cpp_try!(self.temporary_alive(discarded, returned, 0));
        }
        if self.cleanups_.len() > first && self.element_scopes_.get() == 0 {
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        }
        crate::compat::cpp_try!(self.end_full_expression(region));
        crate::compat::cpp_try!(self.end_element_temporaries(&scope));
        if chained {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
            crate::compat::cpp_try!(self.jump(next));
            crate::compat::cpp_try!(self.place_construction_handlers());
            crate::compat::cpp_try!(self.place(next));
        }
        Ok(())
    }

    pub fn copy_volatile_array(
        &self,
        mut ty: &'u SemanticType,
        source: Value,
        destination: Value,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        if ty.kind != SK::Array {
            return Ok(false);
        }
        let mut count = 1u64;
        while ty.kind == SK::Array {
            count = count.wrapping_mul(ty.bound);
            ty = ty.element_type().must();
        }
        if ty.cv & kVolatile == 0 || ClassOfRef(ty).is_some() {
            return Ok(false);
        }
        let stride = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
        let stored = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        crate::compat::cpp_try!(self.copy_volatile_elements(
            stored,
            (source, destination),
            (count, stride),
            (true, true),
        ));
        Ok(true)
    }

    pub fn copy_volatile_elements(
        &self,
        stored: Type,
        (source, destination): (Value, Value),
        (count, stride): (u64, u64),
        (volatile_read, volatile_write): (bool, bool),
    ) -> Result<(), EmissionFailure> {
        let i8 = Type::scalar(TypeKind::I8);
        let i64 = Type::scalar(TypeKind::I64);
        let transfer = |this: &Self, offset: &RValue| -> Result<(), EmissionFailure> {
            let mut from: Place = zeroed();
            from.storage =
                crate::compat::cpp_try!(this.index(i8, IPK_ARRAY_ELEMENT.0, source, offset)).value;
            from.is_volatile = volatile_read;
            from.untyped = true;
            if destination.kind == ValueKind::None {
                crate::compat::cpp_try!(this.load(stored, &from));
                return Ok(());
            }
            let mut to: Place = zeroed();
            to.storage =
                crate::compat::cpp_try!(this.index(i8, IPK_ARRAY_ELEMENT.0, destination, offset))
                    .value;
            to.is_volatile = volatile_write;
            to.untyped = true;
            let value = crate::compat::cpp_try!(this.load(stored, &from));
            this.store(stored, &value, &to)
        };
        if count <= 8 {
            for i in 0..count {
                let offset = crate::compat::cpp_try!(self.integer(i64, i.wrapping_mul(stride)));
                crate::compat::cpp_try!(transfer(self, &offset));
            }
            return Ok(());
        }
        let mut index_slot: Place = zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::CopyArrayIndex, i64)
        ));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &index_slot));
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayEnd));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let current = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let limit = crate::compat::cpp_try!(self.integer(i64, count));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, i64, &current, &limit));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let offset = if stride == 1 {
            current
        } else {
            let stride = crate::compat::cpp_try!(self.integer(i64, stride));
            crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &current, &stride, 0))
        };
        crate::compat::cpp_try!(transfer(self, &offset));
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let next = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i64, &current, &one, 0));
        crate::compat::cpp_try!(self.store(i64, &next, &index_slot));
        crate::compat::cpp_try!(self.jump(condition));
        self.place(end)
    }

    #[inline(never)]
    pub fn copy_volatile_record(
        &self,
        ty: &'u SemanticType,
        source: Value,
        destination: Value,
        volatile_read: bool,
        volatile_write: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let size = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
        let alignment = crate::compat::cpp_try!(self.lowering_.alignment_of(ty, location));
        let mut stride = alignment.min(8);
        while size % stride != 0 {
            stride /= 2;
        }
        let kind = match stride {
            8 => TypeKind::I64,
            4 => TypeKind::U32,
            2 => TypeKind::U16,
            _ => TypeKind::U8,
        };
        self.copy_volatile_elements(
            Type::scalar(kind),
            (source, destination),
            (size / stride, stride),
            (volatile_read, volatile_write),
        )
    }

    pub fn copy_elements(
        &self,
        init: &'u SubobjectInit,
        ty: &'u SemanticType,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let mut element = ty;
        let mut count = 1u64;
        while element.kind == SK::Array {
            count = count.wrapping_mul(element.bound);
            element = element.element_type().must();
        }
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let i8 = Type::scalar(TypeKind::I8);
        let i64 = Type::scalar(TypeKind::I64);
        let constructor = init.constructor.get();
        let assignment = IsAssignment(self.function().must().copy_kind.get());
        let mut guarded = !assignment
            && Self::needs_destruction(element)
            && match constructor {
                Some(constructor) if !constructor.trivial.get() => {
                    crate::compat::cpp_try!(self.call_may_throw(Some(constructor)))
                }
                _ => false,
            };
        let signature =
            constructor.map(|constructor| constructor.base.r#type.get().must().canonical_type());
        let mut k = 1;
        while let Some(signature) = signature
            && k < signature.param_count()
            && !guarded
            && Self::needs_destruction(element)
            && !assignment
            && let Some(constructor) = constructor
            && !constructor.default_arguments.is_null()
        {
            guarded = constructor
                .default_arguments_slice()
                .is_some_and(|defaults| !defaults[k as usize].is_null())
                && crate::compat::cpp_try!(self.may_throw(crate::compat::cpp_try!(
                    self.lowering_.default_argument(constructor, k)
                )));
            k += 1;
        }
        let where_ = ArrayBase {
            place: zeroed(),
            member: init.member.get(),
        };
        let object = crate::compat::cpp_try!(self.this_pointer(location));
        let destination = crate::compat::cpp_try!(self.subobject_of(object, init, location));
        let temporaries =
            !assignment && crate::compat::cpp_try!(self.element_temporaries(constructor, None));
        if self.construction_chain_.get() && count > 8 {
            let object = crate::compat::cpp_try!(self.source_object());
            let source = crate::compat::cpp_try!(self.subobject_of(object, init, location));
            crate::compat::cpp_try!(self.copy_elements_loop(
                init,
                element,
                count,
                (destination, source),
                guarded,
                location,
            ));
            self.copied_address_.set(destination);
            return Ok(());
        }
        if self.construction_chain_.get() {
            let mark = self.construction_actions_.len();
            let mut source = Value::none();
            for i in 0..count {
                let to = crate::compat::cpp_try!(self.element_address(destination, i, size));
                if i == 0 {
                    let object = crate::compat::cpp_try!(self.source_object());
                    source = crate::compat::cpp_try!(self.subobject_of(object, init, location));
                }
                let from = crate::compat::cpp_try!(self.element_address(source, i, size));
                crate::compat::cpp_try!(self.copy_call(init, to, from, location));
                if guarded && i.wrapping_add(1) < count {
                    crate::compat::cpp_try!(self.construction_made(element, to, None));
                }
            }
            self.construction_actions_.truncate(mark);
            self.copied_address_.set(destination);
            return Ok(());
        }
        if count <= 8 {
            let mut source = Value::none();
            for i in 0..count {
                let dispatch = if guarded && i != 0 {
                    crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindDispatch))
                } else {
                    kNoId
                };
                if dispatch != kNoId {
                    crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, dispatch));
                }
                let to = crate::compat::cpp_try!(self.element_address(destination, i, size));
                if i == 0 {
                    let object = crate::compat::cpp_try!(self.source_object());
                    source = crate::compat::cpp_try!(self.subobject_of(object, init, location));
                }
                let from = crate::compat::cpp_try!(self.element_address(source, i, size));
                let scope =
                    crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, true));
                crate::compat::cpp_try!(self.copy_call(init, to, from, location));
                crate::compat::cpp_try!(self.end_element_temporaries(&scope));
                if dispatch == kNoId {
                    continue;
                }
                let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                crate::compat::cpp_try!(self.jump(next));
                crate::compat::cpp_try!(self.place(dispatch));
                crate::compat::cpp_try!(self.destroy_elements(element, &where_, i, location));
                crate::compat::cpp_try!(self.emit_resume(false));
                crate::compat::cpp_try!(self.place(next));
            }
            return Ok(());
        }
        let object = crate::compat::cpp_try!(self.source_object());
        let source = crate::compat::cpp_try!(self.subobject_of(object, init, location));
        let mut index_slot: Place = zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(self.generated_slot(
            if assignment {
                SlotKind::AssignArrayIndex
            } else {
                SlotKind::CopyArrayIndex
            },
            i64,
        )));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &index_slot));
        let condition = crate::compat::cpp_try!(self.new_block(if assignment {
            BlockKind::AssignArrayCond
        } else {
            BlockKind::CopyArrayCond
        }));
        let body = crate::compat::cpp_try!(self.new_block(if assignment {
            BlockKind::AssignArrayBody
        } else {
            BlockKind::CopyArrayBody
        }));
        let end = crate::compat::cpp_try!(self.new_block(if assignment {
            BlockKind::AssignArrayEnd
        } else {
            BlockKind::CopyArrayEnd
        }));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let current = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let bound = crate::compat::cpp_try!(self.integer(i64, count));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, i64, &current, &bound));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let cleanup = if guarded {
            crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayCleanup))
        } else {
            kNoId
        };
        if guarded {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, cleanup));
        }
        let stride = crate::compat::cpp_try!(self.integer(i64, size));
        let to_offset =
            crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &current, &stride, 0));
        let to =
            crate::compat::cpp_try!(self.index(i8, IPK_ARRAY_ELEMENT.0, destination, &to_offset,))
                .value;
        let stride = crate::compat::cpp_try!(self.integer(i64, size));
        let from_offset =
            crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &current, &stride, 0));
        let from =
            crate::compat::cpp_try!(self.index(i8, IPK_ARRAY_ELEMENT.0, source, &from_offset))
                .value;
        let scope = crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, false));
        crate::compat::cpp_try!(self.copy_call(init, to, from, location));
        crate::compat::cpp_try!(self.end_element_temporaries(&scope));
        if guarded {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let next = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i64, &current, &one, 0));
        crate::compat::cpp_try!(self.store(i64, &next, &index_slot));
        crate::compat::cpp_try!(self.jump(condition));
        if guarded {
            let cleanup_body =
                crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorArrayCleanupBody));
            let resume = crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorArrayResume));
            crate::compat::cpp_try!(self.place(cleanup));
            let made = crate::compat::cpp_try!(self.load(i64, &index_slot));
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &made, &zero));
            crate::compat::cpp_try!(self.branch(&test, cleanup_body, resume));
            crate::compat::cpp_try!(self.place(cleanup_body));
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            let last = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &made, &one, 0));
            crate::compat::cpp_try!(self.store(i64, &last, &index_slot));
            let offset = if size != 1 {
                let stride = crate::compat::cpp_try!(self.integer(i64, size));
                crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &last, &stride, 0))
            } else {
                last
            };
            let base = crate::compat::cpp_try!(self.array_base(&where_, location));
            let address =
                crate::compat::cpp_try!(self.index(i8, IPK_ARRAY_ELEMENT.0, base, &offset)).value;
            crate::compat::cpp_try!(self.destroy(element, address, location, false));
            crate::compat::cpp_try!(self.jump(cleanup));
            crate::compat::cpp_try!(self.place(resume));
            crate::compat::cpp_try!(self.emit_resume(false));
        }
        crate::compat::cpp_try!(self.place(end));
        Ok(())
    }

    pub fn copy_elements_loop(
        &self,
        init: &'u SubobjectInit,
        element: &'u SemanticType,
        count: u64,
        (destination, source): (Value, Value),
        guarded: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let i8 = Type::scalar(TypeKind::I8);
        let i64 = Type::scalar(TypeKind::I64);
        let mut index_slot: Place = zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::CopyArrayIndex, i64)
        ));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &index_slot));
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayEnd));
        let cleanup = if guarded {
            crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayCleanup))
        } else {
            kNoId
        };
        let chained = !self.construction_actions_.is_empty();
        let outer = if chained {
            crate::compat::cpp_try!(self.construction_handler())
        } else {
            kNoId
        };
        if chained {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, outer));
        }
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let current = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let bound = crate::compat::cpp_try!(self.integer(i64, count));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, i64, &current, &bound));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let stride = crate::compat::cpp_try!(self.integer(i64, size));
        let offset = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &current, &stride, 0));
        let to = crate::compat::cpp_try!(self.index(i8, IPK_ARRAY_ELEMENT.0, destination, &offset))
            .value;
        let stride = crate::compat::cpp_try!(self.integer(i64, size));
        let offset = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &current, &stride, 0));
        let from =
            crate::compat::cpp_try!(self.index(i8, IPK_ARRAY_ELEMENT.0, source, &offset)).value;
        if guarded {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, cleanup));
        }
        self.construction_chain_.set(false);
        crate::compat::cpp_try!(self.copy_call(init, to, from, location));
        self.construction_chain_.set(true);
        if guarded {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let next = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i64, &current, &one, 0));
        crate::compat::cpp_try!(self.store(i64, &next, &index_slot));
        crate::compat::cpp_try!(self.jump(condition));
        if guarded {
            let test = crate::compat::cpp_try!(self.new_block(BlockKind::ConstructionArrayCleanup));
            let cleanup_body =
                crate::compat::cpp_try!(self.new_block(BlockKind::ConstructionArrayCleanupBody));
            let done =
                crate::compat::cpp_try!(self.new_block(BlockKind::ConstructionArrayCleanupEnd));
            crate::compat::cpp_try!(self.place(cleanup));
            crate::compat::cpp_try!(self.jump(test));
            crate::compat::cpp_try!(self.place(test));
            let made = crate::compat::cpp_try!(self.load(i64, &index_slot));
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            let check =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &made, &zero));
            crate::compat::cpp_try!(self.branch(&check, cleanup_body, done));
            crate::compat::cpp_try!(self.place(cleanup_body));
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            let last = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &made, &one, 0));
            crate::compat::cpp_try!(self.store(i64, &last, &index_slot));
            let guard = crate::compat::cpp_try!(self.open_unwind_guard(
                crate::compat::cpp_try!(self.destructor_may_throw(element)),
                kNoId,
            ));
            let stride = crate::compat::cpp_try!(self.integer(i64, size));
            let offset =
                crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &last, &stride, 0));
            let address =
                crate::compat::cpp_try!(self.index(i8, IPK_ARRAY_ELEMENT.0, destination, &offset,))
                    .value;
            crate::compat::cpp_try!(self.destroy(element, address, location, false));
            crate::compat::cpp_try!(self.close_unwind_guard(guard));
            crate::compat::cpp_try!(self.jump(test));
            self.place_unwind_guard(guard);
            crate::compat::cpp_try!(self.place(done));
            if chained {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                crate::compat::cpp_try!(self.jump(outer));
            } else {
                crate::compat::cpp_try!(self.emit_resume(false));
            }
        }
        crate::compat::cpp_try!(self.place(end));
        if !chained {
            return Ok(());
        }
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
        crate::compat::cpp_try!(self.jump(next));
        crate::compat::cpp_try!(self.place_construction_handlers());
        crate::compat::cpp_try!(self.place(next));
        Ok(())
    }

    pub fn construction_made(
        &self,
        ty: &'u SemanticType,
        address: Value,
        base: Option<&'u BaseClass>,
    ) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.construction_actions_.push(ConstructionAction {
            address,
            r#type: ty,
            handler: kNoId,
            base,
        }));
        Ok(())
    }

    pub fn construction_handler(&self) -> Result<u32, EmissionFailure> {
        if self.construction_resume_.get() == kNoId {
            {
                let stored = crate::compat::cpp_try!(self.new_block(BlockKind::CleanupResume));
                self.construction_resume_.set(stored);
            }
            crate::compat::cpp_try!(self.construction_pending_.push(usize::MAX));
        }
        let mut first = self.construction_actions_.len();
        while first > 0 && self.construction_actions_.at(first - 1).handler == kNoId {
            first -= 1;
        }
        for i in first..self.construction_actions_.len() {
            {
                let stored =
                    crate::compat::cpp_try!(self.new_block(BlockKind::ConstructionCleanup));
                let mut updated = self.construction_actions_.at(i);
                updated.handler = stored;
                self.construction_actions_.set_at(i, updated);
            }
            crate::compat::cpp_try!(self.construction_pending_.push(i));
        }
        Ok(if self.construction_actions_.is_empty() {
            self.construction_resume_.get()
        } else {
            self.construction_actions_.last().must().handler
        })
    }

    pub fn place_construction_handlers(&self) -> Result<(), EmissionFailure> {
        let mut pending = Vec::new();
        self.construction_pending_.swap(&mut pending);
        for i in pending {
            if i == usize::MAX {
                crate::compat::cpp_try!(self.place(self.construction_resume_.get()));
                crate::compat::cpp_try!(self.emit_resume(false));
                continue;
            }
            let action = self.construction_actions_.at(i);
            crate::compat::cpp_try!(self.place(action.handler));
            let guard = crate::compat::cpp_try!(self.open_unwind_guard(
                crate::compat::cpp_try!(self.destructor_may_throw(action.r#type)),
                kNoId,
            ));
            if action.r#type.kind == SK::Array {
                let mut total = 1u64;
                let mut element = action.r#type;
                while element.kind == SK::Array {
                    total = total.wrapping_mul(element.bound);
                    element = element.element_type().must();
                }
                if total > 8 {
                    crate::compat::cpp_try!(self.destroy_array_loop(
                        element,
                        action.address,
                        total,
                        0,
                    ));
                } else {
                    let size = crate::compat::cpp_try!(self.lowering_.size_of(element, 0));
                    for k in (0..total).rev() {
                        let offset = crate::compat::cpp_try!(
                            self.integer(Type::scalar(TypeKind::I64), k.wrapping_mul(size))
                        );
                        let address = crate::compat::cpp_try!(self.index(
                            Type::scalar(TypeKind::I8),
                            IPK_ARRAY_ELEMENT.0,
                            action.address,
                            &offset,
                        ))
                        .value;
                        crate::compat::cpp_try!(self.destroy(element, address, 0, false));
                    }
                }
            } else if let Some(base) = action.base
                && VirtualBaseCount(base.class()) != 0
            {
                crate::compat::cpp_try!(self.destroy_subobject(
                    &Subobject {
                        base: Some(base),
                        member: None,
                        element: -1,
                        deallocation: false,
                    },
                    0,
                    false,
                ));
            } else {
                crate::compat::cpp_try!(self.destroy(action.r#type, action.address, 0, false));
            }
            crate::compat::cpp_try!(self.close_unwind_guard(guard));
            crate::compat::cpp_try!(self.jump(if i > 0 {
                self.construction_actions_.at(i - 1).handler
            } else {
                self.construction_resume_.get()
            }));
            self.place_unwind_guard(guard);
        }
        Ok(())
    }

    pub fn unit_transferable(
        &self,
        first: u32,
        last: u32,
        field: &BitField<'u>,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        let begin = field.unit_offset;
        let end = begin.wrapping_add((integer_bits(field.unit.kind()) / 8) as u64);
        if field.shared || end.wrapping_mul(8) > self.bit_limit_.get() {
            return Ok(false);
        }
        let function = self.function().must();
        let inits = function.init_slice();
        for i in first..=last {
            if inits[i as usize]
                .member
                .get()
                .must()
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
                .cv
                & kVolatile
                != 0
            {
                return Ok(false);
            }
        }
        let (mut from, mut to) = (0, 0);
        let mut i = first;
        while i > 0 {
            i -= 1;
            let init = &inits[i as usize];
            if !init.base.is_null() {
                break;
            }
            crate::compat::cpp_try!(self.subobject_bytes(init, &mut from, &mut to, location));
            if to <= begin {
                break;
            }
            if !self.copied_as_bytes(init) {
                return Ok(false);
            }
        }
        let mut i = 0;
        while i < first && !inits[i as usize].base.is_null() {
            let init = &inits[i as usize];
            crate::compat::cpp_try!(self.subobject_bytes(init, &mut from, &mut to, location));
            if from < end && to > begin && !self.copied_as_bytes(init) {
                return Ok(false);
            }
            i += 1;
        }
        for i in last.wrapping_add(1)..function.init_count() {
            let init = &inits[i as usize];
            crate::compat::cpp_try!(self.subobject_bytes(init, &mut from, &mut to, location));
            if from >= end {
                break;
            }
            if from < to && !self.copied_as_bytes(init) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn copied_as_bytes(&self, init: &'u SubobjectInit) -> bool {
        let ty = if let Some(base) = init.base.get() {
            base.entity().r#type.get().must()
        } else {
            init.member
                .get()
                .must()
                .variable
                .get()
                .must()
                .r#type
                .get()
                .must()
        };
        if !ty.is_reference() {
            let mut object = ty;
            while let Some(element) = object.array_element() {
                object = element;
            }
            if object.cv & kVolatile != 0 {
                return false;
            }
        }
        self.trivial_subobject(init)
    }

    pub fn subobject_bytes(
        &self,
        init: &'u SubobjectInit,
        from: &mut u64,
        to: &mut u64,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        if let Some(base) = init.base.get() {
            *from = base.offset.get();
            *to = from.wrapping_add(
                ClassOfRef(base.entity().r#type.get().must())
                    .must()
                    .nvsize
                    .get(),
            );
            return Ok(());
        }
        let member = init.member.get().must();
        let variable = member.variable.get_as::<VariableEntity>().must();
        if member.bit_field.get() {
            let bit = crate::compat::cpp_try!(self.lowering_.member_bit_offset(variable, location));
            *from = bit / 8;
            *to = bit.wrapping_add(member.width.get()).wrapping_add(7) / 8;
            return Ok(());
        }
        *from = crate::compat::cpp_try!(self.lowering_.member_offset(variable, location));
        *to = from.wrapping_add(crate::compat::cpp_try!(
            self.lowering_
                .size_of(variable.base.r#type.get().must(), location)
        ));
        Ok(())
    }

    pub fn copy_bit_fields(&self, first: u32, location: u32) -> Result<u32, EmissionFailure> {
        let function = self.function().must();
        let inits = function.init_slice();
        let init = &inits[first as usize];
        let field = crate::compat::cpp_try!(
            self.bit_field(
                init.member
                    .get()
                    .must()
                    .variable
                    .get_as::<VariableEntity>()
                    .must(),
                location,
            )
        );
        let mut last = first;
        for i in first.wrapping_add(1)..function.init_count() {
            let Some(member) = inits[i as usize].member.get() else {
                break;
            };
            if !member.bit_field.get() || member.width.get() == 0 {
                break;
            }
            if member.variable.get().must().name.get().is_null() {
                last = i;
                continue;
            }
            let next = crate::compat::cpp_try!(
                self.bit_field(member.variable.get_as::<VariableEntity>().must(), location,)
            );
            if next.unit_offset != field.unit_offset || next.unit.kind() != field.unit.kind() {
                break;
            }
            last = i;
        }
        if !crate::compat::cpp_try!(self.unit_transferable(first, last, &field, location)) {
            for i in first..=last {
                let variable = inits[i as usize]
                    .member
                    .get()
                    .must()
                    .variable
                    .get_as::<VariableEntity>()
                    .must();
                if variable.base.name.get().is_null() {
                    continue;
                }
                let each = crate::compat::cpp_try!(self.bit_field(variable, location));
                let var_type = variable.base.r#type.get().must();
                let is_volatile = var_type.cv & kVolatile != 0;
                let mut from: Place = zeroed();
                let object = crate::compat::cpp_try!(self.source_object());
                from.storage =
                    crate::compat::cpp_try!(self.field_address(object, each.unit_offset));
                from.is_volatile = is_volatile;
                let value = crate::compat::cpp_try!(self.read_bit_field(&each, &from, false));
                let mut target: Place = zeroed();
                let object = crate::compat::cpp_try!(self.this_pointer(location));
                target.storage =
                    crate::compat::cpp_try!(self.field_address(object, each.unit_offset));
                target.is_volatile = is_volatile;
                let value = crate::compat::cpp_try!(self.to_unit(
                    &each,
                    &value,
                    var_type.unqualified_type(),
                ));
                crate::compat::cpp_try!(self.write_bit_field(&each, &target, &value, false));
            }
            return Ok(last);
        }
        let unit_bits = integer_bits(field.unit.kind());
        let unit = Type::scalar(if unit_bits == 8 {
            TypeKind::U8
        } else if unit_bits == 16 {
            TypeKind::U16
        } else if unit_bits == 32 {
            TypeKind::U32
        } else {
            field.unit.kind()
        });
        let mut from: Place = zeroed();
        let object = crate::compat::cpp_try!(self.source_object());
        from.storage = crate::compat::cpp_try!(self.field_address(object, field.unit_offset));
        from.untyped = true;
        let value = crate::compat::cpp_try!(self.load(unit, &from));
        let mut target: Place = zeroed();
        let object = crate::compat::cpp_try!(self.this_pointer(location));
        target.storage = crate::compat::cpp_try!(self.field_address(object, field.unit_offset));
        target.untyped = true;
        crate::compat::cpp_try!(self.store(unit, &value, &target));
        Ok(last)
    }
}
