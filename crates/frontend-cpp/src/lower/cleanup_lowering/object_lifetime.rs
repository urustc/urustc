use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn destroy_temporaries(
        &self,
        first: usize,
        pop: bool,
        completed: Option<&Cleanup<'u>>,
    ) -> Result<(), EmissionFailure> {
        if self.tracked_.get().active && first <= self.tracked_.get().floor {
            crate::compat::cpp_try!(self.finish_tracking());
        }
        let constructed = self.tracked_.get().active
            && self.tracked_.get().construction
            && first <= self.tracked_.get().floor;
        let mut throwing = false;
        let mut i = first;
        while i < self.cleanups_.len() && !throwing {
            throwing = self.cleanups_.at(i).temporary
                && (crate::compat::cpp_try!(
                    self.destructor_may_throw(self.cleanups_.at(i).object_type())
                ) || (completed.is_some() && self.completed_landing_.get())
                    || constructed);
            i += 1;
        }
        if throwing {
            crate::compat::cpp_try!(self.close_region());
            self.drop_segment_floor();
            self.explicit_regions_
                .set(self.explicit_regions_.get().wrapping_add(1));
        }
        let pending = self.chain_blocks_.len();
        for i in (first..self.cleanups_.len()).rev() {
            if !self.cleanups_.at(i).temporary {
                continue;
            }
            let mut handler = kNoId;
            let mut extended = false;
            let mut j = i + 1;
            while j < self.cleanups_.len() && !extended && throwing {
                extended = !self.cleanups_.at(j).temporary;
                j += 1;
            }
            if throwing
                && (completed.is_some() || extended)
                && (crate::compat::cpp_try!(
                    self.destructor_may_throw(self.cleanups_.at(i).object_type())
                ) || (completed.is_some() && self.completed_landing_.get()))
            {
                let mut above = Vec::new();
                crate::compat::cpp_try!(self.cleanups_.copy_tail_to(i, &mut above));
                self.cleanups_.truncate(i);
                for kept in above.iter().skip(1) {
                    if kept.temporary {
                        continue;
                    }
                    let mut kept = *kept;
                    kept.unwind = kNoId;
                    kept.shared_return = kNoId;
                    kept.conditional = kNoId;
                    kept.eh_marked = 0;
                    kept.eh_unmarked = 0;
                    crate::compat::cpp_try!(self.cleanups_.push(kept));
                }
                if let Some(completed) = completed {
                    let mut done: Cleanup<'u> = crate::compat::zeroed::zeroed();
                    done.storage = completed.storage;
                    done.r#type = completed.r#type;
                    done.variable = completed.variable;
                    done.unwind = kNoId;
                    done.shared_return = kNoId;
                    done.conditional = kNoId;
                    crate::compat::cpp_try!(self.cleanups_.push(done));
                }
                handler = if self.eh_contexts_.is_empty() {
                    crate::compat::cpp_try!(self.unwind_entry(self.cleanups_.len()))
                } else {
                    crate::compat::cpp_try!(self.region_landing(self.cleanups_.len()))
                };
                self.cleanups_.truncate(i);
                crate::compat::cpp_try!(self.cleanups_.insert_copy(&above));
            } else if constructed {
                handler = if self.eh_contexts_.is_empty() {
                    crate::compat::cpp_try!(self.unwind_entry(i))
                } else {
                    crate::compat::cpp_try!(self.region_landing(i))
                };
            } else if throwing {
                handler = crate::compat::cpp_try!(self.destruction_handler(i, usize::MAX));
            }
            let cleanup = self.cleanups_.at(i);
            crate::compat::cpp_try!(self.destroy_local(&cleanup, handler, false));
        }
        if throwing {
            self.explicit_regions_
                .set(self.explicit_regions_.get().wrapping_sub(1));
        }
        if self.chain_blocks_.len() != pending {
            let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
            crate::compat::cpp_try!(self.jump(next));
            crate::compat::cpp_try!(self.place_chain_blocks());
            crate::compat::cpp_try!(self.place(next));
        }
        if !pop {
            return Ok(());
        }
        let mut kept = first;
        for i in first..self.cleanups_.len() {
            if self.cleanups_.at(i).temporary {
                continue;
            }
            let mut stored = self.cleanups_.at(i);
            if kept != i {
                stored.unwind = kNoId;
                stored.shared_return = kNoId;
                stored.conditional = kNoId;
                stored.eh_marked = 0;
                stored.eh_unmarked = 0;
                self.cleanups_.set_at(i, stored);
            }
            self.cleanups_.set_at(kept, stored);
            kept += 1;
        }
        self.cleanups_.truncate(kept);
        Ok(())
    }
    pub fn argument_slot(
        &self,
        ty: Type,
        kind: super::super::lowir_local_kinds_h::SlotKind,
    ) -> Result<SlotId, EmissionFailure> {
        if !self.element_sharing_.get() || self.element_scopes_.get() != 1 {
            return Ok(crate::compat::cpp_try!(self.generated_slot(kind, ty)));
        }
        let i = self.element_slots_made_.len();
        let slot = if i < self.element_slots_.len() && self.element_slots_.at(i).r#type == ty {
            self.element_slots_.at(i).slot
        } else {
            crate::compat::cpp_try!(self.generated_slot(kind, ty))
        };
        crate::compat::cpp_try!(
            self.element_slots_made_
                .push(ElementSlot { slot, r#type: ty })
        );
        Ok(slot)
    }
    #[inline(never)]
    pub(in super::super) fn destroy_subobject(
        &self,
        subobject: &super::super::function_lowering_h::Subobject<'u>,
        location: u32,
        unwinding: bool,
    ) -> Result<(), EmissionFailure> {
        if subobject.deallocation {
            return self.deallocate_object(location);
        }
        if unwinding
            && !self.terminate_wrapped_.get()
            && crate::compat::cpp_try!(self.subobject_destructor_may_throw(subobject))
        {
            let terminate = crate::compat::cpp_try!(self.cleanup_terminate(false));
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, terminate));
            self.terminate_wrapped_.set(true);
            crate::compat::cpp_try!(self.destroy_subobject(subobject, location, true));
            self.terminate_wrapped_.set(false);
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            return Ok(());
        }
        if let Some(base) = subobject.base {
            let cls = base.class();
            let destructor = cls.destructor.get().must();
            let object =
                crate::compat::cpp_try!(self.subobject_address(Some(base), None, location));
            let entity = self.function_owner_class();
            let waiting = self.hidden_base_.get();
            let mut value = self.hidden_base_.get();
            value.active = false;
            self.hidden_base_.set(value);
            if VirtualBaseCount(cls) != 0 {
                let vtt = if base.is_virtual.get() {
                    crate::compat::cpp_try!(self.lowering_.vtt_virtual_index(entity, cls))
                } else {
                    crate::compat::cpp_try!(self.lowering_.vtt_base_index(entity, Some(base)))
                };
                self.hidden_base_.set(HiddenBase {
                    active: true,
                    vtt_index: vtt,
                    vtt_pushed: false,
                });
            }
            let own_entry = base.is_virtual.get() && self.function().must().destructor.get();
            if own_entry {
                crate::compat::cpp_try!(self.lowering_.demand_base_entry(destructor));
            }
            crate::compat::cpp_try!(self.call_special(
                destructor,
                if NonInlineDestructor(destructor) || VirtualBaseCount(cls) != 0 || own_entry {
                    super::super::program_lowering_h::EntryVariant::Base
                } else {
                    super::super::program_lowering_h::EntryVariant::Complete
                },
                object,
                &[],
                location,
                false,
            ));
            self.hidden_base_.set(waiting);
            return Ok(());
        }
        let Some(member) = subobject.member else {
            let whole = self.function_owner_class();
            let destructor = whole.destructor.get().must();
            let hidden = self.base_entry_ && VirtualBaseCount(whole) != 0;
            let waiting = self.hidden_base_.get();
            let mut value = self.hidden_base_.get();
            value.active = false;
            self.hidden_base_.set(value);
            if hidden {
                self.hidden_base_.set(HiddenBase {
                    active: true,
                    vtt_index: 0,
                    vtt_pushed: false,
                });
            }
            let object = crate::compat::cpp_try!(self.this_pointer(location));
            let variant = if self.base_entry_ && (NonInlineDestructor(destructor) || hidden) {
                super::super::program_lowering_h::EntryVariant::Base
            } else {
                super::super::program_lowering_h::EntryVariant::Complete
            };
            crate::compat::cpp_try!(self.call_special(
                destructor,
                variant,
                object,
                &[],
                location,
                false,
            ));
            self.hidden_base_.set(waiting);
            return Ok(());
        };
        let member_variable = member.variable.get().must();
        let ty = member_variable.r#type.get().must();
        if ty.kind != SemanticKind::Array {
            let object =
                crate::compat::cpp_try!(self.subobject_address(None, Some(member), location));
            return self.destroy(ty, object, location, false);
        }
        let mut element = ty;
        let mut count = 1u64;
        while element.kind == SemanticKind::Array {
            count = count.wrapping_mul(element.bound);
            element = element.element_type().must();
        }
        let where_ = ArrayBase {
            place: crate::compat::zeroed::zeroed(),
            member: Some(member),
        };
        if subobject.element >= 0 {
            let array_elem = ty.element_type().must();
            let size = crate::compat::cpp_try!(self.lowering_.size_of(array_elem, location));
            let base = crate::compat::cpp_try!(self.array_base(&where_, location));
            let object =
                crate::compat::cpp_try!(
                    self.element_address(base, subobject.element as u64, size,)
                );
            return self.destroy(array_elem, object, location, true);
        }
        if count > 8 && !unwinding && crate::compat::cpp_try!(self.destructor_may_throw(element)) {
            crate::compat::cpp_try!(
                self.destroy_elements_guarded(element, &where_, count, location)
            );
        } else if count > 8 {
            let object = crate::compat::cpp_try!(self.array_base(&where_, location));
            crate::compat::cpp_try!(self.destroy_array_loop(element, object, count, location));
        } else if ty.element_type().must().kind == SemanticKind::Array {
            let array_elem = ty.element_type().must();
            let size = crate::compat::cpp_try!(self.lowering_.size_of(array_elem, location));
            for i in (0..ty.bound).rev() {
                let base = crate::compat::cpp_try!(self.array_base(&where_, location));
                let object = crate::compat::cpp_try!(self.element_address(base, i, size));
                crate::compat::cpp_try!(self.destroy(array_elem, object, location, true));
            }
        } else {
            crate::compat::cpp_try!(self.destroy_elements(element, &where_, count, location));
        }
        Ok(())
    }
}
pub(super) fn NonInlineDestructor(destructor: &FunctionEntity) -> bool {
    (!destructor.implicit.get()
        && !destructor.defaulted.get()
        && !destructor.is_inline.get()
        && (!destructor.instantiated.get() || destructor.explicit_specialization.get()))
        || destructor.is_virtual.get()
}
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub(super) fn subobject_destructor_may_throw(
        &self,
        subobject: &super::super::function_lowering_h::Subobject<'u>,
    ) -> Result<bool, EmissionFailure> {
        if subobject.deallocation {
            return Ok(false);
        }
        let destructor = if let Some(base) = subobject.base {
            base.class().destructor.get()
        } else if let Some(member) = subobject.member {
            let ty = member.variable.get().must().r#type.get().must();
            return self.destructor_may_throw(ty);
        } else {
            self.function_owner_class().destructor.get()
        };
        Ok(
            if let Some(destructor) = destructor
                && !destructor.trivial.get()
            {
                crate::compat::cpp_try!(self.call_may_throw(Some(destructor)))
            } else {
                false
            },
        )
    }
    pub fn array_base(
        &self,
        where_: &ArrayBase<'u>,
        location: u32,
    ) -> Result<Value, EmissionFailure> {
        if where_.member.is_some() {
            return self.subobject_address(None, where_.member, location);
        }
        self.address_of(&where_.place)
    }
    #[inline(never)]
    pub fn destroy_elements(
        &self,
        element: &'u SemanticType,
        where_: &ArrayBase<'u>,
        first: u64,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        for i in (0..first).rev() {
            let base = crate::compat::cpp_try!(self.array_base(where_, location));
            let address = crate::compat::cpp_try!(self.element_address(base, i, size));
            crate::compat::cpp_try!(self.destroy(element, address, location, false));
        }
        Ok(())
    }
    pub fn open_unwind_guard(&self, throws: bool, mut guard: u32) -> Result<u32, EmissionFailure> {
        if !throws {
            return Ok(kNoId);
        }
        if guard == kNoId {
            guard = crate::compat::cpp_try!(self.cleanup_terminate(false));
        }
        self.explicit_regions_
            .set(self.explicit_regions_.get().wrapping_add(1));
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, guard));
        Ok(guard)
    }
    pub fn close_unwind_guard(&self, guard: u32) -> Result<(), EmissionFailure> {
        if guard == kNoId {
            return Ok(());
        }
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        self.explicit_regions_
            .set(self.explicit_regions_.get().wrapping_sub(1));
        Ok(())
    }
    pub fn place_unwind_guard(&self, guard: u32) {
        let _ = guard;
    }
    #[inline(never)]
    pub fn destroy_elements_guarded(
        &self,
        element: &'u SemanticType,
        where_: &ArrayBase<'u>,
        count: u64,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let i64 = Type::scalar(TypeKind::I64);
        let i8 = Type::scalar(TypeKind::I8);
        let base = crate::compat::cpp_try!(self.array_base(where_, location));
        let mut index_slot: super::super::function_lowering_h::Place =
            crate::compat::zeroed::zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(self.generated_slot(
            super::super::lowir_local_kinds_h::SlotKind::DestructorArrayIndex,
            i64,
        )));
        let count = crate::compat::cpp_try!(self.integer(i64, count));
        crate::compat::cpp_try!(self.store(i64, &count, &index_slot));
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayEnd));
        let handler = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayCleanup));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let remaining = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        let test = crate::compat::cpp_try!(self.compare(
            super::super::lowir_types_h::ComparePredicate::Ne,
            i64,
            &remaining,
            &zero,
        ));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let last = crate::compat::cpp_try!(self.binary(
            super::super::lowir_types_h::BinaryOp::Sub,
            i64,
            &remaining,
            &one,
            0,
        ));
        crate::compat::cpp_try!(self.store(i64, &last, &index_slot));
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, handler));
        let offset = if size != 1 {
            let size = crate::compat::cpp_try!(self.integer(i64, size));
            crate::compat::cpp_try!(self.binary(
                super::super::lowir_types_h::BinaryOp::Mul,
                i64,
                &last,
                &size,
                0,
            ))
        } else {
            last
        };
        let address = crate::compat::cpp_try!(self.index(
            i8,
            super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            base,
            &offset,
        ))
        .value;
        crate::compat::cpp_try!(self.destroy(element, address, location, false));
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        crate::compat::cpp_try!(self.jump(condition));
        let handler_body =
            crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayCleanupBody));
        let resume = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayResume));
        crate::compat::cpp_try!(self.place(handler));
        let left = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        let test = crate::compat::cpp_try!(self.compare(
            super::super::lowir_types_h::ComparePredicate::Ne,
            i64,
            &left,
            &zero,
        ));
        crate::compat::cpp_try!(self.branch(&test, handler_body, resume));
        crate::compat::cpp_try!(self.place(handler_body));
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let previous = crate::compat::cpp_try!(self.binary(
            super::super::lowir_types_h::BinaryOp::Sub,
            i64,
            &left,
            &one,
            0,
        ));
        crate::compat::cpp_try!(self.store(i64, &previous, &index_slot));
        let throws = crate::compat::cpp_try!(self.destructor_may_throw(element));
        let guard = crate::compat::cpp_try!(self.open_unwind_guard(throws, kNoId));
        let previous_offset = if size != 1 {
            let size = crate::compat::cpp_try!(self.integer(i64, size));
            crate::compat::cpp_try!(self.binary(
                super::super::lowir_types_h::BinaryOp::Mul,
                i64,
                &previous,
                &size,
                0,
            ))
        } else {
            previous
        };
        let address = crate::compat::cpp_try!(self.index(
            i8,
            super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            base,
            &previous_offset,
        ))
        .value;
        crate::compat::cpp_try!(self.destroy(element, address, location, false));
        crate::compat::cpp_try!(self.close_unwind_guard(guard));
        crate::compat::cpp_try!(self.jump(handler));
        self.place_unwind_guard(guard);
        crate::compat::cpp_try!(self.place(resume));
        crate::compat::cpp_try!(self.emit_resume(false));
        self.place(end)
    }
    #[inline(never)]
    pub fn destroy_array_loop(
        &self,
        element: &'u SemanticType,
        base: Value,
        count: u64,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let i64 = Type::scalar(TypeKind::I64);
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let mut index_slot: super::super::function_lowering_h::Place =
            crate::compat::zeroed::zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(self.generated_slot(
            super::super::lowir_local_kinds_h::SlotKind::DestructorArrayIndex,
            i64,
        )));
        let count = crate::compat::cpp_try!(self.integer(i64, count));
        crate::compat::cpp_try!(self.store(i64, &count, &index_slot));
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayEnd));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let remaining = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        let test = crate::compat::cpp_try!(self.compare(
            super::super::lowir_types_h::ComparePredicate::Ne,
            i64,
            &remaining,
            &zero,
        ));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let last = crate::compat::cpp_try!(self.binary(
            super::super::lowir_types_h::BinaryOp::Sub,
            i64,
            &remaining,
            &one,
            0,
        ));
        crate::compat::cpp_try!(self.store(i64, &last, &index_slot));
        let mut offset = last;
        if size != 1 {
            let size = crate::compat::cpp_try!(self.integer(i64, size));
            offset = crate::compat::cpp_try!(self.binary(
                super::super::lowir_types_h::BinaryOp::Mul,
                i64,
                &offset,
                &size,
                0,
            ));
        }
        let address = crate::compat::cpp_try!(self.index(
            Type::scalar(TypeKind::I8),
            super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            base,
            &offset,
        ))
        .value;
        crate::compat::cpp_try!(self.destroy(element, address, location, false));
        crate::compat::cpp_try!(self.jump(condition));
        self.place(end)
    }
    pub fn element_key(&self) -> ElementKey {
        ElementKey {
            markers: self.markers_.get(),
            regions: self.regions_opened_.get(),
            open: self.region_open_.get(),
            cleanups: self.cleanups_.len(),
            contexts: self.eh_contexts_.len(),
            explicit_regions: self.explicit_regions_.get(),
        }
    }
    #[inline(never)]
    pub fn begin_element_temporaries(
        &self,
        active: bool,
        share: bool,
    ) -> Result<ElementScope, EmissionFailure> {
        let mut scope = ElementScope {
            active,
            first: 0,
            handlers: 0,
            full_expression: false,
            construction: false,
            region_open: false,
            eager_pending: false,
            nothrow_segment: false,
            stale_region: false,
            deferred_region: false,
            region_segment: false,
            hidden_eh: false,
            segment_temporaries: false,
            tracked: false,
            share: false,
        };
        if !active {
            return Ok(scope);
        }
        scope.share = share && self.element_scopes_.get() == 0;
        if scope.share && self.element_key() != self.element_key_.get() {
            self.element_shared_.clear();
            self.element_slots_.clear();
        }
        self.element_sharing_.set(scope.share);
        self.element_slots_made_.clear();
        scope.first = self.cleanups_.len();
        scope.handlers = self.element_handlers_.len();
        scope.full_expression = self.full_expression_.get();
        scope.construction = self.construction_.get();
        scope.region_open = self.region_open_.get();
        scope.eager_pending = self.eager_pending_.get();
        scope.nothrow_segment = self.nothrow_segment_.get();
        scope.stale_region = self.stale_region_.get();
        scope.deferred_region = self.deferred_region_.get();
        scope.region_segment = self.region_segment_.get();
        scope.hidden_eh = self.hidden_eh_.get();
        scope.segment_temporaries = self.segment_temporaries_.get();
        scope.tracked = self.tracked_.get().active;
        let mut value = self.tracked_.get();
        value.active = false;
        self.tracked_.set(value);
        self.full_expression_.set(false);
        self.construction_.set(false);
        self.region_open_.set(false);
        self.eager_pending_.set(false);
        self.nothrow_segment_.set(false);
        self.stale_region_.set(false);
        self.deferred_region_.set(false);
        self.region_segment_.set(false);
        self.hidden_eh_.set(false);
        self.segment_temporaries_.set(false);
        self.explicit_regions_.set(self.explicit_regions_.get() + 1);
        self.element_scopes_.set(self.element_scopes_.get() + 1);
        Ok(scope)
    }
    #[inline(never)]
    pub fn end_element_temporaries(&self, scope: &ElementScope) -> Result<(), EmissionFailure> {
        if !scope.active {
            return Ok(());
        }
        for _ in (scope.handlers..self.element_handlers_.len()).rev() {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        let mut scratch = Vec::new();
        self.element_scratch_.swap(&mut scratch);
        let copied = self
            .element_handlers_
            .assign_tail_to(scope.handlers, &mut scratch);
        self.element_scratch_.swap(&mut scratch);
        crate::compat::cpp_try!(copied);
        self.element_handlers_.truncate(scope.handlers);
        crate::compat::cpp_try!(self.destroy_temporaries(scope.first, true, None));
        let mut placing = false;
        let mut i = 0;
        while i < self.element_scratch_.len() {
            placing = placing || !self.element_scratch_.at(i).shared;
            i += 1;
        }
        if placing {
            let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
            crate::compat::cpp_try!(self.jump(next));
            let mut k = self.element_scratch_.len();
            while k != 0 {
                k -= 1;
                if self.element_scratch_.at(k).shared {
                    continue;
                }
                crate::compat::cpp_try!(self.place(self.element_scratch_.at(k).block));
                // Placing a block can flush deferred work. Read the cleanup
                // after placement, where the source reads it.
                let cleanup = self.element_scratch_.at(k).cleanup;
                crate::compat::cpp_try!(self.destroy_local(&cleanup, kNoId, true));
                crate::compat::cpp_try!(self.emit_resume(false));
            }
            crate::compat::cpp_try!(self.place(next));
        }
        self.explicit_regions_.set(self.explicit_regions_.get() - 1);
        self.element_scopes_.set(self.element_scopes_.get() - 1);
        self.full_expression_.set(scope.full_expression);
        self.construction_.set(scope.construction);
        self.region_open_.set(scope.region_open);
        self.eager_pending_.set(scope.eager_pending);
        self.nothrow_segment_.set(scope.nothrow_segment);
        self.stale_region_.set(scope.stale_region);
        self.deferred_region_.set(scope.deferred_region);
        self.region_segment_.set(scope.region_segment);
        self.hidden_eh_.set(scope.hidden_eh);
        self.segment_temporaries_.set(scope.segment_temporaries);
        let mut value = self.tracked_.get();
        value.active = scope.tracked;
        self.tracked_.set(value);
        if !scope.share {
            return Ok(());
        }
        self.element_sharing_.set(false);
        self.element_shared_.swap_with(&self.element_scratch_);
        self.element_slots_.swap_with(&self.element_slots_made_);
        let stored = self.element_key();
        self.element_key_.set(stored);
        Ok(())
    }
    #[inline(never)]
    pub fn begin_initializer(
        &self,
        init: Option<RefNode<'u, Initializer>>,
        constructor: &'u FunctionEntity,
    ) -> Result<bool, EmissionFailure> {
        let Some(init) = init else {
            return Ok(false);
        };
        if self.full_expression_.get() {
            return Ok(false);
        }
        let init = init.get();
        let caller = crate::compat::cpp_try!(self.caller_destroys(Some(constructor)));
        if init.kind != InitializerKind::Parenthesized {
            self.forced_temporaries_.set(caller);
            let region = crate::compat::cpp_try!(self.begin_full_expression(
                init.expression.get(),
                false,
                false
            ));
            self.forced_temporaries_.set(false);
            return Ok(region);
        }
        let mut made = caller;
        let mut throws = false;
        let args = init.arguments.as_nodes();
        for &argument in args {
            made = made
                || crate::compat::cpp_try!(self.creates_temporaries(argument, None, false, None));
            throws = throws || crate::compat::cpp_try!(self.may_throw(argument));
        }
        if caller {
            self.segment_temporaries_.set(true);
            return self.begin_segment();
        }
        if self.cleanups_.is_empty() && !made {
            return Ok(false);
        }
        self.segment_temporaries_.set(made);
        if throws {
            crate::compat::cpp_try!(self.begin_segment());
            crate::compat::cpp_try!(self.begin_tracking(args, false, false));
            return Ok(true);
        }
        let mut calls = CallTemporaries {
            member_template: false,
            throwing_destructor: false,
            root: false,
        };
        let mut found = false;
        for &argument in args {
            found = crate::compat::cpp_try!(self.creates_temporaries(
                argument,
                Some(&mut calls),
                false,
                None,
            )) || found;
        }
        if !found || calls.throwing_destructor {
            return Ok(false);
        }
        crate::compat::cpp_try!(self.begin_segment());
        self.nothrow_segment_.set(true);
        let stored = if calls.member_template {
            0
        } else {
            self.cleanups_.len()
        };
        self.segment_floor_.set(stored);
        Ok(true)
    }
    pub fn begin_construction(
        &self,
        init: Option<RefNode<'u, Initializer>>,
    ) -> Result<(), EmissionFailure> {
        let mut branched = false;
        if let Some(init) = init {
            let init = init.get();
            if init.kind == InitializerKind::Parenthesized {
                for &argument in init.arguments.as_nodes() {
                    branched = branched || crate::compat::cpp_try!(self.branched_regions(argument));
                }
            } else {
                branched = crate::compat::cpp_try!(self.branched_regions(init.expression.get()));
            }
        }
        self.region_segment_.set(branched);
        self.construction_.set(true);
        if self.terminated_.get() {
            let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
            crate::compat::cpp_try!(self.place(block));
        }
        let stored = self.builder_.insertion_block();
        self.construction_block_.set(stored);
        let stored = self
            .builder_
            .last_instruction(self.construction_block_.get());
        self.construction_after_.set(stored);
        self.construction_depth_.set(self.cleanups_.len());
        Ok(())
    }
    pub fn end_construction(&self) -> Result<(), EmissionFailure> {
        self.construction_.set(false);
        crate::compat::cpp_try!(self.close_region());
        self.region_segment_.set(false);
        Ok(())
    }
    #[inline(never)]
    pub fn construct_elements(
        &self,
        element: &'u SemanticType,
        where_: &ArrayBase<'u>,
        count: u64,
        constructor: Option<&'u FunctionEntity>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let mut throws = false;
        let temporaries =
            crate::compat::cpp_try!(self.element_temporaries(constructor, Some(&mut throws)));
        let guarded = Self::needs_destruction(element) && throws;
        if temporaries && throws {
            crate::compat::cpp_try!(self.before_throwing_call());
        }
        if count <= 8 {
            for i in 0..count {
                if i == 0 || !guarded {
                    let scope =
                        crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, true));
                    let base = crate::compat::cpp_try!(self.array_base(where_, location));
                    let object = crate::compat::cpp_try!(self.element_address(base, i, size));
                    crate::compat::cpp_try!(self.construct(
                        element,
                        object,
                        None,
                        constructor,
                        super::super::program_lowering_h::EntryVariant::Complete,
                        location,
                    ));
                    crate::compat::cpp_try!(self.end_element_temporaries(&scope));
                    continue;
                }
                let dispatch =
                    crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindDispatch));
                let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, dispatch));
                let scope =
                    crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, false));
                let base = crate::compat::cpp_try!(self.array_base(where_, location));
                let object = crate::compat::cpp_try!(self.element_address(base, i, size));
                crate::compat::cpp_try!(self.construct(
                    element,
                    object,
                    None,
                    constructor,
                    super::super::program_lowering_h::EntryVariant::Complete,
                    location,
                ));
                crate::compat::cpp_try!(self.end_element_temporaries(&scope));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                crate::compat::cpp_try!(self.jump(next));
                crate::compat::cpp_try!(self.place(dispatch));
                let throws = crate::compat::cpp_try!(self.destructor_may_throw(element));
                let guard = crate::compat::cpp_try!(self.open_unwind_guard(throws, kNoId));
                crate::compat::cpp_try!(self.destroy_elements(element, where_, i, location));
                crate::compat::cpp_try!(self.close_unwind_guard(guard));
                crate::compat::cpp_try!(self.element_exit());
                self.place_unwind_guard(guard);
                crate::compat::cpp_try!(self.place(next));
            }
            return Ok(());
        }
        let i64 = Type::scalar(TypeKind::I64);
        let mut index_slot: super::super::function_lowering_h::Place =
            crate::compat::zeroed::zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(self.generated_slot(
            super::super::lowir_local_kinds_h::SlotKind::ConstructorArrayIndex,
            i64,
        )));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &index_slot));
        if throws && !temporaries {
            crate::compat::cpp_try!(self.before_throwing_call());
        }
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorArrayCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorArrayBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorArrayEnd));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let current = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let count = crate::compat::cpp_try!(self.integer(i64, count));
        let test = crate::compat::cpp_try!(self.compare(
            super::super::lowir_types_h::ComparePredicate::Ult,
            i64,
            &current,
            &count,
        ));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let mut cleanup = kNoId;
        if guarded {
            cleanup = crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorArrayCleanup));
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, cleanup));
        }
        {
            let mut offset = current;
            let base = crate::compat::cpp_try!(self.array_base(where_, location));
            if size != 1 {
                let size = crate::compat::cpp_try!(self.integer(i64, size));
                offset = crate::compat::cpp_try!(self.binary(
                    super::super::lowir_types_h::BinaryOp::Mul,
                    i64,
                    &offset,
                    &size,
                    0,
                ));
            }
            let object = crate::compat::cpp_try!(self.index(
                Type::scalar(TypeKind::I8),
                super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                base,
                &offset,
            ))
            .value;
            let scope = crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, false));
            crate::compat::cpp_try!(self.construct(
                element,
                object,
                None,
                constructor,
                super::super::program_lowering_h::EntryVariant::Complete,
                location,
            ));
            crate::compat::cpp_try!(self.end_element_temporaries(&scope));
        }
        if guarded {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        let one = crate::compat::cpp_try!(self.integer(i64, 1));
        let next = crate::compat::cpp_try!(self.binary(
            super::super::lowir_types_h::BinaryOp::Add,
            i64,
            &current,
            &one,
            0,
        ));
        crate::compat::cpp_try!(self.store(i64, &next, &index_slot));
        crate::compat::cpp_try!(self.jump(condition));
        if guarded {
            let cleanup_body =
                crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorArrayCleanupBody));
            let resume = crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorArrayResume));
            crate::compat::cpp_try!(self.place(cleanup));
            let constructed = crate::compat::cpp_try!(self.load(i64, &index_slot));
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            let test = crate::compat::cpp_try!(self.compare(
                super::super::lowir_types_h::ComparePredicate::Ne,
                i64,
                &constructed,
                &zero,
            ));
            crate::compat::cpp_try!(self.branch(&test, cleanup_body, resume));
            crate::compat::cpp_try!(self.place(cleanup_body));
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            let last = crate::compat::cpp_try!(self.binary(
                super::super::lowir_types_h::BinaryOp::Sub,
                i64,
                &constructed,
                &one,
                0,
            ));
            crate::compat::cpp_try!(self.store(i64, &last, &index_slot));
            let mut offset = last;
            let base = crate::compat::cpp_try!(self.array_base(where_, location));
            if size != 1 {
                let size = crate::compat::cpp_try!(self.integer(i64, size));
                offset = crate::compat::cpp_try!(self.binary(
                    super::super::lowir_types_h::BinaryOp::Mul,
                    i64,
                    &offset,
                    &size,
                    0,
                ));
            }
            let throws = crate::compat::cpp_try!(self.destructor_may_throw(element));
            let guard = crate::compat::cpp_try!(self.open_unwind_guard(throws, kNoId));
            let object = crate::compat::cpp_try!(self.index(
                Type::scalar(TypeKind::I8),
                super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                base,
                &offset,
            ))
            .value;
            crate::compat::cpp_try!(self.destroy(element, object, location, false));
            crate::compat::cpp_try!(self.close_unwind_guard(guard));
            crate::compat::cpp_try!(self.jump(cleanup));
            self.place_unwind_guard(guard);
            crate::compat::cpp_try!(self.place(resume));
            crate::compat::cpp_try!(self.element_exit());
        }
        crate::compat::cpp_try!(self.place(end));
        Ok(())
    }
    pub fn place_unexpected_landing(&self) -> Result<(), EmissionFailure> {
        let pointer = self.program_.pointer_type();
        let i32 = Type::scalar(TypeKind::I32);
        crate::compat::cpp_try!(self.place(self.terminate_landing_.get()));
        let mut filter = make_instruction(Opcode::EhFilter, Type::scalar(TypeKind::Void));
        filter.immediate = -1;
        filter.flags |= super::super::lowir_types_h::IF_SELECTOR.0;
        self.scratch_.clear();
        for &ty in self.unexpected_specification_.get().must().types {
            let caught = if ty.is_reference() {
                ty.element_type().must()
            } else {
                ty
            };
            let symbol =
                crate::compat::cpp_try!(self.handler_type_information(caught.unqualified_type()));
            crate::compat::cpp_try!(self.scratch_.push(Value::symbol(symbol)));
        }
        filter.extra_first = crate::compat::cpp_try!(
            self.scratch_
                .with_slice(|operands| self.builder_.add_operands(operands))
        );
        filter.extra_count = self.scratch_.len() as u32;
        crate::compat::cpp_try!(self.emit(&filter));
        let selector = super::super::function_lowering_h::RValue {
            value: crate::compat::cpp_try!(self.emit_value(
                make_instruction(Opcode::ExceptionSelector, i32),
                Type::scalar(TypeKind::I64),
            )),
            r#type: i32,
        };
        let violated = crate::compat::cpp_try!(self.new_block(BlockKind::FunctionExceptionAction));
        let allowed = crate::compat::cpp_try!(self.new_block(BlockKind::FunctionExceptionResume));
        let minus_one = crate::compat::cpp_try!(self.integer(i32, u64::MAX));
        let test = crate::compat::cpp_try!(self.compare(
            super::super::lowir_types_h::ComparePredicate::Eq,
            i32,
            &selector,
            &minus_one,
        ));
        crate::compat::cpp_try!(self.branch(&test, violated, allowed));
        crate::compat::cpp_try!(self.place(violated));
        let exception = crate::compat::cpp_try!(
            self.emit_value(make_instruction(Opcode::Exception, pointer), pointer)
        );
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.lowering_.counters_.instructions.get();
            counter.pre_increment();
            self.lowering_.counters_.instructions.set(counter);
        }
        let callee =
            crate::compat::cpp_try!(self.lowering_.runtime_function(
                super::super::program_lowering_h::RuntimeFunction::CallUnexpected
            ));
        crate::compat::cpp_try!(self.builder_.call(
            Type::scalar(TypeKind::Void),
            Value::symbol(callee),
            std::slice::from_ref(&exception),
            kNoId,
            0,
            0,
        ));
        self.terminated_.set(true);
        crate::compat::cpp_try!(self.place(allowed));
        self.terminate(&make_instruction(
            Opcode::Resume,
            Type::scalar(TypeKind::Void),
        ))
    }
    #[inline(never)]
    pub fn place_terminate_landing(&self) -> Result<(), EmissionFailure> {
        if self.terminate_landing_.get() == kNoId {
            return Ok(());
        }
        crate::compat::cpp_try!(self.flush_deferred());
        if self.unexpected_specification_.get().is_some() {
            return self.place_unexpected_landing();
        }
        let pointer = self.program_.pointer_type();
        let action = crate::compat::cpp_try!(self.new_block(BlockKind::FunctionExceptionAction));
        crate::compat::cpp_try!(self.place(self.terminate_landing_.get()));
        let mut catch_all = make_instruction(Opcode::EhCatchAll, Type::scalar(TypeKind::Void));
        catch_all.immediate = 1;
        catch_all.flags |= super::super::lowir_types_h::IF_SELECTOR.0;
        crate::compat::cpp_try!(self.emit(&catch_all));
        if self.exception_slot_.get() == kNoId {
            let stored = crate::compat::cpp_try!(self.generated_slot(
                super::super::lowir_local_kinds_h::SlotKind::FunctionException,
                pointer,
            ));
            self.exception_slot_.set(stored);
        }
        let mut slot: super::super::function_lowering_h::Place = crate::compat::zeroed::zeroed();
        slot.storage = Value::slot(self.exception_slot_.get());
        let exception = super::super::function_lowering_h::RValue {
            value: crate::compat::cpp_try!(
                self.emit_value(make_instruction(Opcode::Exception, pointer), pointer)
            ),
            r#type: pointer,
        };
        crate::compat::cpp_try!(self.store(pointer, &exception, &slot));
        crate::compat::cpp_try!(self.jump(action));
        crate::compat::cpp_try!(self.place(action));
        let argument = crate::compat::cpp_try!(self.load(pointer, &slot)).value;
        #[cfg(not(feature = "telemetry-off"))]
        {
            self.lowering_
                .counters_
                .instructions
                .set(self.lowering_.counters_.instructions.get().wrapping_add(1));
        }
        #[cfg(feature = "telemetry-off")]
        {
            let mut counter = self.lowering_.counters_.instructions.get();
            counter.pre_increment();
            self.lowering_.counters_.instructions.set(counter);
        }
        let callee = crate::compat::cpp_try!(self.lowering_.terminate_helper());
        crate::compat::cpp_try!(self.builder_.call(
            Type::scalar(TypeKind::Void),
            Value::symbol(callee),
            std::slice::from_ref(&argument),
            kNoId,
            0,
            0,
        ));
        self.guard_returns_.set(false);
        crate::compat::cpp_try!(self.zero_return(true));
        self.guard_returns_.set(true);
        self.patch_fallback_slots()
    }
    #[inline(never)]
    pub fn subobject_constructed(
        &self,
        subobject: &super::super::function_lowering_h::Subobject<'u>,
        _location: u32,
    ) -> Result<(), EmissionFailure> {
        if self.constructor_region_.get() {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        let block = crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorCleanup));
        let entry = if self.body_detached_.get() {
            crate::compat::cpp_try!(self.new_block(BlockKind::ConstructorCleanupEntry))
        } else {
            kNoId
        };
        let previous = if !self.constructor_region_.get() {
            kNoId
        } else if self.body_detached_.get() {
            self.constructor_entry_.get()
        } else {
            self.constructor_cleanup_.get()
        };
        crate::compat::cpp_try!(self.deferred_.push(
            super::super::function_lowering_h::DeferredCleanup {
                block,
                subobject: *subobject,
                tail: previous,
                entry,
                contexts: self.eh_contexts_.len(),
            },
        ));
        crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, block));
        self.constructor_region_.set(true);
        self.constructor_cleanup_.set(block);
        if self.body_detached_.get() {
            self.constructor_entry_.set(entry);
            self.body_target_.set(entry);
            self.body_depth_.set(self.eh_contexts_.len());
        }
        if self.eh_contexts_.is_empty() {
            self.resume_block_.set(kNoId);
            self.conditional_resume_.set(kNoId);
            for i in 0..self.cleanups_.len() {
                self.cleanups_.update_at(i, |cleanup| {
                    cleanup.unwind = kNoId;
                    cleanup.conditional = kNoId;
                });
            }
        } else if self.function_try_subobjects() {
            self.eh_contexts_.update_at(0, |updated| {
                updated.chain = [0, 0];
            });
            for i in 0..self.cleanups_.len() {
                self.cleanups_.update_at(i, |cleanup| {
                    cleanup.eh_marked = 0;
                    cleanup.eh_unmarked = 0;
                });
            }
        }
        Ok(())
    }
    #[inline(never)]
    pub fn destructor_epilogue(&self, location: u32) -> Result<(), EmissionFailure> {
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorEnd));
        let count = self.subobjects_.len();
        let i64 = Type::scalar(TypeKind::I64);
        let mut progress: super::super::function_lowering_h::Place =
            crate::compat::zeroed::zeroed();
        progress.storage = Value::slot(self.destructor_progress_.get());
        for i in 0..count {
            if i + 1 == count {
                let subobject = self.subobjects_.at(i);
                crate::compat::cpp_try!(self.destroy_subobject(&subobject, location, false));
                break;
            }
            if self.destructor_progress_.get() != kNoId {
                let next = crate::compat::cpp_try!(self.integer(i64, (i + 1) as u64));
                crate::compat::cpp_try!(self.store(i64, &next, &progress));
                crate::compat::cpp_try!(
                    self.emit_marker(Opcode::EhCleanup, self.destructor_cleanup_.get())
                );
                let subobject = self.subobjects_.at(i);
                crate::compat::cpp_try!(self.destroy_subobject(&subobject, location, false));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                continue;
            }
            let cleanup =
                crate::compat::cpp_try!(self.new_block(BlockKind::DestructorSuffixCleanup));
            let next = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorSuffixNext));
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, cleanup));
            let subobject = self.subobjects_.at(i);
            crate::compat::cpp_try!(self.destroy_subobject(&subobject, location, false));
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            crate::compat::cpp_try!(self.jump(next));
            crate::compat::cpp_try!(self.place(cleanup));
            for k in i + 1..count {
                let subobject = self.subobjects_.at(k);
                crate::compat::cpp_try!(self.destroy_subobject(&subobject, location, true));
            }
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            crate::compat::cpp_try!(self.emit_resume(false));
            crate::compat::cpp_try!(self.place(next));
        }
        crate::compat::cpp_try!(self.jump(end));
        crate::compat::cpp_try!(self.place(self.destructor_cleanup_.get()));
        let detached = self.body_entry_.get() != kNoId;
        if detached {
            crate::compat::cpp_try!(self.open_detached_cleanup(self.body_entry_.get()));
        }
        if self.destructor_progress_.get() == kNoId {
            for i in 0..self.subobjects_.len() {
                let subobject = self.subobjects_.at(i);
                crate::compat::cpp_try!(self.destroy_subobject(&subobject, location, true));
            }
            crate::compat::cpp_try!(self.close_detached_cleanup(detached));
            crate::compat::cpp_try!(self.place(end));
            return Ok(());
        }
        let mut chain = Vec::new();
        crate::compat::cpp_try!(vector::resize(&mut chain, count, 0u32));
        for chain_entry in chain[..count].iter_mut() {
            *chain_entry =
                crate::compat::cpp_try!(self.new_block(BlockKind::DestructorSuffixCleanup));
        }
        self.scratch_.clear();
        for (i, chain_entry) in chain[..count].iter().enumerate() {
            let value = crate::compat::cpp_try!(self.integer(i64, i as u64)).value;
            crate::compat::cpp_try!(self.scratch_.push(value));
            crate::compat::cpp_try!(self.scratch_.push(Value::block(*chain_entry)));
        }
        let mut dispatch = make_instruction(Opcode::Switch, Type::scalar(TypeKind::Void));
        dispatch.ops[0] = crate::compat::cpp_try!(self.load(i64, &progress)).value;
        dispatch.ops[1] = Value::block(chain[0]);
        let extra = self
            .scratch_
            .with_slice(|operands| self.builder_.add_operands(operands));
        dispatch.extra_first = crate::compat::cpp_try!(extra);
        dispatch.extra_count = self.scratch_.len() as u32;
        crate::compat::cpp_try!(self.terminate(&dispatch));
        for i in 0..count {
            crate::compat::cpp_try!(self.place(chain[i]));
            let subobject = self.subobjects_.at(i);
            crate::compat::cpp_try!(self.destroy_subobject(&subobject, location, true));
            if i + 1 < count {
                crate::compat::cpp_try!(self.jump(chain[i + 1]));
                continue;
            }
            crate::compat::cpp_try!(self.close_detached_cleanup(detached));
        }
        self.place(end)
    }
}
