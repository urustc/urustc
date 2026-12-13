use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn zero_bytes(
        &self,
        object: Value,
        size: u64,
        alignment: u64,
    ) -> Result<(), EmissionFailure> {
        if size == 0 {
            return Ok(());
        }
        let mut inst = super::super::lowir_builder_cpp::make_instruction(
            Opcode::ZeroInit,
            IrType::scalar(IrKind::Void),
        );
        inst.ops[0] = object;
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
pub(super) fn CaptureInitializer<'u>(initializer: RefNode<'u, Initializer>) -> Node<'u, Expr> {
    if initializer.kind == InitializerKind::Parenthesized {
        initializer.get().arguments.as_nodes()[0].must()
    } else {
        initializer.get().expression.get().must()
    }
}
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn closure_capture(
        &self,
        entity: Option<GraphRef<'u, Entity>>,
        capture_member: &'u VariableEntity,
        constructor: Option<&'u FunctionEntity>,
        initializer: Option<RefNode<'u, Initializer>>,
        member: &Place,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let ty = capture_member.base.r#type.get().must();
        if let Some(initializer) = initializer {
            if ClassOfRef(ty).is_none() && BracedList(initializer).is_none() {
                let storage = self.lowering_.storage_type(ty)?;
                let value = self.operand(
                    CaptureInitializer(initializer),
                    ConversionContext::Initialization,
                )?;
                let value = self.fit(&value, ty)?;
                self.store(storage, &value, member)?;
            } else {
                self.construct(
                    ty,
                    member.storage,
                    Some(initializer),
                    constructor,
                    EntryVariant::Complete,
                    location,
                )?;
            }
            return Ok(());
        }
        let mut source: Place = zeroed();
        if let Some(entity) = entity {
            source = self.variable_place(Some(entity), entity.get().r#type.get(), location)?;
        } else {
            source.storage = self.object_pointer_as(ClassOfRef(ty).must(), location)?;
        }
        if let Some(constructor) = constructor
            && ty.kind != TypeKind::Array
        {
            let from = self.address_of(&source)?;
            self.construct_from(constructor, member.storage, from, location)?;
        } else if let Some(constructor) = constructor
            && !self.copies_storage(constructor)?
        {
            let from = self.address_of(&source)?;
            self.copy_array_elements(
                ty,
                Some(constructor),
                (member.storage, from),
                location,
                None,
                None,
            )?;
        } else if ClassOfRef(ty).is_some() || ty.kind == TypeKind::Array {
            let from = self.address_of(&source)?;
            self.copy_object(Some(ty), from, member.storage, location)?;
        } else {
            let storage = self.lowering_.storage_type(ty)?;
            let load_type = self.lowering_.storage_type(ty)?;
            let value = self.load(load_type, &source)?;
            self.store(storage, &value, member)?;
        }
        Ok(())
    }
    #[inline(never)]
    pub fn closure_object(
        &self,
        lambda: Node<'u, LambdaExpr>,
        object: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let closure_class =
            ClassOfRef(lambda.get().base_.facts.get().must().r#type.get().must()).must();
        let Some(facts) = self
            .lowering_
            .unit_graph()
            .closure_facts_ref(ptr::from_ref(closure_class))
        else {
            return Ok(());
        };
        let pointer = self.program_.pointer_type();
        let this_member = facts.this_member.get();
        let first = u32::from(this_member.is_some());
        let copied_this =
            this_member.is_some_and(|member| ClassOfRef(member.base.r#type.get().must()).is_some());
        #[derive(Clone, Copy)]
        struct CaptureSpec<'u> {
            entity: Option<GraphRef<'u, Entity>>,
            member: &'u VariableEntity,
            constructor: Option<&'u FunctionEntity>,
            initializer: Option<RefNode<'u, Initializer>>,
        }
        let this_capture = this_member
            .filter(|_| copied_this)
            .map(|member| CaptureSpec {
                entity: None,
                member,
                constructor: facts.this_constructor.get(),
                initializer: None,
            });
        let captures = facts.capture_slice();
        let count = facts.capture_count().wrapping_add(first);
        let copy_throws = |f: &Self, capture: CaptureSpec<'u>| -> Result<bool, EmissionFailure> {
            if capture.initializer.is_some()
                && capture
                    .entity
                    .must()
                    .downcast::<VariableEntity>()
                    .must()
                    .get()
                    .throwing_initializer()
                    .get()
            {
                return Ok(true);
            }
            let Some(constructor) = capture.constructor else {
                return Ok(false);
            };
            let ty = capture.member.base.r#type.get().must();
            Ok(!ty.is_reference()
                && crate::compat::cpp_try!(f.call_may_throw(Some(constructor)))
                && !crate::compat::cpp_try!(f.copies_storage(constructor)))
        };
        let mut last_throwing = 0;
        for i in first..count {
            let raw = &captures[(i - first) as usize];
            let spec = CaptureSpec {
                entity: raw.entity.handle(),
                member: raw.member.get().must(),
                constructor: raw.constructor.get(),
                initializer: raw.initializer.ref_node(),
            };
            if crate::compat::cpp_try!(copy_throws(self, spec)) {
                last_throwing = i;
            }
        }
        let tracking = !self.static_initializer_.get();
        let members = self.cleanups_.len();
        let mut tracked = false;
        let mut pending = false;
        for i in 0..count {
            let is_this = i < first;
            let capture = if is_this {
                this_capture
            } else {
                let raw = &captures[(i - first) as usize];
                Some(CaptureSpec {
                    entity: raw.entity.handle(),
                    member: raw.member.get().must(),
                    constructor: raw.constructor.get(),
                    initializer: raw.initializer.ref_node(),
                })
            };
            let offset = crate::compat::cpp_try!(self.lowering_.member_offset(
                if is_this {
                    this_member.must()
                } else {
                    capture.must().member
                },
                location,
            ));
            let mut member: Place = zeroed();
            member.storage = if offset == 0 {
                object
            } else {
                self.field_address(object, offset)?
            };
            let ty = capture.map(|c| c.member.base.r#type.get().must());
            if pending
                && let Some(c) = capture
                && copy_throws(self, c)?
            {
                self.closure_member_region()?;
                pending = false;
            }
            if let Some(ty) = ty
                && !ty.is_reference()
            {
                let c = capture.must();
                self.closure_capture(
                    c.entity,
                    c.member,
                    c.constructor,
                    c.initializer,
                    &member,
                    location,
                )?;
                if tracking && i < last_throwing && Self::needs_destruction(ty) {
                    let mut cleanup: Cleanup<'u> = zeroed();
                    cleanup.storage = member.storage;
                    cleanup.r#type = Some(ty);
                    cleanup.unwind = kNoId;
                    cleanup.shared_return = kNoId;
                    cleanup.conditional = kNoId;
                    cleanup.flag = kNoId;
                    cleanup.member = true;
                    crate::compat::cpp_try!(self.cleanups_.push(cleanup));
                    tracked = true;
                    pending = true;
                }
                continue;
            }
            let value = if is_this {
                crate::compat::cpp_try!(
                    self.object_pointer_as(
                        ClassOfRef(
                            this_member
                                .must()
                                .base
                                .r#type
                                .get()
                                .must()
                                .element_type()
                                .must(),
                        )
                        .must(),
                        location,
                    )
                )
            } else if let Some(initializer) = capture.must().initializer {
                self.bind_reference(
                    Self::reference_initializer(CaptureInitializer(initializer)),
                    ty.must(),
                    ConversionContext::Initialization,
                    false,
                )?
            } else {
                let entity = capture.must().entity.must();
                let source = crate::compat::cpp_try!(self.variable_place(
                    Some(entity),
                    entity.get().r#type.get(),
                    location,
                ));
                crate::compat::cpp_try!(self.address_of(&source))
            };
            crate::compat::cpp_try!(self.store(
                pointer,
                &RValue {
                    value,
                    r#type: pointer,
                },
                &member,
            ));
        }
        if !tracked {
            return Ok(());
        }
        crate::compat::cpp_try!(self.close_region());
        let mut kept = members;
        let mut below = false;
        let mut i = members;
        while i < self.cleanups_.len() {
            if self.cleanups_.at(i).member {
                below = true;
                i += 1;
                continue;
            }
            let mut cleanup = self.cleanups_.at(i);
            if below {
                cleanup.unwind = kNoId;
                cleanup.shared_return = kNoId;
                cleanup.conditional = kNoId;
                cleanup.eh_marked = 0;
                cleanup.eh_unmarked = 0;
            }
            self.cleanups_.set_at(kept, cleanup);
            kept += 1;
            i += 1;
        }
        self.cleanups_.truncate(kept);
        Ok(())
    }
    pub fn closure_member_region(&self) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.close_region());
        self.eager_pending_.set(false);
        let construction = self.construction_.get();
        self.construction_.set(false);
        crate::compat::cpp_try!(self.open_region(false, true));
        self.construction_.set(construction);
        Ok(())
    }
    #[inline(never)]
    pub(in super::super) fn initialize_array_copy(
        &self,
        ty: &'u Type,
        place: &Place,
        init: RefNode<'u, Initializer>,
        constructor: Option<&'u FunctionEntity>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let expression = array_copy_source(init);
        let destination = crate::compat::cpp_try!(self.address_of(place));
        let facts = expression.get().facts.get().must();
        if facts.category() == ValueCategory::PRValue {
            return self.materialize_prvalue(expression, destination, location);
        }
        let source = crate::compat::cpp_try!(self.address(expression));
        let mut from = facts.r#type.get().must();
        let mut element = ty;
        while element.kind == TypeKind::Array {
            from = from.element_type().must();
            element = element.element_type().must();
        }
        if constructor.is_none() && (from.cv | element.cv) & (kVolatile | kAtomic) == 0 {
            self.copy_object(Some(ty), source, destination, location)
        } else {
            self.copy_array_elements(
                ty,
                constructor,
                (destination, source),
                location,
                Some(from),
                init.get().array_element.node(),
            )
        }
    }
    pub(super) fn copy_array_elements(
        &self,
        ty: &'u Type,
        constructor: Option<&'u FunctionEntity>,
        (destination, source): (Value, Value),
        location: u32,
        source_type: Option<&'u Type>,
        array_element: Option<Node<'u, Expr>>,
    ) -> Result<(), EmissionFailure> {
        let mut element = ty;
        let mut count = 1u64;
        while element.kind == TypeKind::Array {
            count = count.wrapping_mul(element.bound);
            element = element.element_type().must();
        }
        let size = crate::compat::cpp_try!(self.lowering_.size_of(element, location));
        let operand = self.locals_.len() as u32;
        if let Some(array_element) = array_element {
            let mut facts = array_element.get().facts.get().must();
            if facts.flags() & kUserConverted != 0 {
                facts = facts.original().must();
            }
            crate::compat::cpp_try!(
                self.local_index_
                    .set(ptr::from_ref(facts.entity.get().must()).cast(), operand)
            );
            crate::compat::cpp_try!(self.locals_.push(Local {
                slot: 0,
                reference: false,
                captured: false,
                address: Value::ZEROED,
                depth: 0,
            }));
        }
        let copy = |this: &Self, to, from| {
            if let Some(array_element) = array_element {
                this.locals_.update_at(operand as usize, |local| {
                    local.address = from;
                });
                return this.call_constructor(
                    constructor.must(),
                    to,
                    array_element,
                    array_element.get().facts.get().must().conversion.borrow(),
                    location,
                    false,
                );
            }
            if let Some(constructor) = constructor {
                return this.construct_from(constructor, to, from, location);
            }
            let mut input: Place = zeroed();
            let mut target: Place = zeroed();
            input.storage = from;
            target.storage = to;
            Self::qualify(&mut input, source_type.must());
            Self::qualify(&mut target, element);
            let storage = crate::compat::cpp_try!(this.lowering_.storage_type(element));
            let value = crate::compat::cpp_try!(this.load(storage, &input));
            this.store(storage, &value, &target)
        };
        let mut throws = false;
        let defaults =
            crate::compat::cpp_try!(self.element_temporaries(constructor, Some(&mut throws)));
        let temporaries = defaults
            || (array_element.is_some()
                && crate::compat::cpp_try!(self.creates_temporaries(
                    array_element,
                    None,
                    false,
                    None,
                )));
        throws = throws
            || (array_element.is_some() && crate::compat::cpp_try!(self.may_throw(array_element)));
        let guarded = Self::needs_destruction(element) && throws;
        if temporaries && throws && count <= 8 {
            crate::compat::cpp_try!(self.before_throwing_call());
        }
        let mut covered = usize::MAX;
        if count <= 8 {
            for i in 0..count {
                if i == 0 || !guarded {
                    let scope =
                        crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, true));
                    let from = crate::compat::cpp_try!(self.element_address(source, i, size));
                    let to = crate::compat::cpp_try!(self.element_address(destination, i, size));
                    crate::compat::cpp_try!(copy(self, to, from));
                    crate::compat::cpp_try!(self.end_element_temporaries(&scope));
                    continue;
                }
                crate::compat::cpp_try!(self.enclose_element_region(&mut covered));
                let dispatch =
                    crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindDispatch));
                let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, dispatch));
                self.explicit_regions_.set(self.explicit_regions_.get() + 1);
                let scope =
                    crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, false));
                let from = crate::compat::cpp_try!(self.element_address(source, i, size));
                let to = crate::compat::cpp_try!(self.element_address(destination, i, size));
                crate::compat::cpp_try!(copy(self, to, from));
                crate::compat::cpp_try!(self.end_element_temporaries(&scope));
                self.explicit_regions_.set(self.explicit_regions_.get() - 1);
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                let segment = self.region_segment_.get();
                self.region_segment_
                    .set(segment && !self.region_open_.get());
                crate::compat::cpp_try!(self.jump(next));
                crate::compat::cpp_try!(self.place(dispatch));
                let mut j = i;
                while j != 0 {
                    j -= 1;
                    let address =
                        crate::compat::cpp_try!(self.element_address(destination, j, size));
                    crate::compat::cpp_try!(self.destroy(element, address, location, false));
                }
                crate::compat::cpp_try!(self.emit_resume(false));
                self.region_segment_.set(segment);
                crate::compat::cpp_try!(self.place(next));
            }
            return Ok(());
        }
        let i8 = IrType::scalar(IrKind::I8);
        let i64 = IrType::scalar(IrKind::I64);
        let mut index_slot: Place = zeroed();
        index_slot.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::CopyArrayIndex, i64)
        ));
        let zero = crate::compat::cpp_try!(self.integer(i64, 0));
        crate::compat::cpp_try!(self.store(i64, &zero, &index_slot));
        if throws {
            crate::compat::cpp_try!(self.before_throwing_call());
        }
        let segment = self.region_segment_.get();
        if guarded {
            crate::compat::cpp_try!(self.enclose_element_region(&mut covered));
            self.region_segment_
                .set(segment && !self.region_open_.get());
        }
        let condition = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayCond));
        let body = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayBody));
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayEnd));
        crate::compat::cpp_try!(self.jump(condition));
        crate::compat::cpp_try!(self.place(condition));
        let current = crate::compat::cpp_try!(self.load(i64, &index_slot));
        let count = crate::compat::cpp_try!(self.integer(i64, count));
        let test =
            crate::compat::cpp_try!(self.compare(ComparePredicate::Ult, i64, &current, &count));
        crate::compat::cpp_try!(self.branch(&test, body, end));
        crate::compat::cpp_try!(self.place(body));
        let mut cleanup = kNoId;
        if guarded {
            cleanup = crate::compat::cpp_try!(self.new_block(BlockKind::CopyArrayCleanup));
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhCleanup, cleanup));
            self.explicit_regions_.set(self.explicit_regions_.get() + 1);
        }
        let offset = if size != 1 {
            let size = crate::compat::cpp_try!(self.integer(i64, size));
            crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &current, &size, 0))
        } else {
            current
        };
        let scope = crate::compat::cpp_try!(self.begin_element_temporaries(temporaries, false));
        let from = crate::compat::cpp_try!(self.index(
            i8,
            super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            source,
            &offset,
        ))
        .value;
        let to = crate::compat::cpp_try!(self.index(
            i8,
            super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
            destination,
            &offset,
        ))
        .value;
        crate::compat::cpp_try!(copy(self, to, from));
        crate::compat::cpp_try!(self.end_element_temporaries(&scope));
        if guarded {
            self.explicit_regions_.set(self.explicit_regions_.get() - 1);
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
            let constructed = crate::compat::cpp_try!(self.load(i64, &index_slot));
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            let test = crate::compat::cpp_try!(self.compare(
                ComparePredicate::Ne,
                i64,
                &constructed,
                &zero,
            ));
            crate::compat::cpp_try!(self.branch(&test, cleanup_body, resume));
            crate::compat::cpp_try!(self.place(cleanup_body));
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            let last =
                crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &constructed, &one, 0));
            crate::compat::cpp_try!(self.store(i64, &last, &index_slot));
            let last_offset = if size != 1 {
                let size = crate::compat::cpp_try!(self.integer(i64, size));
                crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &last, &size, 0))
            } else {
                last
            };
            let at = crate::compat::cpp_try!(self.index(
                i8,
                super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                destination,
                &last_offset,
            ))
            .value;
            crate::compat::cpp_try!(self.destroy(element, at, location, false));
            crate::compat::cpp_try!(self.jump(cleanup));
            crate::compat::cpp_try!(self.place(resume));
            crate::compat::cpp_try!(self.emit_resume(false));
        }
        self.region_segment_.set(segment);
        crate::compat::cpp_try!(self.place(end));
        Ok(())
    }
    #[inline(never)]
    pub fn finalize_global(&self, finalizer: &Finalizer) -> Result<(), EmissionFailure> {
        let mut storage: Place = zeroed();
        storage.storage = Value::symbol(finalizer.global);
        let callee = Value::symbol(finalizer.destructor);
        let mut skip = kNoId;
        if finalizer.constructed != kNoId {
            let i8 = IrType::scalar(IrKind::I8);
            let mut flag: Place = zeroed();
            flag.storage = Value::symbol(finalizer.constructed);
            let destroy_block = crate::compat::cpp_try!(self.new_block(BlockKind::RefDestroy));
            skip = crate::compat::cpp_try!(self.new_block(BlockKind::RefDestroyDone));
            let flag = crate::compat::cpp_try!(self.load(i8, &flag));
            crate::compat::cpp_try!(self.branch(&flag, destroy_block, skip));
            crate::compat::cpp_try!(self.place(destroy_block));
        } else if finalizer.guard != kNoId {
            let i64 = IrType::scalar(IrKind::I64);
            let mut flag: Place = zeroed();
            flag.storage = Value::symbol(finalizer.guard);
            let mut reached: Place = zeroed();
            reached.storage = crate::compat::cpp_try!(self.address_of(&flag));
            let destroy_block =
                crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticDestroy));
            skip = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticFiniNext));
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            let reached = crate::compat::cpp_try!(self.load(i64, &reached));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &reached, &zero,));
            crate::compat::cpp_try!(self.branch(&test, destroy_block, skip));
            crate::compat::cpp_try!(self.place(destroy_block));
        }
        if finalizer.count > 8 {
            let i64 = IrType::scalar(IrKind::I64);
            let base = crate::compat::cpp_try!(self.address_of(&storage));
            let mut index_slot: Place = zeroed();
            index_slot.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::DestructorArrayIndex, i64)
            ));
            let count = crate::compat::cpp_try!(self.integer(i64, finalizer.count));
            crate::compat::cpp_try!(self.store(i64, &count, &index_slot));
            let condition = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayCond));
            let body = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayBody));
            let end = crate::compat::cpp_try!(self.new_block(BlockKind::DestructorArrayEnd));
            crate::compat::cpp_try!(self.jump(condition));
            crate::compat::cpp_try!(self.place(condition));
            let remaining = crate::compat::cpp_try!(self.load(i64, &index_slot));
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            let test =
                crate::compat::cpp_try!(
                    self.compare(ComparePredicate::Ne, i64, &remaining, &zero,)
                );
            crate::compat::cpp_try!(self.branch(&test, body, end));
            crate::compat::cpp_try!(self.place(body));
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            let last =
                crate::compat::cpp_try!(self.binary(BinaryOp::Sub, i64, &remaining, &one, 0));
            crate::compat::cpp_try!(self.store(i64, &last, &index_slot));
            let mut offset = last;
            if finalizer.element_size != 1 {
                let size = crate::compat::cpp_try!(self.integer(i64, finalizer.element_size));
                offset =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Mul, i64, &offset, &size, 0));
            }
            let object = crate::compat::cpp_try!(self.index(
                IrType::scalar(IrKind::I8),
                super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                base,
                &offset,
            ))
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
            crate::compat::cpp_try!(self.builder_.call(
                IrType::scalar(IrKind::Void),
                callee,
                std::slice::from_ref(&object),
                kNoId,
                0,
                0,
            ));
            crate::compat::cpp_try!(self.jump(condition));
            crate::compat::cpp_try!(self.place(end));
        }
        let base = if finalizer.reference_temporary && finalizer.array && finalizer.count <= 8 {
            crate::compat::cpp_try!(self.address_of(&storage))
        } else {
            Value::none()
        };
        let mut i = finalizer.count;
        while finalizer.count <= 8 && i != 0 {
            i -= 1;
            let mut object = if base.is(ValueKind::None) {
                crate::compat::cpp_try!(self.address_of(&storage))
            } else {
                base
            };
            if !base.is(ValueKind::None) {
                let offset = crate::compat::cpp_try!(self.integer(
                    IrType::scalar(IrKind::I64),
                    i.wrapping_mul(finalizer.element_size),
                ));
                object = crate::compat::cpp_try!(self.index(
                    IrType::scalar(IrKind::I8),
                    super::super::ir_symbol_model_h::IPK_ARRAY_ELEMENT.0,
                    base,
                    &offset,
                ))
                .value;
            } else if finalizer.array {
                object = crate::compat::cpp_try!(self.element_address(
                    object,
                    i,
                    finalizer.element_size,
                ));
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
            if self.terminated_.get() {
                let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
                crate::compat::cpp_try!(self.place(block));
            }
            crate::compat::cpp_try!(self.builder_.call(
                IrType::scalar(IrKind::Void),
                callee,
                std::slice::from_ref(&object),
                kNoId,
                0,
                0,
            ));
        }
        if skip != kNoId {
            crate::compat::cpp_try!(self.jump(skip));
            crate::compat::cpp_try!(self.place(skip));
        }
        Ok(())
    }
    #[inline(never)]
    pub fn destroy_cleanups(
        &self,
        depth: usize,
        returning: bool,
        contexts: usize,
    ) -> Result<(), EmissionFailure> {
        let mut placed = false;
        let mut context = self.eh_contexts_.len();
        let mut i = self.cleanups_.len();
        loop {
            while context > contexts && self.eh_contexts_.at(context - 1).floor >= i {
                let pending = self.chain_blocks_.len();
                crate::compat::cpp_try!(self.exit_context(context - 1));
                placed = placed || self.chain_blocks_.len() != pending;
                context -= 1;
            }
            if i == depth {
                break;
            }
            if !returning || !self.cleanups_.at(i - 1).result {
                let handler = crate::compat::cpp_try!(self.lexical_handler(i - 1, context));
                let cleanup = self.cleanups_.at(i - 1);
                crate::compat::cpp_try!(self.destroy_local(&cleanup, handler, false));
            }
            i -= 1;
        }
        if !placed {
            return Ok(());
        }
        let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
        crate::compat::cpp_try!(self.jump(next));
        crate::compat::cpp_try!(self.place_chain_blocks());
        crate::compat::cpp_try!(self.place(next));
        Ok(())
    }
    pub fn leave_scope(&self, depth: usize) -> Result<(), EmissionFailure> {
        if !self.terminated_.get() {
            crate::compat::cpp_try!(self.destroy_cleanups(depth, false, usize::MAX));
        }
        self.cleanups_.truncate(depth);
        Ok(())
    }
    pub(super) fn begin_initializer_view(
        &self,
        init: Option<InitView<'_, 'u>>,
        constructor: Option<&'u FunctionEntity>,
    ) -> Result<bool, EmissionFailure> {
        if let (Some(InitView::Initializer(init)), Some(constructor)) = (init, constructor) {
            return self.begin_initializer(Some(init), constructor);
        }
        let Some(init) = init else {
            return Ok(false);
        };
        if self.full_expression_.get() {
            return Ok(false);
        }
        let caller = crate::compat::cpp_try!(self.caller_destroys(constructor));
        if init.kind() != InitializerKind::Parenthesized {
            self.forced_temporaries_.set(caller);
            let region = crate::compat::cpp_try!(self.begin_full_expression(
                init.expression(),
                false,
                false,
            ));
            self.forced_temporaries_.set(false);
            return Ok(region);
        }
        let arguments = init.arguments();
        let mut made = caller;
        let mut throws = false;
        for argument in arguments {
            made = made
                || crate::compat::cpp_try!(self.creates_temporaries(*argument, None, false, None));
            throws = throws || crate::compat::cpp_try!(self.may_throw(*argument));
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
            crate::compat::cpp_try!(self.begin_tracking(arguments, false, false));
            return Ok(true);
        }
        let mut calls = CallTemporaries {
            member_template: false,
            throwing_destructor: false,
            root: false,
        };
        let mut found = false;
        for argument in arguments {
            found = crate::compat::cpp_try!(self.creates_temporaries(
                *argument,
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
        {
            let stored = if calls.member_template {
                0
            } else {
                self.cleanups_.len()
            };
            self.segment_floor_.set(stored);
        }
        Ok(true)
    }
    #[inline(never)]
    pub fn local_object(
        &self,
        variable: GraphRef<'u, VariableEntity>,
        place: &Place,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
        object_type: Option<&'u Type>,
        initialization: Option<&StaticInitialization<'u>>,
    ) -> Result<(), EmissionFailure> {
        let declaration = variable.get();
        let ty = object_type.unwrap_or_else(|| declaration.base.r#type.get().must());
        if declaration
            .constructor
            .get()
            .is_some_and(|constructor| constructor.is_consteval().get())
        {
            return self.copy_immediate_object(declaration, ty, place, location);
        }
        let array_source = initializer
            .filter(|init| init.array_copy.get())
            .map(array_copy_source);
        let mut list = if array_source.is_none() {
            initializer.and_then(BracedList)
        } else {
            None
        };
        let source = if let Some(array_source) = array_source {
            Some(WithoutParentheses(array_source))
        } else if let Some(init) = initializer
            && init.kind == InitializerKind::Assign
        {
            Some(WithoutParentheses(init.get().expression.get().must()))
        } else {
            None
        };
        if crate::compat::cpp_try!(self.try_copy_constexpr_object(
            declaration,
            ty,
            place,
            location,
            source
        )) {
            return Ok(());
        }
        let staged = source
            .and_then(|source| source.get().facts.get())
            .and_then(|facts| facts.conversion.borrow());
        if Self::conversion_function(staged)
            && ty.kind != TypeKind::Array
            && IsAggregateClass(ClassOfRef(ty).must())
            && !crate::compat::cpp_try!(
                self.lowering_
                    .indirect_result_function(staged.must().constructor.borrow().must())
            )
        {
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            crate::compat::cpp_try!(self.generated_slot(SlotKind::Argobj, storage));
        }
        let mut elided = if ty.kind != TypeKind::Array
            && let Some(cast) = source.and_then(|source| source.downcast::<FunctionalCastExpr>())
            && let facts = cast.get().base_.facts.get().must()
            && facts.entity.is_null()
            && ptr::eq(
                facts.r#type.get().must().unqualified_type(),
                ty.unqualified_type(),
            )
            && IsAggregateClass(ClassOfRef(ty).must())
        {
            functional_cast_list(cast)
        } else {
            None
        };
        if list.is_none() && elided.is_some_and(|elided| !elided.elements.is_empty()) {
            list = elided;
        } else {
            elided = None;
        }
        if list.is_none() && declaration.constructor.is_null() {
            list = Self::elided_list(initializer, ty);
        }
        let single = if let Some(array_source) = array_source {
            Some(array_source)
        } else if let Some(list) = list {
            Some(list.upcast())
        } else if let Some(init) = initializer {
            if init.kind == InitializerKind::Parenthesized {
                let args = init.get().arguments.as_nodes();
                if args.len() == 1 { args[0] } else { None }
            } else {
                init.get().expression.get()
            }
        } else {
            None
        };
        let first = self.cleanups_.len();
        let aggregate = list.is_some_and(|list| {
            list.get()
                .base_
                .facts
                .get()
                .is_none_or(|facts| !facts.single_class_element())
        }) && (declaration.constructor.is_null() || elided.is_some());
        let moved = if let Some(source) = source.filter(|source| source.kind == ExprKind::Cast) {
            let facts = source.get().facts.get().must();
            let declared_class = ClassOfRef(ty);
            facts.flags() & kReferenceCast != 0
                && ClassOfRef(facts.r#type.get().must()).map(ptr::from_ref)
                    == declared_class.map(ptr::from_ref)
                && match declaration.constructor.get() {
                    Some(constructor) => crate::compat::cpp_try!(self.copies_storage(constructor)),
                    None => false,
                }
                && !declared_class.must().empty.get()
        } else {
            false
        };
        let constructed = ty.kind != TypeKind::Array && !aggregate && !moved;
        if self.terminated_.get() {
            let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
            crate::compat::cpp_try!(self.place(block));
        }
        let start_block = self.builder_.insertion_block();
        let start_after = self.builder_.last_instruction(start_block);
        let object = if constructed {
            crate::compat::cpp_try!(self.address_of(place))
        } else {
            Value::none()
        };
        let region = crate::compat::cpp_try!(self.begin_local_initialization(
            declaration,
            ty,
            initializer,
            list,
            single,
            (start_block, start_after)
        ));
        let saved_extension = self.aggregate_extension_.get();
        let saved_static_object = self.static_object_.get();
        self.aggregate_extension_
            .set(if list.is_some() && !self.static_local_.get() {
                Some(variable.upcast())
            } else {
                None
            });
        let _declared_start = DeclaredStart {
            block: &self.declared_start_block_,
        };
        if self.static_local_.get() {
            self.static_object_.set(true);
        }
        if ty.kind == TypeKind::Array {
            crate::compat::cpp_try!(self.construct_array(
                ty,
                place,
                initializer,
                declaration,
                location,
            ));
        } else if let Some(list) = list
            && list
                .get()
                .base_
                .facts
                .get()
                .is_some_and(|facts| facts.flags() & kInitializerList != 0)
            && declaration.constructor.is_null()
        {
            let owner = if self.static_local_.get() {
                None
            } else {
                Some(variable.upcast())
            };
            let cls = ClassOfRef(ty);
            let address = crate::compat::cpp_try!(self.address_of(place));
            crate::compat::cpp_try!(self.initializer_list_object(
                list,
                address,
                cls,
                owner,
                self.static_local_.get(),
                location,
            ));
        } else if aggregate {
            let path = AddressPath {
                root: AddressPathRoot::Storage,
                base: place.storage,
                first_step: self.path_steps_.len(),
            };
            crate::compat::cpp_try!(self.aggregate_object(ty, &path, list, true, location));
        } else if moved {
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            let from = crate::compat::cpp_try!(self.glvalue(source.must()));
            let value = crate::compat::cpp_try!(self.load(storage, &from));
            crate::compat::cpp_try!(self.store(storage, &value, place));
        } else {
            self.declaring_.set(true);
            crate::compat::cpp_try!(self.construct(
                ty,
                object,
                initializer,
                declaration.constructor.get(),
                EntryVariant::Complete,
                location,
            ));
            self.declaring_.set(false);
        }
        self.aggregate_extension_.set(saved_extension);
        self.static_object_.set(saved_static_object);
        self.complete_local_object(
            (variable, ty),
            place,
            initialization,
            first,
            (single, aggregate),
            region,
        )
    }

    fn complete_local_object(
        &self,
        (variable, ty): (GraphRef<'u, VariableEntity>, &'u Type),
        place: &Place,
        initialization: Option<&StaticInitialization<'u>>,
        mut first: usize,
        (single, aggregate): (Option<Node<'u, Expr>>, bool),
        region: bool,
    ) -> Result<(), EmissionFailure> {
        let result = Some(variable.upcast()) == self.returned_local_.get();
        let inert = !self.static_local_.get()
            && Self::needs_destruction(ty)
            && ty.kind != TypeKind::Array
            && crate::compat::cpp_try!(
                self.lowering_
                    .destructor_does_nothing(Self::object_class(ty).must(), false)
            );
        let destroyed = !self.static_local_.get() && Self::needs_destruction(ty) && !inert;
        let mut made: Cleanup<'u> = zeroed();
        made.storage = place.storage;
        made.r#type = Some(ty);
        made.variable = Some(variable.upcast());
        made.unwind = kNoId;
        made.shared_return = kNoId;
        made.conditional = kNoId;
        let mut completed = made;
        self.completed_landing_
            .set(aggregate && self.completion_address_.get().kind != ValueKind::None);
        if self.completed_landing_.get() {
            completed.storage = self.completion_address_.get();
        }
        self.completion_address_.set(Value::none());
        let chosen = single.map(WithoutParentheses);
        if region
            && let Some(chosen) = chosen
            && chosen.kind == ExprKind::Conditional
            && self.cleanups_.len() > first
            && !self.tracked_.get().active
            && !self.region_open_.get()
            && self.explicit_regions_.get() == 0
            && self.full_expression_.get()
            && chosen.get().facts.get().must().category() == ValueCategory::PRValue
            && ClassOfRef(chosen.get().facts.get().must().r#type.get().must()).is_some()
        {
            let entry = if self.eh_contexts_.is_empty() {
                crate::compat::cpp_try!(self.unwind_entry(first))
            } else {
                crate::compat::cpp_try!(self.region_landing(first))
            };
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, entry));
            self.region_open_.set(true);
            self.eager_pending_.set(false);
            self.region_depth_.set(first);
            self.region_entry_.set(entry);
            self.regions_opened_
                .set(self.regions_opened_.get().wrapping_add(1));
            self.open_serial_.set(self.regions_opened_.get());
        }
        if let Some(initialization) = initialization {
            crate::compat::cpp_try!(
                self.complete_static_initialization(initialization, &mut first)
            );
        }
        crate::compat::cpp_try!(self.destroy_temporaries(
            first,
            true,
            if destroyed { Some(&completed) } else { None },
        ));
        self.completed_landing_.set(false);
        if region {
            crate::compat::cpp_try!(self.end_full_expression(region));
        } else {
            crate::compat::cpp_try!(self.end_construction());
        }
        if self.static_local_.get() {
            return Ok(());
        }
        if inert {
            if !result {
                crate::compat::cpp_try!(
                    self.lowering_
                        .root_destructor(Self::object_class(ty).must().destructor.get().must())
                );
            }
        } else if destroyed {
            crate::compat::cpp_try!(self.cleanups_.push(made));
            {
                let at_index = self.cleanups_.len() - 1;
                let mut updated = self.cleanups_.at(at_index);
                updated.result = result;
                self.cleanups_.set_at(at_index, updated);
            }
        }
        Ok(())
    }

    fn begin_local_initialization(
        &self,
        declaration: &'u VariableEntity,
        ty: &'u Type,
        initializer: Option<RefNode<'u, Initializer>>,
        list: Option<Node<'u, BracedInitList>>,
        single: Option<Node<'u, Expr>>,
        (start_block, start_after): (u32, u32),
    ) -> Result<bool, EmissionFailure> {
        let mut region = false;
        if single.is_some()
            && (list.is_some()
                || crate::compat::cpp_try!(self.creates_temporaries(single, None, false, None)))
        {
            let constructs = match declaration.constructor.get() {
                Some(constructor)
                    if list.is_none()
                        && ty.kind != TypeKind::Array
                        && !constructor.trivial.get() =>
                {
                    crate::compat::cpp_try!(self.call_may_throw(Some(constructor)))
                }
                _ => false,
            };
            region = crate::compat::cpp_try!(self.begin_full_expression(single, false, constructs));
            if region && self.eager_pending_.get() && self.segment_block_.get() == start_block {
                self.declared_start_block_.set(start_block);
                self.declared_start_after_.set(start_after);
            }
            if region
                && self.tracked_.get().active
                && self.tracked_.get().block == start_block
                && self.tracked_.get().first_reset == kNoId
            {
                let mut value = self.tracked_.get();
                value.after = start_after;
                self.tracked_.set(value);
            }
        } else if let Some(init) = initializer
            && init.kind == InitializerKind::Parenthesized
        {
            let mut temporaries =
                crate::compat::cpp_try!(self.caller_destroys(declaration.constructor.get()));
            for argument in init.get().arguments.as_nodes() {
                temporaries = temporaries
                    || crate::compat::cpp_try!(
                        self.creates_temporaries(*argument, None, false, None)
                    );
            }
            region = temporaries
                && crate::compat::cpp_try!(self.begin_initializer_view(
                    Some(InitView::Initializer(init)),
                    declaration.constructor.get(),
                ));
        } else if let Some(init) = initializer
            && crate::compat::cpp_try!(self.caller_destroys(declaration.constructor.get()))
        {
            region = crate::compat::cpp_try!(self.begin_initializer_view(
                Some(InitView::Initializer(init)),
                declaration.constructor.get(),
            ));
        }
        if !region {
            crate::compat::cpp_try!(self.begin_construction(initializer));
        }

        Ok(region)
    }

    fn try_copy_constexpr_object(
        &self,
        declaration: &'u VariableEntity,
        ty: &'u Type,
        place: &Place,
        location: u32,
        source: Option<Node<'u, Expr>>,
    ) -> Result<bool, EmissionFailure> {
        if !self.static_local_.get()
            && declaration.is_constexpr.get()
            && let Some(source) = source
            && source.kind == ExprKind::Id
            && let Some(facts) = source.get().facts.get()
            && let Some(origin) = facts.entity.get_as::<VariableEntity>()
            && origin.is_static.get()
            && origin.is_constexpr.get()
            && !origin.defined.get()
            && let Some(constructor) = declaration.constructor.get()
            && crate::compat::cpp_try!(self.copies_storage(constructor))
            && !Self::needs_destruction(ty)
        {
            let value = crate::compat::cpp_try!(
                self.lowering_
                    .evaluated_value(declaration)
                    .map_err(super::super::symbol_lowering_cpp::SymbolFailure::from)
            );
            let symbol = if let Some(value) = value {
                crate::compat::cpp_try!(self.lowering_.constant_temporary(Some(value), location))
            } else {
                kNoId
            };
            if symbol != kNoId {
                if self.terminated_.get() {
                    let block = crate::compat::cpp_try!(self.new_block(BlockKind::Unreachable));
                    crate::compat::cpp_try!(self.place(block));
                }
                let mut constant: Place = zeroed();
                constant.storage = Value::symbol(symbol);
                let destination = crate::compat::cpp_try!(self.address_of(place));
                let source = crate::compat::cpp_try!(self.address_of(&constant));
                crate::compat::cpp_try!(self.copy_object(Some(ty), source, destination, location));
                return Ok(true);
            }
        }

        Ok(false)
    }

    fn copy_immediate_object(
        &self,
        declaration: &'u VariableEntity,
        ty: &'u Type,
        place: &Place,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let value = crate::compat::cpp_try!(
            self.lowering_
                .evaluated_value(declaration)
                .map_err(super::super::symbol_lowering_cpp::SymbolFailure::from)
        );
        let Some(value) = value else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"an immediate constructor without a constant result",
            ))
            .into());
        };
        let mut source: Place = zeroed();
        source.storage = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.constant_temporary(Some(value), location)
        ));
        // Both addresses emit instructions. Allocate the destination temporary first.
        let destination = crate::compat::cpp_try!(self.address_of(place));
        let source_address = crate::compat::cpp_try!(self.address_of(&source));
        self.copy_object(Some(ty), source_address, destination, location)
    }

    pub fn construct_array(
        &self,
        ty: &'u Type,
        place: &Place,
        init: Option<RefNode<'u, Initializer>>,
        variable: &'u VariableEntity,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let constructor = variable.constructor.get();
        if let Some(init) = init
            && init.array_copy.get()
        {
            return self.initialize_array_copy(ty, place, init, constructor, location);
        }
        if let Some(init) = init {
            let Some(list) = BracedList(init) else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"an array of class objects initialized from an expression",
                ))
                .into());
            };
            if place.storage.is(ValueKind::Symbol) {
                let path = AddressPath {
                    root: AddressPathRoot::Storage,
                    base: place.storage,
                    first_step: self.path_steps_.len(),
                };
                crate::compat::cpp_try!(self.aggregate_array(
                    ty,
                    &path,
                    Some(list.upcast()),
                    location,
                ));
            } else {
                crate::compat::cpp_try!(self.aggregate_array_object(
                    ty,
                    place,
                    Some(list),
                    Some(variable),
                    location,
                ));
            }
            return Ok(());
        }
        if constructor.is_none_or(|constructor| constructor.trivial.get()) {
            return Ok(());
        }
        let mut count = 1u64;
        let mut element = ty;
        while element.kind == TypeKind::Array {
            count = count.wrapping_mul(element.bound);
            element = element.element_type().must();
        }
        let where_ = ArrayBase {
            place: *place,
            member: None,
        };
        crate::compat::cpp_try!(self.construct_elements(
            element,
            &where_,
            count,
            constructor,
            location,
        ));
        Ok(())
    }
    #[inline(never)]
    pub fn construct_global(
        &self,
        global: u32,
        variable: &'u VariableEntity,
        initializer: Option<RefNode<'u, Initializer>>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let mut place: Place = zeroed();
        place.storage = Value::symbol(global);
        let ty = variable.base.r#type.get().must();
        let array_source = initializer
            .filter(|init| init.array_copy.get())
            .map(array_copy_source);
        let mut list = if array_source.is_none() {
            initializer.and_then(BracedList)
        } else {
            None
        };
        if list.is_none() && variable.constructor.is_null() {
            list = Self::elided_list(initializer, ty);
        }
        {
            let stored = !variable.is_thread_local().get();
            self.static_object_.set(stored);
        }
        let first = self.cleanups_.len();
        self.begin_static_initializer();
        let names = self.lowering_.begin_temporary_names(Some(variable), global);
        let single = if let Some(array_source) = array_source {
            Some(array_source)
        } else if let Some(init) = initializer {
            if let Some(list) = list {
                Some(list.upcast())
            } else if init.kind == InitializerKind::Parenthesized {
                let args = init.get().arguments.as_nodes();
                if args.len() == 1 { args[0] } else { None }
            } else {
                init.get().expression.get()
            }
        } else {
            None
        };
        let saved = self.full_root(single);
        if ty.kind == TypeKind::Array {
            crate::compat::cpp_try!(self.construct_array(
                ty,
                &place,
                initializer,
                variable,
                location,
            ));
        } else if let Some(list) = list
            && list
                .get()
                .base_
                .facts
                .get()
                .is_some_and(|facts| facts.flags() & kInitializerList != 0)
            && variable.constructor.is_null()
        {
            let cls = ClassOfRef(ty);
            let address = crate::compat::cpp_try!(self.address_of(&place));
            crate::compat::cpp_try!(self.initializer_list_object(
                list,
                address,
                cls,
                Some(derived_entity_ref(
                    self.lowering_.unit_graph().arena,
                    variable
                )),
                false,
                location,
            ));
        } else if list.is_some() && variable.constructor.is_null() {
            let path = AddressPath {
                root: AddressPathRoot::Storage,
                base: place.storage,
                first_step: self.path_steps_.len(),
            };
            crate::compat::cpp_try!(self.aggregate_object(ty, &path, list, false, location));
        } else {
            let address = crate::compat::cpp_try!(self.address_of(&place));
            crate::compat::cpp_try!(self.construct(
                ty,
                address,
                initializer,
                variable.constructor.get(),
                EntryVariant::Complete,
                location,
            ));
        }
        self.choice_root_.set(saved);
        self.lowering_.end_temporary_names(&names);
        crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        self.static_initializer_.set(false);
        self.static_object_.set(false);
        Ok(())
    }
    #[inline(never)]
    pub fn immediate_construction(
        &self,
        key: *const std::ffi::c_void,
        object: Value,
        bytes: u64,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let Some(value) = self.lowering_.immediate_construction(key) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"an immediate subobject without a constant result",
            ))
            .into());
        };
        let mut source: Place = zeroed();
        source.storage = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.constant_temporary(Some(value), location)
        ));
        let address = crate::compat::cpp_try!(self.address_of(&source));
        let alignment =
            crate::compat::cpp_try!(self.lowering_.alignment_of(value.r#type().must(), location));
        self.copy_span(address, object, bytes, alignment)
    }
    #[inline(never)]
    pub fn initialize_subobjects(&self, location: u32) -> Result<(), EmissionFailure> {
        self.bit_unit_.set(0);
        self.bit_high_.set(0);
        let function = self.function().must();
        let owner_type = function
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
        let entity = ClassOfRef(owner_type).must();
        if let Some(delegation) = function.delegation.ref_node() {
            let ty = owner_type;
            let written = Some(InitView::MemInitializer(delegation));
            let first = self.cleanups_.len();
            let delegate = function.delegate.get();
            let region = crate::compat::cpp_try!(self.begin_initializer_view(written, delegate));
            if self.base_entry_ && VirtualBaseCount(entity) != 0 {
                self.hidden_base_.set(HiddenBase {
                    active: true,
                    vtt_index: 0,
                    vtt_pushed: false,
                });
            }
            let object = crate::compat::cpp_try!(self.this_pointer(location));
            if delegate.is_some_and(|delegate| delegate.is_consteval().get()) {
                let bytes = if self.base_entry_ {
                    entity.nvsize.get()
                } else {
                    crate::compat::cpp_try!(self.lowering_.size_of(ty, location))
                };
                crate::compat::cpp_try!(self.immediate_construction(
                    ptr::from_ref(function).cast(),
                    object,
                    bytes,
                    location,
                ));
            } else {
                crate::compat::cpp_try!(self.construct_view(
                    ty,
                    object,
                    written,
                    delegate,
                    if self.base_entry_ {
                        EntryVariant::Base
                    } else {
                        EntryVariant::Complete
                    },
                    location,
                ));
            }
            {
                let mut value = self.hidden_base_.get();
                value.active = false;
                self.hidden_base_.set(value);
            }
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
            if Self::needs_destruction(ty) {
                crate::compat::cpp_try!(self.subobject_constructed(
                    &Subobject {
                        base: None,
                        member: None,
                        element: -1,
                        deallocation: false,
                    },
                    location,
                ));
            }
            return Ok(());
        }
        self.bit_limit_.set(self.subobject_bit_limit());
        self.tables_pending_.set(VirtualBaseCount(entity) != 0);
        if !self.base_entry_ {
            crate::compat::cpp_try!(self.virtual_base_inits(entity));
            crate::compat::cpp_try!(self.virtual_base_order(entity));
            let mut k = 0;
            while k < self.virtual_order_.len() {
                let shared = self.virtual_order_.at(k);
                let pos = crate::compat::cpp_try!(
                    self.lowering_
                        .virtual_base_position(entity, shared.entity())
                );
                let i = self.virtual_inits_.at(pos as usize);
                if i != u32::MAX {
                    let init = &function.init_slice()[i as usize];
                    crate::compat::cpp_try!(self.construct_base(init, i, location));
                }
                k += 1;
            }
        }
        let mut table_stored = false;
        let mut i = 0;
        while i < function.init_count() {
            let init = &function.init_slice()[i as usize];
            if init.base.get().is_some_and(|base| base.is_virtual.get()) {
                i += 1;
                continue;
            }
            if init.base.is_null() && !table_stored {
                crate::compat::cpp_try!(self.tables_stored(location));
                table_stored = true;
            }
            if init
                .member
                .get()
                .is_none_or(|member| !member.bit_field.get())
            {
                self.bit_unit_.set(0);
            }
            if !init.base.is_null() {
                crate::compat::cpp_try!(self.construct_base(init, i, location));
                i += 1;
                continue;
            }
            let first = self.cleanups_.len();
            let written = if let Some(mem) = init.mem_initializer.ref_node() {
                Some(InitView::MemInitializer(mem))
            } else {
                init.default_initializer
                    .ref_node()
                    .map(InitView::Initializer)
            };
            let region = crate::compat::cpp_try!(
                self.begin_initializer_view(written, init.constructor.get())
            );
            let saved_extension = self.aggregate_extension_.get();
            self.aggregate_extension_.set(
                self.function_.get().map(|function| {
                    derived_entity_ref(self.lowering_.unit_graph().arena, function)
                }),
            );
            let saved_site = self.source_site_.get();
            if init.mem_initializer.is_null()
                && !function.body.is_null()
                && self.source_site_.get() == u32::MAX
            {
                self.source_site_.set(location);
            }
            let _overlap = OverlapScope::new(&self.overlapping_empty_, init.member.get());
            if crate::compat::cpp_try!(self.initialize_member(init, location)) {
                self.bit_high_
                    .set(self.bit_high_.get().max(crate::compat::cpp_try!(
                        self.member_end_bits(init.member.get().must(), location)
                    )));
            }
            self.source_site_.set(saved_site);
            self.aggregate_extension_.set(saved_extension);
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
            let member = init.member.get().must();
            let variant = entity.key.get() == TokenKind::KW_UNION;
            if init.inner_count() != 0 || variant {
                crate::compat::cpp_try!(
                    self.initialized_member_constructed(init, variant, location)
                );
            } else if member.variable.get().must().kind() == EntityKind::Variable
                && !member.variable.get().must().name.get().is_null()
                && Self::needs_destruction(member.variable.get().must().r#type.get().must())
            {
                crate::compat::cpp_try!(self.subobject_constructed(
                    &Subobject {
                        base: None,
                        member: Some(member),
                        element: -1,
                        deallocation: false,
                    },
                    location,
                ));
            }
            i += 1;
        }
        if !table_stored {
            crate::compat::cpp_try!(self.tables_stored(location));
        }
        self.bit_limit_.set(u64::MAX);
        Ok(())
    }
    pub(super) fn initialized_member_constructed(
        &self,
        init: &'u SubobjectInit,
        variant: bool,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        // Unselected variant storage never enters the unwind chain.
        if variant
            && !init.designated()
            && init.mem_initializer.is_null()
            && init.default_initializer.is_null()
        {
            return Ok(());
        }
        if init.inner_count() != 0 {
            let inner_variant = Self::object_class(
                init.member
                    .get()
                    .must()
                    .variable
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must(),
            )
            .must()
            .key
            .get()
                == TokenKind::KW_UNION;
            for inner in init.inner_slice() {
                crate::compat::cpp_try!(self.initialized_member_constructed(
                    inner,
                    inner_variant,
                    location,
                ));
            }
            return Ok(());
        }
        let member = init.member.get().must();
        let variable = member.variable.get().must();
        if variable.kind() == EntityKind::Variable
            && !variable.name.get().is_null()
            && Self::needs_destruction(variable.r#type.get().must())
        {
            crate::compat::cpp_try!(self.subobject_constructed(
                &Subobject {
                    base: None,
                    member: Some(member),
                    element: -1,
                    deallocation: false,
                },
                location,
            ));
        }
        Ok(())
    }
    pub fn tables_stored(&self, location: u32) -> Result<(), EmissionFailure> {
        self.tables_pending_.set(false);
        if self.vtt_param_.get().kind == ValueKind::None {
            self.this_values_.clear();
        }
        self.store_vptr(location)
    }
    pub fn construct_base(
        &self,
        init: &'u SubobjectInit,
        index: u32,
        location: u32,
    ) -> Result<(), EmissionFailure> {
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
        let base_spec = init.base.get().must();
        self.initialize_base_subobject(init, index, location, entity, base_spec)
    }

    fn initialize_base_subobject(
        &self,
        init: &'u SubobjectInit,
        index: u32,
        location: u32,
        entity: &'u ClassEntity,
        base_spec: &'u BaseClass,
    ) -> Result<(), EmissionFailure> {
        let base_record = base_spec.class();
        let base_type = base_record.base.r#type.get().must();
        if init.forwards()
            || !init.mem_initializer.is_null()
            || init
                .constructor
                .get()
                .is_some_and(|constructor| !constructor.trivial.get())
        {
            self.bit_high_.set(
                self.bit_high_.get().max(
                    base_spec
                        .offset
                        .get()
                        .wrapping_add(base_record.nvsize.get())
                        .wrapping_mul(8),
                ),
            );
        }
        if init
            .constructor
            .get()
            .is_some_and(|constructor| constructor.is_consteval().get())
        {
            let object =
                crate::compat::cpp_try!(self.subobject_address(Some(base_spec), None, location,));
            crate::compat::cpp_try!(self.immediate_construction(
                ptr::from_ref(init).cast(),
                object,
                base_record.nvsize.get(),
                location,
            ));
            if Self::needs_destruction(base_type) {
                crate::compat::cpp_try!(self.subobject_constructed(
                    &Subobject {
                        base: Some(base_spec),
                        member: None,
                        element: -1,
                        deallocation: false,
                    },
                    location,
                ));
            }
            return Ok(());
        }
        if VirtualBaseCount(base_record) != 0 {
            let stored = HiddenBase {
                active: true,
                vtt_pushed: false,
                vtt_index: if base_spec.is_virtual.get() {
                    crate::compat::cpp_try!(self.lowering_.vtt_virtual_index(entity, base_record))
                } else {
                    crate::compat::cpp_try!(self.lowering_.vtt_base_index(entity, Some(base_spec)))
                },
            };
            self.hidden_base_.set(stored);
        }
        if init.forwards()
            || init
                .constructor
                .get()
                .is_some_and(|constructor| constructor.inherits_virtual.get())
        {
            let object =
                crate::compat::cpp_try!(self.subobject_address(Some(base_spec), None, location,));
            crate::compat::cpp_try!(self.forward_parameters(
                init.constructor.get().must(),
                object,
                location,
            ));
            {
                let mut value = self.hidden_base_.get();
                value.active = false;
                self.hidden_base_.set(value);
            }
            if Self::needs_destruction(base_type) {
                crate::compat::cpp_try!(self.subobject_constructed(
                    &Subobject {
                        base: Some(base_spec),
                        member: None,
                        element: -1,
                        deallocation: false,
                    },
                    location,
                ));
            }
            return Ok(());
        }
        let given = init.mem_initializer.ref_node();
        let value_initialized = given.is_some_and(|initializer| {
            initializer.arguments.is_empty()
                && initializer
                    .get()
                    .list
                    .get()
                    .is_none_or(|list| list.elements.is_empty())
        });
        let empty_value = base_record.empty.get() && value_initialized;
        let runs = if empty_value {
            init.constructor
                .get()
                .is_some_and(|constructor| !constructor.trivial.get())
        } else {
            given.is_some()
                || init
                    .constructor
                    .get()
                    .is_some_and(|constructor| !constructor.trivial.get())
        };
        if runs {
            let written = given.map(InitView::MemInitializer);
            let first = self.cleanups_.len();
            let region = crate::compat::cpp_try!(
                self.begin_initializer_view(written, init.constructor.get())
            );
            let saved = self.passing_empty_.get();
            self.passing_empty_.set(empty_value);
            let single = given.and_then(|initializer| {
                let args = initializer.get().arguments.as_nodes();
                if args.len() == 1 {
                    args[0]
                } else if let Some(list) = initializer
                    .get()
                    .list
                    .get()
                    .filter(|list| list.elements.len() == 1)
                {
                    list.get().elements.as_nodes()[0]
                } else {
                    None
                }
            });
            let facts = single.and_then(|single| WithoutParentheses(single).get().facts.get());
            let prvalue = facts.is_some_and(|facts| {
                facts.category() == ValueCategory::PRValue
                    && ClassOfRef(facts.r#type.get().must())
                        .is_some_and(|cls| ptr::eq(cls, base_record))
            });
            let stored = value_initialized
                || if let Some(constructor) = init.constructor.get() {
                    crate::compat::cpp_try!(self.copies_storage(constructor))
                } else {
                    prvalue
                };
            {
                let stored = stored && crate::compat::cpp_try!(self.tail_occupied(index, location));
                self.zero_data_only_.set(stored);
            }
            let temporary = self.zero_data_only_.get()
                && prvalue
                && !base_record.empty.get()
                && !Self::needs_destruction(base_type);
            if prvalue {
                self.zero_data_only_.set(false);
            }
            if temporary {
                let subobject = crate::compat::cpp_try!(self.subobject_address(
                    Some(base_spec),
                    None,
                    location,
                ));
                let mut slot: Place = zeroed();
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(base_type));
                slot.storage = Value::slot(crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::Baseobj, storage)
                ));
                let made = crate::compat::cpp_try!(self.address_of(&slot));
                crate::compat::cpp_try!(self.construct_view(
                    base_type,
                    made,
                    written,
                    init.constructor.get(),
                    EntryVariant::Complete,
                    location,
                ));
                let alignment =
                    crate::compat::cpp_try!(self.lowering_.alignment_of(base_type, location));
                crate::compat::cpp_try!(self.copy_span(
                    made,
                    subobject,
                    base_record.nvsize.get(),
                    alignment,
                ));
            } else {
                let object = crate::compat::cpp_try!(self.subobject_address(
                    Some(base_spec),
                    None,
                    location,
                ));
                crate::compat::cpp_try!(self.construct_view(
                    base_type,
                    object,
                    written,
                    init.constructor.get(),
                    EntryVariant::Base,
                    location,
                ));
            }
            self.zero_data_only_.set(false);
            self.passing_empty_.set(saved);
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
        }
        {
            let mut value = self.hidden_base_.get();
            value.active = false;
            self.hidden_base_.set(value);
        }
        if Self::needs_destruction(base_type) {
            crate::compat::cpp_try!(self.subobject_constructed(
                &Subobject {
                    base: Some(base_spec),
                    member: None,
                    element: -1,
                    deallocation: false,
                },
                location,
            ));
        }
        Ok(())
    }

    #[inline(never)]
    pub fn virtual_base_inits(&self, entity: &'u ClassEntity) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(
            self.virtual_inits_
                .assign(VirtualBaseCount(entity) as usize, u32::MAX)
        );
        let function = self.function().must();
        let inits = function.init_slice();
        for i in 0..function.init_count() {
            let position = if let Some(base) = inits[i as usize].base.get()
                && base.is_virtual.get()
            {
                crate::compat::cpp_try!(self.lowering_.virtual_base_position(entity, base.entity()))
            } else {
                u32::MAX
            };
            if position != u32::MAX && self.virtual_inits_.at(position as usize) == u32::MAX {
                self.virtual_inits_.set_at(position as usize, i);
            }
        }
        Ok(())
    }
    pub fn forward_parameters(
        &self,
        constructor: &'u FunctionEntity,
        object: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let base = self.arguments_.len();
        crate::compat::cpp_try!(self.arguments_.push(object));
        let ty = self
            .function()
            .must()
            .base
            .r#type
            .get()
            .must()
            .canonical_type();
        let inherited = constructor.base.r#type.get().must().canonical_type();
        let parameters = if constructor.inherits_virtual.get() {
            0
        } else {
            inherited.param_count()
        };
        let mut i = 0;
        while i < parameters && i < ty.param_count() && (i as usize) < self.parameter_slots_.len() {
            let mut place: Place = zeroed();
            let slot = self.parameter_slots_.at(i as usize);
            place.storage = Value::slot(slot);
            let slot_type = self.builder_.slot_type(slot as usize);
            let value = if slot_type.is_object() {
                place.storage
            } else {
                crate::compat::cpp_try!(self.load(slot_type, &place)).value
            };
            crate::compat::cpp_try!(self.arguments_.push(value));
            i += 1;
        }
        for i in ty.param_count()..parameters {
            if constructor
                .default_arguments_slice()
                .is_none_or(|defaults| defaults[i as usize].is_null())
            {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"an inherited constructor without an argument for a parameter",
                ))
                .into());
            }
            crate::compat::cpp_try!(self.push_default_argument(
                Some(constructor),
                i,
                inherited.param_list()[i as usize],
                location,
            ));
        }
        if ProgramLowering::HiddenBaseParameters(constructor, EntryVariant::Base) {
            crate::compat::cpp_try!(self.hidden_base_arguments(base, location));
        }
        crate::compat::cpp_try!(self.lowering_.demand(constructor, EntryVariant::Base));
        let callee = Value::symbol(crate::compat::cpp_try!(
            self.lowering_.entry_symbol(constructor, EntryVariant::Base)
        ));
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(constructor)));
        crate::compat::cpp_try!(self.emit_call(
            IrType::scalar(IrKind::Void),
            callee,
            base,
            kNoId,
            throws,
            false,
        ));
        Ok(())
    }
    pub fn tail_occupied(&self, index: u32, location: u32) -> Result<bool, EmissionFailure> {
        let inits = self.function().must().init_slice();
        let base = inits[index as usize].base.get().must();
        let cls = base.class();
        if VirtualBaseCount(cls) != 0 {
            return Ok(true);
        }
        let begin = base.offset.get().wrapping_add(cls.nvsize.get());
        let end = base.offset.get().wrapping_add(crate::compat::cpp_try!(
            self.lowering_
                .size_of(base.entity().r#type.get().must(), location)
        ));
        if !base.is_virtual.get() && end.wrapping_mul(8) > self.bit_limit_.get() {
            return Ok(true);
        }
        let (mut from, mut to) = (0, 0);
        for i in 0..index {
            crate::compat::cpp_try!(self.subobject_bytes(
                &inits[i as usize],
                &mut from,
                &mut to,
                location,
            ));
            if from < end && to > begin {
                return Ok(true);
            }
        }
        Ok(false)
    }
    #[inline(never)]
    pub fn subobject_bit_limit(&self) -> u64 {
        let function = self.function().must();
        let entity = ClassOfRef(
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
        let assignment = function.copy_kind.get() == CopyKind::CopyAssignment
            || function.copy_kind.get() == CopyKind::MoveAssignment;
        if assignment || (self.base_entry_ && !function.trivial.get()) {
            return entity.nvsize.get().wrapping_mul(8);
        }
        let mut limit = u64::MAX;
        for vbase in VirtualBaseView(entity) {
            let base = vbase.base_record();
            if !base.class().empty.get() {
                limit = limit.min(base.offset.get().wrapping_mul(8));
            }
        }
        limit
    }
    pub fn initialize_member(
        &self,
        init: &'u SubobjectInit,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        if init.inner_count() != 0 {
            let high = self.bit_high_.get();
            self.bit_unit_.set(0);
            self.bit_high_.set(0);
            let mut wrote = false;
            for inner in init.inner_slice() {
                if inner
                    .member
                    .get()
                    .is_none_or(|member| !member.bit_field.get())
                {
                    self.bit_unit_.set(0);
                }
                let _overlap = OverlapScope::new(&self.overlapping_empty_, inner.member.get());
                if crate::compat::cpp_try!(self.initialize_member(inner, location)) {
                    wrote = true;
                    self.bit_high_.set(crate::compat::cpp_try!(
                        self.member_end_bits(inner.member.get().must(), location)
                    ));
                }
            }
            self.bit_unit_.set(0);
            self.bit_high_.set(high);
            return Ok(wrote);
        }
        let member = init.member.get().must();
        let Some(variable) = member
            .variable
            .handle()
            .and_then(|v| v.downcast::<VariableEntity>())
        else {
            return Ok(false);
        };
        let variable_ref = variable.get();
        if variable_ref.base.name.get().is_null() {
            return Ok(false);
        }
        let written = if let Some(mem) = init.mem_initializer.ref_node() {
            Some(InitView::MemInitializer(mem))
        } else {
            init.default_initializer
                .ref_node()
                .map(InitView::Initializer)
        };
        let ty = variable_ref.base.r#type.get().must();
        if init
            .constructor
            .get()
            .is_some_and(|constructor| constructor.is_consteval().get())
        {
            let object =
                crate::compat::cpp_try!(self.subobject_address(None, Some(member), location,));
            let bytes = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
            crate::compat::cpp_try!(self.immediate_construction(
                ptr::from_ref(init).cast(),
                object,
                bytes,
                location,
            ));
            return Ok(true);
        }
        let class_object = Self::object_class(ty).is_some() && !ty.is_reference();
        if class_object {
            if written.is_none()
                && init
                    .constructor
                    .get()
                    .is_none_or(|constructor| constructor.trivial.get())
            {
                return Ok(false);
            }
            if ty.kind == TypeKind::Array {
                let mut element = ty;
                let mut count = 1u64;
                while element.kind == TypeKind::Array {
                    count = count.wrapping_mul(element.bound);
                    element = element.element_type().must();
                }
                if written.is_some_and(|written| {
                    written.kind() == InitializerKind::Parenthesized
                        && written.arguments().is_empty()
                }) {
                    if init
                        .constructor
                        .get()
                        .is_none_or(|constructor| !UserProvided(constructor))
                    {
                        let address = crate::compat::cpp_try!(self.subobject_address(
                            None,
                            Some(member),
                            location,
                        ));
                        crate::compat::cpp_try!(self.zero_object(ty, address, location));
                    }
                    if init
                        .constructor
                        .get()
                        .is_some_and(|constructor| !constructor.trivial.get())
                    {
                        crate::compat::cpp_try!(self.construct_elements(
                            element,
                            &ArrayBase {
                                place: zeroed(),
                                member: Some(member),
                            },
                            count,
                            init.constructor.get(),
                            location,
                        ));
                    }
                    return Ok(true);
                }
                if let Some(written) = written {
                    let Some(list) = written.braced_list() else {
                        return Err(crate::compat::cpp_try!(LoweringError::new(
                            location,
                            c"an array member initialized from an expression",
                        ))
                        .into());
                    };
                    let first = self.path_steps_.len();
                    let amount =
                        crate::compat::cpp_try!(self.this_member_offset(variable_ref, location));
                    crate::compat::cpp_try!(self.path_steps_.push(PathStep {
                        kind: PathStepKind::Field,
                        amount,
                        element: IrType(0),
                        size: 0,
                        untyped: Self::union_member(Some(variable)),
                    }));
                    crate::compat::cpp_try!(self.aggregate_array(
                        ty,
                        &AddressPath {
                            root: AddressPathRoot::This,
                            base: Value::none(),
                            first_step: first,
                        },
                        Some(list.upcast()),
                        location,
                    ));
                    self.path_steps_.truncate(first);
                    return Ok(true);
                }
                crate::compat::cpp_try!(self.construct_elements(
                    element,
                    &ArrayBase {
                        place: zeroed(),
                        member: Some(member),
                    },
                    count,
                    init.constructor.get(),
                    location,
                ));
                return Ok(true);
            }
            let mut list = written.and_then(InitView::braced_list);
            let elided = if init.constructor.is_null() {
                Self::elided_list_source(written.and_then(InitView::elided_source), ty)
            } else {
                None
            };
            if elided.is_some()
                || (list.is_some()
                    && init.constructor.is_null()
                    && list
                        .must()
                        .get()
                        .base_
                        .facts
                        .get()
                        .is_some_and(|facts| facts.flags() & kInitializerList != 0))
            {
                if let Some(elided) = elided {
                    list = Some(elided);
                }
                let address =
                    crate::compat::cpp_try!(self.subobject_address(None, Some(member), location,));
                crate::compat::cpp_try!(self.initializer_list_object(
                    list.must(),
                    address,
                    ClassOfRef(ty),
                    self.aggregate_extension_.get(),
                    false,
                    location,
                ));
                return Ok(true);
            }
            if list.is_some() && init.constructor.is_null() {
                let first = self.path_steps_.len();
                let amount =
                    crate::compat::cpp_try!(self.this_member_offset(variable_ref, location));
                crate::compat::cpp_try!(self.path_steps_.push(PathStep {
                    kind: PathStepKind::Field,
                    amount,
                    element: IrType(0),
                    size: 0,
                    untyped: Self::union_member(Some(variable)),
                }));
                crate::compat::cpp_try!(self.aggregate_object(
                    ty,
                    &AddressPath {
                        root: AddressPathRoot::This,
                        base: Value::none(),
                        first_step: first,
                    },
                    list,
                    false,
                    location,
                ));
                self.path_steps_.truncate(first);
                return Ok(true);
            }
            let address =
                crate::compat::cpp_try!(self.subobject_address(None, Some(member), location,));
            crate::compat::cpp_try!(self.construct_view(
                ty,
                address,
                written,
                init.constructor.get(),
                EntryVariant::Complete,
                location,
            ));
            return Ok(true);
        }
        self.initialize_scalar_or_bit_field(variable, variable_ref, member, written, location)
    }

    fn initialize_scalar_or_bit_field(
        &self,
        variable: GraphRef<'u, VariableEntity>,
        variable_ref: &'u VariableEntity,
        member: &'u DataMember,
        written: Option<InitView<'_, 'u>>,
        location: u32,
    ) -> Result<bool, EmissionFailure> {
        let Some(written) = written else {
            return Ok(false);
        };
        if member.bit_field.get() {
            let list = written.braced_list();
            let single = if let Some(list) = list {
                list.get().elements.as_nodes().first().copied().flatten()
            } else if written.kind() == InitializerKind::Parenthesized {
                written.arguments().first().copied().flatten()
            } else {
                written.expression()
            };
            let anonymous =
                crate::compat::cpp_try!(self.this_holder_offset(variable_ref, location));
            let first = self.path_steps_.len();
            if anonymous != 0 {
                crate::compat::cpp_try!(self.path_steps_.push(PathStep {
                    kind: PathStepKind::Field,
                    amount: anonymous,
                    element: IrType(0),
                    size: 0,
                    untyped: false,
                }));
            }
            crate::compat::cpp_try!(self.initialize_bit_field(
                (member, variable_ref),
                &AddressPath {
                    root: AddressPathRoot::This,
                    base: Value::none(),
                    first_step: first,
                },
                single,
                true,
                location,
                0,
            ));
            self.path_steps_.truncate(first);
            return Ok(true);
        }
        crate::compat::cpp_try!(self.initialize_scalar_member(variable, member, written, location));
        Ok(true)
    }

    pub(super) fn initialize_scalar_member(
        &self,
        variable: GraphRef<'u, VariableEntity>,
        member: &'u DataMember,
        written: InitView<'_, 'u>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let variable_ref = variable.get();
        let ty = variable_ref.base.r#type.get().must();
        if ty.kind == TypeKind::Array {
            if let Some(list) = written.braced_list() {
                let first = self.path_steps_.len();
                let amount =
                    crate::compat::cpp_try!(self.this_member_offset(variable_ref, location));
                crate::compat::cpp_try!(self.path_steps_.push(PathStep {
                    kind: PathStepKind::Field,
                    amount,
                    element: IrType(0),
                    size: 0,
                    untyped: Self::union_member(Some(variable)),
                }));
                crate::compat::cpp_try!(self.aggregate_array(
                    ty,
                    &AddressPath {
                        root: AddressPathRoot::This,
                        base: Value::none(),
                        first_step: first,
                    },
                    Some(list.upcast()),
                    location,
                ));
                self.path_steps_.truncate(first);
                return Ok(());
            }
            if written.kind() == InitializerKind::Parenthesized && written.arguments().is_empty() {
                let first = self.path_steps_.len();
                let amount =
                    crate::compat::cpp_try!(self.this_member_offset(variable_ref, location));
                crate::compat::cpp_try!(self.path_steps_.push(PathStep {
                    kind: PathStepKind::Field,
                    amount,
                    element: IrType(0),
                    size: 0,
                    untyped: Self::union_member(Some(variable)),
                }));
                crate::compat::cpp_try!(self.aggregate_array(
                    ty,
                    &AddressPath {
                        root: AddressPathRoot::This,
                        base: Value::none(),
                        first_step: first,
                    },
                    None,
                    location,
                ));
                self.path_steps_.truncate(first);
                return Ok(());
            }
            return Err(crate::compat::cpp_try!(LoweringError::new(
                location,
                c"an array member initialized from an expression",
            ))
            .into());
        }
        let storage = if ty.is_reference() {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.lowering_.storage_type(ty))
        };
        let list = written.braced_list();
        let single = if let Some(list) = list {
            if ty.is_reference() {
                Some(Self::reference_initializer(list.upcast()))
            } else if LaneList(ty, Some(list)) {
                Some(list.upcast())
            } else {
                list.get().elements.as_nodes().first().copied().flatten()
            }
        } else if written.kind() == InitializerKind::Parenthesized {
            written.arguments().first().copied().flatten()
        } else {
            written.expression()
        };
        let value = if ty.is_reference() {
            let Some(single) = single else {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    location,
                    c"a reference member without an initializer",
                ))
                .into());
            };
            RValue {
                value: crate::compat::cpp_try!(self.bind_reference(
                    single,
                    ty,
                    ConversionContext::Initialization,
                    false,
                )),
                r#type: storage,
            }
        } else if let Some(single) = single {
            let operand =
                crate::compat::cpp_try!(self.operand(single, ConversionContext::Initialization));
            crate::compat::cpp_try!(self.fit(&operand, ty))
        } else {
            crate::compat::cpp_try!(self.zero_value(ty))
        };
        let mut place: Place = zeroed();
        place.storage =
            crate::compat::cpp_try!(self.subobject_address(None, Some(member), location));
        Self::qualify(&mut place, ty);
        crate::compat::cpp_try!(self.store(storage, &value, &place));
        Ok(())
    }
}
