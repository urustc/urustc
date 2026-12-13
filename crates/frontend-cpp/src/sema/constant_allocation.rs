//! Translation of dev/src/sema/constant_allocation.cpp.
#![forbid(unsafe_code)]

use crate::analyzer_h::{AnalyzerFailure, Message};
use crate::ast_expressions_h::{BracedInitList, DeleteExpr, NewExpr};
use crate::ast_types_h::InitializerKind;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::rewind_pool::TaggedPoolAddr;
use crate::compat::{cpp_try, vector};
use crate::constant_interpreter_cpp::InitializerView;
use crate::constant_interpreter_h::{Argument, ConstEvalResult, ConstantInterpreter};
use crate::constant_storage_h::{ConstAllocation, ConstAllocationKind};
use crate::constant_values_h::{
    ConstPlace, ConstValueDraft, PlaceOf, PointerTo, RootKind, ValueKind, kInvalidView, kPastEnd,
};
use crate::conversions_h::IsVoid;
use crate::entity_records_h::ClassEntity;
use crate::expression_facts_h::Conversion;
use crate::function_records_h::FunctionEntity;
use crate::integral_arithmetic_cpp::join_wide_bits;
use crate::semantic_graph_h::ScopeKind;
use crate::semantic_types_h::{Type, TypeKind, kConst};
use crate::template_records_h::TemplateRole;
use crate::token_kind_h::TokenKind;
use std::ptr;

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    pub(super) fn allocation_at(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> Option<ConstAllocation<'a>> {
        if let Some(storage) = self.storage_.get() {
            let index = place.object as usize;
            if let Some(&slot) = storage.heap.get(index)
                && !slot.value.is_null()
                && slot.generation == place.generation
            {
                return Some(slot);
            }
        }
        self.fail(
            location,
            Message::new(c"an access to a constant allocation whose lifetime has ended"),
        );
        None
    }

    #[inline(never)]
    pub(super) fn allocation_value(
        &mut self,
        expr: Node<'a, NewExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if expr.has_placement && self.cxx20_ {
            return self.placement_value(expr, out);
        }
        let facts = expr.get().base_.facts.get().must();
        let allocation = facts.entity.get_as::<FunctionEntity>().must();
        let signature = allocation.base.r#type.get().must().canonical_type();
        let location = expr.base_.location;
        if !self.analyzer_.cxx20_.get()
            || allocation.base.owner.ptr() != self.analyzer_.graph_.global.ptr()
            || expr.has_placement
            || signature.variadic
            || signature.param_count()
                != if expr.implicit_alignment.get() != 0 {
                    2
                } else {
                    1
                }
        {
            return Ok(self.fail(
                location,
                Message::new(
                    c"constant allocation requires a replaceable global allocation function",
                ),
            ));
        }

        let pointer = facts.r#type.get().must().unqualified_type();
        let element = pointer.element_type().must();
        let mut ty = element;
        let mut count = 1u64;
        if let Some(count_expr) = expr.get().count.node() {
            let mut bound = ConstValueDraft::zero();
            if !cpp_try!(self.operand(count_expr, &mut bound)) {
                return Ok(false);
            }
            if bound.kind != ValueKind::Integer
                || join_wide_bits(bound.high_bits(), bound.bits()) > u128::from(Self::kValueBudget)
            {
                return Ok(self.fail(
                    location,
                    Message::new(
                        c"an array allocation exceeds the constant evaluation storage budget",
                    ),
                ));
            }
            count = bound.bits();
            ty = cpp_try!(self.analyzer_.types_.array(element, count, None));
        }
        let mut place = ConstPlace::zero();
        let kind = if expr.get().count.node().is_some() {
            ConstAllocationKind::Array
        } else {
            ConstAllocationKind::Object
        };
        let init = expr
            .get()
            .initializer
            .get()
            .map(|init| InitializerView::Initializer(init.get()));
        if !cpp_try!(self.allocate_storage(ty, kind, &mut place, location))
            || (count != 0
                && !cpp_try!(self.construct(
                    ty,
                    &place,
                    init,
                    expr.get().constructor.get(),
                    location,
                )))
        {
            return Ok(false);
        }
        if count == 0
            && expr.get().initializer.get().is_some_and(|initializer| {
                initializer.kind == InitializerKind::Braced
                    && !initializer
                        .expression
                        .get()
                        .must()
                        .cast::<BracedInitList>()
                        .elements
                        .is_empty()
            })
        {
            return Ok(self.fail(
                location,
                Message::new(c"an array allocation has more initializers than elements"),
            ));
        }
        place.set_type(Some(element));
        place.flags = if count == 0 { kPastEnd } else { 0 };
        *out = PointerTo(&place, Some(pointer));
        Ok(true)
    }

    fn allocate_storage(
        &mut self,
        ty: &'a Type,
        kind: ConstAllocationKind,
        place: &mut ConstPlace<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let values = if kind == ConstAllocationKind::Allocator {
            ty.bound.wrapping_add(1)
        } else {
            cpp_try!(self.leaves(ty, 0))
        };
        let (heap_values, index) = {
            let storage = cpp_try!(self.class_storage());
            (storage.heap_values, storage.heap.len() as u32)
        };
        if values > Self::kValueBudget.wrapping_sub(heap_values) {
            return Ok(self.fail(
                location,
                Message::new(c"constant allocation exceeds the constant evaluation storage budget"),
            ));
        }

        self.stacks_
            .generation
            .set(self.stacks_.generation.get().wrapping_add(1));
        let generation = self.stacks_.generation.get();
        *place = ConstPlace::zero();
        place.root = RootKind::Allocation;
        place.object = index;
        place.generation = generation;
        place.set_type(Some(ty));
        self.mutable_root(place);
        cpp_try!(self.retain_mutable_allocation());
        let value = cpp_try!(
            self.storage_
                .get_mut()
                .must()
                .mutable_arena
                .alloc_one(ConstValueDraft::zero())
        );
        if kind == ConstAllocationKind::Allocator {
            let count = ty.bound as usize;
            let mut outside = ConstValueDraft::zero();
            outside.kind = ValueKind::OutsideLifetime;
            outside.set_type(ty.element_type());
            let elements = cpp_try!(
                self.storage_
                    .get_mut()
                    .must()
                    .mutable_arena
                    .alloc_slice_fill(count, outside)
            );
            let mut array = ConstValueDraft::zero();
            array.kind = ValueKind::Array;
            array.set_type(Some(ty));
            array.set_pool_elements(elements, ty.bound as u32);
            self.pool_set(value, array);
        } else {
            let skel = cpp_try!(self.skeleton(ty, true));
            self.pool_set(value, skel);
        }
        let storage = self.storage_.get_mut().must();
        cpp_try!(vector::push(
            &mut storage.heap,
            ConstAllocation {
                value,
                r#type: Some(ty),
                generation,
                kind,
            },
        ));
        storage.heap_values += values;
        storage.live_allocations = storage.live_allocations.wrapping_add(1);
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn deallocate_value(
        &mut self,
        expr: Node<'a, DeleteExpr>,
    ) -> Result<bool, AnalyzerFailure> {
        let location = expr.base_.location;
        if !self.analyzer_.cxx20_.get() {
            return Ok(self.fail(
                location,
                Message::new(c"constant deallocation requires C++20"),
            ));
        }
        let Some(operand) = expr.get().operand.get() else {
            return Ok(false);
        };
        let mut pointer = ConstValueDraft::zero();
        if !cpp_try!(self.operand(operand, &mut pointer)) {
            return Ok(false);
        }
        if pointer.kind != ValueKind::Pointer {
            return Ok(self.fail(
                location,
                Message::new(c"constant deallocation requires a pointer"),
            ));
        }
        if pointer.root == RootKind::Null {
            return Ok(true);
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
        if pointer.root != RootKind::Allocation
            || pointer.address_offset() != 0
            || pointer.flags & kInvalidView != 0
            || function.base.owner.ptr() != self.analyzer_.graph_.global.ptr()
        {
            return Ok(self.fail(
                location,
                Message::new(
                    c"constant deallocation requires a pointer returned by constant allocation",
                ),
            ));
        }
        let pointed = pointer.r#type().must().element_type().must();
        let Some(allocation) = self.allocation_at(&PlaceOf(&pointer, Some(pointed)), location)
        else {
            return Ok(false);
        };
        let kind = if expr.array {
            ConstAllocationKind::Array
        } else {
            ConstAllocationKind::Object
        };
        if allocation.kind != kind {
            return Ok(self.fail(
                location,
                Message::new(
                    c"constant allocation and deallocation use different forms of new and delete",
                ),
            ));
        }
        let ty = allocation.r#type.must();
        let allocated = if expr.array {
            ty.element_type().must()
        } else {
            ty
        };
        if !ptr::eq(allocated.unqualified_type(), pointed.unqualified_type()) {
            return Ok(self.fail(
                location,
                Message::new(c"constant deallocation through an unrelated pointer type"),
            ));
        }
        let mut object = PlaceOf(&pointer, Some(ty));
        object.flags &= !kPastEnd;
        if !cpp_try!(self.destroy(&object, location)) {
            return Ok(false);
        }
        if self.allocation_at(&object, location).is_none() {
            return Ok(false);
        }
        let storage = self.storage_.get_mut().must();
        storage.heap[object.object as usize].value = TaggedPoolAddr::NULL;
        storage.live_allocations -= 1;
        Ok(true)
    }

    fn allocator_element(&self, operation: TokenKind) -> Option<&'a Type> {
        if !self.cxx20_ || self.frames_.len() == self.first_frame_ {
            return None;
        }
        let caller = self.frames_.last()?.function?;
        let name = caller.base.name.borrow()?;
        let owner_scope = caller.base.owner.get().must();
        if owner_scope.kind != ScopeKind::Class {
            return None;
        }
        let allocate = operation == TokenKind::KW_NEW;
        let member: &[u8] = if allocate { b"allocate" } else { b"deallocate" };
        if name.spelling_bytes() != member
            || caller
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .param_count()
                != if allocate { 1 } else { 2 }
        {
            return None;
        }
        let owner = owner_scope.entity.get_as::<ClassEntity>().must();
        let specialization = owner.templ.get()?;
        if specialization.role.get() != TemplateRole::Specialization
            || specialization.argument_count() != 1
        {
            return None;
        }
        let primary = specialization.pattern.get()?;
        if primary
            .base
            .name
            .borrow()
            .is_some_and(|n| n.spelling_bytes() == b"allocator")
            && self.analyzer_.in_std(&primary.base)
        {
            specialization
                .argument_types()
                .and_then(|args| args.first().copied().flatten())
        } else {
            None
        }
    }

    #[inline(never)]
    pub(super) fn allocator_operation(
        &mut self,
        function: &'a FunctionEntity,
        arguments: &[Argument<'a>],
        result: &mut ConstEvalResult<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let count = arguments.len() as u32;
        let element = self.allocator_element(function.operator_token.get());
        let signature = function.base.r#type.get().must().canonical_type();
        let Some(element) = element else {
            return Ok(self.fail(
                location,
                Message::new(c"a call of a function that is not constexpr"),
            ));
        };
        if !cpp_try!(self.analyzer_.literal_type(element))
            || function.operator_array.get()
            || !function.primary.is_null()
            || function.templated.get()
            || signature.variadic
            || count != signature.param_count()
            || count == 0
            || count > 2
            || (count == 2
                && cpp_try!(self.analyzer_.alignment_type()).is_none_or(|align| {
                    !ptr::eq(signature.param_list()[1].unqualified_type(), align)
                }))
        {
            return Ok(self.fail(
                location,
                Message::new(c"a call of a function that is not constexpr"),
            ));
        }
        let mut argument = ConstValueDraft::zero();
        if !arguments[0].valued {
            let Some(arg_expr) = arguments[0].expr else {
                return Ok(false);
            };
            let conv = arguments[0].conversion.map(Conversion::as_view);
            if !cpp_try!(self.converted(arg_expr, conv, &mut argument)) {
                return Ok(false);
            }
        } else {
            argument = arguments[0].value;
        }
        if count == 2 {
            let alignment_arg = &arguments[1];
            let mut alignment = ConstValueDraft::zero();
            if !alignment_arg.valued {
                let Some(align_expr) = alignment_arg.expr else {
                    return Ok(false);
                };
                let conv = alignment_arg.conversion.map(Conversion::as_view);
                if !cpp_try!(self.converted(align_expr, conv, &mut alignment)) {
                    return Ok(false);
                }
            }
        }
        if function.operator_token.get() == TokenKind::KW_NEW {
            let size = cpp_try!(self.size_of(element, location));
            let wide = join_wide_bits(argument.high_bits(), argument.bits());
            if argument.kind != ValueKind::Integer
                || size == 0
                || wide / u128::from(size) > u128::from(Self::kValueBudget)
                || !wide.is_multiple_of(u128::from(size))
            {
                return Ok(self.fail(
                    location,
                    Message::new(c"invalid size for a constant allocator allocation"),
                ));
            }
            let bound = argument.bits() / size;
            let array = cpp_try!(self.analyzer_.types_.array(element, bound, None));
            let mut place = ConstPlace::zero();
            if !cpp_try!(self.allocate_storage(
                array,
                ConstAllocationKind::Allocator,
                &mut place,
                location,
            )) {
                return Ok(false);
            }
            place.set_type(Some(element));
            place.flags = if bound == 0 { kPastEnd } else { 0 };
            result.value = PointerTo(&place, signature.element_type());
            return Ok(true);
        }
        if argument.kind != ValueKind::Pointer
            || argument.root != RootKind::Allocation
            || argument.address_offset() != 0
            || argument.flags & kInvalidView != 0
        {
            return Ok(self.fail(
                location,
                Message::new(
                    c"constant allocator deallocation requires the original storage pointer",
                ),
            ));
        }
        let place = PlaceOf(&argument, Some(element));
        let Some(allocation) = self.allocation_at(&place, location) else {
            return Ok(false);
        };
        let ty = allocation.r#type.must();
        if allocation.kind != ConstAllocationKind::Allocator
            || !ptr::eq(ty.element_type().must(), element)
        {
            return Ok(self.fail(
                location,
                Message::new(c"constant allocator deallocation through an unrelated element type"),
            ));
        }
        let local = self.frames_.last().must().first_local + 1;
        let count_place = self.locals_.at(local).place;
        let mut size = ConstValueDraft::zero();
        if !cpp_try!(self.read(&count_place, &mut size, location)) {
            return Ok(false);
        }
        if size.kind != ValueKind::Integer
            || join_wide_bits(size.high_bits(), size.bits()) != u128::from(ty.bound)
        {
            return Ok(self.fail(
                location,
                Message::new(c"constant allocator deallocation with a different element count"),
            ));
        }
        let storage = self.storage_.get_mut().must();
        storage.heap[place.object as usize].value = TaggedPoolAddr::NULL;
        storage.live_allocations -= 1;
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn allocator_cast(
        &mut self,
        value: &ConstValueDraft<'a>,
        target: &'a Type,
        location: u32,
    ) -> bool {
        let Some(element) = self.allocator_element(TokenKind::KW_NEW) else {
            return false;
        };
        if !ptr::eq(
            target.element_type().must().unqualified_type(),
            element.unqualified_type(),
        ) || value.root != RootKind::Allocation
            || value.address_offset() != 0
        {
            return false;
        }
        let Some(allocation) = self.allocation_at(&PlaceOf(value, Some(element)), location) else {
            return false;
        };
        allocation.kind == ConstAllocationKind::Allocator
            && ptr::eq(allocation.r#type.must().element_type().must(), element)
    }

    fn placement_value(
        &mut self,
        expr: Node<'a, NewExpr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let facts = expr.get().base_.facts.get().must();
        let allocation = facts.entity.get_as::<FunctionEntity>().must();
        let signature = allocation.base.r#type.get().must().canonical_type();
        let caller = if self.frames_.len() > self.first_frame_ {
            self.frames_.last().and_then(|frame| frame.function)
        } else {
            None
        };
        let pointer = facts.r#type.get().must().unqualified_type();
        let element = pointer.element_type().must();
        let location = expr.base_.location;
        let allowed_caller = caller.is_some_and(|function| {
            function
                .base
                .name
                .borrow()
                .is_some_and(|name| name.spelling_bytes() == b"construct_at")
                && self.analyzer_.in_std(&function.base)
                && {
                    let ty = function.base.r#type.get().must().canonical_type();
                    ty.param_count() != 0 && ptr::eq(ty.param_list()[0].unqualified_type(), pointer)
                }
        });
        if !allowed_caller
            || element.cv != 0
            || allocation.base.owner.ptr() != self.analyzer_.graph_.global.ptr()
            || !allocation.primary.is_null()
            || allocation.templated.get()
            || signature.variadic
            || signature.param_count() != 2
            || expr.placement.len() != 1
            || signature.param_list()[1].unqualified_type().kind != TypeKind::Pointer
            || !IsVoid(signature.param_list()[1].element_type().must())
        {
            return Ok(self.fail(
                location,
                Message::new(c"placement new outside constant std::construct_at"),
            ));
        }
        if let Some(count_expr) = expr.get().count.node() {
            let mut count = ConstValueDraft::zero();
            if !cpp_try!(self.operand(count_expr, &mut count)) {
                return Ok(false);
            }
            if element.kind != TypeKind::Array
                || count.kind != ValueKind::Integer
                || join_wide_bits(count.high_bits(), count.bits()) != 1
            {
                return Ok(self.fail(
                    location,
                    Message::new(c"invalid array construction in constant std::construct_at"),
                ));
            }
        }
        let placement_expr = expr
            .get()
            .placement
            .get(0)
            .and_then(|child| child.get())
            .must();
        let mut address = ConstValueDraft::zero();
        if !cpp_try!(self.operand(placement_expr, &mut address)) {
            return Ok(false);
        }
        if address.kind != ValueKind::Pointer
            || (address.root != RootKind::Allocation
                && !(address.root == RootKind::Object
                    && (address.count() as usize) >= self.first_object_)
                && !self.is_constructing_address(&address))
        {
            return Ok(self.fail(
                location,
                Message::new(c"std::construct_at requires storage within the constant evaluation"),
            ));
        }
        let place = PlaceOf(&address, Some(element));
        let Some(root) = cpp_try!(self.root_type(&place, location)) else {
            return Ok(false);
        };
        if root.cv & kConst != 0 {
            return Ok(self.fail(
                location,
                Message::new(
                    c"constructing an object in constant storage with const-qualified type",
                ),
            ));
        }
        let Some(slot) = cpp_try!(self.locate_mut(&place, location)) else {
            return Ok(false);
        };
        self.mutable_root(&place);
        cpp_try!(self.retain_mutable_allocation());
        let skel = cpp_try!(self.skeleton(element, true));
        self.pool_set(slot, skel);
        let init = expr
            .get()
            .initializer
            .get()
            .map(|init| InitializerView::Initializer(init.get()));
        if !cpp_try!(self.construct(
            element,
            &place,
            init,
            expr.get().constructor.get(),
            location,
        )) {
            return Ok(false);
        }
        *out = PointerTo(&place, Some(pointer));
        Ok(true)
    }
}
