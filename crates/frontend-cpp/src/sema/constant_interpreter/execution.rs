//! Translation of dev/src/sema/constant_interpreter.cpp.
//! Preserve frozen control flow, shared interpreter state and storage lifetimes.
#![forbid(unsafe_code)]

use crate::analyzer_h::{Analyzer, AnalyzerFailure, Message};
use crate::ast_declarations_h::MemInitializer;
use crate::ast_expressions_h::{
    BinaryExpr, BracedInitList, Expr, FunctionalCastExpr, LiteralExpr, ParenExpr,
};
use crate::ast_types_h::{Initializer, InitializerKind};
use crate::compat::arena_h::{DraftSlice, MonotonicArena, SelfSlot};
use crate::compat::derived::GraphRef;
use crate::compat::long_double::LongDouble;
use crate::compat::node::Must as _;
use crate::compat::node::{Node, OptChild};
use crate::compat::nullable_owned::NullableOwned;
use crate::compat::rewind_pool::{PoolKind, TaggedPoolAddr};
use crate::compat::{BadAlloc, cpp_try, vector};
use crate::constant_frames_h::{MemberSpan, SpanTable};
use crate::constant_interpreter_h::{
    Argument, ConstEvalResult, ConstantInterpreter, Object, ObjectStorage, Region, SourceSiteScope,
    Stacks, StorageView,
};
use crate::constant_values_h::*;
use crate::conversions_h::{ConversionRules, IsComplex, IsFloating, IsVoid, MemberClassOf};
use crate::entity_records_h::{
    AnonymousFieldOf, BaseClass, CAnonymousField, ClassEntity, ConstantState, DataMember, Entity,
    EntityKind, SubobjectMutability, VariableEntity,
};
use crate::expression_facts_h::{
    ConversionDraft, ConversionView, ValueCategory, kLiteralCallRaw, kUserLiteral,
};
use crate::function_records_h::FunctionEntity;
use crate::fundamental_type_h::FundamentalType;
use crate::integral_arithmetic_h::{ConvertIntegral, IntegralKind, IntegralKindOf};
use crate::pointer_map_h::PointerMap;
use crate::semantic_graph_h::ScopeKind;
use crate::semantic_types_h::{Type, TypeKind, kConst, kVolatile};
use crate::small_list_h::SmallList;
use crate::stack_budget_h::stack_bytes_used;
use crate::string_literals_h::{ReadStringCodeUnits, StringCodeUnits};
use crate::subobject_address_h::UnionSelection;
use crate::token_kind_h::TokenKind;
use std::{ffi::c_void, ptr};

/// Borrowed initializer view whose child expressions keep semantic lifetime
/// `'a`, covering AST `Initializer`, constructor `MemInitializer`, and
/// compound-literal `BracedInitList` initializers without synthetic stack nodes.
#[derive(Clone, Copy)]
pub(crate) enum InitializerView<'a> {
    Initializer(&'a Initializer),
    MemInitializer(&'a MemInitializer),
    Braced(Node<'a, BracedInitList>, u32),
    Assign(Node<'a, Expr>, u32),
}

impl<'a> InitializerView<'a> {
    #[inline(always)]
    pub(crate) fn kind(self) -> InitializerKind {
        match self {
            Self::Initializer(init) => init.kind,
            Self::MemInitializer(mem) => {
                if mem.braced {
                    InitializerKind::Braced
                } else {
                    InitializerKind::Parenthesized
                }
            }
            Self::Braced(_, _) => InitializerKind::Braced,
            Self::Assign(_, _) => InitializerKind::Assign,
        }
    }

    #[inline(always)]
    pub(crate) fn expression(self) -> Option<Node<'a, Expr>> {
        match self {
            Self::Initializer(init) => init.expression.get(),
            Self::MemInitializer(mem) => mem.list.get().map(Node::upcast),
            Self::Braced(list, _) => Some(list.upcast()),
            Self::Assign(expr, _) => Some(expr),
        }
    }

    #[inline(always)]
    pub(crate) fn arguments(self) -> &'a [OptChild<Expr>] {
        match self {
            Self::Initializer(init) => init.arguments.as_slice(),
            Self::MemInitializer(mem) => mem.arguments.as_slice(),
            Self::Braced(_, _) | Self::Assign(_, _) => &[],
        }
    }

    #[inline(always)]
    pub(crate) fn location(self) -> u32 {
        match self {
            Self::Initializer(init) => init.location,
            Self::MemInitializer(mem) => mem.location,
            Self::Braced(_, location) | Self::Assign(_, location) => location,
        }
    }

    #[inline(always)]
    pub(crate) fn as_initializer(self) -> Option<&'a Initializer> {
        match self {
            Self::Initializer(init) => Some(init),
            _ => None,
        }
    }
}

#[inline(always)]
fn pool_addr_key(addr: TaggedPoolAddr) -> *const c_void {
    ptr::without_provenance(addr.key_bits() ^ (3usize << (usize::BITS - 2)))
}

#[inline(always)]
fn shared_elements_key(value: &ConstValueDraft<'_>) -> Option<*const c_void> {
    if let Some((addr, _)) = value.pool_elements() {
        Some(pool_addr_key(addr))
    } else if let Some(elems) = value.published_elements() {
        if elems.is_empty() {
            None
        } else {
            Some(elems.as_ptr().cast())
        }
    } else {
        None
    }
}

fn visit_anonymous_field<'a, E>(
    member: GraphRef<'a, CAnonymousField>,
    visit: &mut impl FnMut(&'a VariableEntity) -> Result<(), E>,
) -> Result<&'a VariableEntity, E> {
    let field = member.get().field.handle().must();
    let leaf = if let Some(alias) = field.downcast::<CAnonymousField>() {
        visit_anonymous_field(alias, visit)?
    } else {
        field.get()
    };
    let object = member.get().object.handle().must();
    let record = object
        .get()
        .base
        .r#type
        .get()
        .must()
        .unqualified_type()
        .entity
        .handle()
        .must()
        .cast::<ClassEntity>();
    let mut owner = field.get().base.owner.handle();
    while owner.map_or(ptr::null_mut(), GraphRef::as_ptr) != record.get().scope.ptr() {
        let enclosing = owner
            .must()
            .get()
            .entity
            .handle()
            .must()
            .cast::<ClassEntity>();
        let storage = enclosing
            .get()
            .storage
            .get()
            .must()
            .entity
            .handle()
            .must()
            .cast::<VariableEntity>();
        visit(storage.get())?;
        owner = storage.get().base.owner.handle();
    }
    visit(object.get())?;
    Ok(leaf)
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(always)]
    pub(super) fn storage_view_draft(&self, view: StorageView<'a>) -> ConstValueDraft<'a> {
        match view {
            StorageView::Slot(addr) => self.pool_get(addr),
            StorageView::Published(value) => value.to_draft(),
            StorageView::Zero(_) | StorageView::Missing => {
                panic!("storage_view_draft called on non-materialized StorageView")
            }
        }
    }

    #[inline(always)]
    pub(super) fn element_view(
        &self,
        parent: &ConstValueDraft<'a>,
        index: usize,
    ) -> StorageView<'a> {
        if let Some(elems) = parent.published_elements() {
            StorageView::Published(&elems[index])
        } else {
            let (base, _) = parent.pool_elements().must();
            StorageView::Slot(base.offset(index as u32))
        }
    }

    #[inline(always)]
    pub(super) fn element_draft(
        &self,
        parent: &ConstValueDraft<'a>,
        index: usize,
    ) -> ConstValueDraft<'a> {
        if let Some(elems) = parent.published_elements() {
            elems[index].to_draft()
        } else {
            let (base, _) = parent.pool_elements().must();
            self.pool_get(base.offset(index as u32))
        }
    }

    #[inline(always)]
    pub(super) fn is_constructing_place(&self, place: &ConstPlace<'a>) -> bool {
        if place.root != RootKind::Variable || self.constructing_value_.is_null() {
            return false;
        }
        match (self.constructing_, place.entity()) {
            (Some(c), ConstEntityRef::Entity(e)) => ptr::eq(e.as_ptr().cast::<VariableEntity>(), c),
            (_, ConstEntityRef::None) => true,
            _ => false,
        }
    }

    #[inline(always)]
    pub(super) fn is_constructing_address(&self, value: &ConstValueDraft<'a>) -> bool {
        if value.root != RootKind::Variable || self.constructing_value_.is_null() {
            return false;
        }
        match (self.constructing_, value.address_entity()) {
            (Some(c), ConstEntityRef::Entity(e)) => ptr::eq(e.as_ptr().cast::<VariableEntity>(), c),
            (_, ConstEntityRef::None) => true,
            _ => false,
        }
    }

    fn variable_entity_handle(&self, variable: &'a VariableEntity) -> Option<GraphRef<'a, Entity>> {
        if let Some(dm) = variable.data_member.get()
            && let Some(entity) = dm.variable.handle()
            && ptr::eq(entity.as_ptr().cast::<VariableEntity>(), variable)
        {
            return Some(entity);
        }
        if let Some(templ) = variable.templ.get()
            && let Some(binding) = templ.binding.get()
            && let Some(entity) = binding.entity.handle()
            && ptr::eq(entity.as_ptr().cast::<VariableEntity>(), variable)
        {
            return Some(entity);
        }
        let scope = variable.base.owner.get()?;
        if let Some(last) = scope.last_binding.get()
            && let Some(entity) = last.entity.handle()
            && ptr::eq(entity.as_ptr().cast::<VariableEntity>(), variable)
        {
            return Some(entity);
        }
        if let Some(name) = variable.base.name.borrow()
            && let Some(entry) = self.analyzer_.names_.find(scope, name)
            && let Some(binding) = entry.value
            && let Some(entity) = binding.as_ref().entity.handle()
            && ptr::eq(entity.as_ptr().cast::<VariableEntity>(), variable)
        {
            return Some(entity);
        }
        let mut next = scope.bindings.get();
        while let Some(binding) = next {
            if let Some(entity) = binding.entity.handle()
                && ptr::eq(entity.as_ptr().cast::<VariableEntity>(), variable)
            {
                return Some(entity);
            }
            next = binding.next.get();
        }
        None
    }

    #[inline(always)]
    pub(crate) fn transient_value(&self) -> ConstValueDraft<'a> {
        self.pool_get(self.constructing_value_)
    }

    pub(super) fn register_temporary(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> std::result::Result<(), AnalyzerFailure> {
        if self.cxx20_ {
            self.queue_temporary(place, location)?;
        }
        Ok(())
    }

    pub(super) fn temporary_mark(&self) -> usize {
        match self.storage_.get() {
            Some(storage) if self.cxx20_ => storage.temporaries.len(),
            _ => 0,
        }
    }

    pub(super) fn end_full_expression(
        &mut self,
        first: usize,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        Ok(!self.cxx20_
            || self.storage_.is_null()
            || self.temporary_mark() == first
            || self.destroy_temporaries(first)?)
    }

    pub(super) fn discard_full_expression(
        &mut self,
        expr: Option<Node<'a, Expr>>,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let first = self.temporary_mark();
        Ok(self.discard(expr)? && self.end_full_expression(first)?)
    }

    pub(super) fn test_full_expression(
        &mut self,
        expr: Node<'a, Expr>,
        selected: &mut bool,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let first = self.temporary_mark();
        Ok(self.truth(expr, selected)? && self.end_full_expression(first)?)
    }

    pub(super) fn writable_elements(
        &mut self,
        value: TaggedPoolAddr,
    ) -> std::result::Result<(), AnalyzerFailure> {
        if self.pool_get(value).flags & kSharedElements != 0 {
            self.detach_elements(value)?;
        }
        Ok(())
    }

    pub(super) const kCallDepth: usize = 512;

    #[inline(never)]
    pub(super) fn step(&mut self, location: u32) -> std::result::Result<bool, AnalyzerFailure> {
        if self.steps_ >= self.step_limit_ {
            return Ok(self.fail(
                location,
                Message::new(c"constant evaluation exceeds its step budget"),
            ));
        }
        self.steps_ += 1;
        self.stack_left(location)
    }

    pub(super) fn reuse_call(&mut self, steps: u64, depth: usize, location: u32) -> bool {
        if self.steps_ > self.step_limit_ || steps > self.step_limit_ - self.steps_ {
            return self.fail(
                location,
                Message::new(c"constant evaluation exceeds its step budget"),
            );
        }
        if depth > Self::kCallDepth.wrapping_sub(self.frames_.len().wrapping_sub(self.first_frame_))
        {
            return self.fail(location, Message::new(c"constexpr calls nested too deeply"));
        }
        self.steps_ = self.steps_.wrapping_add(steps);
        if self.frames_.len() > self.first_frame_ {
            let peak = self.frames_.len().wrapping_add(depth);
            let mut frame = self.frames_.last().unwrap();
            frame.peak_depth = frame.peak_depth.max(peak);
            self.frames_.set_at(self.frames_.len() - 1, frame);
        }
        true
    }

    pub(super) fn stack_left(&self, location: u32) -> std::result::Result<bool, AnalyzerFailure> {
        cpp_try!(Analyzer::check_stack(self.analyzer_, location));
        Ok(true)
    }

    pub(super) fn subobjects_too_deep(&self, depth: u32) -> bool {
        let marker = 0u8;
        depth > Self::kSubobjectDepth
            && stack_bytes_used(
                self.analyzer_.stack_base_.get(),
                ptr::addr_of!(marker).addr(),
            ) > self.analyzer_.stack_budget_.get()
    }

    #[inline(never)]
    pub fn new(analyzer: &'e Analyzer<'a>) -> std::result::Result<Self, BadAlloc> {
        let analyzer_ = analyzer;
        let arena_ = &analyzer.constant_scratch_;
        let stacks_ = &analyzer.constant_stacks_;
        let objects_ = &stacks_.objects;
        let locals_ = &stacks_.locals;
        let frames_ = &stacks_.frames;
        let first_object_ = objects_.len();
        let first_local_ = locals_.len();
        let first_frame_ = frames_.len();
        let enclosing_swaps_ = Self::suspend_swaps(analyzer.arena_, stacks_);
        let step_limit_ = analyzer.constexpr_step_limit_.get();
        let steps_ = 0;
        let memo_ = NullableOwned::default();
        let failure_location_ = 0;
        let failure_ = None;
        let constructing_ = None;
        let constructing_value_ = TaggedPoolAddr::NULL;
        let seeking_ = None;
        let source_site_ = Self::kNoSourceSite;
        let source_site_uses_ = 0;
        let source_site_function_ = None;
        let incomplete_class_ = false;
        let cxx20_ = analyzer.cxx20_.get();
        let checking_destruction_ = false;
        let folding_ = false;
        let c_constant_expression_ = false;
        let c_fold_address_constants_ = false;
        let c_fold_const_objects_ = false;
        let c_constexpr_initializer_ = false;
        let c_static_initializer_ = false;
        let base_misses_ = PointerMap::new();
        let zero_array_classes_ = PointerMap::new();
        let storage_ = NullableOwned::default();
        let mutable_owner_ = PointerMap::kMissing;
        let mutable_generation_ = 0;
        if arena_.bytes_reserved() == 0 {
            cpp_try!(arena_.alloc_one(ConstValueDraft::zero()));
        }
        let mark_ = arena_.mark();
        Ok(Self {
            analyzer_,
            arena_,
            stacks_,
            objects_,
            locals_,
            frames_,
            first_object_,
            first_local_,
            first_frame_,
            enclosing_swaps_,
            step_limit_,
            steps_,
            memo_,
            failure_location_,
            failure_,
            constructing_,
            constructing_value_,
            seeking_,
            source_site_,
            source_site_uses_,
            source_site_function_,
            incomplete_class_,
            cxx20_,
            checking_destruction_,
            folding_,
            c_constant_expression_,
            c_fold_address_constants_,
            c_fold_const_objects_,
            c_constexpr_initializer_,
            c_static_initializer_,
            base_misses_,
            zero_array_classes_,
            storage_,
            mutable_owner_,
            mutable_generation_,
            mark_,
        })
    }

    pub(super) fn fail(&mut self, location: u32, why: Message) -> bool {
        if self.failure_.is_none() {
            self.failure_location_ = location;
            self.failure_ = Some(why);
        }
        false
    }

    #[inline(never)]
    pub(super) fn region(&self) -> Region {
        Region {
            objects: self.objects_.len(),
            locals: self.locals_.len(),
            mark: self.arena_.mark(),
            mutable_allocations: match self.storage_.get() {
                None => 0,
                Some(storage) => storage.allocations.len(),
            },
        }
    }

    #[inline(never)]
    pub(super) fn release(
        &mut self,
        region: &Region,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let mut done = true;
        if !self.storage_.is_null() {
            if !self.storage_.get().must().destructions.is_empty() {
                done = cpp_try!(self.destroy_locals(region.objects));
            }
            if self.storage_.get().must().allocations.len() != region.mutable_allocations {
                self.release_mutable(region);
            }
        }
        if self.objects_.len() > region.objects {
            self.objects_.truncate(region.objects);
        }
        if self.locals_.len() > region.locals {
            self.locals_.truncate(region.locals);
        }
        self.arena_.rewind(region.mark);
        Ok(done)
    }

    pub(super) fn suspend_swaps(arena: MonotonicArena<'a>, stacks: &Stacks<'a>) -> usize {
        let active = stacks.active.get();
        let mut i = active;
        while i < stacks.swap_count() {
            let swap = stacks.swap_at(i);
            arena.set_ast_link(swap.node, |e| &e.facts, swap.converted);
            i = i.wrapping_add(1);
        }
        stacks.active.set(stacks.swap_count());
        active
    }

    pub(super) fn resume_swaps(&mut self, active: usize) {
        let arena = self.analyzer_.arena_;
        let mut i = active;
        while i < self.stacks_.swap_count() {
            let swap = self.stacks_.swap_at(i);
            arena.set_ast_link(swap.node, |e| &e.facts, swap.original);
            i = i.wrapping_add(1);
        }
        self.stacks_.active.set(active);
    }
}

impl<'e, 'a> Drop for ConstantInterpreter<'e, 'a> {
    fn drop(&mut self) {
        self.objects_.truncate(self.first_object_);
        self.locals_.truncate(self.first_local_);
        self.frames_.truncate(self.first_frame_);
        self.resume_swaps(self.enclosing_swaps_);
        self.arena_.rewind(self.mark_);
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_steps.set(
                self.analyzer_
                    .graph_
                    .constant_steps
                    .get()
                    .wrapping_add(self.steps_),
            );
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.analyzer_
                .graph_
                .constant_steps
                .update(|mut counter| *counter.add_value(self.steps_));
        }
    }
}

fn CompactClass(cls: Option<&ClassEntity>) -> bool {
    let Some(cls) = cls else {
        return false;
    };
    if cls.base_count.get() != 0 {
        return true;
    }
    let mut member = cls.members.get();
    while let Some(record) = member {
        let field = record
            .variable
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        if !field.is_reference()
            && field.kind != TypeKind::Fundamental
            && field.kind != TypeKind::Enum
            && field.kind != TypeKind::Pointer
            && field.kind != TypeKind::MemberPointer
        {
            return true;
        }
        member = record.next.get();
    }
    false
}

fn StaticStorage(variable: &VariableEntity) -> bool {
    if variable
        .base
        .owner
        .get()
        .is_none_or(|owner| owner.kind == ScopeKind::Namespace || owner.kind == ScopeKind::Class)
    {
        return !variable.member.get();
    }
    variable.is_static.get() || variable.is_extern.get() || variable.is_thread_local().get()
}

fn SameObjectType(mut a: &Type, mut b: &Type) -> bool {
    while a.kind == TypeKind::Array && b.kind == TypeKind::Array {
        if a.bound != b.bound {
            return false;
        }
        a = a.element_type().must();
        b = b.element_type().must();
    }
    a.unqualified.ptr() == b.unqualified.ptr()
        || (a.is_reference() && ptr::eq(a, b))
        || (a.unqualified_type().kind == TypeKind::Pointer
            && b.unqualified_type().kind == TypeKind::Pointer
            && ConversionRules::<AnalyzerFailure>::const_castable(a, b))
}

fn NonBitFieldVariable(member: &DataMember) -> Option<&Entity> {
    if member.bit_field.get() {
        return None;
    }
    let variable = member.variable.get().must();
    (variable.kind() == EntityKind::Variable).then_some(variable)
}

fn OverlappingEmpty(member: &DataMember) -> bool {
    member.overlapping.get()
        && member
            .variable
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .class_entity()
            .is_some_and(|cls| cls.empty.get())
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    fn set_indeterminate(&mut self, addr: TaggedPoolAddr) {
        let val = self.pool_get(addr);
        if val.flags & kSharedElements != 0 || val.kind == ValueKind::CArrayInitializer {
            let mut reset = ConstValueDraft::zero();
            reset.set_type(val.r#type());
            self.pool_set(addr, reset);
            return;
        }
        let kind = val.kind;
        let flags = val.flags & kArrayPrefix;
        if kind != ValueKind::Array && kind != ValueKind::Class {
            self.pool_with_mut(addr, |v| {
                v.flags = flags;
                v.kind = ValueKind::Indeterminate;
            });
            return;
        }
        self.pool_with_mut(addr, |v| {
            v.flags = flags;
            if kind == ValueKind::Class {
                v.set_extra(0);
            }
        });
        let (elems, count) = val.pool_elements().unwrap_or((TaggedPoolAddr::NULL, 0));
        for i in 0..count {
            self.set_indeterminate(elems.offset(i));
        }
    }

    #[inline(never)]
    pub(super) fn skeleton(
        &mut self,
        r#type: &'a Type,
        owned: bool,
    ) -> std::result::Result<ConstValueDraft<'a>, AnalyzerFailure> {
        let mut value = ConstValueDraft::zero();
        value.kind = ValueKind::Indeterminate;
        value.set_type(Some(r#type.unqualified_type()));
        if self.steps_ >= self.step_limit_ {
            return Ok(value);
        }
        self.steps_ += 1;
        if r#type.is_reference() {
            return Ok(value);
        }
        if IsComplex(r#type) {
            value.kind = ValueKind::Array;
            let elements = if owned {
                cpp_try!(
                    self.class_storage()?
                        .mutable_arena
                        .alloc_slice_fill(2, ConstValueDraft::zero())
                )
            } else {
                cpp_try!(self.arena_.alloc_slice_fill(2, ConstValueDraft::zero()))
            };
            let first =
                cpp_try!(self.skeleton(r#type.unqualified_type().element_type().must(), owned,));
            self.pool_set(elements, first);
            self.pool_set(elements.offset(1), first);
            value.set_pool_elements(elements, 2);
            return Ok(value);
        }
        if LaneVector(Some(r#type)) {
            let lanes = r#type.unqualified_type().bound as u32;
            value.kind = ValueKind::Array;
            let elements = if owned {
                cpp_try!(
                    self.class_storage()?
                        .mutable_arena
                        .alloc_slice_fill(lanes as usize, ConstValueDraft::zero())
                )
            } else {
                cpp_try!(
                    self.arena_
                        .alloc_slice_fill(lanes as usize, ConstValueDraft::zero())
                )
            };
            let first =
                cpp_try!(self.skeleton(r#type.unqualified_type().element_type().must(), owned,));
            self.pool_with_slice_mut(elements, lanes as usize, |slots| {
                slots.fill(first);
            });
            value.set_pool_elements(elements, lanes);
            return Ok(value);
        }
        if r#type.kind == TypeKind::Array {
            value.kind = ValueKind::Array;
            value.set_type(Some(r#type));
            let bound = r#type.bound;
            if bound > Self::kValueBudget || bound > self.step_limit_ - self.steps_ {
                self.steps_ = self.step_limit_;
                value.set_count(0);
                return Ok(value);
            }
            let count = bound as u32;
            let elements = if owned {
                cpp_try!(
                    self.class_storage()?
                        .mutable_arena
                        .alloc_slice_fill(count as usize, ConstValueDraft::zero())
                )
            } else {
                cpp_try!(
                    self.arena_
                        .alloc_slice_fill(count as usize, ConstValueDraft::zero())
                )
            };
            let element_ty = r#type.element_type().must();
            for i in 0..count {
                let elem = cpp_try!(self.skeleton(element_ty, owned));
                self.pool_set(elements.offset(i), elem);
            }
            value.set_pool_elements(elements, count);
            return Ok(value);
        }
        let Some(cls) = r#type.unqualified_type().class_entity() else {
            return Ok(value);
        };
        cpp_try!(self.analyzer_.require_complete(Some(cls)));
        value.kind = ValueKind::Class;
        let count = cls.base_count.get().wrapping_add(cls.member_count.get());
        let elements = if owned {
            cpp_try!(
                self.class_storage()?
                    .mutable_arena
                    .alloc_slice_fill(count as usize, ConstValueDraft::zero())
            )
        } else {
            cpp_try!(
                self.arena_
                    .alloc_slice_fill(count as usize, ConstValueDraft::zero())
            )
        };
        let mut index = 0u32;
        let mut bases = cls.bases.get();
        while let Some(base) = bases {
            let subobject = cpp_try!(self.skeleton(base.entity().r#type.get().must(), owned));
            self.pool_set(elements.offset(index), subobject);
            index = index.wrapping_add(1);
            bases = base.next.get();
        }
        let mut members = cls.members.get();
        while let Some(member) = members {
            let subobject =
                cpp_try!(self.skeleton(member.variable.get().must().r#type.get().must(), owned,));
            self.pool_set(
                elements.offset(index.wrapping_add(member.ordinal.get())),
                subobject,
            );
            members = member.next.get();
        }
        value.set_pool_elements(elements, count);
        Ok(value)
    }

    #[inline(never)]
    pub(super) fn new_object(
        &mut self,
        r#type: &'a Type,
        place: &mut ConstPlace<'a>,
        location: u32,
        form: ObjectStorage,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        let mut element = r#type;
        while let Some(inner) = element.array_element() {
            element = inner;
        }
        let cls = if element.is_reference() {
            None
        } else {
            element.unqualified_type().class_entity()
        };
        if let Some(cls) = cls
            && let Some(destructor) = cls.destructor.get()
            && !destructor.trivial.get()
            && (!self.analyzer_.cxx20_.get()
                || (form != ObjectStorage::Tracked && form != ObjectStorage::Temporary)
                || !cpp_try!(self.analyzer_.constexpr_destructor(Some(cls), 0)))
        {
            return Ok(self.fail(
                location,
                Message::new(c"an object with a non-trivial destructor in a constant expression"),
            ));
        }
        cpp_try!(self.size_of(r#type, location));
        let mut prefix = form == ObjectStorage::Prefix
            || (form == ObjectStorage::Temporary && r#type.kind == TypeKind::Array);
        if r#type.kind != TypeKind::Array && cls.is_some() {
            prefix = CompactClass(cls);
        }
        if !prefix && cpp_try!(self.leaves(r#type, 0)) > Self::kValueBudget {
            return Ok(self.fail(
                location,
                Message::new(c"constant evaluation exceeds its storage budget"),
            ));
        }
        let value = cpp_try!(self.arena_.alloc_one(ConstValueDraft::zero()));
        let built = if prefix {
            cpp_try!(self.prefix_skeleton(r#type, 0))
        } else {
            cpp_try!(self.skeleton(r#type, false))
        };
        self.pool_set(value, built);
        if self.steps_ >= self.step_limit_ {
            return Ok(self.fail(
                location,
                Message::new(c"constant evaluation exceeds its storage budget"),
            ));
        }
        self.stacks_
            .generation
            .set(self.stacks_.generation.get().wrapping_add(1));
        let object = Object {
            value,
            r#type: Some(r#type),
            generation: self.stacks_.generation.get(),
            temporary: 0,
        };
        cpp_try!(self.objects_.push(object));
        *place = ConstPlace::zero();
        place.root = RootKind::Object;
        place.object = self.objects_.len().wrapping_sub(1) as u32;
        place.generation = object.generation;
        place.set_type(Some(r#type));
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn literal_object(
        &mut self,
        literal: Node<'a, LiteralExpr>,
        location: u32,
    ) -> std::result::Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let a = self.analyzer_;
        let index = a.literal_index_.find(literal.as_ptr().cast());
        if index != PointerMap::kMissing {
            return Ok(Some(a.literal_values_.at(index as usize)));
        }
        let expr = literal.get().base_.facts.get();
        let user = expr.is_some_and(|e| e.flags() & kUserLiteral != 0);
        let mut scratch = Vec::new();
        let mut units = StringCodeUnits::empty();
        if let Some(expr) = expr
            && let Some(ty) = expr.r#type.get()
            && (ty.kind == TypeKind::Array || user)
        {
            if user && (expr.value() & 255) == kLiteralCallRaw {
                let bytes = literal.spelling.bytes();
                let count = (expr.value() >> 8) as usize;
                for &byte in &bytes[..count] {
                    cpp_try!(vector::push(&mut scratch, u64::from(byte)));
                }
                cpp_try!(vector::push(&mut scratch, 0));
                units = StringCodeUnits::from_scratch(&scratch);
            } else {
                units = cpp_try!(ReadStringCodeUnits(literal, &mut scratch, None));
            }
        }
        if !units.has_units() {
            self.fail(
                location,
                Message::new(c"a string literal outside constant evaluation"),
            );
            return Ok(None);
        }
        let expr = expr.must();
        let array = if user {
            let function = expr.entity.get_as::<FunctionEntity>().must();
            let signature = function.base.r#type.get().must().canonical_type();
            let element = signature.param_list()[0]
                .unqualified_type()
                .element_type()
                .must();
            cpp_try!(a.types_.array(element, units.size() as u64, None))
        } else {
            expr.r#type.get().must()
        };
        let element = array.element_type().must().unqualified_type();
        let mut kind = IntegralKind::new(0, false, false, false);
        IntegralKindOf(element, &mut kind);
        let arena = a.arena_;
        let count = units.size();
        let value = cpp_try!(
            arena.try_alloc_erased_with_self::<ConstValueDraft<'a>, BadAlloc>(|_self_slot| {
                let elems = arena.try_alloc_erased_slice_with(count, |i| {
                    Ok::<_, BadAlloc>(IntegerValue(
                        Some(element),
                        ConvertIntegral(units.unit(i), kind),
                    ))
                })?;
                let mut v = ConstValueDraft::zero();
                v.kind = ValueKind::Array;
                v.set_type(Some(array));
                v.set_published_elements(elems);
                Ok(v)
            },)
        )
        .as_ref();
        cpp_try!(
            a.literal_index_
                .set(literal.as_ptr().cast(), a.literal_values_.len() as u32,)
        );
        cpp_try!(a.literal_values_.push(value));
        Ok(Some(value))
    }

    #[inline(never)]
    pub(super) fn same_literal(
        &mut self,
        a: &ConstValueDraft<'a>,
        b: &ConstValueDraft<'a>,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        if a.root != RootKind::Literal || b.root != RootKind::Literal {
            return Ok(false);
        }
        let Some(a_expr) = a
            .address_entity()
            .as_expr()
            .and_then(|e| e.downcast::<LiteralExpr>())
        else {
            return Ok(false);
        };
        let Some(b_expr) = b
            .address_entity()
            .as_expr()
            .and_then(|e| e.downcast::<LiteralExpr>())
        else {
            return Ok(false);
        };
        let Some(x) = cpp_try!(self.literal_object(a_expr, 0)) else {
            return Ok(false);
        };
        let Some(y) = cpp_try!(self.literal_object(b_expr, 0)) else {
            return Ok(false);
        };
        if x.count() != y.count()
            || !ptr::eq(
                x.r#type().must().element_type().must().unqualified_type(),
                y.r#type().must().element_type().must().unqualified_type(),
            )
        {
            return Ok(false);
        }
        let x_elems = x.published_elements().unwrap_or(&[]);
        let y_elems = y.published_elements().unwrap_or(&[]);
        for (xe, ye) in x_elems.iter().zip(y_elems.iter()) {
            if xe.bits() != ye.bits() {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(super) fn root_type(
        &mut self,
        place: &ConstPlace<'a>,
        location: u32,
    ) -> std::result::Result<Option<&'a Type>, AnalyzerFailure> {
        let ty = match place.root {
            RootKind::Allocation => {
                let Some(allocation) = self.allocation_at(place, location) else {
                    return Ok(None);
                };
                allocation.r#type.must()
            }
            RootKind::Object => {
                if place.object as usize >= self.objects_.len()
                    || self.objects_.at(place.object as usize).generation != place.generation
                {
                    self.fail(
                        location,
                        Message::new(c"an access to an object whose lifetime has ended"),
                    );
                    return Ok(None);
                }
                self.objects_.at(place.object as usize).r#type.must()
            }
            RootKind::Variable => {
                if self.is_constructing_place(place) {
                    if let Some(c) = self.constructing_ {
                        c.base.r#type.get().must()
                    } else {
                        self.pool_get(self.constructing_value_).r#type().must()
                    }
                } else {
                    place.entity().as_entity().must().get().r#type.get().must()
                }
            }
            RootKind::Parameter => place.entity().as_entity().must().get().r#type.get().must(),
            RootKind::Unknown => {
                let ty = place.entity().as_entity().must().get().r#type.get().must();
                if ty.is_reference() {
                    ty.element_type().must()
                } else {
                    ty
                }
            }
            RootKind::Temporary => place.entity().as_temp().must().r#type().must(),
            RootKind::Literal => {
                let literal = place.entity().as_expr().must().cast::<LiteralExpr>();
                let Some(value) = cpp_try!(self.literal_object(literal, location)) else {
                    return Ok(None);
                };
                value.r#type().must()
            }
            RootKind::CompoundLiteral => {
                let literal = place.entity().as_expr().must().cast::<FunctionalCastExpr>();
                literal.get().base_.facts.get().must().r#type.get().must()
            }
            RootKind::Function => {
                self.fail(location, Message::new(c"a function is not an object"));
                return Ok(None);
            }
            RootKind::TypeInfo => {
                self.fail(
                    location,
                    Message::new(c"an access to a std::type_info object"),
                );
                return Ok(None);
            }
            _ => {
                self.fail(
                    location,
                    Message::new(c"an indirection through a null pointer"),
                );
                return Ok(None);
            }
        };
        Ok(Some(ty))
    }

    #[inline(never)]
    pub(super) fn provisional_value(
        &mut self,
        variable: &'a VariableEntity,
    ) -> std::result::Result<Option<&'a ConstValue>, AnalyzerFailure> {
        variable.constant.set(ConstantState::Evaluating);
        let mut inner = cpp_try!(Self::new(self.analyzer_));
        let mut value = None;
        let constant = cpp_try!(inner.initialize(
            variable,
            variable.member_initializer.get(),
            &mut value,
            false,
            false,
        ));
        variable.constant.set(ConstantState::None);
        if !constant {
            return Ok(None);
        }
        self.incomplete_class_ = true;
        Ok(value)
    }

    pub(super) fn root_storage(
        &mut self,
        place: &ConstPlace<'a>,
        write: bool,
        location: u32,
    ) -> std::result::Result<Option<(StorageView<'a>, &'a Type)>, AnalyzerFailure> {
        let root: (StorageView<'a>, &'a Type) = match place.root {
            RootKind::Allocation => {
                let Some(allocation) = self.allocation_at(place, location) else {
                    return Ok(None);
                };
                (
                    StorageView::Slot(allocation.value),
                    allocation.r#type.must(),
                )
            }
            RootKind::Object => {
                if place.object as usize >= self.objects_.len()
                    || self.objects_.at(place.object as usize).generation != place.generation
                {
                    self.fail(
                        location,
                        Message::new(c"an access to an object whose lifetime has ended"),
                    );
                    return Ok(None);
                }
                let object = self.objects_.at(place.object as usize);
                (StorageView::Slot(object.value), object.r#type.must())
            }
            RootKind::Parameter => {
                self.fail(
                    location,
                    Message::new(c"a parameter is not usable in a constant expression"),
                );
                return Ok(None);
            }
            RootKind::Unknown => {
                self.fail(
                    location,
                    Message::new(c"a read or modification of an unspecified object"),
                );
                return Ok(None);
            }
            RootKind::Variable => {
                if self.is_constructing_place(place) {
                    if write
                        && self.checking_destruction_
                        && let Some(place_ty) = place.r#type()
                        && (place.flags & kMutableSubobject != 0
                            || (Analyzer::ObjectClassOf(place_ty).is_some()
                                && cpp_try!(self.analyzer_.mutable_subobjects(place_ty, 0))
                                    != SubobjectMutability::None))
                    {
                        self.fail(
                            location,
                            Message::new(
                                c"a modification of a mutable subobject during constant destruction",
                            ),
                        );
                        return Ok(None);
                    }
                    let ty = if let Some(c) = self.constructing_ {
                        c.base.r#type.get().must()
                    } else {
                        self.pool_get(self.constructing_value_).r#type().must()
                    };
                    return Ok(Some((StorageView::Slot(self.constructing_value_), ty)));
                }
                if write {
                    self.fail(
                        location,
                        Message::new(
                            c"a modification of an object whose lifetime began outside the evaluation",
                        ),
                    );
                    return Ok(None);
                }
                let variable = place
                    .entity()
                    .as_entity()
                    .must()
                    .cast::<VariableEntity>()
                    .get();
                let var_ty = variable.base.r#type.get().must();
                if var_ty.cv & kVolatile != 0 {
                    self.fail(location, Message::new(c"a read of a volatile object"));
                    return Ok(None);
                }
                let mut value = cpp_try!(self.analyzer_.variable_value(variable));
                if value.is_none()
                    && variable.constant_deferred().get()
                    && variable.constant.get() == ConstantState::None
                {
                    value = cpp_try!(self.provisional_value(variable));
                }
                let Some(value) = value else {
                    self.fail(
                        location,
                        Message::new(c"a variable is not usable in a constant expression"),
                    );
                    return Ok(None);
                };
                (StorageView::Published(value), var_ty)
            }
            RootKind::Literal => {
                if write {
                    self.fail(
                        location,
                        Message::new(c"a modification of a string literal"),
                    );
                    return Ok(None);
                }
                let literal = place.entity().as_expr().must().cast::<LiteralExpr>();
                let Some(value) = cpp_try!(self.literal_object(literal, location)) else {
                    return Ok(None);
                };
                (StorageView::Published(value), value.r#type().must())
            }
            RootKind::CompoundLiteral => {
                let literal = place.entity().as_expr().must().cast::<FunctionalCastExpr>();
                if write || !literal.compound_has(FunctionalCastExpr::Constexpr) {
                    self.fail(
                        location,
                        Message::new(
                            c"a C compound literal is not usable in this constant expression",
                        ),
                    );
                    return Ok(None);
                }
                let Some(value) = self.analyzer_.c_compound_constant(literal)? else {
                    self.fail(
                        location,
                        Message::new(c"a C constexpr compound initializer cannot be evaluated"),
                    );
                    return Ok(None);
                };
                (
                    StorageView::Published(value),
                    literal.get().base_.facts.get().must().r#type.get().must(),
                )
            }
            RootKind::Temporary => {
                let mut qualified = place.r#type().must();
                while let Some(element) = qualified.array_element() {
                    qualified = element;
                }
                if write || qualified.cv & (kConst | kVolatile) != kConst {
                    self.fail(
                        location,
                        Message::new(
                            c"an access to a temporary that is not const, bound outside the evaluation",
                        ),
                    );
                    return Ok(None);
                }
                let storage = place.entity().as_temp().must();
                (StorageView::Published(storage), storage.r#type().must())
            }
            RootKind::Function => {
                self.fail(location, Message::new(c"a function is not an object"));
                return Ok(None);
            }
            RootKind::TypeInfo => {
                self.fail(
                    location,
                    Message::new(c"an access to a std::type_info object"),
                );
                return Ok(None);
            }
            _ => {
                self.fail(
                    location,
                    Message::new(c"an indirection through a null pointer"),
                );
                return Ok(None);
            }
        };
        Ok(Some(root))
    }

    #[inline(never)]
    pub(super) fn size_of(
        &mut self,
        r#type: &'a Type,
        _location: u32,
    ) -> std::result::Result<u64, AnalyzerFailure> {
        let mut size = 0;
        let mut alignment = 0;
        if r#type.kind == TypeKind::Function || IsVoid(r#type) {
            return Ok(1);
        }
        cpp_try!(
            self.analyzer_
                .object_layout(r#type, &mut size, &mut alignment)
        );
        Ok(size)
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    fn check_constant_destruction(
        &mut self,
        target: &ConstPlace<'a>,
        value: TaggedPoolAddr,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if !self.finish_allocations(location) {
            return Ok(false);
        }
        let mut evaluation = cpp_try!(Self::new(self.analyzer_));
        let copy_slot = cpp_try!(evaluation.arena_.alloc_one(ConstValueDraft::zero()));
        let mut shared = PointerMap::new();
        let mut payloads = Vec::new();
        let root_draft = self.pool_get(value);
        let copied = cpp_try!(self.copy_for_destruction(
            &root_draft,
            &mut evaluation,
            &mut shared,
            &mut payloads,
        ));
        evaluation.pool_set(copy_slot, copied);
        evaluation.constructing_ = self.constructing_;
        evaluation.constructing_value_ = copy_slot;
        evaluation.checking_destruction_ = true;
        let done = cpp_try!(evaluation.destroy(target, location))
            && evaluation.finish_allocations(location);
        self.incomplete_class_ = self.incomplete_class_ || evaluation.incomplete_class_;
        if done {
            return Ok(true);
        }
        if let Some(failure) = evaluation.failure_ {
            return Ok(self.fail(evaluation.failure_location_, failure));
        }
        Ok(self.fail(
            location,
            Message::new(c"a constexpr variable has nonconstant destruction"),
        ))
    }
}

#[inline(always)]
pub fn PlaceOf<'a>(
    pointer: &ConstValueDraft<'a>,
    designated: impl Into<Option<&'a Type>>,
) -> ConstPlace<'a> {
    ConstPlace::from_pointer_value(
        pointer,
        kPastEnd | kInvalidView | kMutableSubobject,
        designated.into(),
    )
}

#[inline(always)]
pub fn LaneVector<'t>(r#type: impl Into<Option<&'t Type>>) -> bool {
    let Some(r#type) = r#type.into() else {
        return false;
    };
    let ty = r#type.unqualified_type();
    if ty.kind != TypeKind::Vector || !ty.owner.is_null() || ty.bound == 0 {
        return false;
    }
    let lane = ty.element_type().must().unqualified_type();
    lane.kind != TypeKind::Fundamental || lane.fundamental != FundamentalType::Bool
}

// Closure evaluation lends one existing interpreter and its published semantic
// records. Places and values are private, branded copies, not borrows of
// relocatable locals, temporaries, or capture arrays.
pub(super) mod closure_loans {
    use super::super::{Argument, ConstantInterpreter, Local};
    use super::InitializerView;
    use crate::analyzer_h::{AnalyzerFailure, Message};
    use crate::ast_expressions_h::{Expr, LambdaExpr};
    use crate::compat::node::Must as _;
    use crate::compat::{derived::GraphRef, node::Node};
    use crate::constant_values_h::{
        ConstEntityRef, ConstPlace, ConstValueDraft, PointerTo, RootKind,
    };
    use crate::entity_records_h::{ClassEntity, VariableEntity};
    use crate::expression_facts_h::kUserConverted;
    use crate::function_records_h::{Capture, ClosureFacts, FunctionEntity};
    use crate::semantic_graph_h::ScopeKind;
    use crate::semantic_types_h::Type;
    use std::{marker::PhantomData, ops::Deref, ptr};

    type Brand<'brand> = PhantomData<fn(&'brand ()) -> &'brand ()>;

    #[repr(transparent)]
    pub(in super::super) struct RefRecord<'call, 'id, T>(&'id T, PhantomData<&'call ()>);
    impl<T> Copy for RefRecord<'_, '_, T> {}
    impl<T> Clone for RefRecord<'_, '_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<T> Deref for RefRecord<'_, '_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.0
        }
    }
    impl<'call, 'id, T> RefRecord<'call, 'id, T> {
        fn new(r: &'id T) -> Self {
            Self(r, PhantomData)
        }
    }

    #[repr(transparent)]
    pub(in super::super) struct Record<'call, 'id, T>(GraphRef<'id, T>, PhantomData<&'call ()>);
    impl<T> Copy for Record<'_, '_, T> {}
    impl<T> Clone for Record<'_, '_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<T> Deref for Record<'_, '_, T> {
        type Target = T;
        fn deref(&self) -> &T {
            self.0.get()
        }
    }
    impl<'call, 'id, T> Record<'call, 'id, T> {
        fn new(r: GraphRef<'id, T>) -> Self {
            Self(r, PhantomData)
        }
    }

    pub(in super::super) type Function<'call, 'id> = RefRecord<'call, 'id, FunctionEntity>;
    pub(in super::super) type Member<'call, 'id> = Record<'call, 'id, VariableEntity>;

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub(in super::super) struct Typed<'call, 'id>(&'id Type, PhantomData<&'call ()>);
    impl<'call, 'id> Typed<'call, 'id> {
        fn new(ty: &'id Type) -> Self {
            Self(ty, PhantomData)
        }
        pub(in super::super) fn is_class(self) -> bool {
            self.0.unqualified_type().class_entity().is_some()
        }
    }
    impl Deref for Typed<'_, '_> {
        type Target = Type;
        fn deref(&self) -> &Type {
            self.0
        }
    }
    impl<'call, 'id> Member<'call, 'id> {
        pub(in super::super) fn r#type(self) -> Typed<'call, 'id> {
            Typed::new(self.0.get().base.r#type.get().must())
        }
    }

    #[repr(transparent)]
    pub(in super::super) struct Syntax<'call, 'id, T>(Node<'id, T>, PhantomData<&'call ()>);
    impl<T> Copy for Syntax<'_, '_, T> {}
    impl<T> Clone for Syntax<'_, '_, T> {
        fn clone(&self) -> Self {
            *self
        }
    }
    impl<'call, 'id> Syntax<'call, 'id, LambdaExpr> {
        pub(in super::super) fn location(self) -> u32 {
            self.0.get().base_.location
        }
        pub(in super::super) fn r#type(self) -> Typed<'call, 'id> {
            Typed::new(self.0.get().base_.facts.get().must().r#type.get().must())
        }
    }

    #[repr(transparent)]
    #[derive(Clone, Copy)]
    pub(in super::super) struct Place<'id>(ConstPlace<'id>);
    impl Place<'_> {
        pub(in super::super) fn has_unknown_capture(self) -> bool {
            self.0.root == RootKind::Unknown || self.0.root == RootKind::Parameter
        }
    }

    #[repr(transparent)]
    pub(in super::super) struct Value<'id>(ConstValueDraft<'id>);

    #[derive(Clone, Copy)]
    pub(in super::super) struct Captured<'call, 'id>(&'id Capture, PhantomData<&'call ()>);
    impl<'call, 'id> Captured<'call, 'id> {
        pub(in super::super) fn member(self) -> Member<'call, 'id> {
            Record::new(self.0.member.handle().must())
        }
        pub(in super::super) fn constructor(self) -> Option<Function<'call, 'id>> {
            self.0.constructor.get().map(RefRecord::new)
        }
        pub(in super::super) fn has_initializer(self) -> bool {
            !self.0.initializer.is_null()
        }
    }

    pub(in super::super) struct Closure<'call, 'id>(&'id ClosureFacts, PhantomData<&'call ()>);
    impl<'call, 'id> Closure<'call, 'id> {
        pub(in super::super) fn this_member(&self) -> Option<Member<'call, 'id>> {
            self.0.this_member.handle().map(Record::new)
        }
        pub(in super::super) fn this_constructor(&self) -> Option<Function<'call, 'id>> {
            self.0.this_constructor.get().map(RefRecord::new)
        }
        pub(in super::super) fn count(&self) -> u32 {
            self.0.capture_count()
        }
        pub(in super::super) fn capture(&self, index: u32) -> Captured<'call, 'id> {
            Captured(&self.0.capture_slice()[index as usize], PhantomData)
        }
        pub(in super::super) fn matches(&self, function: Function<'call, 'id>) -> bool {
            self.0.call.get().is_some_and(|c| ptr::eq(c, function.0))
                || self.0.call.ptr() == function.0.primary.ptr()
        }
    }

    pub(in super::super) struct Members<'call, 'id> {
        target: Place<'id>,
        source: Place<'id>,
        element: Typed<'call, 'id>,
        bound: u64,
        stride: u64,
    }
    impl<'call, 'id> Members<'call, 'id> {
        pub(in super::super) fn bound(&self) -> u64 {
            self.bound
        }
        pub(in super::super) fn at(
            &self,
            index: u64,
        ) -> (Typed<'call, 'id>, Place<'id>, Place<'id>) {
            assert!(index < self.bound, "copied array member");
            let mut to = self.target;
            let mut from = self.source;
            to.0.set_type(Some(self.element.0));
            from.0
                .set_type(self.source.0.r#type().must().element_type());
            let offset = index.wrapping_mul(self.stride) as i64;
            to.0.offset = to.0.offset.wrapping_add(offset);
            from.0.offset = from.0.offset.wrapping_add(offset);
            (self.element, to, from)
        }
    }

    pub(in super::super) struct Query<'call, 'eval, 'brand, 'id> {
        eval: &'call mut ConstantInterpreter<'eval, 'id>,
        _brand: Brand<'brand>,
    }
    fn enter<'call, 'eval, 'a, R>(
        eval: &'call mut ConstantInterpreter<'eval, 'a>,
        call: impl for<'brand> FnOnce(Query<'call, 'eval, 'brand, 'a>) -> R,
    ) -> R {
        call(Query {
            eval,
            _brand: PhantomData,
        })
    }

    impl<'call, 'eval, 'brand, 'id> Query<'call, 'eval, 'brand, 'id> {
        fn closure(&self, class: Option<&'id ClassEntity>) -> Option<Closure<'call, 'id>> {
            let class = class?;
            self.eval
                .analyzer_
                .graph_
                .closure_facts_ref(ptr::from_ref(class))
                .map(|row| Closure(row, PhantomData))
        }
        pub(in super::super) fn closure_type(
            &self,
            ty: Typed<'call, 'id>,
        ) -> Option<Closure<'call, 'id>> {
            self.closure(ty.0.unqualified_type().class_entity())
        }
        pub(in super::super) fn closure_owner(
            &self,
            func: Function<'call, 'id>,
        ) -> Option<Closure<'call, 'id>> {
            let scope = func.0.base.owner.get()?;
            if scope.kind != ScopeKind::Class {
                return None;
            }
            self.closure(scope.entity.get_as::<ClassEntity>())
        }
        pub(in super::super) fn cxx17(&self) -> bool {
            self.eval.analyzer_.cxx17_.get()
        }
        pub(in super::super) fn literal(
            &self,
            ty: Typed<'call, 'id>,
        ) -> Result<bool, AnalyzerFailure> {
            self.eval.analyzer_.literal_type(ty.0)
        }
        pub(in super::super) fn fail(&mut self, location: u32, why: Message) -> bool {
            self.eval.fail(location, why)
        }
        pub(in super::super) fn this_place(
            &mut self,
            location: u32,
        ) -> Result<Option<Place<'id>>, AnalyzerFailure> {
            let mut out = ConstPlace::zero();
            self.eval
                .this_place(&mut out, location)
                .map(|ok| ok.then_some(Place(out)))
        }
        pub(in super::super) fn member_slot(
            &mut self,
            object: Place<'id>,
            member: Member<'call, 'id>,
            location: u32,
        ) -> Result<Option<Place<'id>>, AnalyzerFailure> {
            let mut out = ConstPlace::zero();
            self.eval
                .member_slot(&object.0, member.0, &mut out, location)
                .map(|ok| ok.then_some(Place(out)))
        }
        pub(in super::super) fn capture_source(
            &mut self,
            captured: Captured<'call, 'id>,
            location: u32,
        ) -> Result<Option<Place<'id>>, AnalyzerFailure> {
            let mut out = ConstPlace::zero();
            let entity = captured.0.entity.handle().must();
            self.eval
                .entity_place(entity, entity.get().r#type.get().must(), &mut out, location)
                .map(|ok| ok.then_some(Place(out)))
        }
        pub(in super::super) fn construct_capture(
            &mut self,
            capture: Captured<'call, 'id>,
            ty: Typed<'call, 'id>,
            target: Place<'id>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            let initializer = capture.0.initializer.get().must();
            self.eval.construct(
                ty.0,
                &target.0,
                Some(InitializerView::Initializer(initializer)),
                capture.0.constructor.get(),
                location,
            )
        }
        pub(in super::super) fn reference_value(
            &self,
            source: Place<'id>,
            ty: Typed<'call, 'id>,
        ) -> Value<'id> {
            Value(PointerTo(&source.0, Some(ty.0)))
        }
        pub(in super::super) fn skeleton(
            &mut self,
            ty: Typed<'call, 'id>,
        ) -> Result<Value<'id>, AnalyzerFailure> {
            self.eval.skeleton(ty.0, false).map(Value)
        }
        pub(in super::super) fn write(
            &mut self,
            target: Place<'id>,
            value: Value<'id>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            self.eval.write(&target.0, &value.0, location)
        }
        pub(in super::super) fn read(
            &mut self,
            source: Place<'id>,
            location: u32,
        ) -> Result<Option<Value<'id>>, AnalyzerFailure> {
            let mut out = ConstValueDraft::zero();
            self.eval
                .read(&source.0, &mut out, location)
                .map(|ok| ok.then_some(Value(out)))
        }
        pub(in super::super) fn array_members(
            &mut self,
            array: Typed<'call, 'id>,
            target: Place<'id>,
            source: Place<'id>,
            location: u32,
        ) -> Result<Members<'call, 'id>, AnalyzerFailure> {
            let element = Typed::new(array.0.element_type().must());
            let stride = self.eval.size_of(element.0, location)?;
            Ok(Members {
                target,
                source,
                element,
                stride,
                bound: array.bound,
            })
        }
        pub(in super::super) fn temporary_mark(&self) -> usize {
            self.eval.temporary_mark()
        }
        pub(in super::super) fn end_full_expression(
            &mut self,
            first: usize,
        ) -> Result<bool, AnalyzerFailure> {
            self.eval.end_full_expression(first)
        }
        pub(in super::super) fn run_bound(
            &mut self,
            ctor: Function<'call, 'id>,
            target: Place<'id>,
            source: Place<'id>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            let mut arg = Argument::zero();
            arg.bound = true;
            arg.place = source.0;
            self.eval
                .run_constructor(ctor.0, &target.0, &[arg], location)
        }
        pub(in super::super) fn run_array_element(
            &mut self,
            ctor: Function<'call, 'id>,
            target: Place<'id>,
            source: Place<'id>,
            element: Syntax<'call, 'id, Expr>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            let mut arg = Argument::zero();
            let mut facts = element.0.get().facts.get().must();
            arg.expr = Some(element.0);
            arg.conversion = facts.conversion.borrow();
            if facts.flags() & kUserConverted != 0 {
                facts = facts.original().must();
            }
            let first = self.eval.locals_.len();
            self.eval.locals_.push(Local {
                entity: facts.entity.handle(),
                place: source.0,
            })?;
            let made = self
                .eval
                .run_constructor(ctor.0, &target.0, &[arg], location)?;
            self.eval.locals_.truncate(first);
            Ok(made)
        }
        pub(in super::super) fn bind_local(
            &mut self,
            object: Place<'id>,
            captured: Captured<'call, 'id>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            let entity = captured.0.entity.handle();
            let mut local = Local {
                entity,
                place: ConstPlace::zero(),
            };
            let member = captured.member();
            if object.has_unknown_capture() && member.r#type().is_reference() {
                local.place.root = RootKind::Unknown;
                local
                    .place
                    .set_entity(entity.map_or(ConstEntityRef::None, ConstEntityRef::Entity));
                local.place.set_type(member.r#type().0.element_type());
            } else if !self
                .eval
                .member_place(&object.0, member.0, &mut local.place, location)?
            {
                return Ok(false);
            }
            self.eval.locals_.push(local)?;
            Ok(true)
        }
    }

    impl<'a> ConstantInterpreter<'_, 'a> {
        #[inline(always)]
        pub(in super::super) fn closure_object(
            &mut self,
            expr: Node<'a, LambdaExpr>,
            target: &ConstPlace<'a>,
        ) -> Result<bool, AnalyzerFailure> {
            enter(self, |mut q| {
                q.closure_object(Syntax(expr, PhantomData), Place(*target))
            })
        }

        #[inline(always)]
        pub(in super::super) fn copy_initialized_value(
            &mut self,
            ty: &'a Type,
            constructor: Option<&'a FunctionEntity>,
            target: &ConstPlace<'a>,
            source: &ConstPlace<'a>,
            location: u32,
            array_element: Option<Node<'a, Expr>>,
        ) -> Result<bool, AnalyzerFailure> {
            enter(self, |mut q| {
                q.copy_initialized_value(
                    Typed::new(ty),
                    constructor.map(RefRecord::new),
                    Place(*target),
                    Place(*source),
                    location,
                    array_element.map(|node| Syntax(node, PhantomData)),
                )
            })
        }

        #[inline(always)]
        pub(in super::super) fn bind_closure_captures(
            &mut self,
            function: &'a FunctionEntity,
            object: &ConstPlace<'a>,
            location: u32,
        ) -> Result<bool, AnalyzerFailure> {
            enter(self, |mut q| {
                q.bind_closure_captures(RefRecord::new(function), Place(*object), location)
            })
        }
    }
}

/// A copied prefix from this evaluator, never an arbitrary raw value header.
#[derive(Clone, Copy)]
pub(crate) struct PrefixValue<'a>(ConstValueDraft<'a>);

impl PrefixValue<'_> {
    pub(crate) fn indeterminate() -> Self {
        Self(ConstValueDraft::zero())
    }
}

/// Read-only type identity selected by a live prefix/value query.
#[derive(Clone, Copy)]
pub(crate) struct PrefixType<'t>(&'t Type);

impl<'t> PrefixType<'t> {
    pub(crate) fn linked(link: &'t crate::compat::arena_link::Link<Type>) -> Self {
        Self(link.get().must())
    }

    pub(crate) fn is_array(self) -> bool {
        self.0.kind == TypeKind::Array
    }

    pub(crate) fn array(self, zero: bool) -> PrefixValue<'t> {
        assert!(self.is_array(), "array prefix type");
        let mut value = ConstantInterpreter::array_prefix(self.0);
        if zero {
            value.flags |= kArrayTailZero;
        }
        PrefixValue(value)
    }

    pub(crate) fn class(self) -> Option<PrefixShape<'t>> {
        if self.0.is_reference() {
            return None;
        }
        let class = self.0.unqualified_type().class_entity()?;
        Some(PrefixShape {
            ty: self,
            class: Some(class),
        })
    }

    pub(crate) fn parts(self) -> Option<PrefixShape<'t>> {
        (IsComplex(self.0) || LaneVector(Some(self.0))).then_some(PrefixShape {
            ty: self,
            class: None,
        })
    }

    pub(crate) fn scalar(self) -> PrefixValue<'t> {
        let mut value = ConstValueDraft::zero();
        value.set_type(Some(self.0.unqualified_type()));
        PrefixValue(value)
    }

    pub(crate) fn zero_child(self, child: PrefixValue<'t>) -> bool {
        let child = child.0;
        if child.kind == ValueKind::Class {
            return child.flags & kClassZero != 0;
        }
        if child.kind == ValueKind::Array {
            let child_ty = child.r#type().must();
            let ty = if ptr::eq(child_ty, self.0) {
                self.0
            } else {
                let ty = self.0.unqualified_type();
                assert!(ptr::eq(child_ty, ty), "array prefix type");
                ty
            };
            if ty.kind == TypeKind::Array {
                return ConstantInterpreter::scalar_array(ty);
            }
        }
        child.kind != ValueKind::Indeterminate
    }
}

/// A selected cache identity and the matching representation of its slots.
/// Both are derived from the same admitted type, never from a raw key.
#[derive(Clone, Copy)]
pub(crate) struct PrefixShape<'t> {
    ty: PrefixType<'t>,
    class: Option<&'t ClassEntity>,
}

impl<'t> PrefixShape<'t> {
    fn key(self) -> PrefixKey {
        if let Some(class) = self.class {
            PrefixKey(ptr::from_ref(class).cast())
        } else {
            PrefixKey(self.ty.0.unqualified.ptr().cast())
        }
    }

    pub(crate) fn class_record(self) -> Option<&'t ClassEntity> {
        self.class
    }

    pub(crate) fn element(self) -> PrefixType<'t> {
        assert!(self.class.is_none(), "prefix part shape");
        PrefixType(self.ty.0.unqualified_type().element_type().must())
    }

    pub(crate) fn plan(self) -> PrefixPlan<'t> {
        let count = if let Some(class) = self.class {
            class
                .base_count
                .get()
                .wrapping_add(class.member_count.get())
        } else if IsComplex(self.ty.0) {
            2
        } else {
            self.ty.0.unqualified_type().bound as u32
        };
        PrefixPlan { shape: self, count }
    }
}

#[derive(Clone, Copy)]
struct PrefixKey(*const c_void);

#[derive(Clone, Copy)]
pub(crate) struct PrefixPlan<'t> {
    shape: PrefixShape<'t>,
    count: u32,
}

impl PrefixPlan<'_> {
    pub(crate) fn count(self) -> u32 {
        self.count
    }
}

enum StagedRows<'a> {
    Inline {
        buf: [ConstValueDraft<'a>; 4],
        len: usize,
    },
    Heap(Vec<ConstValueDraft<'a>>),
}

impl<'a> StagedRows<'a> {
    fn as_slice(&self) -> &[ConstValueDraft<'a>] {
        match self {
            Self::Inline { buf, len } => &buf[..*len],
            Self::Heap(v) => v.as_slice(),
        }
    }

    fn as_mut_slice(&mut self) -> &mut [ConstValueDraft<'a>] {
        match self {
            Self::Inline { buf, len } => &mut buf[..*len],
            Self::Heap(v) => v.as_mut_slice(),
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Inline { len, .. } => *len,
            Self::Heap(v) => v.len(),
        }
    }
}

/// A dense construction cursor backed by a reserved immutable pool slice.
pub(crate) struct PrefixSlots<'a> {
    plan: PrefixPlan<'a>,
    zero: bool,
    addr: TaggedPoolAddr,
    staged: StagedRows<'a>,
    written: usize,
}

impl<'a> PrefixSlots<'a> {
    pub(crate) fn write(&mut self, index: u32, child: PrefixValue<'a>) {
        let index = index as usize;
        assert_eq!(index, self.written, "prefix layout ordinal");
        self.staged.as_mut_slice()[index] = child.0;
        self.written += 1;
    }

    pub(crate) fn fill(&mut self, child: PrefixValue<'a>) {
        assert!(self.plan.shape.class.is_none(), "prefix parts");
        for slot in &mut self.staged.as_mut_slice()[self.written..] {
            *slot = child.0;
        }
        self.written = self.staged.len();
    }
}

/// Exclusive evaluation for prefix construction.
pub(crate) struct PrefixDemand<'p, 'e, 'a> {
    eval: &'p mut ConstantInterpreter<'e, 'a>,
}

impl<'p, 'e, 'a> PrefixDemand<'p, 'e, 'a> {
    pub(crate) fn too_deep(&self, depth: u32) -> bool {
        self.eval.subobjects_too_deep(depth)
    }

    pub(crate) fn at_limit(&self) -> bool {
        self.eval.steps_ >= self.eval.step_limit_
    }

    pub(crate) fn stop(&mut self) {
        self.eval.steps_ = self.eval.step_limit_;
    }

    pub(crate) fn step(&mut self) {
        self.eval.steps_ = self.eval.steps_.wrapping_add(1);
    }

    pub(crate) fn exceeds_value_budget(&self, count: u32) -> bool {
        u64::from(count) > ConstantInterpreter::kValueBudget
            || u64::from(count) >= self.eval.step_limit_ - self.eval.steps_
    }

    pub(crate) fn known_prefix(
        &mut self,
        zero: bool,
        shape: PrefixShape<'a>,
    ) -> Result<Option<PrefixValue<'a>>, BadAlloc> {
        let storage = cpp_try!(self.eval.class_storage());
        let PrefixKey(key) = shape.key();
        let known = storage.classes[usize::from(zero)].find(key);
        Ok((known != PointerMap::kMissing).then(|| PrefixValue(storage.values[known as usize])))
    }

    pub(crate) fn prefix_slots(
        &mut self,
        plan: PrefixPlan<'a>,
        zero: bool,
    ) -> Result<PrefixSlots<'a>, BadAlloc> {
        let count = plan.count as usize;
        let storage = cpp_try!(self.eval.class_storage());
        let addr = cpp_try!(
            storage
                .immutable_arena
                .alloc_slice_fill(count, ConstValueDraft::zero())
        );
        let staged = if count <= 4 {
            StagedRows::Inline {
                buf: [ConstValueDraft::zero(); 4],
                len: count,
            }
        } else {
            let mut v = Vec::new();
            cpp_try!(vector::resize(&mut v, count, ConstValueDraft::zero()));
            StagedRows::Heap(v)
        };
        Ok(PrefixSlots {
            plan,
            zero,
            addr,
            staged,
            written: 0,
        })
    }

    pub(crate) fn publish_prefix(
        &mut self,
        slots: PrefixSlots<'a>,
        extra: u32,
        zero_class: bool,
    ) -> Result<PrefixValue<'a>, BadAlloc> {
        let count = slots.staged.len();
        assert_eq!(slots.written, count, "complete prefix layout");
        let shape = slots.plan.shape;
        let PrefixKey(key) = shape.key();
        let mut value = ConstValueDraft::zero();
        value.kind = if shape.class.is_some() {
            ValueKind::Class
        } else {
            ValueKind::Array
        };
        value.set_type(Some(shape.ty.0.unqualified_type()));
        value.set_pool_elements(slots.addr, slots.plan.count);
        value.flags = kSharedElements | if zero_class { kClassZero } else { 0 };
        value.set_extra(extra);
        let storage = self.eval.storage_.get_mut().must();
        storage
            .immutable_arena
            .slice_mut(slots.addr, count)
            .copy_from_slice(slots.staged.as_slice());
        cpp_try!(storage.classes[usize::from(slots.zero)].set(key, storage.values.len() as u32));
        cpp_try!(vector::push(&mut storage.values, value));
        Ok(PrefixValue(value))
    }

    pub(crate) fn zero_leaf(
        &mut self,
        ty: PrefixType<'a>,
    ) -> Result<PrefixValue<'a>, AnalyzerFailure> {
        let PrefixValue(mut value) = ty.scalar();
        self.eval.zero_scalar_draft(&mut value)?;
        Ok(PrefixValue(value))
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    pub(crate) fn prefix_skeleton(
        &mut self,
        ty: &'a Type,
        depth: u32,
    ) -> Result<ConstValueDraft<'a>, AnalyzerFailure> {
        self.prefix_value(ty, depth, false)
    }

    #[inline(never)]
    pub(crate) fn prefix_value(
        &mut self,
        ty: &'a Type,
        depth: u32,
        zero: bool,
    ) -> Result<ConstValueDraft<'a>, AnalyzerFailure> {
        PrefixDemand { eval: self }
            .build(PrefixType(ty), depth, zero)
            .map(|value| value.0)
    }

    pub(crate) fn retain_mutable_allocation(&mut self) -> Result<(), AnalyzerFailure> {
        let owner = self.mutable_owner_;
        let generation = self.mutable_generation_;
        let storage = cpp_try!(self.class_storage());
        crate::constant_class_storage_cpp::record_mutable_allocation(
            &mut storage.mutable_arena,
            &mut storage.allocations,
            owner,
            generation,
        )
    }

    fn detach_elements(&mut self, value_addr: TaggedPoolAddr) -> Result<(), AnalyzerFailure> {
        cpp_try!(self.retain_mutable_allocation());
        let draft = self.pool_get(value_addr);
        let count = draft.count() as usize;
        let copied = if let Some(published) = draft.published_elements() {
            let dest = cpp_try!(
                self.class_storage()?
                    .mutable_arena
                    .alloc_slice_fill(count, ConstValueDraft::zero())
            );
            let dst_slice = self
                .storage_
                .get_mut()
                .must()
                .mutable_arena
                .slice_mut(dest, count);
            for (dst, src) in dst_slice.iter_mut().zip(published.iter()) {
                *dst = src.to_draft();
            }
            dest
        } else {
            let (src_addr, _) = draft.pool_elements().must();
            match src_addr.kind() {
                Some(PoolKind::Immutable) => {
                    let storage = cpp_try!(self.class_storage());
                    let src = storage.immutable_arena.slice(src_addr, count);
                    cpp_try!(
                        storage
                            .mutable_arena
                            .copy_slice(src, ConstValueDraft::zero())
                    )
                }
                Some(PoolKind::Scratch) => {
                    let arena = self.arena_;
                    let storage = cpp_try!(self.class_storage());
                    cpp_try!(arena.with_slice(src_addr, count, |src| {
                        storage
                            .mutable_arena
                            .copy_slice(src, ConstValueDraft::zero())
                    }))
                }
                Some(PoolKind::Mutable) => {
                    let mut temp = Vec::new();
                    cpp_try!(vector::reserve(&mut temp, count));
                    {
                        let storage = self.storage_.get().must();
                        temp.extend_from_slice(storage.mutable_arena.slice(src_addr, count));
                    }
                    let storage = self.storage_.get_mut().must();
                    cpp_try!(
                        storage
                            .mutable_arena
                            .copy_slice(&temp, ConstValueDraft::zero())
                    )
                }
                None => panic!("detach_elements on null pool address"),
            }
        };
        self.pool_with_mut(value_addr, |v| {
            v.set_pool_elements(copied, draft.count());
            v.flags &= !(kSharedElements | kClassZero);
        });
        Ok(())
    }

    fn release_mutable(&mut self, region: &Region) {
        let Some(storage) = self.storage_.get() else {
            return;
        };
        if storage.allocations.len() == region.mutable_allocations {
            return;
        }
        for allocation in &storage.allocations[region.mutable_allocations..] {
            if allocation.object == PointerMap::kMissing
                || ((allocation.object as usize) < region.objects
                    && self.objects_.at(allocation.object as usize).generation
                        == allocation.generation)
            {
                return;
            }
        }
        let mark = storage.allocations[region.mutable_allocations].mark;
        let storage = self.storage_.get_mut().must();
        storage.mutable_arena.rewind(mark);
        storage.allocations.truncate(region.mutable_allocations);
    }
}

#[path = "execution/initialization.rs"]
mod initialization;
#[path = "execution/object_access.rs"]
mod object_access;
