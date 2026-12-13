#![forbid(unsafe_code)]
//! Source-order translation of dev/src/lower/initializer_list_lowering.cpp.
use super::aggregates_h::{IsAggregateClass, IsSubaggregate, LaneList};
use super::ast_expressions_h::{BracedInitList, Expr, ExprKind, FunctionalCastExpr};
use super::ast_types_h::{Initializer, InitializerKind};
use super::conversions_h::ClassOfRef;
use super::entity_records_h::{ClassEntity, Entity, EntityKind, VariableEntity};
use super::expression_facts_h::kInitializerList;
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{ConversionContext, FunctionLowering, Place, RValue};
use super::function_records_h::FunctionEntity;
use super::lowir_instruction_h::{Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, Opcode, Type as IrType, TypeKind as IrKind,
};
use super::program_lowering_h::{EntryVariant, LoweringError};
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::Type;
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::derived::GraphRef;
use crate::compat::node::{Must as _, Node, RefNode};
use crate::compat::zeroed::zeroed;
use std::ptr;

fn functional_cast_list<'a>(
    cast: Node<'a, FunctionalCastExpr>,
) -> Option<Node<'a, BracedInitList>> {
    cast.get()
        .braced
        .get()
        .or_else(|| cast.get().aggregate.node())
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn list_object(expr: Node<'u, Expr>) -> Option<Node<'u, BracedInitList>> {
        let e = WithoutParentheses(expr);
        let list = if let Some(list) = e.downcast::<BracedInitList>() {
            Some(list)
        } else if let Some(cast) = e.downcast::<FunctionalCastExpr>() {
            functional_cast_list(cast)
        } else {
            None
        }?;
        if list
            .get()
            .base_
            .facts
            .get()
            .is_none_or(|facts| facts.flags() & kInitializerList == 0)
        {
            return None;
        }
        let facts = e.get().facts.get()?;
        if facts
            .conversion
            .borrow()
            .is_some_and(|conversion| !conversion.constructor.is_null())
        {
            return None;
        }
        if facts
            .entity
            .get()
            .is_none_or(|made| made.kind() != EntityKind::Function)
        {
            Some(list)
        } else {
            None
        }
    }

    pub fn destroyed_list_array(expr: Node<'u, Expr>) -> bool {
        let Some(list) = Self::list_object(expr) else {
            return false;
        };
        if !list.elements.empty()
            && Self::destroyed_temporary(list.get().base_.facts.get().must().target().must())
        {
            return true;
        }
        for item in list.get().elements.as_nodes() {
            if Self::destroyed_list_array(item.must()) {
                return true;
            }
        }
        false
    }

    pub(super) fn elided_list_source(
        source: Option<Node<'u, Expr>>,
        ty: &'u Type,
    ) -> Option<Node<'u, BracedInitList>> {
        let source = source?;
        let normalized = WithoutParentheses(source);
        if normalized.kind != ExprKind::FunctionalCast {
            return None;
        }
        let list = Self::list_object(source)?;
        if ptr::eq(
            normalized
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type(),
            ty.unqualified_type(),
        ) {
            Some(list)
        } else {
            None
        }
    }

    pub fn elided_list(
        init: Option<RefNode<'u, Initializer>>,
        ty: &'u Type,
    ) -> Option<Node<'u, BracedInitList>> {
        let init = init?;
        let source = if init.kind == InitializerKind::Assign {
            init.get().expression.get()
        } else if init.kind == InitializerKind::Parenthesized && init.arguments.len() == 1 {
            init.get().arguments.as_nodes()[0]
        } else {
            None
        };
        Self::elided_list_source(source, ty)
    }

    pub fn list_variable(
        variable: Option<GraphRef<'u, VariableEntity>>,
        init: Option<RefNode<'u, Initializer>>,
    ) -> Option<Node<'u, BracedInitList>> {
        let init = init?;
        let variable = variable?.get();
        if !variable.constructor.is_null() || variable.base.r#type.get().must().is_reference() {
            return None;
        }
        let list = if init.kind == InitializerKind::Braced
            || (init.kind == InitializerKind::Assign
                && init.get().expression.get().must().kind == ExprKind::BracedInit)
        {
            init.get()
                .expression
                .get()
                .map(|expr| expr.cast::<BracedInitList>())
        } else {
            Self::elided_list(Some(init), variable.base.r#type.get().must())
        };
        list.filter(|list| {
            list.get()
                .base_
                .facts
                .get()
                .is_some_and(|facts| facts.flags() & kInitializerList != 0)
        })
    }

    #[inline(never)]
    pub fn initializer_list_object(
        &self,
        list: Node<'u, BracedInitList>,
        object: Value,
        entity: Option<&'u ClassEntity>,
        owner: Option<GraphRef<'u, Entity>>,
        mut persistent: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let array = list.get().base_.facts.get().must().target().must();
        let variable = owner
            .and_then(|o| o.downcast::<VariableEntity>())
            .map(|v| v.get());
        persistent = persistent
            || variable.is_some_and(|variable| {
                variable.is_static.get()
                    || variable.base.owner.get().is_none_or(|scope| {
                        scope.kind == ScopeKind::Namespace
                            || (scope.kind == ScopeKind::Class && !variable.member.get())
                    })
            });
        let first = entity.and_then(|entity| entity.members.get());
        let second = first.and_then(|first| first.next.get());
        let Some(second) = second else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"a std::initializer_list without its array's address and size members",
            ))
            .into());
        };
        let first = first.must();
        let offsets = [
            crate::compat::cpp_try!(
                self.lowering_
                    .member_offset(first.variable.get_as::<VariableEntity>().must(), location)
            ),
            crate::compat::cpp_try!(
                self.lowering_
                    .member_offset(second.variable.get_as::<VariableEntity>().must(), location)
            ),
        ];
        let empty = list.elements.is_empty();
        let elements = if empty {
            Value::none()
        } else {
            crate::compat::cpp_try!(self.backing_array(
                list,
                array,
                persistent,
                if persistent { None } else { owner },
            ))
        };
        let pointer = self.program_.pointer_type();
        let i64 = IrType::scalar(IrKind::I64);
        let i8 = IrType::scalar(IrKind::I8);
        let mut values = [RValue {
            value: elements,
            r#type: pointer,
        }; 2];
        if empty {
            values[0] = crate::compat::cpp_try!(self.integer(pointer, 0));
        }
        let size = crate::compat::cpp_try!(
            self.lowering_
                .storage_type(second.variable.get().must().r#type.get().must())
        );
        values[1] = crate::compat::cpp_try!(self.integer(size, array.bound));
        for i in 0..2 {
            let mut member: Place = zeroed();
            member.storage = if offsets[i] == 0 {
                object
            } else {
                let offset = crate::compat::cpp_try!(self.integer(i64, offsets[i]));
                crate::compat::cpp_try!(self.index(i8, 0, object, &offset)).value
            };
            crate::compat::cpp_try!(self.store(values[i].r#type, &values[i], &member));
        }
        Ok(())
    }

    pub fn backing_array(
        &self,
        list: Node<'u, BracedInitList>,
        array: &'u Type,
        persistent: bool,
        owner: Option<GraphRef<'u, Entity>>,
    ) -> Result<Value, EmissionFailure> {
        let element = array.element_type().must();
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, list.base_.location));
        let destroyed = !persistent && Self::destroyed_temporary(element);
        if owner.is_none()
            && (destroyed
                || (!persistent
                    && self.eager_pending_.get()
                    && self.guarded_branches_.get() == 0
                    && self.reopened_choices_.get() == 0))
        {
            crate::compat::cpp_try!(self.temporary_region(false, false));
        }
        let mut storage: Place = zeroed();
        storage.storage =
            crate::compat::cpp_try!(self.temporary_storage(array, persistent, SlotKind::Initlist));
        let base = crate::compat::cpp_try!(self.address_of(&storage));
        crate::compat::cpp_try!(self.open_deferred_region());
        let i8 = IrType::scalar(IrKind::I8);
        let i64 = IrType::scalar(IrKind::I64);
        let element_class = ClassOfRef(element);
        let object = element_class.is_some();
        let guarded = object && Self::needs_destruction(element);
        if guarded
            && (!persistent || self.static_local_.get())
            && self.explicit_regions_.get() == 0
            && crate::compat::cpp_try!(self.counts_elements(array, Some(list.upcast())))
        {
            if IsAggregateClass(element_class.must()) {
                return self.chained_elements(list, array, base, persistent, owner, &storage);
            }
            for item in list.get().elements.as_nodes() {
                let item = item.must();
                if crate::compat::cpp_try!(self.creates_temporaries(
                    Some(item),
                    None,
                    false,
                    Some(element),
                )) {
                    return self.chained_elements(list, array, base, persistent, owner, &storage);
                }
            }
        }
        if guarded && list.elements.len() > 8 {
            return self.counted_elements(list, array, base, persistent, owner, &storage);
        }
        let mut made = [Value::none(); 8];
        let mut made_count = 0;
        let mut inside = false;
        let mut covered = usize::MAX;
        for (i, item) in list.get().elements.as_nodes().iter().enumerate() {
            let i = i as u32;
            let item = item.must();
            if !object {
                let mut source = Some(item);
                let mut lanes = None;
                if let Some(inner) = item.downcast::<BracedInitList>() {
                    if LaneList(element, Some(inner)) {
                        lanes = Some(inner);
                    }
                    source = inner.get().elements.as_nodes().first().copied().flatten();
                }
                let value = if let Some(lanes) = lanes {
                    crate::compat::cpp_try!(self.vector_list(element, lanes))
                } else if let Some(source) = source {
                    let value = crate::compat::cpp_try!(
                        self.operand(source, ConversionContext::ArrayElement)
                    );
                    crate::compat::cpp_try!(self.fit(&value, element))
                } else {
                    crate::compat::cpp_try!(self.zero_value(element))
                };
                let mut target: Place = zeroed();
                target.storage = if i == 0 {
                    base
                } else {
                    crate::compat::cpp_try!(self.backing_element_address(base, i, size, i8, i64))
                };
                let ty = crate::compat::cpp_try!(self.lowering_.storage_type(element));
                crate::compat::cpp_try!(self.store(ty, &value, &target));
                continue;
            }
            let dispatch = if guarded && i != 0 {
                crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindDispatch))
            } else {
                kNoId
            };
            let next = if dispatch != kNoId {
                crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd))
            } else {
                kNoId
            };
            let start = self.cleanups_.len();
            if dispatch != kNoId {
                inside = inside || self.region_open_.get();
                crate::compat::cpp_try!(self.enclose_element_region(&mut covered));
            }
            let split =
                dispatch != kNoId && (inside || (!persistent && self.full_expression_.get()));
            let enclosing = if split && self.region_open_.get() {
                self.region_entry_.get()
            } else {
                kNoId
            };
            let mut target = base;
            if i != 0 && !split {
                target =
                    crate::compat::cpp_try!(self.backing_element_address(base, i, size, i8, i64));
            }
            if dispatch != kNoId {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, dispatch));
                self.explicit_regions_.set(self.explicit_regions_.get() + 1);
            }
            if split {
                target =
                    crate::compat::cpp_try!(self.backing_element_address(base, i, size, i8, i64));
            }
            if let Some(nested) = Self::list_object(item) {
                crate::compat::cpp_try!(self.initializer_list_object(
                    nested,
                    target,
                    element_class,
                    owner,
                    persistent,
                    item.location,
                ));
            } else if item.kind == ExprKind::BracedInit && IsSubaggregate(element) {
                crate::compat::cpp_try!(self.materialize_extended(
                    item,
                    target,
                    owner,
                    persistent,
                    item.location,
                ));
            } else if item.kind == ExprKind::BracedInit {
                crate::compat::cpp_try!(self.materialize(item, target, item.location));
            } else {
                crate::compat::cpp_try!(
                    self.initialize_from(
                        item,
                        WithoutParentheses(item)
                            .get()
                            .facts
                            .get()
                            .must()
                            .conversion
                            .borrow(),
                        target,
                        item.location,
                    )
                );
            }
            if dispatch != kNoId {
                self.explicit_regions_.set(self.explicit_regions_.get() - 1);
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                let segment = self.region_segment_.get();
                self.region_segment_
                    .set(self.region_segment_.get() && enclosing == kNoId);
                crate::compat::cpp_try!(self.jump(next));
                self.region_segment_.set(segment);
                crate::compat::cpp_try!(self.place(dispatch));
                let contexts = enclosing != kNoId && !self.eh_contexts_.is_empty();
                let resumes = contexts && self.lowering_.platform_exception_lifetimes();
                if contexts
                    && !resumes
                    && let Some(attempt_index) = self.innermost_try()
                {
                    let attempt = self.eh_contexts_.at(attempt_index);
                    crate::compat::cpp_try!(self.emit_try_clauses(
                        attempt.statement,
                        attempt.chain_first,
                        attempt.chain_count,
                    ));
                    crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, kNoId));
                }
                let mut c = self.cleanups_.len();
                while c > start {
                    c -= 1;
                    let cleanup = self.cleanups_.at(c);
                    crate::compat::cpp_try!(self.destroy_local(&cleanup, kNoId, true));
                }
                let mut j = made_count;
                while j != 0 {
                    j -= 1;
                    crate::compat::cpp_try!(self.destroy(element, made[j], item.location, false));
                }
                if resumes {
                    self.region_segment_.set(false);
                    crate::compat::cpp_try!(self.emit_resume(false));
                    self.region_segment_.set(segment);
                } else if enclosing != kNoId {
                    crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                    if !contexts {
                        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                    }
                    self.region_segment_.set(false);
                    crate::compat::cpp_try!(self.jump(enclosing));
                    crate::compat::cpp_try!(
                        self.note_region(
                            self.builder_
                                .last_instruction(self.builder_.insertion_block()),
                        )
                    );
                    self.region_segment_.set(segment);
                } else {
                    crate::compat::cpp_try!(self.emit_resume(false));
                }
                crate::compat::cpp_try!(self.place(next));
            }
            if guarded {
                made[made_count] = target;
                made_count += 1;
            }
        }
        let mut saved = 0;
        if destroyed && guarded && !crate::compat::cpp_try!(self.destructor_may_throw(element)) {
            saved = self.element_values_.len() as u32 + 1;
            crate::compat::cpp_try!(self.element_values_.insert_copy(&made[..made_count]));
        }
        crate::compat::cpp_try!(self.finish_backing_array(
            list,
            base,
            array,
            (persistent, owner),
            &storage,
            saved,
        ));
        Ok(base)
    }

    fn backing_element_address(
        &self,
        base: Value,
        i: u32,
        size: u64,
        i8: IrType,
        i64: IrType,
    ) -> Result<Value, EmissionFailure> {
        let offset = crate::compat::cpp_try!(self.integer(i64, u64::from(i).wrapping_mul(size)));
        Ok(crate::compat::cpp_try!(self.index(
            i8,
            super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            base,
            &offset,
        ))
        .value)
    }

    pub fn finish_backing_array(
        &self,
        list: Node<'u, BracedInitList>,
        base: Value,
        array: &'u Type,
        (persistent, owner): (bool, Option<GraphRef<'u, Entity>>),
        storage: &Place,
        saved: u32,
    ) -> Result<(), EmissionFailure> {
        let element = array.element_type().must();
        if persistent && Self::needs_destruction(element) && ClassOfRef(element).is_some() {
            if crate::compat::cpp_try!(self.static_temporary(
                storage.storage.index,
                array,
                list.base_.location,
            )) {
            } else if self.static_local_.get() || self.lowering_.object_mode() {
                crate::compat::cpp_try!(self.register_destruction(
                    storage.storage.index,
                    array,
                    list.base_.location,
                    false,
                ));
            } else {
                crate::compat::cpp_try!(self.lowering_.finalize(
                    storage.storage.index,
                    array,
                    list.base_.location,
                    kNoId,
                ));
            }
        } else if !persistent && Self::destroyed_temporary(element) {
            if crate::compat::cpp_try!(self.temporary_alive(base, array, saved))
                && let Some(owner) = owner
            {
                self.extend_temporary(owner);
            }
            if self.full_expression_.get()
                && !self.region_open_.get()
                && ClassOfRef(element).is_some()
            {
                self.eager_pending_.set(false);
                crate::compat::cpp_try!(self.open_region(false, true));
            }
        } else if !persistent {
            crate::compat::cpp_try!(self.temporary_done(false));
        }
        Ok(())
    }

    pub fn enclose_element_region(&self, covered: &mut usize) -> Result<(), EmissionFailure> {
        if self.cleanups_.is_empty() {
            if self.region_open_.get() {
                crate::compat::cpp_try!(self.close_region());
            }
            return Ok(());
        }
        if !self.full_expression_.get() && !self.region_open_.get() {
            return Ok(());
        }
        if *covered == usize::MAX && self.region_open_.get() {
            *covered = self.cleanups_.len();
        }
        if self.region_open_.get() && *covered == self.cleanups_.len() {
            return Ok(());
        }
        crate::compat::cpp_try!(self.close_region());
        crate::compat::cpp_try!(self.open_region(false, true));
        *covered = self.cleanups_.len();
        Ok(())
    }

    pub fn counted_elements(
        &self,
        list: Node<'u, BracedInitList>,
        array: &'u Type,
        base: Value,
        persistent: bool,
        owner: Option<GraphRef<'u, Entity>>,
        storage: &Place,
    ) -> Result<Value, EmissionFailure> {
        let element = array.element_type().must();
        let i8 = IrType::scalar(IrKind::I8);
        let i64 = IrType::scalar(IrKind::I64);
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, list.base_.location));
        let mut count: Place = zeroed();
        count.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::InitlistConstructorIndex, i64)
        ));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &count));
        let cleanup =
            crate::compat::cpp_try!(self.new_block(BlockKind::InitlistConstructorCleanup));
        let mut covered = usize::MAX;
        for (i, item) in list.get().elements.as_nodes().iter().enumerate() {
            let i = i as u32;
            let item = item.must();
            let mut target = base;
            if i != 0 {
                crate::compat::cpp_try!(self.enclose_element_region(&mut covered));
                let value = crate::compat::cpp_try!(self.integer(i64, u64::from(i)));
                crate::compat::cpp_try!(self.store(i64, &value, &count));
                target =
                    crate::compat::cpp_try!(self.backing_element_address(base, i, size, i8, i64));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, cleanup));
                self.explicit_regions_.set(self.explicit_regions_.get() + 1);
            }
            if item.kind == ExprKind::BracedInit && IsSubaggregate(element) {
                crate::compat::cpp_try!(self.materialize_extended(
                    item,
                    target,
                    owner,
                    persistent,
                    item.location,
                ));
            } else if item.kind == ExprKind::BracedInit {
                crate::compat::cpp_try!(self.materialize(item, target, item.location));
            } else {
                crate::compat::cpp_try!(
                    self.initialize_from(
                        item,
                        WithoutParentheses(item)
                            .get()
                            .facts
                            .get()
                            .must()
                            .conversion
                            .borrow(),
                        target,
                        item.location,
                    )
                );
            }
            if i != 0 {
                self.explicit_regions_.set(self.explicit_regions_.get() - 1);
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            }
        }
        let value = crate::compat::cpp_try!(self.integer(i64, u64::from(list.elements.len())));
        crate::compat::cpp_try!(self.store(i64, &value, &count));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::InitlistConstructorEnd));
        let split = list.elements.len() > 1
            && (self.region_open_.get() || (!persistent && self.full_expression_.get()));
        let enclosing = if split && self.region_open_.get() {
            self.region_entry_.get()
        } else {
            kNoId
        };
        let segment = self.region_segment_.get();
        self.region_segment_
            .set(self.region_segment_.get() && enclosing == kNoId);
        crate::compat::cpp_try!(self.jump(end));
        self.region_segment_.set(false);
        crate::compat::cpp_try!(self.place(cleanup));
        let contexts = enclosing != kNoId && !self.eh_contexts_.is_empty();
        let resumes = contexts && self.lowering_.platform_exception_lifetimes();
        if contexts
            && !resumes
            && let Some(attempt_index) = self.innermost_try()
        {
            let attempt = self.eh_contexts_.at(attempt_index);
            crate::compat::cpp_try!(self.emit_try_clauses(
                attempt.statement,
                attempt.chain_first,
                attempt.chain_count,
            ));
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, kNoId));
        }
        let test =
            crate::compat::cpp_try!(self.new_block(BlockKind::InitlistConstructorCleanupCondition));
        crate::compat::cpp_try!(self.jump(test));
        crate::compat::cpp_try!(self.place(test));
        let made = crate::compat::cpp_try!(self.load(i64, &count));
        let body =
            crate::compat::cpp_try!(self.new_block(BlockKind::InitlistConstructorCleanupBody));
        let resume = crate::compat::cpp_try!(self.new_block(BlockKind::InitlistConstructorResume));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        let testvalue =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &made, &zero));
        crate::compat::cpp_try!(self.branch(&testvalue, body, resume));
        crate::compat::cpp_try!(self.place(body));
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let last = crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &made, &one, 0));
        crate::compat::cpp_try!(self.store(i64, &last, &count));
        let mut offset = last;
        if size != 1 {
            let size = crate::compat::cpp_try!(self.integer(i64, size));
            offset = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &offset, &size, 0));
        }
        let at = crate::compat::cpp_try!(self.index(
            i8,
            super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            base,
            &offset,
        ))
        .value;
        crate::compat::cpp_try!(self.destroy(element, at, list.base_.location, false));
        crate::compat::cpp_try!(self.jump(test));
        crate::compat::cpp_try!(self.place(resume));
        if enclosing != kNoId && !resumes {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            if !contexts {
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            }
            crate::compat::cpp_try!(self.jump(enclosing));
            crate::compat::cpp_try!(
                self.note_region(
                    self.builder_
                        .last_instruction(self.builder_.insertion_block()),
                )
            );
        } else {
            crate::compat::cpp_try!(self.emit_resume(false));
        }
        self.region_segment_.set(segment);
        crate::compat::cpp_try!(self.place(end));
        crate::compat::cpp_try!(self.finish_backing_array(
            list,
            base,
            array,
            (persistent, owner),
            storage,
            0,
        ));
        Ok(base)
    }

    pub fn chained_elements(
        &self,
        list: Node<'u, BracedInitList>,
        array: &'u Type,
        base: Value,
        persistent: bool,
        owner: Option<GraphRef<'u, Entity>>,
        storage: &Place,
    ) -> Result<Value, EmissionFailure> {
        let element = array.element_type().must();
        let i8 = IrType::scalar(IrKind::I8);
        let i64 = IrType::scalar(IrKind::I64);
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, list.base_.location));
        let (counted, mut count) =
            crate::compat::cpp_try!(self.push_counted(array, storage.storage, kNoId));
        let saved_members = self.aggregate_members_.get();
        let saved_regions = self.member_regions_.get();
        self.aggregate_members_.set(usize::MAX);
        let mut made = [Value::none(); 8];
        for (i, item) in list.get().elements.as_nodes().iter().enumerate() {
            let i = i as u32;
            let item = item.must();
            let first = self.cleanups_.len();
            let target = if i == 0 {
                base
            } else {
                crate::compat::cpp_try!(self.backing_element_address(base, i, size, i8, i64))
            };
            if let Some(nested) = Self::list_object(item) {
                crate::compat::cpp_try!(self.initializer_list_object(
                    nested,
                    target,
                    ClassOfRef(element),
                    owner,
                    persistent,
                    item.location,
                ));
            } else if item.kind == ExprKind::BracedInit && IsSubaggregate(element) {
                crate::compat::cpp_try!(self.materialize_extended(
                    item,
                    target,
                    owner,
                    persistent,
                    item.location,
                ));
            } else if item.kind == ExprKind::BracedInit {
                crate::compat::cpp_try!(self.materialize(item, target, item.location));
            } else {
                crate::compat::cpp_try!(
                    self.initialize_from(
                        item,
                        WithoutParentheses(item)
                            .get()
                            .facts
                            .get()
                            .must()
                            .conversion
                            .borrow(),
                        target,
                        item.location,
                    )
                );
            }
            let (result, updated) = self
                .element_count_
                .with_frame_out(count, || self.element_made(first));
            count = updated;
            crate::compat::cpp_try!(result);
            if i < 8 {
                made[i as usize] = target;
            }
        }
        self.aggregate_members_.set(saved_members);
        self.member_regions_.set(saved_regions);
        crate::compat::cpp_try!(self.end_counted(counted));
        let mut saved = 0;
        if list.elements.len() <= 8 && !crate::compat::cpp_try!(self.destructor_may_throw(element))
        {
            saved = self.element_values_.len() as u32 + 1;
            crate::compat::cpp_try!(
                self.element_values_
                    .insert_copy(&made[..list.elements.len() as usize])
            );
        }
        crate::compat::cpp_try!(self.finish_backing_array(
            list,
            base,
            array,
            (persistent, owner),
            storage,
            saved,
        ));
        Ok(base)
    }

    #[inline(never)]
    pub fn list_constructor_call(
        &self,
        constructor: &'u FunctionEntity,
        variant: EntryVariant,
        object: Value,
        list: Node<'u, BracedInitList>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let ty = constructor.base.r#type.get().must().canonical_type();
        let parameter = ty.param_list()[0];
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(constructor)));
        crate::compat::cpp_try!(self.begin_call(throws));
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        let list_type = if parameter.is_reference() {
            parameter.element_type().must()
        } else {
            parameter
        };
        let entity = ClassOfRef(list_type).must();
        let mut temporary: Place = zeroed();
        temporary.storage = if parameter.is_reference() {
            crate::compat::cpp_try!(self.temporary_storage(list_type, false, SlotKind::Arg))
        } else {
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(list_type));
            Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Argobj, storage)
            ))
        };
        let argument = crate::compat::cpp_try!(self.address_of(&temporary));
        crate::compat::cpp_try!(self.initializer_list_object(
            list,
            argument,
            Some(entity),
            None,
            false,
            location,
        ));
        let value = if parameter.is_reference()
            || !crate::compat::cpp_try!(self.lowering_.passed_directly(entity))
        {
            argument
        } else {
            temporary.storage
        };
        crate::compat::cpp_try!(self.arguments_.push(value));
        for i in 1..ty.param_count() {
            if constructor
                .default_arguments_slice()
                .is_none_or(|defaults| defaults[i as usize].is_null())
            {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a constructor call without an argument for a parameter",
                ))
                .into());
            }
            crate::compat::cpp_try!(self.push_default_argument(
                Some(constructor),
                i,
                ty.param_list()[i as usize],
                location,
            ));
        }
        crate::compat::cpp_try!(self.lowering_.demand(constructor, variant));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.entry_symbol(constructor, variant)
        ));
        crate::compat::cpp_try!(self.emit_call(
            IrType::scalar(IrKind::Void),
            callee,
            base,
            kNoId,
            throws,
            false,
        ));
        self.end_call(throws);
        Ok(())
    }
}
