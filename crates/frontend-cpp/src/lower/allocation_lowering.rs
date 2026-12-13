//! Source-order translation of dev/src/lower/allocation_lowering.cpp.
#![forbid(unsafe_code)]

use super::aggregates_h::IsAggregateClass;
use super::ast_expressions_h::{BracedInitList, DeleteExpr, Expr, ExprKind, NewExpr};
use super::ast_types_h::InitializerKind;
use super::conversions_h::IsVoid;
use super::entity_records_h::{ClassEntity, NamespaceEntity};
use super::expression_facts_h::{kFolded, kSizedArrayDelete};
use super::function_lowering_cpp::EmissionFailure;
use super::function_lowering_h::{
    AddressPath, AddressPathRoot, ArrayNewShape, Cleanup, ConversionContext, EhContext,
    FunctionLowering, Place, RValue,
};
use super::function_records_h::FunctionEntity;
use super::fundamental_type_h::FundamentalType;
use super::integral_arithmetic_h::{IntegralKind, IntegralKindOf};
use super::lowir_instruction_h::{Literal, Value, kNoId};
use super::lowir_local_kinds_h::{BlockKind, SlotKind};
use super::lowir_types_h::{
    BinaryOp, ComparePredicate, ConvertOp, Opcode, Type as IrType, TypeKind as IrKind, ValueKind,
    integer_bits,
};
use super::member_pointer_representation_cpp::AbiWordType;
use super::program_lowering_h::EntryVariant;
use super::semantic_graph_h::ScopeKind;
use super::semantic_types_h::{Type, TypeKind};
use super::target_model_h::{cxx_abi, data_layout};
use crate::ast_expressions_h::WithoutParentheses;
use crate::compat::node::{Must as _, Node};
use std::ptr;

fn ElementClass(mut ty: &Type) -> Option<&ClassEntity> {
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ty.unqualified_type().class_entity()
}
fn SignedCount(ty: &Type) -> bool {
    let mut kind = IntegralKind::new(0, false, false, false);
    IntegralKindOf(ty, &mut kind) && kind.is_signed && kind.bits > 1
}
fn ReservedPlacement(function: &FunctionEntity) -> bool {
    let parameters = function.base.r#type.get().must().canonical_type();
    let owner = function.base.owner.get();
    let global = !function.member.get()
        && owner.is_some_and(|owner| {
            owner.kind == ScopeKind::Namespace
                && owner
                    .entity
                    .handle()
                    .is_some_and(|entity| entity.cast::<NamespaceEntity>().depth.get() == 0)
        });
    global
        && !function.templated.get()
        && function.primary.is_null()
        && !parameters.variadic
        && parameters.param_count() == 2
        && parameters.param_list()[1].kind == TypeKind::Pointer
        && IsVoid(parameters.param_list()[1].pointee().must())
        && parameters.param_list()[1].pointee().must().cv == 0
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn array_new_shape(
        &self,
        expr: Node<'u, NewExpr>,
    ) -> Result<ArrayNewShape<'u>, EmissionFailure> {
        let expr_facts = expr.get().base_.facts.get().must();
        let function = expr_facts.entity.get_as::<FunctionEntity>();
        let mut per_element: u64 = 1;
        let mut element = expr_facts.target().must();
        while let Some(inner) = element.array_element() {
            per_element = per_element.wrapping_mul(element.bound);
            element = inner;
        }
        let element_size =
            crate::compat::cpp_try!(self.lowering_.size_of(element, expr.base_.location));
        let stride = element_size.wrapping_mul(per_element);
        let cookie = self.array_cookie(
            element,
            expr_facts.flags() & kSizedArrayDelete != 0,
            function,
        );
        let cookie_bytes = if cookie {
            u64::from(cxx_abi(self.program_.target()).word_bytes).max(crate::compat::cpp_try!(
                self.lowering_.alignment_of(element, expr.base_.location)
            ))
        } else {
            0
        };
        let count = WithoutParentheses(expr.get().count.node().must());
        let facts = count.get().facts.get().must();
        let constant = facts.flags() & kFolded != 0 || count.kind == ExprKind::Literal;
        let value = if constant { facts.value() } else { 0 };
        let count_type = facts
            .conversion
            .borrow()
            .and_then(|conversion| conversion.result.borrow())
            .unwrap_or_else(|| facts.r#type.get().must().unqualified_type());
        let list = expr
            .get()
            .initializer
            .get()
            .filter(|init| init.kind == InitializerKind::Braced)
            .and_then(|init| init.get().expression.get())
            .map(|list| list.cast::<BracedInitList>());
        let listed = list
            .and_then(|list| list.get().base_.facts.get())
            .map(|facts| facts.r#type.get().must())
            .filter(|ty| ty.kind == TypeKind::Array)
            .map_or(0, |ty| ty.bound);
        let maximum = if data_layout(self.program_.target()).pointer_bytes == 4 {
            i32::MAX as u64
        } else {
            i64::MAX as u64
        };
        let largest = maximum
            .wrapping_sub(cookie_bytes)
            .checked_div(stride)
            .unwrap_or(maximum);
        Ok(ArrayNewShape {
            element,
            count: Some(count),
            count_type: Some(count_type),
            per_element,
            element_size,
            stride,
            cookie_bytes,
            value,
            listed,
            largest,
            cookie,
            constant,
        })
    }

    pub fn count_may_be_invalid(
        &self,
        shape: &ArrayNewShape<'u>,
        limit: &mut u64,
    ) -> Result<bool, EmissionFailure> {
        let count = shape.count.must();
        let ty = if shape.constant {
            count.get().facts.get().must().r#type.get().must()
        } else {
            shape.count_type.must()
        };
        let is_signed = SignedCount(ty);
        let bits =
            crate::compat::cpp_try!(self.lowering_.size_of(ty, count.location)).wrapping_mul(8);
        *limit = shape.largest;
        if shape.constant {
            return Ok((is_signed && bits <= 64 && (shape.value as i64) < 0)
                || shape.value > *limit
                || shape.value < shape.listed);
        }
        if shape.listed != 0 || is_signed {
            return Ok(true);
        }
        Ok(bits >= 64 || ((1u64 << bits) - 1) > *limit)
    }

    #[inline(never)]
    pub fn length_may_throw(&self, expr: Node<'u, NewExpr>) -> Result<bool, EmissionFailure> {
        let mut limit = 0;
        if expr.count.is_null() {
            return Ok(false);
        }
        let function = expr
            .get()
            .base_
            .facts
            .get()
            .must()
            .entity
            .get_as::<FunctionEntity>()
            .must();
        if crate::compat::cpp_try!(self.lowering_.function_nothrow(function))
            && !ReservedPlacement(function)
        {
            return Ok(false);
        }
        let shape = crate::compat::cpp_try!(self.array_new_shape(expr));
        self.count_may_be_invalid(&shape, &mut limit)
    }

    pub fn array_cookie(
        &self,
        element: &'u Type,
        sized: bool,
        allocation: Option<&'u FunctionEntity>,
    ) -> bool {
        let Some(entity) = ElementClass(element) else {
            return false;
        };
        if let Some(allocation) = allocation
            && !allocation.member.get()
        {
            let signature = allocation.base.r#type.get().must().canonical_type();
            let second = if signature.param_count() == 2 {
                Some(signature.param_list()[1])
            } else {
                None
            };
            if let Some(second) = second
                && !signature.variadic
                && second.kind == TypeKind::Pointer
                && second.cv == 0
                && second.element_type().must().kind == TypeKind::Fundamental
                && second.element_type().must().cv == 0
                && second.element_type().must().fundamental == FundamentalType::Void
            {
                return false;
            }
        }
        sized
            || entity
                .destructor
                .get()
                .is_some_and(|destructor| !destructor.trivial.get())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn tests_allocation(&self, expr: Node<'u, NewExpr>) -> Result<bool, EmissionFailure> {
        let work = !expr.initializer.is_null()
            || expr
                .constructor
                .get()
                .is_some_and(|constructor| !constructor.trivial.get());
        if !expr.count.is_null() {
            return Ok(false);
        }
        let function = expr
            .get()
            .base_
            .facts
            .get()
            .must()
            .entity
            .get_as::<FunctionEntity>()
            .must();
        Ok(
            crate::compat::cpp_try!(self.lowering_.function_nothrow(function))
                && !ReservedPlacement(function)
                && work,
        )
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn free_storage(
        &self,
        deallocator: Option<&'u FunctionEntity>,
        raw: Value,
        size: &RValue,
        location: u32,
        placement: u32,
        alignment: u64,
    ) -> Result<(), EmissionFailure> {
        let Some(deallocator) = deallocator else {
            return Err(
                crate::compat::cpp_try!(super::program_lowering_h::LoweringError::new(
                    location,
                    c"no deallocation function matches the allocation function",
                ))
                .into(),
            );
        };
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(raw));
        let count = deallocator
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_count();
        for i in 1..count {
            let value = if placement != 0 {
                let index = placement.wrapping_sub(2).wrapping_add(i) as usize;
                if index >= self.element_values_.len() {
                    use super::internal_error_h::InternalError;
                    // The frozen braced-array path can supply only a saved
                    // size for a sized aligned deallocator. There is no
                    // initialized source argument at the next index.
                    return Err(EmissionFailure::Internal(crate::compat::cpp_try!(
                        InternalError::from_cstr(
                            c"missing saved deallocation argument",
                            InternalError::kNoLocation,
                        )
                    )));
                }
                self.element_values_.at(index)
            } else if i == u32::from(deallocator.alignment_parameter.get()) {
                crate::compat::cpp_try!(
                    self.integer(AbiWordType(self.program_.target()), alignment)
                )
                .value
            } else {
                size.value
            };
            crate::compat::cpp_try!(self.arguments_.push(value));
        }
        crate::compat::cpp_try!(self.lowering_.demand(deallocator, EntryVariant::Complete));
        let symbol = crate::compat::cpp_try!(self.lowering_.function_symbol(deallocator));
        crate::compat::cpp_try!(self.emit_call(
            IrType::scalar(IrKind::Void),
            Value::symbol(symbol),
            base,
            kNoId,
            false,
            false,
        ));
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn constant_value(&self, ty: IrType, bits: u64) -> Result<RValue, EmissionFailure> {
        self.constant(ty, bits)
    }

    #[inline(never)]
    pub fn null_member_pointer_elements(
        &self,
        elements: &RValue,
        element: &'u Type,
        count: &RValue,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let i64 = AbiWordType(self.program_.target());
        let i8 = IrType::scalar(IrKind::I8);
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let mut index_slot: Place = crate::compat::zeroed::zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::NullMemberIndex, i64)
        ));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &index_slot));
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::NullMemberCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::NullMemberBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::NullMemberEnd));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let i = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let test = crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, i64, &i, count));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let size = crate::compat::cpp_try!(self.integer(i64, size));
        let offset = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &i, &size, 0));
        let at = crate::compat::cpp_try!(self.index(
            i8,
            super::ir_symbol_model_h::IPK_NONE.0,
            elements.value,
            &offset,
        ))
        .value;
        crate::compat::cpp_try!(self.null_data_member_pointers(element, at, 0, true));
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let next = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i64, &i, &one, 0));
        crate::compat::cpp_try!(self.store(i64, &next, &index_slot));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(end));
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn allocation_arguments(
        &self,
        expr: Node<'u, NewExpr>,
        function: &'u FunctionEntity,
    ) -> Result<(), EmissionFailure> {
        let signature = function.base.r#type.get().must().canonical_type();
        if expr.implicit_alignment.get() != 0 {
            let alignment = crate::compat::cpp_try!(self.integer(
                AbiWordType(self.program_.target()),
                u64::from(expr.implicit_alignment.get()),
            ));
            crate::compat::cpp_try!(self.arguments_.push(alignment.value));
        }
        let first = if expr.implicit_alignment.get() != 0 {
            2
        } else {
            1
        };
        let placement = expr.get().placement.as_nodes();
        let params = signature.param_list();
        for (i, &arg) in placement.iter().enumerate() {
            let parameter = (i as u32).wrapping_add(first);
            crate::compat::cpp_try!(self.push_argument(
                arg.must(),
                if parameter < signature.param_count() {
                    Some(params[parameter as usize])
                } else {
                    None
                },
            ));
        }
        for i in first.wrapping_add(placement.len() as u32)..signature.param_count() {
            crate::compat::cpp_try!(self.push_default_argument(
                Some(function),
                i,
                params[i as usize],
                expr.base_.location,
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn allocation_result(
        &self,
        function: &'u FunctionEntity,
        base: usize,
    ) -> Result<Value, EmissionFailure> {
        if ReservedPlacement(function) {
            let result = self.arguments_.at(base + 1);
            self.arguments_.truncate(base);
            return Ok(result);
        }
        crate::compat::cpp_try!(self.lowering_.demand(function, EntryVariant::Complete));
        // GNU evaluates the potentially throwing query before the symbol demand.
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(function)));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.function_symbol(function)
        ));
        let pointer = self.program_.pointer_type();
        self.emit_call(pointer, callee, base, kNoId, throws, false)
    }

    #[inline(never)]
    pub fn allocation(&self, expr: Node<'u, NewExpr>) -> Result<RValue, EmissionFailure> {
        if !expr.count.is_null() {
            return self.array_allocation(expr);
        }
        let facts = expr.get().base_.facts.get().must();
        let function = facts.entity.get_as::<FunctionEntity>().must();
        let ty = facts.target().must();
        let i64 = AbiWordType(self.program_.target());
        let bytes = crate::compat::cpp_try!(self.lowering_.size_of(ty, expr.base_.location));
        let size = if bytes <= 0x7fffffff && integer_bits(i64.kind()) > 32 {
            let value = crate::compat::cpp_try!(self.integer(IrType::scalar(IrKind::I32), bytes));
            crate::compat::cpp_try!(self.convert_op(ConvertOp::SExt, i64, &value))
        } else {
            crate::compat::cpp_try!(self.integer(i64, bytes))
        };
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(size.value));
        crate::compat::cpp_try!(self.allocation_arguments(expr, function));
        let entity = ty.unqualified_type().class_entity();
        let mut deallocator = expr.get().deallocation.get();
        if deallocator.is_some()
            && !crate::compat::cpp_try!(self.initialization_may_throw(expr, entity))
        {
            deallocator = None;
        }
        let mut placement_values = 0;
        if deallocator.is_some() && !expr.placement.is_empty() {
            placement_values = self.element_values_.len() as u32 + 1;
            crate::compat::cpp_try!(
                self.arguments_
                    .with_range(base + 1.., |args| self.element_values_.insert_copy(args))
            );
        }
        let pointer = self.program_.pointer_type();
        let object = RValue {
            value: crate::compat::cpp_try!(self.allocation_result(function, base)),
            r#type: pointer,
        };
        let placement = ReservedPlacement(function);
        let mut end = kNoId;
        if crate::compat::cpp_try!(self.tests_allocation(expr)) {
            if self.tracked_.get().active
                && self.region_open_.get()
                && self.explicit_regions_.get() == 0
            {
                crate::compat::cpp_try!(self.close_region());
            }
            let initialize = crate::compat::cpp_try!(self.new_block(BlockKind::NewInit));
            end = crate::compat::cpp_try!(self.new_block(BlockKind::NewEnd));
            let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
            let test = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Ne,
                pointer,
                &object,
                &zero,
            ));
            crate::compat::cpp_try!(self.branch(&test, initialize, end));
            crate::compat::cpp_try!(self.place(initialize));
        }
        if deallocator.is_none() || placement {
            crate::compat::cpp_try!(self.allocation_initializer(expr, ty, entity, &object));
            if end != kNoId {
                crate::compat::cpp_try!(self.jump(end));
                crate::compat::cpp_try!(self.place(end));
            }
            return Ok(object);
        }
        let opened = self.full_expression_.get()
            && self.eager_pending_.get()
            && self.segment_temporaries_.get()
            && !self.region_open_.get()
            && self.explicit_regions_.get() == 0
            && !self.tracked_.get().active
            && end == kNoId;
        if opened {
            crate::compat::cpp_try!(self.open_region(true, false));
            crate::compat::cpp_try!(self.close_region());
        }
        let freed = self.cleanups_.len();
        if self.tracked_.get().active {
            let mut value = self.tracked_.get();
            value.construction = true;
            self.tracked_.set(value);
        }
        let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
        cleanup.storage = object.value;
        cleanup.r#type = Some(ty);
        cleanup.unwind = kNoId;
        cleanup.shared_return = kNoId;
        cleanup.conditional = kNoId;
        cleanup.flag = kNoId;
        cleanup.saved_elements = placement_values;
        crate::compat::cpp_try!(self.cleanups_.push(cleanup));
        {
            let at_index = self.cleanups_.len() - 1;
            let mut updated = self.cleanups_.at(at_index);
            updated.deallocator = deallocator;
            self.cleanups_.set_at(at_index, updated);
        }
        crate::compat::cpp_try!(self.split_region());
        let saved_members = self.aggregate_members_.get();
        let saved_regions = self.member_regions_.get();
        crate::compat::cpp_try!(self.element_count_.with_cleared(|| {
            let stored = if let Some(entity) = entity
                && expr.constructor.is_null()
                && IsAggregateClass(entity)
            {
                self.cleanups_.len()
            } else {
                usize::MAX
            };
            self.aggregate_members_.set(stored);
            self.member_regions_.set(false);
            self.allocation_initializer(expr, ty, entity, &object)
        }));
        self.aggregate_members_.set(saved_members);
        self.member_regions_.set(saved_regions);
        crate::compat::cpp_try!(self.end_counted(freed));
        if end != kNoId {
            crate::compat::cpp_try!(self.jump(end));
            crate::compat::cpp_try!(self.place(end));
        }
        if opened
            && self.full_expression_.get()
            && !self.region_open_.get()
            && self.explicit_regions_.get() == 0
        {
            let entry = if self.eh_contexts_.is_empty() {
                crate::compat::cpp_try!(self.unwind_entry(freed))
            } else {
                crate::compat::cpp_try!(self.region_landing(freed))
            };
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, entry));
            self.region_open_.set(true);
            self.eager_pending_.set(false);
            self.region_depth_.set(freed);
            self.region_entry_.set(entry);
            self.regions_opened_
                .set(self.regions_opened_.get().wrapping_add(1));
            self.open_serial_.set(self.regions_opened_.get());
        }
        Ok(object)
    }

    pub fn initialization_may_throw(
        &self,
        expr: Node<'u, NewExpr>,
        entity: Option<&'u ClassEntity>,
    ) -> Result<bool, EmissionFailure> {
        let hidden = self.hidden_eh_.get();
        self.hidden_eh_.set(false);
        let init = expr.get().initializer.get();
        let constructor = if entity.is_some() {
            expr.get().constructor.get()
        } else {
            None
        };
        let mut throws = constructor.is_some_and(|c| !c.trivial.get())
            && crate::compat::cpp_try!(self.call_may_throw(constructor));
        if !throws
            && let Some(constructor) = constructor
            && !constructor.default_arguments.is_null()
        {
            let written = if let Some(init) = init
                && init.kind == InitializerKind::Parenthesized
            {
                init.arguments.len()
            } else {
                0
            };
            let mut i = written;
            while i < constructor
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_count()
                && !throws
            {
                throws = constructor
                    .default_arguments_slice()
                    .is_some_and(|defaults| !defaults[i as usize].is_null())
                    && {
                        let argument = crate::compat::cpp_try!(
                            self.lowering_.default_argument(constructor, i)
                        );
                        crate::compat::cpp_try!(self.may_throw(argument))
                    };
                i += 1;
            }
        }
        if !throws {
            throws = crate::compat::cpp_try!(self.initializer_may_throw(init));
        }
        if !throws
            && let Some(entity) = entity
            && constructor.is_none()
            && IsAggregateClass(entity)
        {
            throws = crate::compat::cpp_try!(self.omitted_may_throw(entity, 0));
        }
        self.hidden_eh_.set(hidden);
        Ok(throws)
    }

    pub fn allocation_initializer(
        &self,
        expr: Node<'u, NewExpr>,
        ty: &'u Type,
        entity: Option<&'u ClassEntity>,
        object: &RValue,
    ) -> Result<(), EmissionFailure> {
        let init = expr.get().initializer.get();
        let saved = self.aggregate_extension_.get();
        let saved_overlap = self.overlapping_empty_.get();
        if entity.is_some_and(|e| e.empty.get()) && !expr.placement.is_empty() {
            self.overlapping_empty_.set(true);
        }
        self.aggregate_extension_.set(None);
        if let Some(entity) = entity {
            let list = init
                .filter(|init| init.kind == InitializerKind::Braced)
                .and_then(|init| init.get().expression.get())
                .map(|list| list.cast::<BracedInitList>());
            let mut count = 0;
            if let Some(list_node) = list
                && expr.constructor.is_null()
                && IsAggregateClass(entity)
                && !list_node.elements.is_empty()
            {
                let mut next = 0;
                if crate::compat::cpp_try!(self.helper_shape(entity, list, &mut count)) {
                    crate::compat::cpp_try!(self.aggregate_helper_call(
                        entity,
                        count,
                        object.value,
                        (list, &mut next),
                        expr.base_.location,
                        0,
                    ));
                } else {
                    crate::compat::cpp_try!(self.structured_class(
                        entity,
                        ty.cv,
                        object.value,
                        list,
                        &mut next,
                        expr.base_.location,
                    ));
                }
            } else if let Some(list_node) = list
                && list_node.elements.is_empty()
                && expr.constructor.is_null()
                && IsAggregateClass(entity)
                && crate::compat::cpp_try!(self.lowering_.empty_list_constructs(entity, 0))
            {
                let path = AddressPath {
                    root: AddressPathRoot::Value,
                    base: object.value,
                    first_step: self.path_steps_.len(),
                };
                crate::compat::cpp_try!(self.aggregate_object(
                    ty,
                    &path,
                    list,
                    false,
                    expr.base_.location,
                ));
            } else if let Some(list_node) = list
                && list_node.elements.is_empty()
            {
                crate::compat::cpp_try!(self.value_initialize(
                    ty,
                    object.value,
                    expr.get().constructor.get(),
                    EntryVariant::Complete,
                    expr.base_.location,
                ));
            } else {
                crate::compat::cpp_try!(self.construct(
                    ty,
                    object.value,
                    init,
                    expr.get().constructor.get(),
                    EntryVariant::Complete,
                    expr.base_.location,
                ));
            }
        } else if let Some(init) = init {
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = object.value;
            if init.kind == InitializerKind::Parenthesized && init.arguments.is_empty() {
                let value = crate::compat::cpp_try!(self.zero_value(ty));
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
                crate::compat::cpp_try!(self.store(storage, &value, &place));
            } else {
                crate::compat::cpp_try!(self.initialize_storage(
                    ty,
                    &place,
                    init,
                    expr.base_.location,
                ));
            }
        }
        self.aggregate_extension_.set(saved);
        self.overlapping_empty_.set(saved_overlap);
        Ok(())
    }

    pub fn invalid_length(&self, invalid: Option<&RValue>) -> Result<(), EmissionFailure> {
        let void_type = IrType::scalar(IrKind::Void);
        let mut valid = kNoId;
        if let Some(invalid) = invalid {
            crate::compat::cpp_try!(self.before_throwing_call());
            let fail = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayNewLengthInvalid));
            valid = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayNewLengthValid));
            crate::compat::cpp_try!(self.branch(invalid, fail, valid));
            crate::compat::cpp_try!(self.place(fail));
        }
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_
                .runtime_function(super::program_lowering_h::RuntimeFunction::BadArrayNewLength)
        ));
        crate::compat::cpp_try!(self.emit_call(
            void_type,
            callee,
            self.arguments_.len(),
            kNoId,
            true,
            false,
        ));
        if valid == kNoId {
            return Ok(());
        }
        crate::compat::cpp_try!(self.terminate(&super::lowir_builder_cpp::make_instruction(
            Opcode::Unreachable,
            void_type
        )));
        crate::compat::cpp_try!(self.place(valid));
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn array_allocation(&self, expr: Node<'u, NewExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let function = facts.entity.get_as::<FunctionEntity>().must();
        let ty = facts.target().must();
        let shape = crate::compat::cpp_try!(self.array_new_shape(expr));
        let per_element = shape.per_element;
        let element = shape.element;
        let element_size = shape.element_size;
        let stride = shape.stride;
        let entity = ElementClass(ty);
        let cookie = shape.cookie;
        let cookie_bytes = shape.cookie_bytes;
        let i64 = AbiWordType(self.program_.target());
        let constant = shape.constant;
        let init = expr.get().initializer.get();
        let list = init
            .filter(|init| init.kind == InitializerKind::Braced)
            .and_then(|init| init.get().expression.get())
            .map(|list| list.cast::<BracedInitList>());
        let listed = shape.listed;
        let mut limit = 0;
        let checked = crate::compat::cpp_try!(self.count_may_be_invalid(&shape, &mut limit));
        let pointer = self.program_.pointer_type();
        let nothrow = crate::compat::cpp_try!(self.lowering_.function_nothrow(function))
            && !ReservedPlacement(function);
        let mut end = kNoId;
        let mut value_slot: Place = crate::compat::zeroed::zeroed();
        if nothrow && checked {
            value_slot.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Call, pointer)
            ));
            end = crate::compat::cpp_try!(self.new_block(BlockKind::NewEnd));
        }
        let (size, size_slot, count_value) = crate::compat::cpp_try!(self.array_allocation_size(
            expr,
            &shape,
            (pointer, i64),
            (checked, limit),
            (nothrow, end),
            &value_slot
        ));
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(size.value));
        crate::compat::cpp_try!(self.allocation_arguments(expr, function));
        let mut placement_values = 0;
        if !expr.deallocation.is_null() && !expr.placement.is_empty() {
            placement_values = self.element_values_.len() as u32 + 1;
            crate::compat::cpp_try!(
                self.arguments_
                    .with_range(base + 1.., |args| self.element_values_.insert_copy(args))
            );
        }
        let raw = RValue {
            r#type: pointer,
            value: crate::compat::cpp_try!(self.allocation_result(function, base)),
        };
        if nothrow {
            if end == kNoId {
                value_slot.storage = Value::slot(crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::Call, pointer)
                ));
            }
            crate::compat::cpp_try!(self.store(pointer, &raw, &value_slot));
            let initialize = crate::compat::cpp_try!(self.new_block(BlockKind::NewInit));
            if end == kNoId {
                end = crate::compat::cpp_try!(self.new_block(BlockKind::NewEnd));
            }
            let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, pointer, &raw, &zero));
            crate::compat::cpp_try!(self.branch(&test, initialize, end));
            crate::compat::cpp_try!(self.place(initialize));
        }
        let mut known_size: RValue = crate::compat::zeroed::zeroed();
        if size_slot != kNoId {
            let mut slot: Place = crate::compat::zeroed::zeroed();
            slot.storage = Value::slot(size_slot);
            known_size = crate::compat::cpp_try!(self.load(i64, &slot));
        }
        let (elements, count) = crate::compat::cpp_try!(self.array_allocation_cookie(
            &shape,
            i64,
            raw,
            known_size,
            count_value,
            entity
        ));
        let value_init = init
            .is_some_and(|i| i.kind == InitializerKind::Parenthesized && i.arguments.is_empty())
            || list.is_some();
        let constructor = expr.get().constructor.get();
        let constructs = entity.is_some()
            && constructor.is_some_and(|c| !c.trivial.get() && !self.does_nothing(c));
        let listed_elements = listed.wrapping_mul(per_element);
        let trailing = !constant || count_value.wrapping_mul(per_element) > listed_elements;
        let mut freed = usize::MAX;
        let mut rest = elements;
        if listed != 0 {
            let hidden = self.hidden_eh_.get();
            self.hidden_eh_.set(false);
            let rest_throws =
                trailing && constructs && crate::compat::cpp_try!(self.call_may_throw(constructor));
            self.hidden_eh_.set(hidden);
            freed = crate::compat::cpp_try!(self.new_list_elements(
                expr,
                list.must(),
                &elements,
                (&raw, &size),
                placement_values,
                rest_throws,
            ));
            let offset = crate::compat::cpp_try!(self.integer(i64, listed.wrapping_mul(stride)));
            rest = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                super::ir_symbol_model_h::IPK_NONE.0,
                elements.value,
                &offset,
            ));
        }
        let listed_bytes = listed.wrapping_mul(stride);
        let rest_bytes = |f: &Self| -> Result<RValue, EmissionFailure> {
            let mut bytes = if constant {
                crate::compat::cpp_try!(f.integer(
                    i64,
                    count_value.wrapping_mul(stride).wrapping_add(cookie_bytes),
                ))
            } else {
                known_size
            };
            if cookie_bytes != 0 {
                let cookie = crate::compat::cpp_try!(f.integer(i64, cookie_bytes));
                bytes = crate::compat::cpp_try!(f.binary(BinaryOp::Sub, i64, &bytes, &cookie, 0));
            }
            if listed_bytes != 0 {
                let listed = crate::compat::cpp_try!(f.integer(i64, listed_bytes));
                f.binary(BinaryOp::Sub, i64, &bytes, &listed, 0)
            } else {
                Ok(bytes)
            }
        };
        let rest_count = |f: &Self| -> Result<RValue, EmissionFailure> {
            if constant {
                return f.constant_value(
                    i64,
                    count_value
                        .wrapping_mul(per_element)
                        .wrapping_sub(listed_elements),
                );
            }
            let all = if cookie || entity.is_some() {
                count
            } else {
                let size = crate::compat::cpp_try!(f.integer(i64, element_size));
                crate::compat::cpp_try!(f.binary(BinaryOp::UDiv, i64, &known_size, &size, 0))
            };
            if listed_elements != 0 {
                let listed = crate::compat::cpp_try!(f.integer(i64, listed_elements));
                f.binary(BinaryOp::Sub, i64, &all, &listed, 0)
            } else {
                Ok(all)
            }
        };
        if trailing
            && value_init
            && (entity.is_none()
                || constructor.is_none_or(|c| c.implicit.get() || c.defaulted.get()))
        {
            let bytes = crate::compat::cpp_try!(rest_bytes(self));
            crate::compat::cpp_try!(self.zero_bytes_dynamic(&rest, &bytes));
        }
        if trailing
            && value_init
            && crate::compat::cpp_try!(self.lowering_.holds_data_member_pointer(Some(element)))
            && (entity.is_none()
                || constructor.is_none_or(|c| c.implicit.get() || c.defaulted.get()))
        {
            let count = crate::compat::cpp_try!(rest_count(self));
            crate::compat::cpp_try!(self.null_member_pointer_elements(
                &rest,
                element,
                &count,
                expr.base_.location,
            ));
        }
        if (trailing || (constant && count_value == 0)) && constructs {
            let count = crate::compat::cpp_try!(rest_count(self));
            crate::compat::cpp_try!(self.construct_new_elements(
                element,
                (&rest, &count),
                (&raw, &size),
                (
                    constructor,
                    if freed != usize::MAX {
                        None
                    } else {
                        expr.get().deallocation.get()
                    }
                ),
                expr.base_.location,
                if freed != usize::MAX {
                    0
                } else {
                    placement_values
                },
            ));
        }
        if freed != usize::MAX {
            crate::compat::cpp_try!(self.end_counted(freed));
        }
        if end == kNoId {
            return Ok(elements);
        }
        crate::compat::cpp_try!(self.store(pointer, &elements, &value_slot));
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(end));
        self.load(pointer, &value_slot)
    }

    fn array_allocation_cookie(
        &self,
        shape: &ArrayNewShape<'u>,
        i64: IrType,
        raw: RValue,
        known_size: RValue,
        count_value: u64,
        entity: Option<&'u ClassEntity>,
    ) -> Result<(RValue, RValue), EmissionFailure> {
        let constant = shape.constant;
        let cookie = shape.cookie;
        let cookie_bytes = shape.cookie_bytes;
        let element_size = shape.element_size;
        let per_element = shape.per_element;
        let mut elements = raw;
        let mut count: RValue = crate::compat::zeroed::zeroed();
        if cookie {
            let bytes = crate::compat::cpp_try!(self.integer(i64, cookie_bytes));
            elements = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                super::ir_symbol_model_h::IPK_NONE.0,
                raw.value,
                &bytes,
            ));
            if constant {
                count = crate::compat::cpp_try!(
                    self.constant_value(i64, count_value.wrapping_mul(per_element))
                );
            } else {
                let bytes = crate::compat::cpp_try!(self.integer(i64, cookie_bytes));
                let element_bytes = crate::compat::cpp_try!(self.binary(
                    BinaryOp::Sub,
                    i64,
                    &known_size,
                    &bytes,
                    0,
                ));
                let size = crate::compat::cpp_try!(self.integer(i64, element_size));
                count = crate::compat::cpp_try!(self.binary(
                    BinaryOp::UDiv,
                    i64,
                    &element_bytes,
                    &size,
                    0,
                ));
            }
            let mut header: Place = crate::compat::zeroed::zeroed();
            let word_bytes = u64::from(cxx_abi(self.program_.target()).word_bytes);
            header.storage = if cookie_bytes == word_bytes {
                raw.value
            } else {
                let offset = crate::compat::cpp_try!(
                    self.integer(i64, cookie_bytes.wrapping_sub(word_bytes))
                );
                crate::compat::cpp_try!(self.index(
                    IrType::scalar(IrKind::I8),
                    super::ir_symbol_model_h::IPK_NONE.0,
                    raw.value,
                    &offset,
                ))
                .value
            };
            crate::compat::cpp_try!(self.store(i64, &count, &header));
        } else if entity.is_some() && !constant {
            let size = crate::compat::cpp_try!(self.integer(i64, element_size));
            count =
                crate::compat::cpp_try!(self.binary(BinaryOp::UDiv, i64, &known_size, &size, 0));
        }

        Ok((elements, count))
    }

    fn array_allocation_size(
        &self,
        expr: Node<'u, NewExpr>,
        shape: &ArrayNewShape<'u>,
        (pointer, i64): (IrType, IrType),
        (checked, limit): (bool, u64),
        (nothrow, end): (bool, u32),
        value_slot: &Place,
    ) -> Result<(RValue, u32, u64), EmissionFailure> {
        let constant = shape.constant;
        let stride = shape.stride;
        let cookie_bytes = shape.cookie_bytes;
        let listed = shape.listed;
        let null_length = |f: &Self, invalid: &RValue, end: u32| -> Result<(), EmissionFailure> {
            let fail = crate::compat::cpp_try!(f.new_block(BlockKind::ArrayNewLengthInvalid));
            let valid = crate::compat::cpp_try!(f.new_block(BlockKind::ArrayNewLengthValid));
            crate::compat::cpp_try!(f.branch(invalid, fail, valid));
            crate::compat::cpp_try!(f.place(fail));
            let zero = crate::compat::cpp_try!(f.integer(pointer, 0));
            crate::compat::cpp_try!(f.store(pointer, &zero, value_slot));
            crate::compat::cpp_try!(f.jump(end));
            crate::compat::cpp_try!(f.place(valid));
            Ok(())
        };
        let mut count_value = 0u64;
        let mut size_slot = kNoId;
        let mut size;
        if constant {
            count_value = shape.value;
            if checked && nothrow {
                let right = crate::compat::cpp_try!(self.integer(i64, 0));
                let left = crate::compat::cpp_try!(self.integer(i64, 0));
                let invalid =
                    crate::compat::cpp_try!(self.compare(ComparePredicate::Eq, i64, &left, &right));
                crate::compat::cpp_try!(null_length(self, &invalid, end));
            } else if checked {
                crate::compat::cpp_try!(self.invalid_length(None));
            }
            size = crate::compat::cpp_try!(self.integer(
                i64,
                if checked {
                    u64::MAX
                } else {
                    count_value.wrapping_mul(stride).wrapping_add(cookie_bytes)
                },
            ));
        } else {
            let count_type = shape.count_type;
            let promoted = crate::compat::cpp_try!(
                self.operand(expr.get().count.node().must(), ConversionContext::Operand)
            );
            let bits = integer_bits(promoted.r#type.kind());
            let size_bits = integer_bits(i64.kind());
            let count = if bits == size_bits {
                promoted
            } else {
                crate::compat::cpp_try!(self.convert_integer(
                    &promoted,
                    count_type,
                    i64,
                    ConversionContext::Operand,
                    false,
                    false,
                ))
            };
            let wide = bits > size_bits;
            let compared = if wide { promoted.r#type } else { i64 };
            let full = if wide { promoted } else { count };
            let bound = |f: &Self, value: u64| -> Result<RValue, EmissionFailure> {
                if wide {
                    Ok(crate::compat::cpp_try!(f.integer_bits(
                        compared,
                        &Literal {
                            low: value,
                            high: 0,
                        },
                    )))
                } else {
                    Ok(crate::compat::cpp_try!(f.integer(i64, value)))
                }
            };
            if checked {
                let over = if listed != 0 {
                    let bound = crate::compat::cpp_try!(bound(self, listed));
                    crate::compat::cpp_try!(self.binary(BinaryOp::Sub, compared, &full, &bound, 0,))
                } else {
                    full
                };
                let bound = crate::compat::cpp_try!(bound(self, limit.wrapping_sub(listed)));
                let invalid = crate::compat::cpp_try!(self.compare(
                    ComparePredicate::Ugt,
                    compared,
                    &over,
                    &bound,
                ));
                if nothrow {
                    crate::compat::cpp_try!(null_length(self, &invalid, end));
                } else {
                    crate::compat::cpp_try!(self.invalid_length(Some(&invalid)));
                }
            }
            size = count;
            if stride != 1 {
                let stride = crate::compat::cpp_try!(self.integer(i64, stride));
                size = crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &size, &stride, 0));
            }
            if cookie_bytes != 0 {
                let cookie = crate::compat::cpp_try!(self.integer(i64, cookie_bytes));
                size = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i64, &size, &cookie, 0));
            }
            let mut slot: Place = crate::compat::zeroed::zeroed();
            size_slot = crate::compat::cpp_try!(self.generated_slot(SlotKind::ArrayNewSize, i64));
            slot.storage = Value::slot(size_slot);
            crate::compat::cpp_try!(self.store(i64, &size, &slot));
        }

        Ok((size, size_slot, count_value))
    }

    pub fn new_list_elements(
        &self,
        expr: Node<'u, NewExpr>,
        list: Node<'u, BracedInitList>,
        elements: &RValue,
        (raw, size): (&RValue, &RValue),
        placement: u32,
        rest_throws: bool,
    ) -> Result<usize, EmissionFailure> {
        let prefix = list.get().base_.facts.get().must().r#type.get().must();
        let entity = ElementClass(prefix);
        let hidden = self.hidden_eh_.get();
        self.hidden_eh_.set(false);
        let throws = crate::compat::cpp_try!(self.may_throw(Some(list.upcast())))
            || rest_throws
            || (entity.is_some()
                && crate::compat::cpp_try!(self.omitted_may_throw(entity.must(), 0)));
        self.hidden_eh_.set(hidden);
        let mut freed = usize::MAX;
        if throws && let Some(deallocator) = expr.get().deallocation.get() {
            let mut saved = placement;
            if saved == 0 {
                crate::compat::cpp_try!(self.element_values_.push(size.value));
                saved = self.element_values_.len() as u32;
            }
            freed = self.cleanups_.len();
            let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
            cleanup.storage = raw.value;
            cleanup.r#type = Some(prefix);
            cleanup.unwind = kNoId;
            cleanup.shared_return = kNoId;
            cleanup.conditional = kNoId;
            cleanup.flag = kNoId;
            cleanup.saved_elements = saved;
            crate::compat::cpp_try!(self.cleanups_.push(cleanup));
            {
                let at_index = self.cleanups_.len() - 1;
                let mut updated = self.cleanups_.at(at_index);
                updated.deallocator = Some(deallocator);
                self.cleanups_.set_at(at_index, updated);
            }
            crate::compat::cpp_try!(self.split_region());
        }
        let saved_extension = self.aggregate_extension_.get();
        let saved_members = self.aggregate_members_.get();
        let saved_regions = self.member_regions_.get();
        self.aggregate_extension_.set(None);
        crate::compat::cpp_try!(self.element_count_.with_cleared(|| {
            let stored = if freed != usize::MAX {
                self.cleanups_.len()
            } else {
                usize::MAX
            };
            self.aggregate_members_.set(stored);
            self.member_regions_.set(false);
            let path = AddressPath {
                root: AddressPathRoot::Value,
                base: elements.value,
                first_step: self.path_steps_.len(),
            };
            self.aggregate_array(prefix, &path, Some(list.upcast()), expr.base_.location)
        }));
        self.aggregate_extension_.set(saved_extension);
        self.aggregate_members_.set(saved_members);
        self.member_regions_.set(saved_regions);
        Ok(freed)
    }

    #[inline(never)]
    pub fn zero_bytes_dynamic(
        &self,
        storage: &RValue,
        size: &RValue,
    ) -> Result<(), EmissionFailure> {
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(storage.value));
        let zero = crate::compat::cpp_try!(self.integer(IrType::scalar(IrKind::I32), 0));
        crate::compat::cpp_try!(self.arguments_.push(zero.value));
        crate::compat::cpp_try!(self.arguments_.push(size.value));
        let (pointer, callee) = (
            self.program_.pointer_type(),
            Value::symbol(crate::compat::cpp_try!(self.lowering_.memset_function())),
        );
        crate::compat::cpp_try!(self.emit_call(pointer, callee, base, kNoId, false, false));
        Ok(())
    }
}

impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn construct_new_elements(
        &self,
        element: &'u Type,
        (elements, count): (&RValue, &RValue),
        (raw, size_argument): (&RValue, &RValue),
        (constructor, deallocator): (Option<&'u FunctionEntity>, Option<&'u FunctionEntity>),
        location: u32,
        placement: u32,
    ) -> Result<(), EmissionFailure> {
        let i64 = AbiWordType(self.program_.target());
        let i8 = IrType::scalar(IrKind::I8);
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let mut index_slot: Place = crate::compat::zeroed::zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::ArrayNewIndex, i64)
        ));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &index_slot));
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayNewCtorCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayNewCtorBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayNewCtorEnd));
        let mut guarded = false;
        let temporaries =
            crate::compat::cpp_try!(self.element_temporaries(constructor, Some(&mut guarded)));
        let cleanup = if guarded {
            crate::compat::cpp_try!(self.new_block(BlockKind::ArrayNewCtorCleanup))
        } else {
            kNoId
        };
        let after = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayNewCtorCont));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let current = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, i64, &current, count));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let size_value = crate::compat::cpp_try!(self.integer(i64, size));
        let offset =
            crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &current, &size_value, 0));
        let object = crate::compat::cpp_try!(self.index(
            i8,
            super::ir_symbol_model_h::IPK_NONE.0,
            elements.value,
            &offset,
        ))
        .value;
        let mut attempt = EhContext {
            is_try: false,
            catch_unwind_throws: false,
            floor: 0,
            statement: None,
            dispatch: 0,
            entry: 0,
            end: 0,
            chain: [0; 2],
            landing: 0,
            stack: 0,
            chain_stack: 0,
            lexical: 0,
            lexical_stack: 0,
            chain_first: 0,
            chain_count: 0,
            unwinds: false,
            end_throws: false,
            return_exit: 0,
            key: ptr::null(),
        };
        let mut dispatched = false;
        let transient = guarded
            && !self.full_expression_.get()
            && !self.construction_.get()
            && !self.region_open_.get();
        if guarded {
            crate::compat::cpp_try!(self.before_throwing_call());
            dispatched = self.landing_try(&mut attempt);
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, cleanup));
        }
        let scope = crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, false));
        crate::compat::cpp_try!(self.construct(
            element,
            object,
            None,
            constructor,
            EntryVariant::Complete,
            location,
        ));
        crate::compat::cpp_try!(self.end_element_temporaries(&scope));
        if guarded {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        if transient {
            crate::compat::cpp_try!(self.close_region());
        }
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let next = crate::compat::cpp_try!(self.binary(BinaryOp::Add, i64, &current, &one, 0));
        crate::compat::cpp_try!(self.store(i64, &next, &index_slot));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(end));
        crate::compat::cpp_try!(self.jump(after));
        if guarded {
            crate::compat::cpp_try!(self.place(cleanup));
            if dispatched {
                crate::compat::cpp_try!(self.landing_dispatch(&attempt));
            }
            let constructed = crate::compat::cpp_try!(self.load(i64, &index_slot));
            if Self::needs_destruction(element) {
                let mut dtor_slot: Place = crate::compat::zeroed::zeroed();
                dtor_slot.storage = Value::slot(crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::ArrayDtorIndex, i64)
                ));
                crate::compat::cpp_try!(self.store(i64, &constructed, &dtor_slot));
                let dtor_condition =
                    crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDtorCond));
                let dtor_body = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDtorBody));
                let dtor_end = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDtorEnd));
                crate::compat::cpp_try!(self.jump(dtor_condition));
                crate::compat::cpp_try!(self.place(dtor_condition));
                let left = crate::compat::cpp_try!(self.load(i64, &dtor_slot));
                let zero = crate::compat::cpp_try!(self.integer(i64, 0));
                let test =
                    crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &left, &zero,));
                crate::compat::cpp_try!(self.branch(&test, dtor_body, dtor_end));
                crate::compat::cpp_try!(self.place(dtor_body));
                let one = crate::compat::cpp_try!(self.integer(i64, 1));
                let previous =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &left, &one, 0));
                crate::compat::cpp_try!(self.store(i64, &previous, &dtor_slot));
                let size = crate::compat::cpp_try!(self.integer(i64, size));
                let offset =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &previous, &size, 0));
                let object = crate::compat::cpp_try!(self.index(
                    i8,
                    super::ir_symbol_model_h::IPK_NONE.0,
                    elements.value,
                    &offset,
                ))
                .value;
                crate::compat::cpp_try!(self.destroy(element, object, location, false));
                crate::compat::cpp_try!(self.jump(dtor_condition));
                crate::compat::cpp_try!(self.place(dtor_end));
            }
            if deallocator.is_some() {
                let alignment =
                    crate::compat::cpp_try!(self.lowering_.alignment_of(element, location));
                crate::compat::cpp_try!(self.free_storage(
                    deallocator,
                    raw.value,
                    size_argument,
                    location,
                    placement,
                    alignment,
                ));
            }
            if dispatched {
                crate::compat::cpp_try!(self.landing_exit(&attempt));
            } else {
                crate::compat::cpp_try!(self.emit_resume(false));
            }
        }
        crate::compat::cpp_try!(self.place(after));
        Ok(())
    }

    pub fn destroy_deleted(
        &self,
        entity: &'u ClassEntity,
        object: Value,
    ) -> Result<(), EmissionFailure> {
        let destructor = entity.destructor.get().must();
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(destructor)));
        crate::compat::cpp_try!(self.begin_call(throws));
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        crate::compat::cpp_try!(self.lowering_.demand(destructor, EntryVariant::Complete));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_
                .entry_symbol(destructor, EntryVariant::Complete)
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

    pub fn deleted_storage(
        &self,
        deallocator: &'u FunctionEntity,
        storage: Value,
        object: &'u Type,
        block: Value,
    ) -> Result<usize, EmissionFailure> {
        let mut saved = 0;
        if block.kind != ValueKind::None {
            saved = self.element_values_.len() as u32 + 1;
            crate::compat::cpp_try!(self.element_values_.push(block));
            if deallocator.alignment_parameter.get() != 0 {
                let alignment = crate::compat::cpp_try!(self.lowering_.alignment_of(object, 0));
                let value = crate::compat::cpp_try!(
                    self.integer(AbiWordType(self.program_.target()), alignment)
                );
                crate::compat::cpp_try!(self.element_values_.push(value.value));
            }
        }
        let freed = self.cleanups_.len();
        let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
        cleanup.storage = storage;
        cleanup.r#type = Some(object);
        cleanup.unwind = kNoId;
        cleanup.shared_return = kNoId;
        cleanup.conditional = kNoId;
        cleanup.flag = kNoId;
        cleanup.saved_elements = saved;
        crate::compat::cpp_try!(self.cleanups_.push(cleanup));
        {
            let at_index = self.cleanups_.len() - 1;
            let mut updated = self.cleanups_.at(at_index);
            updated.deallocator = Some(deallocator);
            self.cleanups_.set_at(at_index, updated);
        }
        crate::compat::cpp_try!(self.split_region());
        Ok(freed)
    }

    #[inline(never)]
    pub fn deletion(&self, expr: Node<'u, DeleteExpr>) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let function = facts.entity.get_as::<FunctionEntity>().must();
        let mut object = facts.target().must();
        while expr.array && object.kind == TypeKind::Array {
            object = object.element_type().must();
        }
        let incomplete = facts.flags() & super::expression_facts_h::kIncompleteDelete != 0;
        let entity = if incomplete {
            None
        } else {
            object.unqualified_type().class_entity()
        };
        let i64 = AbiWordType(self.program_.target());
        let i8 = IrType::scalar(IrKind::I8);
        let pointer = self.program_.pointer_type();
        let value = crate::compat::cpp_try!(
            self.operand(expr.get().operand.get().must(), ConversionContext::Operand)
        );
        let none = RValue {
            r#type: IrType::scalar(IrKind::Void),
            value: Value::none(),
        };
        let cookie = expr.array
            && entity.is_some()
            && self.array_cookie(object, facts.flags() & kSizedArrayDelete != 0, None);
        let mut end = kNoId;
        if entity.is_some() && (cookie || !expr.array) {
            let nonnull = crate::compat::cpp_try!(self.new_block(if expr.array {
                BlockKind::ArrayDeleteNonnull
            } else {
                BlockKind::DeleteNonnull
            }));
            end = crate::compat::cpp_try!(self.new_block(if expr.array {
                BlockKind::ArrayDeleteEnd
            } else {
                BlockKind::DeleteEnd
            }));
            let zero = crate::compat::cpp_try!(self.integer(pointer, 0));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, pointer, &value, &zero));
            crate::compat::cpp_try!(self.branch(&test, nonnull, end));
            crate::compat::cpp_try!(self.place(nonnull));
        }
        if !expr.array
            && let Some(entity) = entity
            && entity.destructor.get().is_some_and(|d| d.is_virtual.get())
        {
            crate::compat::cpp_try!(self.virtual_deletion(entity, &value));
            crate::compat::cpp_try!(self.jump(end));
            crate::compat::cpp_try!(self.place(end));
            return Ok(none);
        }
        let mut storage = value.value;
        let size = if incomplete {
            0
        } else {
            crate::compat::cpp_try!(self.lowering_.size_of(object, expr.base_.location))
        };
        let sized = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .param_count()
            > 1
            && function.alignment_parameter.get() != 1;
        let mut block = crate::compat::cpp_try!(self.integer(i64, size));
        let mut freed = usize::MAX;
        if cookie {
            let word_bytes = u64::from(cxx_abi(self.program_.target()).word_bytes);
            let cookie_bytes = word_bytes.max(crate::compat::cpp_try!(
                self.lowering_.alignment_of(object, expr.base_.location)
            ));
            let negative =
                crate::compat::cpp_try!(self.integer(i64, 0u64.wrapping_sub(cookie_bytes)));
            storage = crate::compat::cpp_try!(self.index(
                i8,
                super::ir_symbol_model_h::IPK_NONE.0,
                value.value,
                &negative,
            ))
            .value;
            let mut header: Place = crate::compat::zeroed::zeroed();
            header.storage = if cookie_bytes == word_bytes {
                storage
            } else {
                let negative =
                    crate::compat::cpp_try!(self.integer(i64, 0u64.wrapping_sub(word_bytes)));
                crate::compat::cpp_try!(self.index(
                    i8,
                    super::ir_symbol_model_h::IPK_NONE.0,
                    value.value,
                    &negative,
                ))
                .value
            };
            let count = crate::compat::cpp_try!(self.load(i64, &header));
            if sized {
                let size = crate::compat::cpp_try!(self.integer(i64, size));
                let element_bytes =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &count, &size, 0));
                let cookie = crate::compat::cpp_try!(self.integer(i64, cookie_bytes));
                block = crate::compat::cpp_try!(self.binary(
                    BinaryOp::Add,
                    i64,
                    &element_bytes,
                    &cookie,
                    0,
                ));
            }
            if Self::needs_destruction(object) {
                let mut index_slot: Place = crate::compat::zeroed::zeroed();
                index_slot.storage = Value::slot(crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::ArrayDeleteIndex, i64)
                ));
                crate::compat::cpp_try!(self.store(i64, &count, &index_slot));
                if crate::compat::cpp_try!(self.destructor_may_throw(object)) {
                    freed = crate::compat::cpp_try!(self.deleted_storage(
                        function,
                        storage,
                        object,
                        if sized { block.value } else { Value::none() },
                    ));
                    let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
                    cleanup.storage = value.value;
                    cleanup.r#type = Some(object);
                    cleanup.unwind = kNoId;
                    cleanup.shared_return = kNoId;
                    cleanup.conditional = kNoId;
                    cleanup.flag = index_slot.storage.index;
                    crate::compat::cpp_try!(self.cleanups_.push(cleanup));
                    {
                        let at_index = self.cleanups_.len() - 1;
                        let mut updated = self.cleanups_.at(at_index);
                        updated.counted = true;
                        self.cleanups_.set_at(at_index, updated);
                    }
                    crate::compat::cpp_try!(self.split_region());
                }
                let condition =
                    crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDeleteDtorCond));
                let body = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDeleteDtorBody));
                let done = crate::compat::cpp_try!(self.new_block(BlockKind::ArrayDeleteDtorEnd));
                crate::compat::cpp_try!(self.jump(condition));
                crate::compat::cpp_try!(self.place(condition));
                let left = crate::compat::cpp_try!(self.load(i64, &index_slot));
                let zero = crate::compat::cpp_try!(self.integer(i64, 0));
                let test =
                    crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &left, &zero,));
                crate::compat::cpp_try!(self.branch(&test, body, done));
                crate::compat::cpp_try!(self.place(body));
                let one = crate::compat::cpp_try!(self.integer(i64, 1));
                let previous =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &left, &one, 0));
                crate::compat::cpp_try!(self.store(i64, &previous, &index_slot));
                let size = crate::compat::cpp_try!(self.integer(i64, size));
                let offset =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &previous, &size, 0));
                let element_ptr = crate::compat::cpp_try!(self.index(
                    i8,
                    super::ir_symbol_model_h::IPK_NONE.0,
                    value.value,
                    &offset,
                ))
                .value;
                crate::compat::cpp_try!(self.destroy_deleted(entity.must(), element_ptr));
                crate::compat::cpp_try!(self.jump(condition));
                crate::compat::cpp_try!(self.place(done));
            }
        } else if let Some(entity) = entity
            && Self::needs_destruction(object)
        {
            if crate::compat::cpp_try!(self.destructor_may_throw(object)) {
                freed = crate::compat::cpp_try!(self.deleted_storage(
                    function,
                    storage,
                    object,
                    Value::none(),
                ));
            }
            crate::compat::cpp_try!(self.destroy_deleted(entity, value.value));
        }
        if freed != usize::MAX {
            crate::compat::cpp_try!(self.end_counted(freed));
        }
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(storage));
        if sized {
            crate::compat::cpp_try!(self.arguments_.push(block.value));
        }
        if function.alignment_parameter.get() != 0 {
            let alignment =
                crate::compat::cpp_try!(self.lowering_.alignment_of(object, expr.base_.location));
            let value = crate::compat::cpp_try!(self.integer(i64, alignment));
            crate::compat::cpp_try!(self.arguments_.push(value.value));
        }
        crate::compat::cpp_try!(self.lowering_.demand(function, EntryVariant::Complete));
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(function)));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.function_symbol(function)
        ));
        crate::compat::cpp_try!(self.emit_call(
            IrType::scalar(IrKind::Void),
            callee,
            base,
            kNoId,
            throws,
            false,
        ));
        if end != kNoId {
            crate::compat::cpp_try!(self.jump(end));
            crate::compat::cpp_try!(self.place(end));
        }
        Ok(none)
    }
}
