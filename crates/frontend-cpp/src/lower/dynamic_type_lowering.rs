//! Source-order translation of dev/src/lower/dynamic_type_lowering.cpp.
#![forbid(unsafe_code)]

use super::ast_expressions_h::{BinaryExpr, CastExpr, Expr, TypeTraitExpr, UnaryExpr};
use super::conversions_h::IsVoid;
use super::entity_records_h::ClassEntity;
use super::expression_facts_h::{kDynamicType, kOperatorCall};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, FunctionLowering, Place, RValue};
use super::lowir_builder_cpp::make_instruction;
use super::lowir_instruction_h::{SymbolId, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{ComparePredicate, Opcode, Type, TypeKind};
use super::member_pointer_representation_cpp::{AbiTableHeaderBytes, AbiWordType};
use super::pointer_map_h::PointerMap;
use super::program_lowering_h::{
    ClassPair, HintFacts, HintStep, ProgramLowering, RuntimeFunction, UnitLowering,
};
use super::semantic_types_h::Access;
use super::symbol_lowering_cpp::SymbolFailure;
use super::target_model_h::cxx_abi;
use super::token_kind_h::TokenKind;
use crate::ast_expressions_h::WithoutParentheses as rtti_inner;
use crate::compat::node::{Must as _, Node};
use std::ptr;

const kHintWork: u32 = 1u32 << 16;

fn HintOf(public_count: u32, virtual_found: bool, found_offset: u64) -> i64 {
    if public_count == 0 {
        return -2;
    }
    if public_count == 1 && !virtual_found {
        return found_offset as i64;
    }
    if virtual_found { -1 } else { -3 }
}

impl<'p, 'a, 'u> UnitLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn dynamic_cast_hint(
        &self,
        cls: &'u ClassEntity,
        base: &'u ClassEntity,
        location: u32,
    ) -> Result<i64, SymbolFailure> {
        let derived = ptr::from_ref(cls);
        if cls.bases.is_null() {
            return self.hint_walk(cls, Some(base), location);
        }
        let key = ClassPair {
            cls: derived,
            base: ptr::from_ref(base).cast(),
        };
        if let Some(known) = self.cast_hints_.find(&key) {
            return Ok(known);
        }
        let same_class = self.hint_class_.get().is_some_and(|c| ptr::eq(c, cls));
        if same_class && !self.hint_facts_taken_.get() {
            crate::compat::cpp_try!(self.hint_walk(cls, None, location));
            self.hint_facts_taken_.set(true);
        }

        let hint = if same_class && !self.hint_overflow_.get() {
            self.walked_hint(base)
        } else {
            if !same_class {
                self.hint_class_.set(Some(cls));
                self.hint_facts_taken_.set(false);
                self.hint_overflow_.set(false);
            }
            crate::compat::cpp_try!(self.hint_walk(cls, Some(base), location))
        };
        crate::compat::cpp_try!(self.cast_hints_.insert(&key, &hint));
        Ok(hint)
    }

    fn hint_walk(
        &self,
        cls: &'u ClassEntity,
        base: Option<&'u ClassEntity>,
        location: u32,
    ) -> Result<i64, SymbolFailure> {
        crate::compat::cpp_try!(self.hint_stack_.assign_copy(&[HintStep {
            cls,
            offset: 0,
            public_path: true,
            virtual_path: false,
        }]));
        if base.is_none() {
            self.hint_index_.clear();
            self.hint_facts_.clear();
        }
        let mut public_count = 0u32;
        let mut work = 0u32;
        let mut virtual_found = false;
        let mut found_offset = 0;
        while !self.hint_stack_.is_empty() {
            let step = self.hint_stack_.pop().must();
            work = work.wrapping_add(1);
            if work > kHintWork {
                if base.is_none() {
                    self.hint_overflow_.set(true);
                }
                return Ok(-1);
            }
            if base.is_some_and(|target| ptr::eq(step.cls, target)) {
                if step.public_path {
                    public_count = public_count.wrapping_add(1);
                    virtual_found = virtual_found || step.virtual_path;
                    found_offset = step.offset;
                }
                continue;
            }
            if base.is_none() && step.public_path {
                let id = ptr::from_ref(step.cls).cast();
                let known = self.hint_index_.find(id);
                if known == PointerMap::kMissing {
                    crate::compat::cpp_try!(
                        self.hint_index_.set(id, self.hint_facts_.len() as u32)
                    );
                    crate::compat::cpp_try!(self.hint_facts_.push(HintFacts {
                        public_count: 1,
                        virtual_path: step.virtual_path,
                        offset: step.offset,
                    }));
                } else {
                    let mut facts = self.hint_facts_.at(known as usize);
                    facts.public_count = facts.public_count.wrapping_add(1);
                    facts.virtual_path = facts.virtual_path || step.virtual_path;
                    facts.offset = step.offset;
                    self.hint_facts_.set_at(known as usize, facts);
                }
            }
            crate::compat::cpp_try!(self.size_of(step.cls.base.r#type.get().must(), location));
            let mut next_base = step.cls.bases.get();
            while let Some(next) = next_base {
                let child = next.base.get().must();
                crate::compat::cpp_try!(self.hint_stack_.push(HintStep {
                    cls: child,
                    offset: step.offset.wrapping_add(next.offset.get()),
                    public_path: step.public_path && next.access.get() == Access::Public,
                    virtual_path: step.virtual_path || next.is_virtual.get(),
                }));
                next_base = next.next.get();
            }
        }
        Ok(HintOf(public_count, virtual_found, found_offset))
    }
}

impl ProgramLowering<'_> {
    pub fn walked_hint(&self, base: &ClassEntity) -> i64 {
        let known = self.hint_index_.find(ptr::from_ref(base).cast());
        if known == PointerMap::kMissing {
            return HintOf(0, false, 0);
        }
        let facts = self.hint_facts_.at(known as usize);
        HintOf(facts.public_count, facts.virtual_path, facts.offset)
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn address_of_symbol(&self, symbol: SymbolId) -> Result<Value, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::symbol(symbol);
        self.address_of(&place)
    }

    pub fn dynamic_type_information(
        &self,
        object: Value,
        failure: RuntimeFunction,
        test_null: bool,
    ) -> Result<Value, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        if test_null {
            let address = RValue {
                value: object,
                r#type: pointer,
            };
            let fail = crate::compat::cpp_try!(self.new_block(BlockKind::TypeidFail));
            let scan = crate::compat::cpp_try!(self.new_block(BlockKind::TypeidScan));
            let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
            let test = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Eq,
                pointer,
                &address,
                &zero,
            ));
            crate::compat::cpp_try!(self.branch(&test, fail, scan));
            crate::compat::cpp_try!(self.place(fail));
            crate::compat::cpp_try!(self.runtime_failure(failure));
            crate::compat::cpp_try!(self.place(scan));
        }
        let mut vptr: Place = crate::compat::zeroed::zeroed();
        vptr.storage = object;
        let table = crate::compat::cpp_try!(self.load(pointer, &vptr));
        let mut slot: Place = crate::compat::zeroed::zeroed();
        let displacement = crate::compat::cpp_try!(self.integer(
            AbiWordType(self.program_.target()),
            (-i64::from(cxx_abi(self.program_.target()).word_bytes)) as u64
        ));
        slot.storage = crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            0,
            table.value,
            &displacement,
        ))
        .value;
        Ok(crate::compat::cpp_try!(self.load(pointer, &slot)).value)
    }

    pub fn runtime_failure(&self, failure: RuntimeFunction) -> Result<(), EmissionFailure> {
        if !self.region_open_.get()
            && !self.chain_empty()
            && !self.static_initializer_.get()
            && self.explicit_regions_.get() == 0
        {
            let target = if self.tracked_region() {
                crate::compat::cpp_try!(self.tracked_target())
            } else if self.eh_contexts_.is_empty() {
                crate::compat::cpp_try!(self.unwind_entry(self.cleanups_.len()))
            } else {
                crate::compat::cpp_try!(self.region_landing(self.cleanups_.len()))
            };
            let mut marker = make_instruction(Opcode::EhTry, Type::scalar(TypeKind::Void));
            marker.ops[0] = Value::block(target);
            let emitted = crate::compat::cpp_try!(self.emit(&marker));
            crate::compat::cpp_try!(self.note_region(emitted));
        }
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
        }
        let runtime = crate::compat::cpp_try!(self.lowering_.runtime_function(failure));
        crate::compat::cpp_try!(self.builder_.call(
            Type::scalar(TypeKind::Void),
            Value::symbol(runtime),
            &[],
            kNoId,
            0,
            0,
        ));
        self.terminate(&make_instruction(
            Opcode::Unreachable,
            Type::scalar(TypeKind::Void),
        ))
    }

    #[inline(never)]
    pub fn typeid_place(&self, expr: Node<'u, TypeTraitExpr>) -> Result<Place, EmissionFailure> {
        let mut place: Place = crate::compat::zeroed::zeroed();
        let facts = expr.get().base_.facts.get().must();
        if facts.flags() & kDynamicType == 0 {
            let target = facts.target().must();
            place.storage = Value::symbol(crate::compat::cpp_try!(
                self.lowering_.type_information(target)
            ));
            return Ok(place);
        }
        let raw_operand = expr.get().operand.get().must();
        let operand = rtti_inner(raw_operand);
        let through_pointer = operand.downcast::<UnaryExpr>().is_some_and(|unary| {
            unary.op == TokenKind::OP_STAR
                && (unary.base_.facts.is_null()
                    || unary.base_.facts.get().must().flags() & kOperatorCall == 0)
        });
        let object = crate::compat::cpp_try!(self.address(raw_operand));
        if !self.lowering_.host_objects() {
            let ty = operand.get().facts.get().must().r#type.get().must();
            crate::compat::cpp_try!(
                self.lowering_
                    .class_table(ty.unqualified_type().class_entity())
            );
        }
        place.storage = crate::compat::cpp_try!(self.dynamic_type_information(
            object,
            RuntimeFunction::BadTypeid,
            through_pointer,
        ));
        Ok(place)
    }

    #[inline(never)]
    pub fn type_identity(&self, expr: Node<'u, BinaryExpr>) -> Result<RValue, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let left = RValue {
            value: crate::compat::cpp_try!(self.address(expr.get().left.get().must())),
            r#type: pointer,
        };
        let right = RValue {
            value: crate::compat::cpp_try!(self.address(expr.get().right.get().must())),
            r#type: pointer,
        };
        self.compare(
            if expr.op == TokenKind::OP_EQ {
                ComparePredicate::Eq
            } else {
                ComparePredicate::Ne
            },
            pointer,
            &left,
            &right,
        )
    }

    pub fn runtime_cast(
        &self,
        from: &'u ClassEntity,
        to: &'u ClassEntity,
        object: Value,
        reference: bool,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::DynCast, pointer)
        ));
        let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
        crate::compat::cpp_try!(self.store(pointer, &zero, &result));
        let address = RValue {
            value: object,
            r#type: pointer,
        };
        let scan = crate::compat::cpp_try!(self.new_block(BlockKind::DynCastScan));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::DynCastEnd));
        let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, pointer, &address, &zero,));
        crate::compat::cpp_try!(self.branch(&test, end, scan));
        crate::compat::cpp_try!(self.place(scan));
        let mut arguments = [Value::none(); 4];
        arguments[0] = object;
        let from_symbol = crate::compat::cpp_try!(self.lowering_.class_information(from, true));
        arguments[1] = crate::compat::cpp_try!(self.address_of_symbol(from_symbol));
        let to_symbol = crate::compat::cpp_try!(self.lowering_.class_information(to, true));
        arguments[2] = crate::compat::cpp_try!(self.address_of_symbol(to_symbol));
        let hint = crate::compat::cpp_try!(self.lowering_.dynamic_cast_hint(to, from, location));
        arguments[3] =
            crate::compat::cpp_try!(self.integer(AbiWordType(self.program_.target()), hint as u64))
                .value;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            {
                let mut counter = self.lowering_.counters_.instructions.get();
                counter.pre_increment();
                self.lowering_.counters_.instructions.set(counter);
            }
        }
        let runtime = crate::compat::cpp_try!(
            self.lowering_
                .runtime_function(RuntimeFunction::DynamicCast)
        );
        let found = RValue {
            value: Value::temp(crate::compat::cpp_try!(self.builder_.call(
                pointer,
                Value::symbol(runtime),
                &arguments,
                kNoId,
                0,
                0,
            ))),
            r#type: pointer,
        };
        crate::compat::cpp_try!(self.store(pointer, &found, &result));
        if reference {
            let fail = crate::compat::cpp_try!(self.new_block(BlockKind::DynCastFail));
            let success = crate::compat::cpp_try!(self.new_block(BlockKind::DynCastFound));
            let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
            let test =
                crate::compat::cpp_try!(
                    self.compare(ComparePredicate::Eq, pointer, &found, &zero,)
                );
            crate::compat::cpp_try!(self.branch(&test, fail, success));
            crate::compat::cpp_try!(self.place(fail));
            crate::compat::cpp_try!(self.runtime_failure(RuntimeFunction::BadCast));
            crate::compat::cpp_try!(self.place(success));
            crate::compat::cpp_try!(self.jump(end));
            let block = crate::compat::cpp_try!(self.new_block(BlockKind::Block));
            crate::compat::cpp_try!(self.place(block));
        }
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(end));
        Ok(crate::compat::cpp_try!(self.load(pointer, &result)).value)
    }

    pub fn most_derived_object(&self, object: Value) -> Result<Value, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let i64 = AbiWordType(self.program_.target());
        let mut result: Place = crate::compat::zeroed::zeroed();
        result.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::DynCast, pointer)
        ));
        let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
        crate::compat::cpp_try!(self.store(pointer, &zero, &result));
        let address = RValue {
            value: object,
            r#type: pointer,
        };
        let scan = crate::compat::cpp_try!(self.new_block(BlockKind::DynCastScan));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::DynCastEnd));
        let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, pointer, &address, &zero,));
        crate::compat::cpp_try!(self.branch(&test, end, scan));
        crate::compat::cpp_try!(self.place(scan));
        let mut vptr: Place = crate::compat::zeroed::zeroed();
        vptr.storage = object;
        let mut top: Place = crate::compat::zeroed::zeroed();
        let offset = crate::compat::cpp_try!(self.integer(
            i64,
            (-i64::from(AbiTableHeaderBytes(self.program_.target()))) as u64
        ));
        let table = crate::compat::cpp_try!(self.load(pointer, &vptr));
        top.storage = crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            0,
            table.value,
            &offset,
        ))
        .value;
        let offset = crate::compat::cpp_try!(self.load(i64, &top));
        let value =
            crate::compat::cpp_try!(self.index(Type::scalar(TypeKind::I8), 0, object, &offset,));
        crate::compat::cpp_try!(self.store(pointer, &value, &result));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(end));
        Ok(crate::compat::cpp_try!(self.load(pointer, &result)).value)
    }

    pub fn dynamic_cast_pointer(
        &self,
        expr: Node<'u, CastExpr>,
    ) -> Result<RValue, EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let cast_type = expr.get().base_.facts.get().must().r#type.get().must();
        let raw_operand = expr.get().operand.get().must();
        if IsVoid(cast_type.element_type().must()) {
            let object =
                crate::compat::cpp_try!(self.operand(raw_operand, ConversionContext::Cast)).value;
            return Ok(RValue {
                r#type: pointer,
                value: crate::compat::cpp_try!(self.most_derived_object(object)),
            });
        }
        let source = rtti_inner(raw_operand);
        let from_ty = source.get().facts.get().must().r#type.get().must();
        let from = from_ty
            .unqualified_type()
            .element_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        let to = cast_type
            .element_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        let object =
            crate::compat::cpp_try!(self.operand(raw_operand, ConversionContext::Cast)).value;
        Ok(RValue {
            r#type: pointer,
            value: crate::compat::cpp_try!(self.runtime_cast(
                from,
                to,
                object,
                false,
                expr.base_.location,
            )),
        })
    }

    pub fn dynamic_cast_reference(
        &self,
        expr: Node<'u, CastExpr>,
    ) -> Result<Place, EmissionFailure> {
        let raw_operand = expr.get().operand.get().must();
        let source = rtti_inner(raw_operand);
        let from = source
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        let to = expr
            .get()
            .base_
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        let mut place: Place = crate::compat::zeroed::zeroed();
        let object = crate::compat::cpp_try!(self.address(raw_operand));
        place.storage =
            crate::compat::cpp_try!(
                self.runtime_cast(from, to, object, true, expr.base_.location,)
            );
        Ok(place)
    }
}
