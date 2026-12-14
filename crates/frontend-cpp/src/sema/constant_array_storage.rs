//! Translation of dev/src/sema/constant_array_storage.cpp.
#![forbid(unsafe_code)]

use crate::aggregates_h::IsAggregateClass;
use crate::analyzer_h::{AnalyzerFailure, Message};
use crate::ast_expressions_h::BracedInitList;
use crate::c_initializer_h::*;
use crate::compat::arena_h::MonotonicArena;
use crate::compat::derived::GraphRef;
use crate::compat::node::Must as _;
use crate::compat::node::Node;
use crate::compat::rewind_pool::TaggedPoolAddr;
use crate::compat::{BadAlloc, CppDefault, algorithm::unique, cpp_try, sort::sort, vector};
use crate::constant_c_array_h::{CArrayConstant, CArrayPatch, VisitCArrayPatches};
use crate::constant_interpreter_h::{
    CArrayInitialization, ConstantInterpreter, ObjectStorage, StorageView,
};
use crate::constant_values_h::{
    ConstPlace, ConstValue, ConstValueDraft, IntegerValue, LaneVector, ValueKind, kArrayPrefix,
    kArrayTailZero,
};
use crate::conversions_h::{IsComplex, IsScalar};
use crate::entity_records_h::{ClassEntity, DataMember, EntityKind, VariableEntity};
use crate::integral_arithmetic_h::{ConvertIntegral, IntegralKind, IntegralKindOf};
use crate::pointer_map_h::PointerMap;
use crate::semantic_types_h::{Type, TypeKind};
use crate::small_list_h::SmallList;
use crate::string_literals_h::ReadStringCodeUnits;
use crate::token_kind_h::TokenKind;
use std::{mem::size_of, ptr};

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    pub(super) fn scalar_array(mut ty: &Type) -> bool {
        if ty.kind != TypeKind::Array {
            return false;
        }
        while let Some(element) = ty.array_element() {
            ty = element;
        }
        IsScalar(ty) || IsComplex(ty) || LaneVector(Some(ty))
    }

    pub(super) fn array_prefix(ty: &'a Type) -> ConstValueDraft<'a> {
        let mut value = ConstValueDraft::zero();
        value.kind = ValueKind::Array;
        value.set_type(Some(ty));
        value.flags = kArrayPrefix;
        value
    }

    #[inline(never)]
    pub(super) fn zero_array_tail(
        &mut self,
        mut ty: &'a Type,
        depth: u32,
    ) -> Result<bool, AnalyzerFailure> {
        while let Some(element) = ty.array_element() {
            ty = element;
        }
        if ty.is_reference() || depth > 64 {
            return Ok(false);
        }
        let Some(cls) = ty.unqualified_type().class_entity() else {
            return Ok(true);
        };
        if !IsAggregateClass(cls) {
            return Ok(cls.default_constructor.get().is_some_and(|constructor| {
                constructor.trivial.get() && !constructor.deleted.get()
            }));
        }
        if self.zero_array_classes_.find(ptr::from_ref(cls).cast()) != PointerMap::kMissing {
            return Ok(true);
        }
        let mut bases = cls.bases.get();
        while let Some(base) = bases {
            if !cpp_try!(
                self.zero_array_tail(base.entity().r#type.get().must(), depth.wrapping_add(1),)
            ) {
                return Ok(false);
            }
            bases = base.next.get();
        }
        let mut members = cls.members.get();
        while let Some(member) = members {
            let entity = member.variable.handle().must();
            if entity.kind() == EntityKind::Variable
                && (!member.bit_field.get() || !entity.name.is_null())
            {
                if !entity.cast::<VariableEntity>().member_initializer.is_null() {
                    return Ok(false);
                }
                let zero = cpp_try!(
                    self.zero_array_tail(entity.get().r#type.get().must(), depth.wrapping_add(1),)
                );
                if !zero {
                    return Ok(false);
                }
                if cls.key.get() == TokenKind::KW_UNION {
                    break;
                }
            }
            members = member.next.get();
        }
        cpp_try!(self.zero_array_classes_.set(ptr::from_ref(cls).cast(), 1));
        Ok(true)
    }

    pub(super) fn first_zero_member_record(cls: &ClassEntity) -> Option<&DataMember> {
        let mut members = cls.members.get();
        while let Some(member) = members {
            let variable = member.variable.get().must();
            if variable.kind() == EntityKind::Variable
                && (!member.bit_field.get() || !variable.name.is_null())
            {
                return Some(member);
            }
            members = member.next.get();
        }
        None
    }

    pub(super) fn expand_array_draft(
        &mut self,
        array: &mut ConstValueDraft<'a>,
        ty: &'a Type,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if cpp_try!(self.leaves(ty, 0))
            > Self::kArrayExpansionBytes / size_of::<ConstValue>() as u64
        {
            return Ok(self.fail(
                location,
                Message::new(c"constant evaluation exceeds its storage budget"),
            ));
        }
        cpp_try!(self.retain_mutable_allocation());
        let dense = cpp_try!(self.skeleton(ty, true));
        if self.steps_ >= self.step_limit_ {
            return Ok(self.fail(
                location,
                Message::new(c"constant evaluation exceeds its storage budget"),
            ));
        }
        let (dense_elems, dense_count) = dense.pool_elements().unwrap_or((TaggedPoolAddr::NULL, 0));
        let old_count = array.count() as usize;
        let tail_zero = array.flags & kArrayTailZero != 0;
        for i in 0..dense_count as usize {
            let dst = dense_elems.offset(i as u32);
            if i < old_count {
                let src = self.element_view(array, i);
                cpp_try!(self.copy_into_view(dst, src));
            } else if tail_zero {
                cpp_try!(self.zero_into(dst));
            }
        }
        *array = dense;
        Ok(true)
    }

    pub(super) fn expand_array(
        &mut self,
        array: TaggedPoolAddr,
        ty: &'a Type,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let mut draft = self.pool_get(array);
        if !cpp_try!(self.expand_array_draft(&mut draft, ty, location)) {
            return Ok(false);
        }
        self.pool_set(array, draft);
        Ok(true)
    }

    pub(super) fn zero_storage(&mut self, ty: &'a Type) -> Result<TaggedPoolAddr, AnalyzerFailure> {
        if !cpp_try!(self.step(0)) {
            return Ok(TaggedPoolAddr::NULL);
        }
        let zero = cpp_try!(self.arena_.alloc_one(ConstValueDraft::zero()));
        if ty.unqualified_type().kind == TypeKind::Complex {
            let skel = cpp_try!(self.skeleton(ty, false));
            self.pool_set(zero, skel);
            cpp_try!(self.zero_into(zero));
        } else {
            let val = cpp_try!(self.prefix_value(ty, 0, true));
            self.pool_set(zero, val);
        }
        if self.steps_ >= self.step_limit_ {
            return Ok(TaggedPoolAddr::NULL);
        }
        Ok(zero)
    }

    // A member's elements can outlive its constructor frame. Keep them with
    // their owner when the constructor releases its scratch storage.
    pub(super) fn allocate_array_prefix(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        capacity: usize,
        location: u32,
    ) -> Result<Option<TaggedPoolAddr>, AnalyzerFailure> {
        if self.frames_.len() != self.first_frame_ {
            let Some(root) = self.root_type(target, location)? else {
                return Ok(None);
            };
            if target.offset != 0 || !ptr::eq(root.unqualified_type(), ty.unqualified_type()) {
                self.retain_mutable_allocation()?;
                let storage = self.class_storage()?;
                return Ok(Some(cpp_try!(
                    storage
                        .mutable_arena
                        .alloc_slice_fill(capacity, ConstValueDraft::zero())
                )));
            }
        }
        Ok(Some(cpp_try!(
            self.arena_
                .alloc_slice_fill(capacity, ConstValueDraft::zero())
        )))
    }

    #[inline(never)]
    pub(super) fn aggregate_array(
        &mut self,
        ty: &'a Type,
        target: &ConstPlace<'a>,
        list: Node<'a, BracedInitList>,
        next: &mut u32,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(value_addr) = cpp_try!(self.locate_mut(target, location)) else {
            return Ok(false);
        };
        let prefix = self.pool_get(value_addr).flags & kArrayPrefix != 0;
        let mut count = ty.bound;
        if prefix {
            let remaining = if *next < list.elements.len() {
                u64::from(list.elements.len() - *next)
            } else {
                0
            };
            count = count.min(remaining);
            let capacity = ty.bound.min(remaining + 1);
            if capacity > Self::kValueBudget
                || capacity > self.step_limit_.wrapping_sub(self.steps_)
            {
                return Ok(self.fail(
                    location,
                    Message::new(c"constant evaluation exceeds its storage budget"),
                ));
            }
            let Some(elements) =
                self.allocate_array_prefix(ty, target, capacity as usize, location)?
            else {
                return Ok(false);
            };
            self.pool_with_mut(value_addr, |v| {
                v.set_pool_elements(elements, 0);
            });
        }
        let element_ty = ty.element_type().must();
        let size = cpp_try!(self.size_of(element_ty, location));
        let initialize =
            |this: &mut Self, value_addr: TaggedPoolAddr, index: u64, next: &mut u32| {
                if prefix && index >= u64::from(this.pool_get(value_addr).count()) {
                    let element = cpp_try!(this.prefix_skeleton(element_ty, 0));
                    let (elems_addr, _) = this.pool_get(value_addr).pool_elements().must();
                    this.pool_set(elems_addr.offset(index as u32), element);
                    this.pool_with_mut(value_addr, |v| {
                        v.set_count(index.wrapping_add(1) as u32);
                    });
                    if this.steps_ >= this.step_limit_ {
                        return Ok(this.fail(
                            location,
                            Message::new(c"constant evaluation exceeds its storage budget"),
                        ));
                    }
                }
                let mut place = *target;
                place.offset = place.offset.wrapping_add(index.wrapping_mul(size) as i64);
                place.set_type(Some(element_ty));
                this.aggregate_element(element_ty, &place, list, next, location)
            };
        let mut made = 0u64;
        while made < count {
            if !cpp_try!(initialize(self, value_addr, made, next)) {
                return Ok(false);
            }
            made += 1;
            if prefix && *next >= list.elements.len() {
                break;
            }
        }
        if prefix {
            if made < ty.bound && !cpp_try!(self.zero_array_tail(element_ty, 0)) {
                let omitted = made;
                made += 1;
                if !cpp_try!(initialize(self, value_addr, omitted, next)) {
                    return Ok(false);
                }
                self.pool_with_mut(value_addr, |v| {
                    v.set_count(made as u32);
                });
                self.mutable_root(target);
                if !cpp_try!(self.expand_array(value_addr, ty, location)) {
                    return Ok(false);
                }
                while made < ty.bound {
                    let omitted = made;
                    made += 1;
                    if !cpp_try!(initialize(self, value_addr, omitted, next)) {
                        return Ok(false);
                    }
                }
                return Ok(true);
            }
            self.pool_with_mut(value_addr, |v| {
                v.set_count(made as u32);
                v.flags |= kArrayTailZero;
            });
        }
        Ok(true)
    }
}

fn ArraySpan(spans: &[CInitializerArrayChild], index: u64) -> Option<&CInitializerArrayChild> {
    if spans.is_empty() {
        return None;
    }
    let span = spans.partition_point(|entry| entry.limit <= index);
    if span != spans.len() && spans[span].index <= index {
        Some(&spans[span])
    } else {
        None
    }
}

fn MayContainUnion(mut ty: &Type) -> bool {
    while let Some(element) = ty.array_element() {
        ty = element;
    }
    ty.unqualified_type().class_entity().is_some()
}

fn MayChangeVariant(lane: &CInitializerFieldSpans) -> bool {
    if lane.kind() != CInitializerFieldKind::Value {
        return lane.kind() != CInitializerFieldKind::PreserveVariant;
    }
    let first = lane.spans().first().must();
    let plan = first.initializer.get().must();
    MayContainUnion(plan.r#type.get().must())
}

struct UnionEffects {
    preserves: bool,
    changes: bool,
}

fn ArrayUnionEffects(plan: GraphRef<'_, CInitializer>) -> UnionEffects {
    let plan_view = plan.get();
    let mut result = UnionEffects {
        preserves: false,
        changes: !plan_view.children.is_empty()
            || plan_view.projection == CInitializerProjection::Rectangles,
    };
    if let Some(lanes) = CInitializer::field_spans(plan) {
        for lane in lanes {
            if lane.kind() == CInitializerFieldKind::PreserveVariant {
                result.preserves = true;
            } else if !result.changes {
                result.changes = MayChangeVariant(lane);
            }
        }
    }
    result
}

fn ProvesVariantRanges(source: Option<&CArrayConstant>, plan: GraphRef<'_, CInitializer>) -> bool {
    let Some(source) = source else {
        return false;
    };
    if source.same_variants.is_null() {
        return false;
    }
    let proven = source
        .initializer
        .handle()
        .and_then(CInitializer::field_spans)
        .unwrap_or(&[]);
    let mut position = 0;
    let lanes = CInitializer::field_spans(plan).unwrap_or(&[]);
    for lane in lanes {
        if lane.kind() != CInitializerFieldKind::PreserveVariant {
            continue;
        }
        let prior = loop {
            let Some(prior) = proven.get(position) else {
                return false;
            };
            if prior.kind() == CInitializerFieldKind::PreserveVariant
                && prior.owner.ptr() == lane.owner.ptr()
                && prior.offset == lane.offset
                && prior.member.ptr() == lane.member.ptr()
            {
                break prior;
            }
            position += 1;
        };
        for span in lane.spans() {
            let covering = ArraySpan(prior.spans(), span.index);
            if covering.is_none_or(|entry| entry.limit < span.limit) {
                return false;
            }
        }
        position += 1;
    }
    true
}

fn CanKeepPointUpdate(
    plan: GraphRef<'_, CInitializer>,
    mut inherited: bool,
    changes_variant: &mut bool,
) -> bool {
    let plan_view = plan.get();
    if plan_view.projection != CInitializerProjection::None
        || plan_view.has_storage_extent
        || (!plan_view.value.is_null() && !plan_view.children.is_empty())
    {
        return false;
    }
    let ty = plan_view.r#type.get().must();
    if inherited && plan_view.replaces_value() {
        *changes_variant |= MayContainUnion(ty);
        inherited = false;
    }
    if plan_view.children.is_empty() {
        return true;
    }
    let record = ty.unqualified_type().class_entity();
    if inherited && record.is_some_and(|record| record.key.get() == TokenKind::KW_UNION) {
        return false;
    }
    if let Some(children) = plan_view.children.as_right() {
        for child in children {
            if (inherited && ty.kind == TypeKind::Array && child.limit - child.index != 1)
                || !CanKeepPointUpdate(
                    child.initializer.handle().must(),
                    inherited,
                    changes_variant,
                )
            {
                return false;
            }
        }
    } else if let Some(children) = plan_view.children.as_left() {
        for child in children {
            if !CanKeepPointUpdate(
                child.initializer.handle().must(),
                inherited,
                changes_variant,
            ) {
                return false;
            }
        }
    }
    true
}

fn KeepPointUpdates(plan: GraphRef<'_, CInitializer>, changes_variant: &mut bool) -> bool {
    let children = plan.get().array_children();
    let needs_source =
        |child: &CInitializerArrayChild| !child.initializer.get().must().replaces_value();
    if children.is_empty() || !children.iter().any(needs_source) {
        return false;
    }
    for entry in children {
        if (needs_source(entry) && entry.limit - entry.index != 1)
            || !CanKeepPointUpdate(entry.initializer.handle().must(), true, changes_variant)
        {
            return false;
        }
    }
    true
}

fn AssignPatch<'a>(
    arena: MonotonicArena<'a>,
    source: Option<&'a CArrayPatch>,
    value: Option<&'a CArrayPatch>,
    first: u64,
    limit: u64,
    lo: u64,
    hi: u64,
) -> Result<Option<&'a CArrayPatch>, BadAlloc> {
    if lo <= first && limit <= hi {
        return Ok(value);
    }
    let mid = first + (limit - first) / 2;
    let (mut lower, mut upper) = match source {
        Some(node) if node.value.is_null() => (node.lower.get(), node.upper.get()),
        _ => (source, source),
    };
    if lo < mid {
        lower = AssignPatch(arena, lower, value, first, mid, lo, hi)?;
    }
    if hi > mid {
        upper = AssignPatch(arena, upper, value, mid, limit, lo, hi)?;
    }
    let same = match (lower, upper) {
        (Some(l), Some(u)) => ptr::eq(l, u),
        (None, None) => true,
        _ => false,
    };
    if same && lower.is_none_or(|node| !node.value.is_null()) {
        return Ok(lower);
    }
    let node = CArrayPatch::alloc_in(arena, None, lower, upper)?;
    Ok(Some(node.as_ref()))
}

fn PatchedElement(
    mut patch: Option<&CArrayPatch>,
    mut limit: u64,
    index: u64,
) -> Option<&ConstValue> {
    let mut first = 0;
    while let Some(node) = patch {
        if let Some(value) = node.value.get() {
            return Some(value);
        }
        let mid = first + (limit - first) / 2;
        if index < mid {
            patch = node.lower.get();
            limit = mid;
        } else {
            patch = node.upper.get();
            first = mid;
        }
    }
    None
}

#[derive(Clone, Copy)]
struct CArraySpec<'a> {
    initializer: Option<GraphRef<'a, CInitializer>>,
    prefix: Option<&'a ConstValue>,
    patches: Option<&'a CArrayPatch>,
    previous: Option<&'a CArrayConstant>,
    same_variants: Option<&'a CArrayConstant>,
}

impl<'a> CArraySpec<'a> {
    const fn empty() -> Self {
        Self {
            initializer: None,
            prefix: None,
            patches: None,
            previous: None,
            same_variants: None,
        }
    }

    fn from_constant(c: &'a CArrayConstant) -> Self {
        Self {
            initializer: c.initializer.handle(),
            prefix: c.prefix.get(),
            patches: c.patches.get(),
            previous: c.previous.get(),
            same_variants: c.same_variants.get(),
        }
    }

    fn has_layers(self) -> bool {
        self.previous.is_some()
            || self
                .initializer
                .is_some_and(|plan| plan.get().projection != CInitializerProjection::None)
    }

    fn variant_source(self) -> Self {
        self.same_variants.map_or(self, Self::from_constant)
    }

    fn store(
        self,
        arena: MonotonicArena<'a>,
        ty: &'a Type,
    ) -> Result<ConstValueDraft<'a>, BadAlloc> {
        let saved = CArrayConstant::alloc_in(
            arena,
            self.initializer,
            self.prefix,
            self.patches,
            self.previous,
            self.same_variants,
        )?;
        let mut result = ConstValueDraft::zero();
        result.kind = ValueKind::CArrayInitializer;
        result.set_type(Some(ty));
        result.set_c_array(Some(saved.as_ref()));
        Ok(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct ArraySpanEntry<'a> {
    initializer: GraphRef<'a, CInitializer>,
    index: u64,
    limit: u64,
}
impl CppDefault for ArraySpanEntry<'_> {
    fn cpp_default() -> std::mem::MaybeUninit<Self> {
        std::mem::MaybeUninit::uninit()
    }
}

impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    pub(super) fn descend_c_array(
        &mut self,
        array: &ConstValueDraft<'a>,
        offset: i64,
        wanted: &'a Type,
        depth: u32,
    ) -> Result<StorageView<'a>, AnalyzerFailure> {
        let array_ty = array.r#type().must();
        let ty = array_ty.element_type().must();
        let stride = self.size_of(ty, 0)?;
        if offset < 0 || stride == 0 {
            return Ok(StorageView::Missing);
        }
        let index = offset as u64 / stride;
        if index >= array_ty.bound {
            return Ok(StorageView::Missing);
        }
        let c_array = CArraySpec::from_constant(array.c_array().must());
        let selected = self.c_array_element(c_array, array_ty, index, 0)?;
        if !selected.found() {
            return Ok(StorageView::Missing);
        }
        self.descend_view(
            selected,
            ty,
            (offset as u64 % stride) as i64,
            wanted,
            false,
            depth.wrapping_add(1),
        )
    }

    fn c_array_element(
        &mut self,
        array: CArraySpec<'a>,
        ty: &'a Type,
        index: u64,
        location: u32,
    ) -> Result<StorageView<'a>, AnalyzerFailure> {
        if let Some(value) = PatchedElement(array.patches, ty.bound, index) {
            return Ok(StorageView::Published(value));
        }
        let element = ty.element_type().must();
        if let Some(prefix) = array.prefix
            && index < u64::from(prefix.count())
        {
            let elems = prefix.published_elements().must();
            return Ok(StorageView::Published(&elems[index as usize]));
        }
        let Some(plan) = array.initializer else {
            return Ok(StorageView::Zero(element));
        };
        if array.has_layers() {
            return self.c_projected_element(array, ty, index, location, false);
        }
        if let Some(child) = ArraySpan(plan.get().array_children(), index) {
            let mut object = ConstPlace::zero();
            let mut value = StorageView::Missing;
            let saved = self.c_constexpr_initializer_;
            self.c_constexpr_initializer_ = true;
            let child_plan = child.initializer.handle().must();
            let initialized =
                self.new_object(element, &mut object, location, ObjectStorage::Prefix)?
                    && self.c_initialize(child_plan, &object, location, false)?
                    && {
                        value = self.locate_read(&object, location)?;
                        value.found()
                    };
            self.c_constexpr_initializer_ = saved;
            return Ok(if initialized {
                value
            } else {
                StorageView::Missing
            });
        }
        if let Some(literal) = CInitializerString(plan.get().value.node()) {
            let mut scratch = Vec::new();
            let units = ReadStringCodeUnits(literal, &mut scratch, None)?;
            if index < units.size() as u64 {
                let mut kind = IntegralKind::new(0, false, false, false);
                if !IntegralKindOf(element, &mut kind) {
                    return Ok(StorageView::Missing);
                }
                let value = self.arena_.alloc_one(IntegerValue(
                    Some(element.unqualified_type()),
                    ConvertIntegral(units.unit(index as usize), kind),
                ))?;
                return Ok(StorageView::Slot(value));
            }
        }
        Ok(StorageView::Zero(element))
    }

    fn c_projected_element(
        &mut self,
        array: CArraySpec<'a>,
        ty: &'a Type,
        index: u64,
        location: u32,
        check_variants: bool,
    ) -> Result<StorageView<'a>, AnalyzerFailure> {
        let element = ty.element_type().must();
        let mut layers = SmallList::<GraphRef<'a, CInitializer>, 8>::new();
        let mut whole: Option<GraphRef<'a, CInitializer>> = None;
        let mut source = StorageView::Zero(element);
        let mut current = Some(array);
        while let Some(mut spec) = current {
            if check_variants {
                spec = spec.variant_source();
            }
            if let Some(patch) = PatchedElement(spec.patches, ty.bound, index) {
                source = StorageView::Published(patch);
                break;
            }
            if !spec.has_layers() {
                source = self.c_array_element(spec, ty, index, location)?;
                break;
            }
            let plan = spec.initializer.must();
            let child = ArraySpan(plan.get().array_children(), index);
            let projected = plan.get().projection != CInitializerProjection::None;
            if projected {
                layers.push(plan)?;
            }
            if let Some(child) = child {
                let child_plan = child.initializer.handle().must();
                if projected || child_plan.get().replaces_value() {
                    whole = Some(child_plan);
                    break;
                }
                layers.push(child_plan)?;
            }
            current = spec.previous.map(CArraySpec::from_constant);
        }
        if !source.found() || (layers.is_empty() && whole.is_none()) {
            return Ok(source);
        }
        let mut row = ConstPlace::zero();
        if !self.new_object(element, &mut row, location, ObjectStorage::Prefix)? {
            return Ok(StorageView::Missing);
        }
        let Some(value) = self.locate_mut(&row, location)? else {
            return Ok(StorageView::Missing);
        };
        let saved = self.c_constexpr_initializer_;
        self.c_constexpr_initializer_ = true;
        let mut initialize = || -> Result<bool, AnalyzerFailure> {
            if let Some(whole_plan) = whole {
                if !self.c_initialize(whole_plan, &row, location, false)? {
                    return Ok(false);
                }
            } else if !matches!(source, StorageView::Zero(_)) {
                self.copy_into_view(value, source)?;
            } else {
                self.zero_into(value)?;
            }
            while let Some(plan) = layers.pop() {
                let applied = if plan.get().projection == CInitializerProjection::None {
                    self.c_initialize(plan, &row, location, true)?
                } else {
                    self.c_projected_row(plan, &row, index, location)?
                };
                if !applied {
                    return Ok(false);
                }
            }
            let draft = self.pool_get(value);
            self.complete(&draft)
        };
        let initialized = initialize()?;
        self.c_constexpr_initializer_ = saved;
        Ok(if initialized {
            StorageView::Slot(value)
        } else {
            StorageView::Missing
        })
    }

    fn check_c_array_variants(
        &mut self,
        array: CArraySpec<'a>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        #[repr(C)]
        #[derive(Copy, Clone)]
        struct Span {
            first: u64,
            limit: u64,
        }
        impl CppDefault for Span {
            fn cpp_default() -> std::mem::MaybeUninit<Self> {
                std::mem::MaybeUninit::uninit()
            }
        }
        let mut required = SmallList::<Span, 8>::new();
        let mut edges = SmallList::<u64, 16>::new();
        let plan = array.initializer.must();
        let plan_ty = plan.get().r#type.get().must();
        if let Some(fields) = CInitializer::field_spans(plan) {
            for lane in fields {
                if lane.kind() == CInitializerFieldKind::PreserveVariant {
                    for span in lane.spans() {
                        let limit = span.limit;
                        required.push(Span {
                            first: span.index,
                            limit,
                        })?;
                        edges.push(span.index)?;
                        edges.push(limit)?;
                    }
                }
            }
        }
        if required.is_empty() {
            return Ok(true);
        }
        let required = required.as_mut_slice();
        sort(required, |a, b| a.first < b.first);
        let mut first = edges[0];
        let mut limit = first;
        for &edge in &edges[1..] {
            first = first.min(edge);
            limit = limit.max(edge);
        }
        let add_span = |edges: &mut SmallList<u64, 16>, lo: u64, hi: u64| {
            if lo < limit && first < hi {
                edges.push(first.max(lo))?;
                edges.push(limit.min(hi))?;
            }
            Ok::<(), BadAlloc>(())
        };
        let mut version = Some(array);
        while let Some(mut spec) = version {
            spec = spec.variant_source();
            VisitCArrayPatches(spec.patches, 0, plan_ty.bound, &mut |lo, hi, _| {
                add_span(&mut edges, lo, hi)?;
                Ok::<bool, BadAlloc>(true)
            })?;
            if let Some(prefix) = spec.prefix {
                for i in first..=u64::from(prefix.count()).min(limit) {
                    edges.push(i)?;
                }
            }
            if let Some(init) = spec.initializer {
                for child in init.get().array_children() {
                    add_span(&mut edges, child.index, child.limit)?;
                }
                if let Some(lanes) = CInitializer::field_spans(init) {
                    for lane in lanes {
                        if MayChangeVariant(lane) {
                            for span in lane.spans() {
                                add_span(&mut edges, span.index, span.limit)?;
                            }
                        }
                    }
                }
            }
            version = spec.previous.map(CArraySpec::from_constant);
        }
        let edges = edges.as_mut_slice();
        sort(edges, |a, b| a < b);
        let end = unique(edges);
        let owner = self.mutable_owner_;
        let generation = self.mutable_generation_;
        let mut edge = 0;
        for span in required {
            while edge != end && edges[edge] < span.first {
                edge += 1;
            }
            while edge != end && edges[edge] < span.limit {
                let frame = self.region();
                let i = edges[edge];
                edge += 1;
                let value = self.c_projected_element(array, plan_ty, i, location, true)?;
                self.mutable_owner_ = owner;
                self.mutable_generation_ = generation;
                if !value.found() || !self.release(&frame)? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn c_projected_row(
        &mut self,
        plan: GraphRef<'a, CInitializer>,
        row: &ConstPlace<'a>,
        index: u64,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        if plan.get().projection == CInitializerProjection::Rectangles {
            let mut cells = SmallList::<ArraySpanEntry<'a>, 8>::new();
            if let Some(rectangles) = CInitializer::rectangles(plan) {
                for region in rectangles {
                    if region.row <= index && index < region.row_limit {
                        cells.push(ArraySpanEntry {
                            initializer: region.initializer.handle().must(),
                            index: region.column,
                            limit: region.column_limit,
                        })?;
                    }
                }
            }
            if cells.is_empty() {
                return Ok(true);
            }
            let Some(value) = self.locate_mut(row, location)? else {
                return Ok(false);
            };
            let row_ty = row.r#type().must();
            return self.patch_c_array_entries(
                value,
                row_ty,
                cells.as_slice().iter().copied(),
                location,
            );
        }
        if let Some(lanes) = CInitializer::field_spans(plan) {
            for lane in lanes {
                let Some(span) = ArraySpan(lane.spans(), index) else {
                    continue;
                };
                let mut field = *row;
                field.offset = field.offset.wrapping_add(lane.offset as i64);
                if lane.kind() != CInitializerFieldKind::Value {
                    if !self.c_select_variant_at(lane, field, location)? {
                        return Ok(false);
                    }
                    continue;
                }
                let span_init = span.initializer.handle().must();
                field.set_type(if lane.member.is_null() {
                    span_init.get().r#type.get()
                } else {
                    lane.owner.get()
                });
                if let Some(member) = lane.member.get() {
                    let member_var = member.variable.handle().must().cast::<VariableEntity>();
                    let base = field;
                    if !self.member_slot(&base, member_var, &mut field, location)? {
                        return Ok(false);
                    }
                }
                if !self.c_initialize(span_init, &field, location, false)? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    #[inline(never)]
    pub(super) fn prepare_c_array(
        &mut self,
        plan: GraphRef<'a, CInitializer>,
        target: &ConstPlace<'a>,
        location: u32,
        inherited: bool,
    ) -> Result<CArrayInitialization, AnalyzerFailure> {
        let plan_view = plan.get();
        let plan_ty = plan_view.r#type.get().must();
        let inherited = inherited && plan_view.value.is_null();
        let ordinary = plan_view.projection == CInitializerProjection::None;
        let projected = !ordinary
            && self.c_constexpr_initializer_
            && plan_view.value.is_null()
            && self.leaves(plan_ty, 0)?
                > Self::kArrayExpansionBytes / size_of::<ConstValue>() as u64;
        let sparse = |this: &mut Self| -> Result<bool, AnalyzerFailure> {
            if !this.c_constexpr_initializer_ || !ordinary || plan_view.children.is_empty() {
                return Ok(false);
            }
            let count = this.leaves(plan_ty, 0)?;
            Ok(
                count > Self::kArrayExpansionBytes / size_of::<ConstValue>() as u64
                    || count >= 32 + u64::from(plan_view.children.len()) * 4,
            )
        };
        let save_plan = !inherited
            && sparse(self)?
            && (plan_view.value.is_null() || CInitializerString(plan_view.value.node()).is_some());
        if !inherited && !save_plan && !projected && plan_view.value.is_null() {
            return Ok(CArrayInitialization::InPlace);
        }
        let Some(storage) = self.locate_mut(target, location)? else {
            return Ok(CArrayInitialization::Failed);
        };
        let storage_draft = self.pool_get(storage);
        let retained = storage_draft.kind == ValueKind::CArrayInitializer;
        if projected {
            let mut previous: Option<&'a CArrayConstant> = None;
            if inherited {
                if retained {
                    previous = storage_draft.c_array();
                } else if storage_draft.kind == ValueKind::Array && self.complete(&storage_draft)? {
                    let prefix = if storage_draft.count() == 0 {
                        None
                    } else {
                        let published = self.publish(&storage_draft, location)?;
                        if published.is_none() {
                            return Ok(CArrayInitialization::Failed);
                        }
                        published
                    };
                    let saved = CArrayConstant::alloc_in(
                        self.analyzer_.arena_,
                        None,
                        prefix,
                        None,
                        None,
                        None,
                    )?;
                    previous = Some(saved.as_ref());
                } else {
                    return Ok(CArrayInitialization::InPlace);
                }
            }
            let mut next = CArraySpec {
                initializer: Some(plan),
                prefix: None,
                patches: None,
                previous,
                same_variants: None,
            };
            let effects = ArrayUnionEffects(plan);
            if effects.preserves
                && (effects.changes || !ProvesVariantRanges(previous, plan))
                && !self.check_c_array_variants(next, location)?
            {
                return Ok(CArrayInitialization::Failed);
            }
            if let Some(previous) = previous
                && !effects.changes
            {
                next.same_variants = Some(previous.variant_source());
            }
            let stored = next.store(self.analyzer_.arena_, plan_ty)?;
            self.pool_set(storage, stored);
            return Ok(CArrayInitialization::Stored);
        }
        if !inherited {
            if save_plan {
                let stored = CArraySpec {
                    initializer: Some(plan),
                    prefix: None,
                    patches: None,
                    previous: None,
                    same_variants: None,
                }
                .store(self.analyzer_.arena_, plan_ty)?;
                self.pool_set(storage, stored);
                return Ok(CArrayInitialization::Stored);
            }
            if retained && !plan_view.value.is_null() {
                self.pool_set(storage, Self::array_prefix(plan_ty));
            }
            return Ok(CArrayInitialization::InPlace);
        }
        let mut changes_variant = false;
        if ordinary
            && retained
            && self.c_constexpr_initializer_
            && storage_draft.c_array().must().has_layers()
            && KeepPointUpdates(plan, &mut changes_variant)
        {
            let source = storage_draft.c_array().must();
            let variant_source = if changes_variant {
                None
            } else {
                Some(source.variant_source())
            };
            let stored = CArraySpec {
                initializer: Some(plan),
                prefix: None,
                patches: None,
                previous: Some(source),
                same_variants: variant_source,
            }
            .store(self.analyzer_.arena_, plan_ty)?;
            self.pool_set(storage, stored);
            return Ok(CArrayInitialization::Stored);
        }
        if ordinary
            && (retained
                || (storage_draft.kind == ValueKind::Array
                    && storage_draft.flags & kArrayTailZero != 0
                    && sparse(self)?))
        {
            let entries = plan_view.array_children().iter().map(|c| ArraySpanEntry {
                initializer: c.initializer.handle().must(),
                index: c.index,
                limit: c.limit,
            });
            return Ok(
                if self.patch_c_array_entries(storage, plan_ty, entries, location)? {
                    CArrayInitialization::Stored
                } else {
                    CArrayInitialization::Failed
                },
            );
        }
        Ok(CArrayInitialization::InPlace)
    }

    pub(super) fn expand_c_array(
        &mut self,
        array_addr: TaggedPoolAddr,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let original = self.pool_get(array_addr);
        let ty = original.r#type().must();
        let c_array = CArraySpec::from_constant(original.c_array().must());
        let mut dense = Self::array_prefix(ty);
        dense.flags |= kArrayTailZero;
        if !self.expand_array_draft(&mut dense, ty, location)? {
            return Ok(false);
        }
        let (dense_elems, dense_count) = dense.pool_elements().unwrap_or((TaggedPoolAddr::NULL, 0));
        let owner = self.mutable_owner_;
        let generation = self.mutable_generation_;
        for i in 0..dense_count {
            let frame = self.region();
            let prior = self.c_array_element(c_array, ty, u64::from(i), location)?;
            self.mutable_owner_ = owner;
            self.mutable_generation_ = generation;
            if !prior.found() {
                return Ok(false);
            }
            if !matches!(prior, StorageView::Zero(_)) {
                self.copy_into_view(dense_elems.offset(i), prior)?;
            }
            if !self.release(&frame)? {
                return Ok(false);
            }
        }
        self.pool_set(array_addr, dense);
        Ok(true)
    }

    fn patch_c_array_entries(
        &mut self,
        array_addr: TaggedPoolAddr,
        ty: &'a Type,
        children: impl Iterator<Item = ArraySpanEntry<'a>>,
        location: u32,
    ) -> Result<bool, AnalyzerFailure> {
        let array_draft = self.pool_get(array_addr);
        let mut updated = CArraySpec::empty();
        if array_draft.kind == ValueKind::CArrayInitializer {
            updated = CArraySpec::from_constant(array_draft.c_array().must());
        } else if array_draft.count() != 0 {
            let published = self.publish(&array_draft, location)?;
            if published.is_none() {
                return Ok(false);
            }
            updated.prefix = published;
        }
        updated.same_variants = None;
        let arena = self.analyzer_.arena_;
        let mut repeated = PointerMap::new();
        let mut values: Vec<&'a CArrayPatch> = Vec::new();
        for child in children {
            let child_plan = child.initializer;
            let prior = if child_plan.get().repeat_value {
                repeated.find(child_plan.as_ptr().cast())
            } else {
                PointerMap::kMissing
            };
            let patch = if prior == PointerMap::kMissing {
                let Some(value) = self.evaluate_c_array_patch(updated, child, ty, location)? else {
                    return Ok(false);
                };
                let leaf = CArrayPatch::alloc_in(arena, Some(value), None, None)?.as_ref();
                if child_plan.get().repeat_value {
                    repeated.set(child_plan.as_ptr().cast(), values.len() as u32)?;
                    vector::push(&mut values, leaf)?;
                }
                leaf
            } else {
                values[prior as usize]
            };
            updated.patches = AssignPatch(
                arena,
                updated.patches,
                Some(patch),
                0,
                ty.bound,
                child.index,
                child.limit,
            )?;
        }
        let stored = updated.store(arena, ty)?;
        self.pool_set(array_addr, stored);
        Ok(true)
    }

    fn evaluate_c_array_patch(
        &mut self,
        source: CArraySpec<'a>,
        child: ArraySpanEntry<'a>,
        ty: &'a Type,
        location: u32,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let frame = self.region();
        let mut object = ConstPlace::zero();
        if !self.new_object(
            ty.element_type().must(),
            &mut object,
            location,
            ObjectStorage::Prefix,
        )? {
            return Ok(None);
        }
        let Some(value) = self.locate_mut(&object, location)? else {
            return Ok(None);
        };
        let plan = child.initializer;
        let inherited = !plan.get().starts_value.get() && plan.get().value.is_null();
        if inherited {
            let base = self.c_array_element(source, ty, child.index, location)?;
            if !base.found() {
                return Ok(None);
            }
            self.mutable_root(&object);
            if !matches!(base, StorageView::Zero(_)) {
                self.copy_into_view(value, base)?;
            } else {
                self.zero_into(value)?;
            }
        }
        if !self.c_initialize(plan, &object, location, inherited)? {
            return Ok(None);
        }
        let final_draft = self.pool_get(value);
        if !self.complete(&final_draft)? {
            return Ok(None);
        }
        let result = self.publish(&final_draft, location)?;
        Ok(if self.release(&frame)? { result } else { None })
    }
}
