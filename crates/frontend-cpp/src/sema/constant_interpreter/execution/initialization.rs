use super::*;
impl<'e, 'a> ConstantInterpreter<'e, 'a> {
    #[inline(never)]
    pub(in super::super) fn advance(
        &mut self,
        pointer: &mut ConstValueDraft<'a>,
        count: i64,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        if pointer.root == RootKind::Null {
            return Ok(
                count == 0 || self.fail(location, Message::new(c"arithmetic on a null pointer"))
            );
        }
        let pointer_ty = pointer.r#type().must();
        if pointer_ty.kind != TypeKind::Pointer {
            return Ok(self.fail(
                location,
                Message::new(c"arithmetic on a pointer that designates no object"),
            ));
        }
        let element = pointer_ty.element_type().must();
        let function_bytes = element.kind == TypeKind::Function
            && self.c_static_initializer_
            && self.analyzer_.c_source();
        if pointer.root == RootKind::Function && !function_bytes {
            return Ok(self.fail(
                location,
                Message::new(c"arithmetic on a pointer that designates no object"),
            ));
        }
        let byte_stride = function_bytes || (self.analyzer_.c_source() && IsVoid(element));
        let size = if byte_stride {
            1
        } else {
            self.size_of(element, location)? as i64
        };
        if count == 0 {
            return Ok(true);
        }
        if size == 0 {
            return Ok(self.fail(
                location,
                Message::new(c"arithmetic on a pointer to an incomplete type"),
            ));
        }
        if self.c_static_initializer_ {
            let mut bits = (pointer.address_offset() as u64)
                .wrapping_add((count as u64).wrapping_mul(size as u64));
            if pointer.root == RootKind::AbsoluteAddress {
                if self.analyzer_.types_.layout().pointer_bytes == 4 {
                    bits = u64::from(bits as u32);
                }
                if bits == 0 {
                    pointer.root = RootKind::Null;
                }
            }
            pointer.set_address_offset(bits as i64);
            return Ok(true);
        }
        let place = PlaceOf(pointer, Some(element));
        let mut first = 0;
        let mut bound = 0;
        if !cpp_try!(self.array_of(&place, size, &mut first, &mut bound, location)) {
            return Ok(false);
        }
        let moved = (place.offset - first) / size + count;
        if moved < 0 || moved > bound {
            return Ok(self.fail(
                location,
                Message::new(c"pointer arithmetic beyond the array's bounds"),
            ));
        }
        pointer.set_address_offset(first + moved * size);
        pointer.flags = if moved == bound {
            pointer.flags | kPastEnd
        } else {
            pointer.flags & !kPastEnd
        };
        Ok(true)
    }
    pub(super) fn copy_draft_to_pool(
        &mut self,
        source: &ConstValueDraft<'a>,
        dest_mutable: bool,
    ) -> std::result::Result<ConstValueDraft<'a>, BadAlloc> {
        let mut target = *source;
        if source.flags & kSharedElements != 0 {
            return Ok(target);
        }
        if source.kind != ValueKind::Array && source.kind != ValueKind::Class {
            return Ok(target);
        }
        let count = source.count() as usize;
        let dest_elems = if dest_mutable {
            self.class_storage()?
                .mutable_arena
                .alloc_slice_fill(count, ConstValueDraft::zero())?
        } else {
            self.arena_
                .alloc_slice_fill(count, ConstValueDraft::zero())?
        };
        for i in 0..count {
            let child = self.element_draft(source, i);
            let copied = self.copy_draft_to_pool(&child, dest_mutable)?;
            self.pool_set(dest_elems.offset(i as u32), copied);
        }
        target.set_pool_elements(dest_elems, source.count());
        Ok(target)
    }
    pub(super) fn copy_draft_to_arena(
        &self,
        source: &ConstValueDraft<'a>,
        arena: MonotonicArena<'a>,
        shared: &mut PointerMap,
        payloads: &mut Vec<&'a [ConstValue]>,
        rebase: Option<(u32, u32, SelfSlot<'a, ConstValue>)>,
    ) -> std::result::Result<ConstValueDraft<'a>, BadAlloc> {
        let mut target = *source;
        if let Some((source_object, source_generation, self_slot)) = rebase
            && target.kind == ValueKind::Pointer
            && target.root == RootKind::Object
            && target.count() == source_object
            && target.extra() == source_generation
        {
            target.root = RootKind::Temporary;
            target.set_address_self_slot(self_slot);
            target.set_count_extra(0, 0);
        }
        if source.kind != ValueKind::Array && source.kind != ValueKind::Class {
            return Ok(target);
        }
        if source.flags & kSharedElements != 0
            && let Some(key) = shared_elements_key(source)
        {
            let known = shared.find_bits(key);
            if known != PointerMap::kMissing {
                target.set_published_elements(payloads[known as usize]);
                return Ok(target);
            }
        }
        let child_rebase = if source.flags & kSharedElements != 0 {
            None
        } else {
            rebase
        };
        let count = source.count() as usize;
        let slice = arena.try_alloc_erased_slice_with(count, |i| {
            let child = self.element_draft(source, i);
            self.copy_draft_to_arena(&child, arena, shared, payloads, child_rebase)
        })?;
        if source.flags & kSharedElements != 0
            && let Some(key) = shared_elements_key(source)
        {
            shared.set_bits(key, payloads.len() as u32)?;
            vector::push(payloads, slice)?;
        }
        target.set_published_elements(slice);
        Ok(target)
    }
    pub(super) fn copy_for_destruction(
        &self,
        source: &ConstValueDraft<'a>,
        dest: &mut ConstantInterpreter<'e, 'a>,
        shared: &mut PointerMap,
        payloads: &mut Vec<TaggedPoolAddr>,
    ) -> std::result::Result<ConstValueDraft<'a>, BadAlloc> {
        let mut target = *source;
        if source.kind != ValueKind::Array && source.kind != ValueKind::Class {
            return Ok(target);
        }
        if source.flags & kSharedElements != 0 {
            if source.published_elements().is_some() {
                return Ok(target);
            }
            if let Some((src_addr, count)) = source.pool_elements() {
                let key = pool_addr_key(src_addr);
                let known = shared.find_bits(key);
                if known != PointerMap::kMissing {
                    target.set_pool_elements(payloads[known as usize], count);
                    return Ok(target);
                }
                let dest_elems = dest
                    .class_storage()?
                    .immutable_arena
                    .alloc_slice_fill(count as usize, ConstValueDraft::zero())?;
                shared.set_bits(key, payloads.len() as u32)?;
                vector::push(payloads, dest_elems)?;
                for i in 0..count as usize {
                    let child = self.element_draft(source, i);
                    let copied = self.copy_for_destruction(&child, dest, shared, payloads)?;
                    *dest
                        .storage_
                        .get_mut()
                        .must()
                        .immutable_arena
                        .get_mut(dest_elems.offset(i as u32)) = copied;
                }
                target.set_pool_elements(dest_elems, count);
                return Ok(target);
            }
        }
        let count = source.count() as usize;
        let dest_elems = dest
            .arena_
            .alloc_slice_fill(count, ConstValueDraft::zero())?;
        for i in 0..count {
            let child = self.element_draft(source, i);
            let copied = self.copy_for_destruction(&child, dest, shared, payloads)?;
            dest.pool_set(dest_elems.offset(i as u32), copied);
        }
        target.set_pool_elements(dest_elems, source.count());
        Ok(target)
    }
    pub(crate) fn zero_scalar_draft(
        &mut self,
        target: &mut ConstValueDraft<'a>,
    ) -> std::result::Result<(), AnalyzerFailure> {
        let Some(ty) = target.r#type() else {
            return Ok(());
        };
        if ty.is_reference() {
            return Ok(());
        }
        if IsComplex(ty) {
            let mut zero = ConstValueDraft::zero();
            zero.set_type(Some(
                ty.unqualified_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
            ));
            cpp_try!(self.zero_scalar_draft(&mut zero));
            cpp_try!(self.complex_value(ty, &zero, &zero, target));
        } else if LaneVector(Some(ty)) {
            let mut zero = ConstValueDraft::zero();
            zero.set_type(Some(
                ty.unqualified_type()
                    .element_type()
                    .must()
                    .unqualified_type(),
            ));
            cpp_try!(self.zero_scalar_draft(&mut zero));
            cpp_try!(self.vector_value(ty, &[], Some(&zero), target));
        } else if IsFloating(ty) {
            *target = cpp_try!(FloatingValue(ty, LongDouble::from_words(0, 0)));
        } else if ty.kind == TypeKind::MemberPointer {
            *target = NullMemberPointer(Some(ty));
        } else if ty.kind == TypeKind::Pointer
            || (ty.kind == TypeKind::Fundamental && ty.fundamental == FundamentalType::NullptrT)
        {
            *target = ConstValueDraft::zero();
            target.kind = ValueKind::Pointer;
            target.root = RootKind::Null;
            target.set_type(Some(ty));
        } else {
            *target = IntegerValue(Some(ty), 0);
        }
        target.flags = kValueZeroed;
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn zero_into(
        &mut self,
        target: TaggedPoolAddr,
    ) -> std::result::Result<(), AnalyzerFailure> {
        let value = self.pool_get(target);
        if value.flags & kSharedElements != 0 || value.kind == ValueKind::CArrayInitializer {
            let ty = value.r#type().must();
            let built = cpp_try!(self.prefix_value(ty, 0, true));
            self.pool_set(target, built);
            return Ok(());
        }
        if value.kind == ValueKind::Array {
            if value.flags & kArrayPrefix != 0 {
                self.pool_with_mut(target, |v| {
                    v.flags |= kArrayTailZero;
                });
            }
            let (elems, count) = value.pool_elements().unwrap_or((TaggedPoolAddr::NULL, 0));
            for i in 0..count {
                cpp_try!(self.zero_into(elems.offset(i)));
            }
            return Ok(());
        }
        if value.kind == ValueKind::Class {
            let cls = value
                .r#type()
                .and_then(|ty| ty.unqualified_type().class_entity());
            let (elems, count) = value.pool_elements().unwrap_or((TaggedPoolAddr::NULL, 0));
            if let Some(cls) = cls
                && cls.key.get() == TokenKind::KW_UNION
            {
                if let Some(member) = Self::first_zero_member_record(cls) {
                    self.pool_with_mut(target, |v| {
                        v.set_extra(member.ordinal.get().wrapping_add(1));
                    });
                    cpp_try!(self.zero_into(
                        elems.offset(cls.base_count.get().wrapping_add(member.ordinal.get()))
                    ));
                }
                return Ok(());
            }
            for i in 0..count {
                cpp_try!(self.zero_into(elems.offset(i)));
            }
            return Ok(());
        }
        let mut scalar = value;
        cpp_try!(self.zero_scalar_draft(&mut scalar));
        self.pool_set(target, scalar);
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn complete(
        &mut self,
        value: &ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if value.flags & kSharedElements == 0 {
            return self.complete_elements(value);
        }
        let Some(key) = shared_elements_key(value) else {
            return self.complete_elements(value);
        };
        let known = cpp_try!(self.class_storage()).complete.find_bits(key);
        if known != PointerMap::kMissing {
            return Ok(known != 0);
        }
        let result = cpp_try!(self.complete_elements(value));
        cpp_try!(
            cpp_try!(self.class_storage())
                .complete
                .set_bits(key, u32::from(result))
        );
        Ok(result)
    }
    pub(in super::super) fn complete_elements(
        &mut self,
        value: &ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        if value.kind == ValueKind::Indeterminate || value.kind == ValueKind::OutsideLifetime {
            return Ok(false);
        }
        if value.kind != ValueKind::Array && value.kind != ValueKind::Class {
            return Ok(true);
        }
        let ty = value.r#type().must();
        if value.kind == ValueKind::Array
            && value.flags & kArrayPrefix != 0
            && u64::from(value.count()) < ty.bound
            && value.flags & kArrayTailZero == 0
        {
            return Ok(false);
        }
        let cls = if value.kind == ValueKind::Class {
            ty.unqualified_type().class_entity()
        } else {
            None
        };
        if let Some(cls) = cls {
            let is_union = cls.key.get() == TokenKind::KW_UNION;
            let mut index = 0u32;
            let mut base = cls.bases.get();
            while let Some(current) = base {
                let child = self.element_draft(value, index as usize);
                if !cpp_try!(self.complete(&child)) {
                    return Ok(false);
                }
                base = current.next.get();
                index = index.wrapping_add(1);
            }
            let mut member = cls.members.get();
            while let Some(current) = member {
                let variable = current.variable.get().must();
                if (!variable.name.is_null() || !current.bit_field.get())
                    && (!is_union || value.extra() == current.ordinal.get().wrapping_add(1))
                {
                    let child = self
                        .element_draft(value, index.wrapping_add(current.ordinal.get()) as usize);
                    if !cpp_try!(self.complete(&child)) {
                        return Ok(false);
                    }
                }
                member = current.next.get();
            }
            return Ok(!is_union || value.extra() != 0 || cls.members.is_null());
        }
        for i in 0..value.count() as usize {
            let child = self.element_draft(value, i);
            if !cpp_try!(self.complete(&child)) {
                return Ok(false);
            }
        }
        Ok(true)
    }
    pub(in super::super) fn immediate_value(
        &mut self,
        source: &'a ConstValue,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<(), BadAlloc> {
        let draft = source.to_draft();
        *out = self.copy_draft_to_pool(&draft, false)?;
        Ok(())
    }
    pub(in super::super) fn publishable(&self, value: &ConstValueDraft<'a>) -> bool {
        if value.kind == ValueKind::OutsideLifetime {
            return false;
        }
        if value.flags & kSharedElements != 0 {
            return true;
        }
        if value.kind == ValueKind::Pointer {
            if value.root == RootKind::Object
                || value.root == RootKind::Parameter
                || value.root == RootKind::Unknown
                || value.root == RootKind::Allocation
            {
                return false;
            }
            if value.root == RootKind::Function {
                return !value
                    .address_entity()
                    .as_entity()
                    .must()
                    .cast::<FunctionEntity>()
                    .is_consteval()
                    .get();
            }
            if value.root == RootKind::Variable {
                let Some(entity) = value.address_entity().as_entity() else {
                    return false;
                };
                let variable = entity.cast::<VariableEntity>().get();
                return StaticStorage(variable) && !variable.is_thread_local().get();
            }
            if value.root == RootKind::CompoundLiteral {
                return value
                    .address_entity()
                    .as_expr()
                    .must()
                    .cast::<FunctionalCastExpr>()
                    .compound_static
                    .get();
            }
            return true;
        }
        if value.kind == ValueKind::MemberPointer
            && let Some(entity) = value.address_entity().as_entity()
            && value
                .r#type()
                .must()
                .unqualified_type()
                .element_type()
                .must()
                .kind
                == TypeKind::Function
        {
            return !entity.cast::<FunctionEntity>().is_consteval().get();
        }
        if value.kind != ValueKind::Array && value.kind != ValueKind::Class {
            return true;
        }
        for i in 0..value.count() as usize {
            let child = self.element_draft(value, i);
            if !self.publishable(&child) {
                return false;
            }
        }
        true
    }
    #[inline(never)]
    pub(crate) fn publish(
        &mut self,
        value: &ConstValueDraft<'a>,
        location: u32,
    ) -> std::result::Result<Option<&'a ConstValue>, AnalyzerFailure> {
        if !cpp_try!(self.end_full_expression(0)) || !self.finish_allocations(location) {
            return Ok(None);
        }
        if !self.publishable(value) {
            self.fail(
                location,
                Message::new(c"a constant designates an object without static storage duration"),
            );
            return Ok(None);
        }
        let arena = self.analyzer_.arena_;
        let mut shared = PointerMap::new();
        let mut payloads: Vec<&'a [ConstValue]> = Vec::new();
        let copy = cpp_try!(
            arena.try_alloc_erased_with_self::<ConstValueDraft<'a>, BadAlloc>(|_self_slot| {
                self.copy_draft_to_arena(value, arena, &mut shared, &mut payloads, None)
            },)
        );
        Ok(Some(copy.as_ref()))
    }
    pub(super) fn finish_allocations(&mut self, location: u32) -> bool {
        match self.storage_.get() {
            None => true,
            Some(storage) => {
                storage.live_allocations == 0
                    || self.fail(
                        location,
                        Message::new(c"constant evaluation did not deallocate allocated storage"),
                    )
            }
        }
    }
    pub(crate) fn evaluate_initializer(
        &mut self,
        expr: impl Into<Option<Node<'a, Expr>>>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let Some(expr) = expr.into() else {
            return Ok(None);
        };
        let mut value = ConstValueDraft::zero();
        if cpp_try!(self.evaluate_impl(expr, true, &mut value)) && !self.incomplete_class_ {
            self.publish(&value, expr.location)
        } else {
            Ok(None)
        }
    }
    pub(in super::super) fn static_variable_place(&self, place: &ConstPlace<'a>) -> bool {
        self.is_constructing_place(place)
            && self
                .constructing_
                .is_some_and(|c| StaticStorage(c) && !c.is_thread_local().get())
    }
    #[inline(never)]
    pub(in super::super) fn extend_temporary(
        &mut self,
        place: &mut ConstPlace<'a>,
        location: u32,
    ) -> std::result::Result<bool, AnalyzerFailure> {
        if place.object as usize >= self.objects_.len()
            || self.objects_.at(place.object as usize).generation != place.generation
        {
            return Ok(self.fail(
                location,
                Message::new(c"a reference bound to an object whose lifetime has ended"),
            ));
        }
        let temporary = self.pool_get(self.objects_.at(place.object as usize).value);
        if !cpp_try!(self.complete(&temporary)) {
            return Ok(self.fail(
                location,
                Message::new(c"a temporary bound to a reference leaves a subobject uninitialized"),
            ));
        }
        let arena = self.analyzer_.arena_;
        let mut shared = PointerMap::new();
        let mut payloads: Vec<&'a [ConstValue]> = Vec::new();
        let source_object = place.object;
        let source_generation = place.generation;
        let published = cpp_try!(
            arena.try_alloc_erased_with_self::<ConstValueDraft<'a>, BadAlloc>(|self_slot| {
                self.copy_draft_to_arena(
                    &temporary,
                    arena,
                    &mut shared,
                    &mut payloads,
                    Some((source_object, source_generation, self_slot)),
                )
            },)
        )
        .as_ref();
        let published_draft = published.to_draft();
        if !self.publishable(&published_draft) {
            return Ok(self.fail(
                location,
                Message::new(
                    c"a constant designates another object without static storage duration",
                ),
            ));
        }
        self.forget_temporary(place);
        place.root = RootKind::Temporary;
        place.set_entity(ConstEntityRef::Temp(published));
        place.object = 0;
        place.generation = 0;
        Ok(true)
    }
    #[inline(always)]
    pub(crate) fn evaluate_c_compound_initializer(
        &mut self,
        list: impl Into<Option<Node<'a, BracedInitList>>>,
    ) -> std::result::Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let Some(list) = list.into() else {
            return Ok(None);
        };
        self.evaluate_c_compound_initializer_impl(list)
    }
    #[inline(never)]
    pub(super) fn evaluate_c_compound_initializer_impl(
        &mut self,
        list: Node<'a, BracedInitList>,
    ) -> std::result::Result<Option<&'a ConstValue>, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        self.analyzer_
            .graph_
            .constant_evaluations
            .update(|mut counter| *counter.pre_increment());
        self.c_constant_expression_ = true;
        self.c_constexpr_initializer_ = true;
        let ty = list.get().base_.facts.get().must().r#type.get().must();
        let location = list.base_.location;
        let mut value = ConstValueDraft::zero();
        if ty.kind == TypeKind::Array || ty.unqualified_type().class_entity().is_some() {
            let view = InitializerView::Braced(list, location);
            let mut object = ConstPlace::zero();
            if !self.new_object(ty, &mut object, location, ObjectStorage::Prefix)?
                || !self.construct(ty, &object, Some(view), None, location)?
            {
                return Ok(None);
            }
            let storage = self.locate_read(&object, location)?;
            if !storage.found() {
                return Ok(None);
            }
            value = self.storage_view_draft(storage);
        } else if !self.rvalue(list.upcast(), &mut value)? {
            return Ok(None);
        }
        if self.complete(&value)? && !self.incomplete_class_ {
            self.publish(&value, location)
        } else {
            Ok(None)
        }
    }
    #[inline(never)]
    pub(in super::super) fn member_pointer_object(
        &mut self,
        e: Node<'a, BinaryExpr>,
        pointer: &mut ConstValueDraft<'a>,
        out: &mut ConstPlace<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let loc = e.base_.location;
        let left = e.get().left.get().must();
        let right = e.get().right.get().must();
        let mut object = ConstPlace::zero();
        if e.op == TokenKind::OP_ARROWSTAR {
            let mut address = ConstValueDraft::zero();
            if !cpp_try!(self.operand(left, &mut address)) {
                return Ok(false);
            }
            if address.kind != ValueKind::Pointer || address.root == RootKind::Null {
                return Ok(self.fail(loc, Message::new(c"->* through a null pointer")));
            }
            object = PlaceOf(&address, address.r#type().and_then(Type::element_type));
        } else if !cpp_try!(self.object_place(left, &mut object)) {
            return Ok(false);
        }
        if !cpp_try!(self.operand(right, pointer)) {
            return Ok(false);
        }
        let Some(member_entity) = pointer.address_entity().as_entity() else {
            return Ok(self.fail(
                loc,
                Message::new(c"a null pointer to member applied to an object"),
            ));
        };
        if pointer.kind != ValueKind::MemberPointer {
            return Ok(self.fail(
                loc,
                Message::new(c"a null pointer to member applied to an object"),
            ));
        }
        let cls = pointer
            .r#type()
            .must()
            .owner_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
        if object
            .r#type()
            .must()
            .unqualified_type()
            .class_entity()
            .is_none_or(|c| !ptr::eq(c, cls))
            && !cpp_try!(self.adjust_to_base(&mut object, cls, loc))
        {
            return Ok(false);
        }
        let home = MemberClassOf(member_entity.get());
        if pointer.address_offset() != 0 || home.is_none_or(|h| !ptr::eq(h, cls)) {
            let home = home.must();
            object.offset = object.offset.wrapping_add(pointer.address_offset());
            let qualified = cpp_try!(
                self.analyzer_
                    .types_
                    .qualified(home.base.r#type.get().must(), object.r#type().must().cv,)
            );
            object.set_type(Some(qualified));
            let Some(root) = cpp_try!(self.root_type(&object, loc)) else {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a pointer to member of a class the object does not contain"),
                ));
            };
            if !cpp_try!(self.holds(root, object.offset, home.base.r#type.get().must(), 0,)) {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a pointer to member of a class the object does not contain"),
                ));
            }
        }
        *out = object;
        Ok(true)
    }
    #[inline(never)]
    pub(crate) fn evaluate_immediate_construction(
        &mut self,
        r#type: &'a Type,
        default_init: Option<&'a Initializer>,
        mem_init: Option<&'a MemInitializer>,
        constructor: Option<&'a FunctionEntity>,
        location: u32,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        self.analyzer_
            .graph_
            .constant_evaluations
            .update(|mut counter| *counter.pre_increment());
        let init = if let Some(written) = mem_init {
            Some(InitializerView::MemInitializer(written))
        } else {
            default_init.map(InitializerView::Initializer)
        };
        let mut object = ConstPlace::zero();
        let mut value = ConstValueDraft::zero();
        if !cpp_try!(self.new_object(r#type, &mut object, location, ObjectStorage::Tracked))
            || !cpp_try!(self.construct(r#type, &object, init, constructor, location))
            || !cpp_try!(self.end_full_expression(0))
            || !cpp_try!(self.read(&object, &mut value, location))
            || !cpp_try!(self.complete(&value))
        {
            return Ok(None);
        }
        if !self.incomplete_class_ {
            self.publish(&value, location)
        } else {
            Ok(None)
        }
    }
    #[inline(never)]
    pub(crate) fn evaluate_immediate_conversion(
        &mut self,
        expr: Node<'a, Expr>,
        conversion: &ConversionDraft<'a>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        self.analyzer_
            .graph_
            .constant_evaluations
            .update(|mut counter| *counter.pre_increment());
        let function = conversion.constructor.must().as_ref();
        let returned = if function.constructor.get() {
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
                .must()
        } else {
            function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must()
        };
        let mut result = ConstEvalResult::zero();
        let mut object = ConstPlace::zero();
        let is_class =
            !returned.is_reference() && returned.unqualified_type().class_entity().is_some();
        if is_class {
            if !cpp_try!(self.new_object(
                returned,
                &mut object,
                expr.location,
                ObjectStorage::Tracked,
            )) {
                return Ok(None);
            }
            result.target = Some(object);
        }
        let mut value = ConstValueDraft::zero();
        if function.constructor.get() {
            let argument = Argument {
                expr: Some(expr),
                conversion: conversion.argument,
                bound: false,
                place: ConstPlace::zero(),
                valued: false,
                value: ConstValueDraft::zero(),
            };
            if !cpp_try!(self.run_constructor(function, &object, &[argument], expr.location,)) {
                return Ok(None);
            }
        } else if !cpp_try!(self.conversion_call(
            expr,
            expr.get().facts.get().must(),
            function,
            &mut result,
        )) {
            return Ok(None);
        }
        if returned.is_reference() {
            let ptr_ty = cpp_try!(
                self.analyzer_
                    .types_
                    .pointer(returned.element_type().must())
            );
            value = PointerTo(&result.place, Some(ptr_ty));
        } else if is_class {
            if !cpp_try!(self.end_full_expression(0))
                || !cpp_try!(self.read(&object, &mut value, expr.location))
                || !cpp_try!(self.complete(&value))
            {
                return Ok(None);
            }
        } else {
            value = result.value;
        }
        if !self.incomplete_class_ {
            self.publish(&value, expr.location)
        } else {
            Ok(None)
        }
    }
    #[inline(always)]
    pub(crate) fn evaluate_immediate(
        &mut self,
        expr: impl Into<Option<Node<'a, Expr>>>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let Some(expr) = expr.into() else {
            return Ok(None);
        };
        self.evaluate_immediate_impl(expr)
    }
    #[inline(never)]
    pub(super) fn evaluate_immediate_impl(
        &mut self,
        expr: Node<'a, Expr>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        self.analyzer_
            .graph_
            .constant_evaluations
            .update(|mut counter| *counter.pre_increment());
        let facts = expr.get().facts.get().must();
        let ty = facts.r#type.get().must();
        let mut value = ConstValueDraft::zero();
        if IsVoid(ty) {
            if !cpp_try!(self.discard(Some(expr))) {
                return Ok(None);
            }
            value.set_type(Some(ty));
        } else if facts.category() != ValueCategory::PRValue {
            let mut place = ConstPlace::zero();
            if !cpp_try!(self.glvalue(expr, &mut place)) {
                return Ok(None);
            }
            let ptr_ty = cpp_try!(self.analyzer_.types_.pointer(ty));
            value = PointerTo(&place, Some(ptr_ty));
        } else if ty.unqualified_type().class_entity().is_some() {
            let mut object = ConstPlace::zero();
            let location = expr.location;
            if !cpp_try!(self.new_object(ty, &mut object, location, ObjectStorage::Tracked))
                || !cpp_try!(self.materialize(expr, &object))
                || !cpp_try!(self.end_full_expression(0))
                || !cpp_try!(self.read(&object, &mut value, location))
                || !cpp_try!(self.complete(&value))
            {
                return Ok(None);
            }
        } else if !cpp_try!(self.rvalue(expr, &mut value)) || !cpp_try!(self.complete(&value)) {
            return Ok(None);
        }
        if !self.incomplete_class_ {
            self.publish(&value, expr.location)
        } else {
            Ok(None)
        }
    }
    pub(crate) fn evaluate_immediate_at(
        &mut self,
        expr: impl Into<Option<Node<'a, Expr>>>,
        site: u32,
        function: Option<&'a FunctionEntity>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        let Some(expr) = expr.into() else {
            return Ok(None);
        };
        let mut scope = SourceSiteScope::new(self, site, false);
        scope.source_site_function_ = function;
        scope.evaluate_immediate_impl(expr)
    }
    pub(in super::super) fn source_function(&self) -> Option<&'a FunctionEntity> {
        let mut i = self.frames_.len();
        while i > self.first_frame_ {
            i -= 1;
            if let Some(function) = self.frames_.at(i).function {
                return Some(function);
            }
        }
        if let Some(function) = self.source_site_function_ {
            Some(function)
        } else {
            self.analyzer_.body_field(|body| &body.function).flatten()
        }
    }
    #[inline(never)]
    pub(in super::super) fn immediate_result(
        &mut self,
        expr: Node<'a, Expr>,
    ) -> Result<Option<&'a ConstValue>, AnalyzerFailure> {
        if self.source_site_ == Self::kNoSourceSite
            && let Some(immediate) = expr.get().facts.get().must().immediate()
        {
            return Ok(Some(immediate));
        }
        let function = self.source_function();
        let value = cpp_try!(self.analyzer_.immediate_result(
            expr,
            self.source_site_,
            function,
            Some(&mut self.source_site_uses_),
        ));
        if value.is_none() {
            self.fail(
                expr.location,
                Message::new(c"an immediate invocation is not a constant expression at this use"),
            );
        }
        Ok(value)
    }
    #[inline(always)]
    pub(crate) fn evaluate(
        &mut self,
        e: impl Into<Option<Node<'a, Expr>>>,
        converted: bool,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(e) = e.into() else {
            return Ok(false);
        };
        self.evaluate_impl(e, converted, out)
    }
    #[inline(never)]
    pub(super) fn evaluate_impl(
        &mut self,
        e: Node<'a, Expr>,
        converted: bool,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.analyzer_
                .graph_
                .constant_evaluations
                .update(|mut counter| *counter.pre_increment());
        }
        let ok = if converted {
            cpp_try!(self.operand(e, out))
        } else {
            cpp_try!(self.rvalue(e, out))
        };
        if !ok {
            return Ok(false);
        }
        if out.kind == ValueKind::Indeterminate
            || out.kind == ValueKind::Array
            || out.kind == ValueKind::Class
            || out.kind == ValueKind::CArrayInitializer
        {
            return Ok(self.fail(e.location, Message::new(c"not a constant scalar value")));
        }
        Ok((!self.analyzer_.cxx20_.get()
            || (cpp_try!(self.end_full_expression(0)) && self.valid_pointer(out, e.location)))
            && self.finish_allocations(e.location))
    }
    pub(crate) fn evaluate_c_constant(
        &mut self,
        expr: impl Into<Option<Node<'a, Expr>>>,
        converted: bool,
        out: &mut ConstValueDraft<'a>,
        fold_address: bool,
        fold_const_objects: bool,
    ) -> Result<bool, AnalyzerFailure> {
        self.c_constant_expression_ = true;
        self.c_fold_address_constants_ = fold_address;
        self.c_fold_const_objects_ = fold_const_objects;
        self.evaluate(expr, converted, out)
    }
    #[inline(always)]
    pub(crate) fn evaluate_designation(
        &mut self,
        expr: impl Into<Option<Node<'a, Expr>>>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(expr) = expr.into() else {
            return Ok(false);
        };
        self.evaluate_designation_impl(expr, out)
    }
    #[inline(never)]
    pub(super) fn evaluate_designation_impl(
        &mut self,
        expr: Node<'a, Expr>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        self.analyzer_
            .graph_
            .constant_evaluations
            .update(|mut counter| *counter.pre_increment());
        let mut place = ConstPlace::zero();
        if !self.glvalue(expr, &mut place)? {
            return Ok(false);
        }
        let location = expr.location;
        if place.bit_field().is_some() {
            return Ok(self.fail(
                location,
                Message::new(c"a bit-field cannot be a reference template argument"),
            ));
        }
        let ref_ty = self
            .analyzer_
            .types_
            .reference(place.r#type().must(), false)?;
        *out = PointerTo(&place, Some(ref_ty));
        Ok(cpp_try!(self.end_full_expression(0))
            && self.valid_pointer(out, location)
            && self.finish_allocations(location))
    }
    pub(crate) fn evaluate_after(
        &mut self,
        e: impl Into<Option<Node<'a, Expr>>>,
        c: Option<ConversionView<'a>>,
        out: &mut ConstValueDraft<'a>,
    ) -> Result<bool, AnalyzerFailure> {
        let Some(e) = e.into() else {
            return Ok(false);
        };
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.analyzer_
                .graph_
                .constant_evaluations
                .update(|mut counter| *counter.pre_increment());
        }
        if !cpp_try!(self.converted(e, c, out)) {
            return Ok(false);
        }
        if out.kind == ValueKind::Indeterminate
            || out.kind == ValueKind::Array
            || out.kind == ValueKind::Class
            || out.kind == ValueKind::CArrayInitializer
        {
            return Ok(self.fail(e.location, Message::new(c"not a constant scalar value")));
        }
        Ok((!self.analyzer_.cxx20_.get()
            || (cpp_try!(self.end_full_expression(0)) && self.valid_pointer(out, e.location)))
            && self.finish_allocations(e.location))
    }
    #[inline(never)]
    pub(crate) fn initialize(
        &mut self,
        variable: &'a VariableEntity,
        initializer: Option<&'a Initializer>,
        out: &mut Option<&'a ConstValue>,
        transient: bool,
        static_zero: bool,
    ) -> Result<bool, AnalyzerFailure> {
        let entity = self.variable_entity_handle(variable);
        self.initialize_impl(
            Some(variable),
            entity,
            variable.base.r#type.get().must(),
            variable.constructor.get(),
            variable.is_constexpr.get(),
            initializer.map(InitializerView::Initializer),
            out,
            transient,
            static_zero,
        )
    }
    #[inline(never)]
    pub(crate) fn initialize_scratch(
        &mut self,
        r#type: &'a Type,
        constructor: Option<&'a FunctionEntity>,
        is_constexpr: bool,
        initializer: Option<InitializerView<'a>>,
        out: &mut Option<&'a ConstValue>,
    ) -> Result<bool, AnalyzerFailure> {
        self.initialize_impl(
            None,
            None,
            r#type,
            constructor,
            is_constexpr,
            initializer,
            out,
            false,
            false,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn initialize_impl(
        &mut self,
        variable: Option<&'a VariableEntity>,
        entity: Option<GraphRef<'a, Entity>>,
        ty: &'a Type,
        constructor: Option<&'a FunctionEntity>,
        is_constexpr: bool,
        initializer: Option<InitializerView<'a>>,
        out: &mut Option<&'a ConstValue>,
        transient: bool,
        static_zero: bool,
    ) -> Result<bool, AnalyzerFailure> {
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.analyzer_.graph_.constant_evaluations.set(
                self.analyzer_
                    .graph_
                    .constant_evaluations
                    .get()
                    .wrapping_add(1),
            );
        }
        #[cfg(feature = "telemetry-off")]
        {
            self.analyzer_
                .graph_
                .constant_evaluations
                .update(|mut counter| *counter.pre_increment());
        }
        self.c_constexpr_initializer_ = self.analyzer_.c_source_.get() && is_constexpr;
        self.c_constant_expression_ = self.c_constexpr_initializer_;
        self.c_fold_const_objects_ =
            self.analyzer_.c_source_.get() && !self.c_constexpr_initializer_;
        let loc = initializer.map_or(0, InitializerView::location);
        if ty.is_reference() {
            let Some(initializer) = initializer else {
                return Ok(self.fail(loc, Message::new(c"a reference without an initializer")));
            };
            let single = Self::reference_initializer(initializer);
            let mut place = ConstPlace::zero();
            let mut inner = single;
            while let Some(node) = inner
                && let Some(paren) = node.downcast::<ParenExpr>()
            {
                inner = Some(paren.get().inner.get());
            }
            let Some(single_expr) = single else {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a reference initializer outside constant evaluation"),
                ));
            };
            let Some(inner_facts) = inner.and_then(|node| node.get().facts.get()) else {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a reference initializer outside constant evaluation"),
                ));
            };
            let conv = inner_facts.conversion.borrow();
            if !cpp_try!(self.bind(single_expr, conv, ty, &mut place)) {
                return Ok(self.fail(
                    loc,
                    Message::new(c"a reference initializer outside constant evaluation"),
                ));
            }
            if place.root == RootKind::Object
                && cpp_try!(Self::binds_temporary(single_expr, conv))
                && !cpp_try!(self.extend_temporary(&mut place, loc))
            {
                return Ok(false);
            }
            *out = cpp_try!(self.publish(&PointerTo(&place, Some(ty)), loc));
            return Ok(out.is_some());
        }
        let cls = if ty.kind == TypeKind::Array {
            None
        } else {
            ty.unqualified_type().class_entity()
        };
        if let Some(cls) = cls {
            cpp_try!(self.analyzer_.require_complete(Some(cls)));
        }
        let prefix = CompactClass(cls);
        if !prefix && cpp_try!(self.leaves(ty, 0)) > Self::kValueBudget {
            return Ok(self.fail(
                loc,
                Message::new(c"constant evaluation exceeds its storage budget"),
            ));
        }
        let storage = cpp_try!(self.arena_.alloc_one(ConstValueDraft::zero()));
        let built = if prefix {
            cpp_try!(self.prefix_skeleton(ty, 0))
        } else {
            cpp_try!(self.skeleton(ty, false))
        };
        self.pool_set(storage, built);
        if static_zero && initializer.is_none() && constructor.is_none_or(|c| c.trivial.get()) {
            cpp_try!(self.zero_into(storage));
        }
        if self.steps_ >= self.step_limit_ {
            return Ok(self.fail(
                loc,
                Message::new(c"constant evaluation exceeds its storage budget"),
            ));
        }
        self.constructing_ = variable;
        self.constructing_value_ = storage;
        let mut target = ConstPlace::zero();
        target.root = RootKind::Variable;
        target.set_entity(match entity {
            Some(e) => ConstEntityRef::Entity(e),
            None => ConstEntityRef::None,
        });
        target.set_type(Some(ty));
        if !cpp_try!(self.construct(ty, &target, initializer, constructor, loc))
            || !cpp_try!(self.end_full_expression(0))
        {
            return Ok(false);
        }
        let storage_draft = self.pool_get(storage);
        if !cpp_try!(self.complete(&storage_draft)) {
            return Ok(self.fail(
                loc,
                Message::new(c"a constexpr object leaves a subobject uninitialized"),
            ));
        }
        if self.analyzer_.cxx20_.get()
            && is_constexpr
            && Analyzer::nontrivial_destruction(ty)
            && !cpp_try!(self.check_constant_destruction(&target, storage, loc))
        {
            return Ok(false);
        }
        let storage_draft = self.pool_get(storage);
        if transient
            && storage_draft.kind == ValueKind::Integer
            && storage_draft.flags & kValueZeroed == 0
            && HeldAsConstant(&storage_draft)
        {
            *out = None;
            return Ok(self.finish_allocations(loc));
        }
        *out = cpp_try!(self.publish(&storage_draft, loc));
        Ok(out.is_some())
    }
}
