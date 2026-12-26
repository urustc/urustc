use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    #[inline(never)]
    pub fn member(&self, expr: Node<'u, MemberExpr>) -> Result<Place, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let entity = facts.entity.handle();
        if let Some(ent) = entity
            && let Some(func) = ent.downcast::<FunctionEntity>()
            && func.is_static.get()
        {
            crate::compat::cpp_try!(self.member_object(expr));
            return self.variable_place(entity, facts.r#type.get(), expr.base_.location);
        }
        let Some(variable) = entity.and_then(|ent| ent.downcast::<VariableEntity>()) else {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                expr.base_.location,
                c"member functions are outside the procedural lowering slice",
            ))
            .into());
        };
        if !variable.member.get() {
            crate::compat::cpp_try!(self.member_object(expr));
            return self.variable_place(
                Some(variable.upcast()),
                facts.r#type.get(),
                expr.base_.location,
            );
        }
        let arrow = expr.op == TokenKind::OP_ARROW;
        let base_expr = expr.get().base.node().must();
        let mut object = if arrow {
            crate::compat::cpp_try!(self.operand(base_expr, ConversionContext::Operand)).value
        } else {
            crate::compat::cpp_try!(self.object_address(base_expr))
        };
        let mut object_type = WithoutParentheses(base_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        if arrow {
            object_type = if object_type.kind == SK::Array {
                object_type.element_type().must()
            } else {
                object_type.unqualified_type().element_type().must()
            };
        }
        let mut from = object_type.unqualified_type().class_entity();
        let mut access = if from.is_some_and(|from| VirtualBaseCount(from) != 0) {
            self.member_base_access(base_expr, arrow)
        } else {
            BaseAccess::Table
        };
        let naming = crate::compat::cpp_try!(self.lowering_.member_naming_class(expr.upcast()));
        if let Some(naming) = naming {
            object = crate::compat::cpp_try!(self.to_base(
                object,
                from.must(),
                naming,
                expr.base_.location,
                access,
            ));
            from = Some(naming);
            access = BaseAccess::Table;
        }
        self.member_place(
            object,
            from,
            variable,
            facts.r#type.get().must(),
            expr.base_.location,
            access,
        )
    }
    #[inline(never)]
    pub fn cast(
        &self,
        expr: Node<'u, Expr>,
        operand_expr: Node<'u, Expr>,
    ) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().facts.get().must();
        if facts.flags() & kRuntimeCheck != 0 {
            return self.dynamic_cast_pointer(expr.cast());
        }
        if facts.flags() & kRuntimeTypeEvaluation != 0 {
            let bounds = self
                .lowering_
                .unit_graph()
                .runtime_bounds_ref(expr.as_ptr().cast());
            crate::compat::cpp_try!(self.evaluate_runtime_bounds(bounds, None, expr.location));
        }
        let ty = facts.r#type.get().must();
        if super::super::conversions_h::IsVoid(ty) {
            crate::compat::cpp_try!(self.discard_to_void(operand_expr));
            return Ok(crate::compat::cpp_try!(
                self.integer(Type::scalar(TypeKind::Void), 0)
            ));
        }
        let operand_facts = WithoutParentheses(operand_expr).get().facts.get().must();
        let conversion = operand_facts.conversion.borrow();
        if Self::conversion_function(conversion) {
            let value = crate::compat::cpp_try!(self.converted_value(
                operand_expr,
                conversion.must(),
                ConversionContext::Cast,
            ));
            return self.fit(&value, ty);
        }
        if ty.unqualified_type().kind == SK::MemberPointer
            && conversion.is_some_and(|conversion| {
                conversion.second == ValueConversion::MemberToDerived
                    || facts.flags() & kBaseCast != 0
            })
        {
            return self.member_pointer_cast(expr, operand_expr);
        }
        let value = crate::compat::cpp_try!(self.rvalue(operand_expr));
        if conversion.is_some_and(|conversion| conversion.second == ValueConversion::NullPointer) {
            return self.apply_conversion(operand_expr, &value, ConversionContext::Cast);
        }
        if conversion.is_some_and(|conversion| conversion.second == ValueConversion::DerivedToBase)
            && IsPointerType(ty)
        {
            let from = crate::compat::cpp_try!(DecayedType(
                &self.lowering_.unit_graph().types,
                operand_facts.r#type.get().must(),
            ))
            .element_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
            return self.pointer_to_base(
                &value,
                from,
                ty.unqualified_type()
                    .element_type()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .must(),
                expr.location,
                NonNullPointer(operand_expr),
                !IsConditional(operand_expr),
            );
        }
        if facts.flags() & kDerivedCast != 0 {
            let from = crate::compat::cpp_try!(DecayedType(
                &self.lowering_.unit_graph().types,
                operand_facts.r#type.get().must(),
            ))
            .element_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
            return self.pointer_to_derived(
                &value,
                from,
                ty.unqualified_type()
                    .element_type()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .must(),
                expr.location,
                NonNullPointer(operand_expr),
            );
        }
        if facts.flags() & kBaseCast != 0 {
            let from = crate::compat::cpp_try!(DecayedType(
                &self.lowering_.unit_graph().types,
                operand_facts.r#type.get().must(),
            ))
            .element_type()
            .must()
            .unqualified_type()
            .class_entity()
            .must();
            let to = ty
                .unqualified_type()
                .element_type()
                .must()
                .unqualified_type()
                .class_entity()
                .must();
            let route = crate::compat::cpp_try!(self.lowering_.base_route(from, to, expr.location));
            if route.via.is_some() || route.offset != 0 {
                return self.pointer_to_base(
                    &value,
                    from,
                    to,
                    expr.location,
                    NonNullPointer(operand_expr),
                    true,
                );
            }
        }
        let source = crate::compat::cpp_try!(DecayedType(
            &self.lowering_.unit_graph().types,
            operand_facts.r#type.get().must(),
        ))
        .unqualified_type();
        if ty.unqualified_type().extended_vector()
            && source.kind != SK::Vector
            && (expr.kind != ExprKind::Cast
                || expr
                    .cast::<super::super::ast_expressions_h::CastExpr>()
                    .cast
                    != TokenKind::KW_REINTERPET_CAST)
        {
            return super::super::vector_lowering_cpp::VectorCastInput::new(
                self,
                ty.unqualified_type(),
                source,
            )
            .vector_scalar_cast(&value);
        }
        if !ptr::eq(source, ty.unqualified_type())
            && (source.kind == SK::Vector || ty.unqualified_type().kind == SK::Vector)
        {
            let value = crate::compat::cpp_try!(self.fit(&value, source));
            return self.reinterpret_bytes(&value, ty);
        }
        let literal = IsLiteralExpression(operand_expr);
        let source = crate::compat::cpp_try!(DecayedType(
            &self.lowering_.unit_graph().types,
            operand_facts.r#type.get().must(),
        ));
        let value = crate::compat::cpp_try!(self.convert(
            &value,
            source,
            ty,
            ConversionContext::Cast,
            literal,
        ));
        self.fit(&value, ty)
    }
    pub fn variadic_wide_type(&self, ty: &'u SemanticType) -> Type {
        let object = ty.unqualified_type();
        if object.kind == SK::BitInt {
            let alignment = bit_int_alignment(object.layout_flags.target(), 128);
            return Type::object(16, if alignment == 8 { 3 } else { 4 });
        }
        let pair =
            object.kind == SK::MemberPointer && object.element_type().must().kind == SK::Function;
        Type::object(16, if pair { 3 } else { 4 })
    }
    pub fn variadic_wide_object(
        &self,
        value: &RValue,
        ty: &'u SemanticType,
    ) -> Result<Value, EmissionFailure> {
        let bytes = self.variadic_wide_type(ty);
        let mut object: Place = crate::compat::zeroed::zeroed();
        object.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Arg, bytes)
        ));
        let mut view: Place = crate::compat::zeroed::zeroed();
        view.storage = crate::compat::cpp_try!(self.address_of(&object));
        crate::compat::cpp_try!(self.store(value.r#type, value, &view));
        Ok(object.storage)
    }
    pub fn temporary_storage(
        &self,
        ty: &'u SemanticType,
        persistent: bool,
        kind: SlotKind,
    ) -> Result<Value, EmissionFailure> {
        if persistent {
            return Ok(Value::symbol(crate::compat::cpp_try!(
                self.lowering_.static_temporary(ty, None)
            )));
        }
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        Ok(Value::slot(crate::compat::cpp_try!(
            self.generated_slot(kind, storage)
        )))
    }
    #[inline(never)]
    pub fn persistent_alive(
        &self,
        storage: Value,
        ty: &'u SemanticType,
    ) -> Result<(), EmissionFailure> {
        if !storage.is(ValueKind::Symbol) {
            return Ok(());
        }
        if !Self::needs_destruction(ty) {
            return Ok(());
        }

        let registered = if self.static_local_.get() {
            kNoId
        } else {
            crate::compat::cpp_try!(self.lowering_.temporary_registration_guard(storage.index))
        };
        if registered != kNoId {
            let i64 = Type::scalar(TypeKind::I64);
            let mut flag: Place = crate::compat::zeroed::zeroed();
            flag.storage = Value::symbol(registered);
            let run = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorRun));
            let done = crate::compat::cpp_try!(self.new_block(BlockKind::LocalStaticCtorDone));
            // GNU evaluates the integer operand before the load operand here.
            let zero = crate::compat::cpp_try!(self.integer(i64, 0));
            let read = crate::compat::cpp_try!(self.load(i64, &flag));
            let test =
                crate::compat::cpp_try!(self.compare(ComparePredicate::Ne, i64, &read, &zero));
            crate::compat::cpp_try!(self.branch(&test, done, run));
            crate::compat::cpp_try!(self.place(run));
            let one = crate::compat::cpp_try!(self.integer(i64, 1));
            crate::compat::cpp_try!(self.store(i64, &one, &flag));
            crate::compat::cpp_try!(self.register_destruction(storage.index, ty, 0, false));
            crate::compat::cpp_try!(self.jump(done));
            crate::compat::cpp_try!(self.place(done));
            return Ok(());
        }
        if crate::compat::cpp_try!(self.static_temporary(storage.index, ty, 0)) {
            return Ok(());
        }
        if self.static_local_.get() || self.lowering_.object_mode() {
            return self.register_destruction(storage.index, ty, 0, false);
        }
        let flag = crate::compat::cpp_try!(self.lowering_.static_temporary_constructed(
            storage.index,
            ty,
            0,
        ));
        let mut place: Place = crate::compat::zeroed::zeroed();
        place.storage = Value::symbol(flag);
        let i8 = Type::scalar(TypeKind::I8);
        let one = crate::compat::cpp_try!(self.integer(i8, 1));
        self.store(i8, &one, &place)
    }
    pub fn scalar_temporary(
        &self,
        expr: Node<'u, Expr>,
        chosen: Value,
        source: &'u SemanticType,
        (storage, ty): (Type, &'u SemanticType),
        persistent: bool,
        kind: SlotKind,
    ) -> Result<Value, EmissionFailure> {
        if !persistent
            && chosen.is(ValueKind::Slot)
            && WithoutParentheses(expr).kind == ExprKind::Conditional
            && crate::compat::cpp_try!(self.lowering_.storage_type(source)) == storage
        {
            return Ok(chosen);
        }
        self.temporary_storage(ty, persistent, kind)
    }
    pub fn bind_reference(
        &self,
        expr: Node<'u, Expr>,
        reference: &'u SemanticType,
        context: ConversionContext,
        persistent: bool,
    ) -> Result<Value, EmissionFailure> {
        self.bind_converted(
            expr,
            WithoutParentheses(expr)
                .get()
                .facts
                .get()
                .must()
                .conversion
                .borrow(),
            reference,
            context,
            persistent,
        )
    }
    pub fn bind_extended(
        &self,
        expr: Node<'u, Expr>,
        reference: &'u SemanticType,
        owner: Option<GraphRef<'u, Entity>>,
    ) -> Result<Value, EmissionFailure> {
        let mark = self.persistent_path_.len();
        let own = self.binding_temporary(Some(expr));
        if own.is_none() {
            crate::compat::cpp_try!(self.extension_path(expr));
        }
        let saved = self.scope_extension_.get();
        let saved_root = self.extension_root_.get();
        self.scope_extension_.set(owner);
        self.extension_root_.set(Some(expr));
        let address = crate::compat::cpp_try!(self.bind_reference(
            expr,
            reference,
            ConversionContext::Initialization,
            false,
        ));
        self.scope_extension_.set(saved);
        self.extension_root_.set(saved_root);
        self.persistent_path_.truncate(mark);
        if own.is_some() {
            self.extend_temporary(owner.must());
        }
        Ok(address)
    }
    pub fn extend_temporary(&self, owner: GraphRef<'u, Entity>) {
        let mut cleanup = self.cleanups_.last().must();
        cleanup.temporary = false;
        cleanup.variable = Some(owner);
        self.cleanups_.set_at(self.cleanups_.len() - 1, cleanup);
    }
    #[inline(never)]
    pub fn aggregate_extends(&self, list: Node<'u, Expr>) -> Result<bool, EmissionFailure> {
        let base = self.throw_scan_.len();
        crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(Some(list))));
        let mut found = false;
        while !found && self.throw_scan_.len() > base {
            let ThrowScanItem::Expr(Some(item)) = self.throw_scan_.last().must() else {
                self.throw_scan_.pop();
                continue;
            };
            let e = WithoutParentheses(item);
            self.throw_scan_.pop();
            if e.kind == ExprKind::BracedInit && Self::list_object(e).is_some() {
                found = Self::destroyed_list_array(e);
                continue;
            }
            if e.kind == ExprKind::BracedInit {
                let list = e.cast::<BracedInitList>();
                for elem in list.get().elements.as_nodes() {
                    crate::compat::cpp_try!(self.throw_scan_.push(ThrowScanItem::Expr(*elem)));
                }
                continue;
            }
            let binding = e
                .get()
                .facts
                .get()
                .and_then(|facts| facts.conversion.borrow());
            found = binding.is_some_and(|binding| binding.form == ConversionForm::Reference)
                && crate::compat::cpp_try!(self.extends_temporary(e));
        }
        self.throw_scan_.truncate(base);
        Ok(found)
    }
    #[inline(never)]
    pub fn bind_converted(
        &self,
        expr: Node<'u, Expr>,
        conversion: Option<&'u Conversion>,
        reference: &'u SemanticType,
        context: ConversionContext,
        persistent: bool,
    ) -> Result<Value, EmissionFailure> {
        let normalized = WithoutParentheses(expr);
        let facts = normalized.get().facts.get();
        if normalized.kind == ExprKind::BracedInit
            && let Some(source) = normalized
                .cast::<BracedInitList>()
                .get()
                .result_source
                .node()
        {
            return self.bind_converted(source, conversion, reference, context, persistent);
        }
        let reference_kind = if context == ConversionContext::Argument {
            SlotKind::Refarg
        } else if context == ConversionContext::Return {
            SlotKind::Retref
        } else {
            SlotKind::Tmpref
        };
        if normalized.kind == ExprKind::BracedInit
            && facts.must().r#type.get().must().is_reference()
        {
            return self.bind_reference(
                normalized
                    .cast::<BracedInitList>()
                    .get()
                    .elements
                    .get(0)
                    .must()
                    .get()
                    .must(),
                reference,
                context,
                persistent,
            );
        }
        if Self::conversion_function(conversion) {
            return self.converted_reference(expr, conversion.must(), reference, persistent);
        }
        let facts = facts.must();
        if facts.category() == ValueCategory::PRValue
            && facts.r#type.get().must().kind == SK::Array
            && reference.element_type().must().kind == SK::Array
            && normalized.kind == ExprKind::FunctionalCast
            && !normalized.cast::<FunctionalCastExpr>().braced.is_null()
        {
            return self.array_temporary_cast(
                normalized.cast(),
                persistent,
                if context == ConversionContext::Argument {
                    SlotKind::Argarr
                } else {
                    SlotKind::Arraytmp
                },
            );
        }
        if facts.r#type.get().is_some_and(|ty| ty.kind == SK::Array)
            && normalized.kind == ExprKind::BracedInit
            && reference.element_type().must().kind == SK::Array
        {
            return self.array_temporary_list(
                normalized,
                normalized.cast(),
                persistent,
                if context == ConversionContext::Argument {
                    SlotKind::Argarr
                } else {
                    SlotKind::Arraytmp
                },
            );
        }
        if let Some(conversion) = conversion
            && let Some(constructor) = conversion.constructor.borrow()
        {
            let result = conversion.result.borrow().must();
            let destroyed = !persistent && Self::destroyed_temporary(result);
            if destroyed {
                crate::compat::cpp_try!(self.temporary_region(false, false));
            }
            let mut temporary: Place = crate::compat::zeroed::zeroed();
            temporary.storage = crate::compat::cpp_try!(self.temporary_storage(
                result,
                persistent,
                if context == ConversionContext::Argument {
                    SlotKind::Arg
                } else {
                    SlotKind::Tmpobj
                },
            ));
            let object = crate::compat::cpp_try!(self.address_of(&temporary));
            crate::compat::cpp_try!(self.open_deferred_region());
            crate::compat::cpp_try!(self.call_constructor(
                constructor,
                object,
                expr,
                conversion.argument.borrow(),
                expr.location,
                false,
            ));
            if destroyed {
                let alive = crate::compat::cpp_try!(self.temporary_alive(object, result, 0));
                let mut i = 0;
                while alive
                    && let Some(ext) = self.scope_extension_.get()
                    && i < self.persistent_path_.len()
                {
                    if self.persistent_path_.at(i) == normalized {
                        self.extend_temporary(ext);
                        break;
                    }
                    i += 1;
                }
            } else if persistent {
                crate::compat::cpp_try!(self.persistent_alive(temporary.storage, result));
            }
            return Ok(object);
        }
        if let Some(conversion) = conversion
            && conversion.form == ConversionForm::Reference
            && conversion.temporary
        {
            let object = conversion
                .result
                .borrow()
                .unwrap_or_else(|| reference.element_type().must());
            self.conditional_slot_.set(Value::none());
            let mut value = crate::compat::cpp_try!(self.rvalue(expr));
            let chosen = self.conditional_slot_.get();
            let decayed = crate::compat::cpp_try!(DecayedType(
                &self.lowering_.unit_graph().types,
                facts.r#type.get().must(),
            ));
            let converted = crate::compat::cpp_try!(self.convert_implicit(
                &value,
                decayed,
                object,
                context,
                expr.location,
            ));
            value = crate::compat::cpp_try!(self.fit(&converted, object));
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(object));
            let mut temporary: Place = crate::compat::zeroed::zeroed();
            temporary.storage = crate::compat::cpp_try!(self.scalar_temporary(
                expr,
                chosen,
                facts.r#type.get().must(),
                (storage, object),
                persistent,
                reference_kind,
            ));
            crate::compat::cpp_try!(self.store(storage, &value, &temporary));
            return self.address_of(&temporary);
        }
        if facts.category() == ValueCategory::PRValue
            && facts.r#type.get().must().unqualified_type().kind == SK::Class
        {
            let object = crate::compat::cpp_try!(self.temporary_object(
                expr,
                persistent,
                if context == ConversionContext::Argument {
                    SlotKind::Arg
                } else {
                    SlotKind::Tmpobj
                },
            ));
            if conversion
                .is_some_and(|conversion| conversion.second == ValueConversion::DerivedToBase)
            {
                return self.to_base(
                    object,
                    facts
                        .r#type
                        .get()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .must(),
                    reference
                        .element_type()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .must(),
                    expr.location,
                    BaseAccess::Complete,
                );
            }
            return Ok(object);
        }
        if facts.category() == ValueCategory::PRValue
            && facts.r#type.get().must().kind != SK::Function
        {
            self.conditional_slot_.set(Value::none());
            let mut value = crate::compat::cpp_try!(self.rvalue(expr));
            let chosen = self.conditional_slot_.get();
            let element = reference.element_type().must();
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(element));
            value = crate::compat::cpp_try!(self.fit(&value, element));
            let mut temporary: Place = crate::compat::zeroed::zeroed();
            temporary.storage = crate::compat::cpp_try!(self.scalar_temporary(
                expr,
                chosen,
                facts.r#type.get().must(),
                (storage, element),
                persistent,
                reference_kind,
            ));
            crate::compat::cpp_try!(self.store(storage, &value, &temporary));
            return self.address_of(&temporary);
        }
        self.bind_cast_operand(expr, normalized, reference, facts, conversion, persistent)
    }

    fn bind_cast_operand(
        &self,
        expr: Node<'u, Expr>,
        normalized: Node<'u, Expr>,
        reference: &'u SemanticType,
        facts: &'u crate::expression_facts_h::ExprFacts,
        conversion: Option<&'u Conversion>,
        persistent: bool,
    ) -> Result<Value, EmissionFailure> {
        let made = CastTemporaryOperand(normalized);
        let bound = if let Some(made) = made {
            crate::compat::cpp_try!(self.bind_reference(
                made,
                facts.target().must(),
                ConversionContext::Cast,
                persistent,
            ))
        } else {
            crate::compat::cpp_try!(self.address(expr))
        };
        if conversion.is_some_and(|conversion| conversion.second == ValueConversion::DerivedToBase)
        {
            let from = facts
                .r#type
                .get()
                .must()
                .unqualified_type()
                .class_entity()
                .must();
            let access = if made.is_none() && VirtualBaseCount(from) != 0 {
                self.member_base_access(expr, false)
            } else {
                BaseAccess::Table
            };
            return self.to_base(
                bound,
                from,
                reference
                    .element_type()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .must(),
                expr.location,
                access,
            );
        }
        Ok(bound)
    }

    pub fn push_default_argument(
        &self,
        callee: Option<&'u FunctionEntity>,
        index: u32,
        parameter: &'u SemanticType,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let saved = self.source_site_.get();
        if self.source_site_.get() == Self::kNoSourceSite && location != 0 {
            self.source_site_.set(location);
        }
        let argument =
            crate::compat::cpp_try!(self.lowering_.default_argument(callee.must(), index)).must();
        crate::compat::cpp_try!(self.push_argument(argument, Some(parameter)));
        self.source_site_.set(saved);
        Ok(())
    }
    pub fn variadic_argument_fact(
        &self,
        classes: u8,
        ty: TypeKind,
        shape: AggregateShape,
    ) -> Result<(), EmissionFailure> {
        if classes == 0 && ty == TypeKind::Void && shape.element == AggregateElement::None {
            return Ok(());
        }
        let index = self.arguments_.len();
        while self
            .variadic_facts_
            .last()
            .is_some_and(|entry| entry.0 >= index)
        {
            self.variadic_facts_.pop();
        }
        let kind = if shape.element == AggregateElement::None {
            ty.0
        } else {
            0x80 | shape.element.0
        };
        let value = u32::from(classes) | (u32::from(kind) << 8) | (u32::from(shape.count) << 16);
        crate::compat::cpp_try!(self.variadic_facts_.push((index, value)));
        Ok(())
    }
    pub fn arguments(
        &self,
        written: &[Option<Node<'u, Expr>>],
        function: &'u SemanticType,
        callee: Option<&'u FunctionEntity>,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let given = written.len() as u32;
        let params = function.param_list();
        let param_count = params.len() as u32;
        let count = if param_count > given {
            param_count
        } else {
            given
        };
        for i in 0..count {
            let argument = if i < given { written[i as usize] } else { None };
            let Some(argument) = argument else {
                if callee.is_none_or(|callee| {
                    callee
                        .default_arguments_slice()
                        .is_none_or(|defaults| defaults[i as usize].is_null())
                }) {
                    return Err(crate::compat::cpp_try!(LoweringError::new(
                        location,
                        c"a call without an argument for a parameter",
                    ))
                    .into());
                }
                crate::compat::cpp_try!(self.push_default_argument(
                    callee,
                    i,
                    params[i as usize],
                    location,
                ));
                continue;
            };
            crate::compat::cpp_try!(self.push_argument(
                argument,
                if i < param_count {
                    Some(params[i as usize])
                } else {
                    None
                },
            ));
        }
        Ok(())
    }
    pub fn push_argument(
        &self,
        argument: Node<'u, Expr>,
        parameter: Option<&'u SemanticType>,
    ) -> Result<(), EmissionFailure> {
        self.push_converted(
            argument,
            parameter,
            WithoutParentheses(argument)
                .get()
                .facts
                .get()
                .must()
                .conversion
                .borrow(),
        )
    }
    #[inline(never)]
    pub fn push_converted(
        &self,
        argument: Node<'u, Expr>,
        parameter: Option<&'u SemanticType>,
        conversion: Option<&'u Conversion>,
    ) -> Result<(), EmissionFailure> {
        if let Some(parameter) = parameter
            && parameter.is_reference()
        {
            let bound = crate::compat::cpp_try!(self.bind_converted(
                argument,
                conversion,
                parameter,
                ConversionContext::Argument,
                false,
            ));
            crate::compat::cpp_try!(self.arguments_.push(bound));
        } else if let Some(parameter) = parameter
            && parameter.unqualified_type().kind == SK::Class
        {
            if parameter.transparent_union() {
                let abi = super::super::aggregates_h::CTransparentUnionAbiTypeRef(parameter);
                let mut source = argument.get().facts.get().must().r#type.get().must();
                if source.unqualified_type().class_entity().is_some() {
                    let mut object: Place = crate::compat::zeroed::zeroed();
                    object.storage = self.object_address(argument)?;
                    object.is_volatile = source.cv & super::super::semantic_types_h::kVolatile != 0;
                    object.untyped = true;
                    let storage = self.lowering_.storage_type(abi)?;
                    let value = self.load(storage, &object)?.value;
                    self.arguments_.push(value)?;
                } else {
                    let argument_value = self.rvalue(argument)?;
                    let value = self.apply_converted(
                        argument,
                        conversion,
                        &argument_value,
                        ConversionContext::Argument,
                    )?;
                    if let Some(conversion) = conversion {
                        source = conversion.result.borrow().must();
                    }
                    let converted =
                        self.convert(&value, source, abi, ConversionContext::Argument, false)?;
                    let value = self.fit(&converted, abi)?.value;
                    self.arguments_.push(value)?;
                }
                return Ok(());
            }
            crate::compat::cpp_try!(self.push_class_argument(argument, parameter, conversion));
        } else if parameter.is_none()
            && WithoutParentheses(argument)
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .is_some_and(|ty| ty.unqualified_type().kind == SK::Class)
            && !Self::conversion_function(conversion)
        {
            let ty = WithoutParentheses(argument)
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type();
            let mut temporary: Place = crate::compat::zeroed::zeroed();
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            temporary.storage = Value::slot(crate::compat::cpp_try!(
                self.generated_slot(SlotKind::Arg, storage)
            ));
            let object = crate::compat::cpp_try!(self.address_of(&temporary));
            crate::compat::cpp_try!(self.initialize_from(
                argument,
                conversion,
                object,
                argument.location,
            ));
            if (self.lowering_.object_mode() || needs_aggregate_shape(self.program_.target()))
                && crate::compat::cpp_try!(self.lowering_.passed_directly(ty.class_entity().must()))
            {
                let shape = if needs_aggregate_shape(self.program_.target()) {
                    crate::compat::cpp_try!(self.lowering_.aggregate_shape(Some(ty)))
                } else {
                    AggregateShape::default()
                };
                let classes = if self.lowering_.object_mode() {
                    crate::compat::cpp_try!(self.lowering_.object_classes(Some(ty)))
                } else {
                    0
                };
                crate::compat::cpp_try!(self.variadic_argument_fact(
                    classes,
                    TypeKind::Void,
                    shape,
                ));
                crate::compat::cpp_try!(self.arguments_.push(temporary.storage));
            } else {
                crate::compat::cpp_try!(self.arguments_.push(object));
            }
        } else {
            let mut value = if Self::conversion_function(conversion) {
                crate::compat::cpp_try!(self.converted_value(
                    argument,
                    conversion.must(),
                    ConversionContext::Argument,
                ))
            } else {
                let value = crate::compat::cpp_try!(self.rvalue(argument));
                crate::compat::cpp_try!(self.apply_converted(
                    argument,
                    conversion,
                    &value,
                    ConversionContext::Argument,
                ))
            };
            if let Some(parameter) = parameter {
                value = crate::compat::cpp_try!(self.fit(&value, parameter));
            }
            if parameter.is_none() && value.r#type.kind() == TypeKind::I128 {
                let ty = conversion
                    .and_then(|c| c.target.borrow())
                    .unwrap_or_else(|| {
                        WithoutParentheses(argument)
                            .get()
                            .facts
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must()
                    });
                if self.lowering_.aarch64_member_pointer_pair(ty)
                    || (is_wasm(self.program_.target()) && ty.kind == SK::BitInt)
                {
                    // Preserve eight-byte alignment at the unnamed boundary.
                    let shape = crate::compat::cpp_try!(self.lowering_.aggregate_shape(Some(ty)));
                    crate::compat::cpp_try!(self.variadic_argument_fact(0, TypeKind::Void, shape,));
                    let object = crate::compat::cpp_try!(self.variadic_wide_object(&value, ty));
                    crate::compat::cpp_try!(self.arguments_.push(object));
                    return Ok(());
                }
            }
            let classes = if parameter.is_none()
                && self.lowering_.object_mode()
                && (value.r#type.is_object() || value.r#type.kind() == TypeKind::I128)
            {
                let ty = conversion.and_then(|c| c.target.borrow()).or_else(|| {
                    WithoutParentheses(argument)
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                });
                crate::compat::cpp_try!(self.lowering_.object_classes(ty))
            } else {
                0
            };
            let passed_type = if parameter.is_none()
                && needs_aggregate_shape(self.program_.target())
                && !value.r#type.is_object()
            {
                value.r#type.kind()
            } else {
                TypeKind::Void
            };
            let mut passed_shape = AggregateShape::default();
            if parameter.is_none()
                && needs_aggregate_shape(self.program_.target())
                && value.r#type.is_object()
            {
                let ty = conversion.and_then(|c| c.target.borrow()).or_else(|| {
                    WithoutParentheses(argument)
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                });
                passed_shape = crate::compat::cpp_try!(self.lowering_.aggregate_shape(ty));
            }
            if classes != 0
                || passed_type != TypeKind::Void
                || passed_shape.element != AggregateElement::None
            {
                crate::compat::cpp_try!(self.variadic_argument_fact(
                    classes,
                    passed_type,
                    passed_shape,
                ));
            }
            if parameter.is_none()
                && value.r#type.kind() == TypeKind::I128
                && self.lowering_.object_mode()
                && !is_aarch64(self.program_.target())
            {
                value.value = crate::compat::cpp_try!(
                    self.variadic_wide_object(
                        &value,
                        WithoutParentheses(argument)
                            .get()
                            .facts
                            .get()
                            .must()
                            .r#type
                            .get()
                            .must(),
                    )
                );
            }
            crate::compat::cpp_try!(self.arguments_.push(value.value));
        }
        Ok(())
    }

    fn push_class_argument(
        &self,
        argument: Node<'u, Expr>,
        parameter: &'u SemanticType,
        conversion: Option<&'u Conversion>,
    ) -> Result<(), EmissionFailure> {
        let caller = crate::compat::cpp_try!(self.caller_destroyed(Some(parameter)));
        if caller {
            crate::compat::cpp_try!(self.temporary_region(false, false));
        }
        let target = parameter.unqualified_type().class_entity().must();
        let kind = if caller || !crate::compat::cpp_try!(self.lowering_.passed_directly(target)) {
            SlotKind::Arg
        } else {
            SlotKind::Argobj
        };
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(parameter));
        let slot = if caller {
            crate::compat::cpp_try!(self.argument_slot(storage, kind))
        } else {
            crate::compat::cpp_try!(self.generated_slot(kind, storage))
        };
        let mut temporary: Place = crate::compat::zeroed::zeroed();
        temporary.storage = Value::slot(slot);
        let object = crate::compat::cpp_try!(self.address_of(&temporary));
        if caller {
            crate::compat::cpp_try!(self.region_event());
        }
        let saved = self.passing_empty_.get();
        let source = WithoutParentheses(argument);
        {
            let stored = source.kind == ExprKind::FunctionalCast
                && source
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .and_then(|ty| ty.unqualified_type().class_entity())
                    .is_some_and(|cls| ptr::eq(cls, target));
            self.passing_empty_.set(stored);
        }
        crate::compat::cpp_try!(self.initialize_from(
            argument,
            conversion,
            object,
            argument.location,
        ));
        self.passing_empty_.set(saved);
        if caller {
            crate::compat::cpp_try!(self.temporary_alive(
                if self.element_sharing_.get() && self.element_scopes_.get() == 1 {
                    temporary.storage
                } else {
                    object
                },
                parameter,
                0,
            ));
        }
        let value = if caller || !crate::compat::cpp_try!(self.lowering_.passed_directly(target)) {
            object
        } else {
            Value::slot(slot)
        };
        crate::compat::cpp_try!(self.arguments_.push(value));

        Ok(())
    }

    pub fn object_address(&self, expr: Node<'u, Expr>) -> Result<Value, EmissionFailure> {
        let e = WithoutParentheses(expr);
        if e.get().facts.get().must().category() != ValueCategory::PRValue {
            return self.address(e);
        }
        self.temporary_object(e, false, SlotKind::Tmpobj)
    }
    pub fn call_object(
        &self,
        expr: Node<'u, CallExpr>,
        function: &'u FunctionEntity,
    ) -> Result<Value, EmissionFailure> {
        let callee = WithoutParentheses(expr.get().callee.node().must());
        let target = function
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
            .unqualified_type()
            .class_entity()
            .must();
        self.call_object_class_.set(None);
        if expr.get().base_.facts.get().must().flags() & kOperatorCall != 0 {
            let object = crate::compat::cpp_try!(self.object_address(callee));
            return self.to_base(
                object,
                callee
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .must(),
                target,
                expr.base_.location,
                BaseAccess::Table,
            );
        }
        if callee.get().facts.get().must().flags() & kImplicitThis != 0 {
            let mut current = self.object_class_current();
            self.call_object_class_.set(current);
            let mut object = crate::compat::cpp_try!(self.object_pointer(expr.base_.location));
            if current.must().anonymous.get() {
                let mut anonymous = 0;
                let home = crate::compat::cpp_try!(self.lowering_.anonymous_home(
                    current.must(),
                    &mut anonymous,
                    expr.base_.location,
                ));
                object = crate::compat::cpp_try!(self.anonymous_object(
                    object,
                    &mut current,
                    Some(home),
                    expr.base_.location,
                ));
            }
            let naming = crate::compat::cpp_try!(self.lowering_.call_naming_class(expr));
            if let Some(naming) = naming {
                object = crate::compat::cpp_try!(self.to_base(
                    object,
                    current.must(),
                    naming,
                    expr.base_.location,
                    BaseAccess::Table,
                ));
                current = Some(naming);
            }
            return self.to_base(
                object,
                current.must(),
                target,
                expr.base_.location,
                BaseAccess::Table,
            );
        }
        if callee.kind != ExprKind::Member {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                expr.base_.location,
                c"a member function call without an object",
            ))
            .into());
        }
        let access = callee.cast::<MemberExpr>();
        let base_expr = access.get().base.node().must();
        let mut object_type = WithoutParentheses(base_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must();
        let mut object;
        if access.op == TokenKind::OP_ARROW {
            object =
                crate::compat::cpp_try!(self.operand(base_expr, ConversionContext::Operand)).value;
            object_type = if object_type.kind == SK::Array {
                object_type.element_type().must()
            } else {
                object_type.unqualified_type().element_type().must()
            };
        } else {
            object = crate::compat::cpp_try!(self.object_address(base_expr));
        }
        let mut from = object_type.unqualified_type().class_entity();
        self.call_object_class_.set(from);
        let naming = crate::compat::cpp_try!(self.lowering_.member_naming_class(access.upcast()));
        if let Some(naming) = naming {
            object = crate::compat::cpp_try!(self.to_base(
                object,
                from.must(),
                naming,
                expr.base_.location,
                BaseAccess::Table,
            ));
            from = Some(naming);
        }
        self.to_base(
            object,
            from.must(),
            target,
            expr.base_.location,
            BaseAccess::Table,
        )
    }
    #[inline(never)]
    pub fn operator_call(
        &self,
        expr: Node<'u, Expr>,
        destination: Value,
    ) -> Result<RValue, EmissionFailure> {
        let e = WithoutParentheses(expr);
        let facts = e.get().facts.get().must();
        let function = facts.entity.get_as::<FunctionEntity>().must();
        let mut operands: [Option<Node<'u, Expr>>; 2] = [None; 2];

        let mut postfix = false;
        let count = match e.kind {
            ExprKind::Binary | ExprKind::Assign => {
                let binary = e.cast::<BinaryExpr>();
                operands[0] = binary.get().left.get();
                operands[1] = binary.get().right.get();
                2
            }
            ExprKind::Subscript => {
                let sub = e.cast::<SubscriptExpr>();
                operands[0] = sub.get().base.get();
                operands[1] = sub.get().index.get();
                2
            }
            ExprKind::Postfix | ExprKind::Unary => {
                postfix = e.kind == ExprKind::Postfix;
                operands[0] = e.cast::<UnaryExpr>().get().operand.get();
                1
            }
            _ => {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    e.location,
                    c"an operator call outside the supported forms",
                ))
                .into());
            }
        };
        let ty = function.base.r#type.get().must().canonical_type();
        let member = function.member.get() && !function.is_static.get();
        let base = self.arguments_.len();
        let throws = crate::compat::cpp_try!(self.call_may_throw(Some(function)));
        crate::compat::cpp_try!(self.begin_call(throws));
        if crate::compat::cpp_try!(self.lowering_.indirect_result_function(function)) {
            crate::compat::cpp_try!(self.arguments_.push(destination));
        }
        let mut first = 0;
        let mut object_value = Value::none();
        if member {
            let object = WithoutParentheses(operands[0].must());
            let address = crate::compat::cpp_try!(self.object_address(object));
            object_value = crate::compat::cpp_try!(
                self.to_base(
                    address,
                    object
                        .get()
                        .facts
                        .get()
                        .must()
                        .r#type
                        .get()
                        .must()
                        .unqualified_type()
                        .class_entity()
                        .must(),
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
                        .unqualified_type()
                        .class_entity()
                        .must(),
                    e.location,
                    BaseAccess::Table,
                )
            );
            crate::compat::cpp_try!(self.arguments_.push(object_value));
            first = 1;
        }
        for (i, operand_entry) in operands[..count].iter().enumerate().skip(first) {
            crate::compat::cpp_try!(
                self.push_argument(operand_entry.must(), Some(ty.param_list()[i - first]))
            );
        }
        if postfix {
            let zero = crate::compat::cpp_try!(self.integer(Type::scalar(TypeKind::I32), 0));
            crate::compat::cpp_try!(self.arguments_.push(zero.value));
        }
        if self.arguments_.len() == base + 2
            && crate::compat::cpp_try!(self.copy_assignment(
                function,
                object_value,
                self.arguments_.at(base + 1),
                e.location,
            ))
        {
            let copied = RValue {
                r#type: crate::compat::cpp_try!(self.result_type_function(function)),
                value: object_value,
            };
            self.arguments_.truncate(base);
            self.end_call(throws);
            return Ok(copied);
        }
        let mut signature = kNoId;
        let callee = crate::compat::cpp_try!(self.member_callee(
            function,
            object_value,
            facts.flags() & super::super::expression_facts_h::kVirtualCall != 0,
            &mut signature,
        ));
        let result = crate::compat::cpp_try!(self.result_type_function(function));
        let mut value = RValue {
            r#type: result,
            value: Value::none(),
        };
        value.value =
            crate::compat::cpp_try!(self.emit_call(result, callee, base, signature, throws, false));
        self.end_call(throws);
        if result.kind() == TypeKind::Obj {
            crate::compat::cpp_try!(self.copy_result(
                &value,
                facts.r#type.get().must(),
                destination,
                e.location,
            ));
        }
        Ok(value)
    }
    #[inline(never)]
    pub fn literal(
        &self,
        expr: Node<'u, LiteralExpr>,
        destination: Value,
    ) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let location = expr.base_.location;
        let resolve_storage = |ty: &'u SemanticType| self.lowering_.storage_type(ty);
        let scan_floating = |ty: &'u SemanticType, length: u32, allow_overflow| {
            self.source_floating_literal(
                ty,
                &expr.get().spelling.bytes()[..length as usize],
                location,
                allow_overflow,
                resolve_storage,
            )
        };
        if facts.flags() & kUserLiteral != 0 {
            let function = facts.entity.get_as::<FunctionEntity>().must();
            let base = self.arguments_.len();
            let indirect =
                crate::compat::cpp_try!(self.lowering_.indirect_result_function(function));
            if indirect {
                crate::compat::cpp_try!(self.arguments_.push(destination));
            }
            if (facts.value() & 255) == kLiteralCallString {
                let signature = function.base.r#type.get().must().canonical_type();
                let unit = signature.param_list()[0].unqualified_type().element_type();
                let mut array: Place = crate::compat::zeroed::zeroed();
                array.storage = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_.string_literal(expr, unit)
                ));
                let address = crate::compat::cpp_try!(self.address_of(&array));
                crate::compat::cpp_try!(self.arguments_.push(address));
                let length = crate::compat::cpp_try!(
                    self.integer_semantic(signature.param_list()[1], facts.value() >> 8)
                );
                crate::compat::cpp_try!(self.arguments_.push(length.value));
            } else if (facts.value() & 255) == kLiteralCallRaw {
                let mut array: Place = crate::compat::zeroed::zeroed();
                array.storage = Value::symbol(crate::compat::cpp_try!(
                    self.lowering_.string_literal(expr, None)
                ));
                let address = crate::compat::cpp_try!(self.address_of(&array));
                crate::compat::cpp_try!(self.arguments_.push(address));
            } else if (facts.value() & 255) == kLiteralCallCharacter {
                let parameter = function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .param_list()[0];
                let value =
                    crate::compat::cpp_try!(self.integer_semantic(parameter, facts.value() >> 8));
                crate::compat::cpp_try!(self.arguments_.push(value.value));
            } else if (facts.value() & 255) == kLiteralCallCooked {
                let length = (facts.value() >> 8) as u32;
                let parameter = function
                    .base
                    .r#type
                    .get()
                    .must()
                    .canonical_type()
                    .param_list()[0];
                let mut digits = 0;
                if !super::super::conversions_h::IsFloating(parameter) {
                    let text = &expr.get().spelling.bytes()[..length as usize];
                    if !UserIntegerValue(text, length, &mut digits) {
                        return Err(crate::compat::cpp_try!(LoweringError::new(
                            location,
                            c"a user-defined integer literal beyond unsigned long long",
                        ))
                        .into());
                    }
                    let storage = crate::compat::cpp_try!(self.lowering_.storage_type(parameter));
                    let value = crate::compat::cpp_try!(self.integer(storage, digits));
                    crate::compat::cpp_try!(self.arguments_.push(value.value));
                } else {
                    let value = crate::compat::cpp_try!(scan_floating(parameter, length, false));
                    crate::compat::cpp_try!(self.arguments_.push(value.value));
                }
            }
            crate::compat::cpp_try!(self.lowering_.demand(function, EntryVariant::Complete));
            let ty = crate::compat::cpp_try!(self.result_type_function(function));
            let throws = crate::compat::cpp_try!(self.call_may_throw(Some(function)));
            let symbol = crate::compat::cpp_try!(self.lowering_.function_symbol(function));
            let value = RValue {
                r#type: ty,
                value: crate::compat::cpp_try!(self.emit_call(
                    ty,
                    Value::symbol(symbol),
                    base,
                    kNoId,
                    throws,
                    false,
                )),
            };
            if ty.kind() == TypeKind::Obj {
                crate::compat::cpp_try!(self.copy_result(
                    &value,
                    facts.r#type.get().must(),
                    destination,
                    location,
                ));
            }
            return Ok(value);
        }
        let ty = facts.r#type.get().must();
        if expr.floating {
            let [low, high] = expr.cast::<FloatingLiteralExpr>().bits_words();
            return self.floating_encoding(ty, Literal { low, high }, resolve_storage);
        }
        if expr.imaginary {
            let component = ty.element_type().must();
            let imaginary = if super::super::conversions_h::IsFloating(component) {
                crate::compat::cpp_try!(scan_floating(component, facts.value() as u32, true))
            } else {
                let storage = crate::compat::cpp_try!(self.lowering_.storage_type(component));
                crate::compat::cpp_try!(self.integer(storage, facts.value()))
            };
            let real = crate::compat::cpp_try!(self.zero_value(component));
            return self.complex_value(ty, &real, &imaginary);
        }
        let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
        if super::super::conversions_h::IsFloating(ty) {
            return scan_floating(ty, facts.value() as u32, false);
        }
        if expr.bit_int && ty.bound > 64 {
            return Ok(crate::compat::cpp_try!(self.integer_bits(
                storage,
                &Literal {
                    low: facts.value(),
                    high: LiteralExpr::integer_high_bits(expr),
                },
            )));
        }
        Ok(crate::compat::cpp_try!(
            self.integer(storage, facts.value())
        ))
    }
    #[inline(never)]
    pub fn builtin_trait_value(
        &self,
        node: Node<'u, BuiltinTraitExpr>,
    ) -> Result<RValue, EmissionFailure> {
        use super::super::lowir_types_h::BinaryOp;
        let facts = node.get().base_.facts.get().must();
        if (node.r#trait == GnuTrait::RealPart || node.r#trait == GnuTrait::ImagPart)
            && WithoutParentheses(node.get().operand.get().must())
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must()
                .unqualified_type()
                .kind
                == SK::Complex
        {
            return self.complex_part(
                WithoutParentheses(node.get().operand.get().must()),
                node.r#trait == GnuTrait::ImagPart,
            );
        }
        if node.r#trait == GnuTrait::RealPart {
            return self.rvalue(node.get().operand.get().must());
        }
        if node.r#trait == GnuTrait::ImagPart {
            crate::compat::cpp_try!(self.discard(node.get().operand.get().must()));
            let result_type = facts.r#type.get().must();
            let ty = crate::compat::cpp_try!(self.lowering_.storage_type(result_type));
            if SoftFloatOf(result_type) != SoftFloat::None {
                return self.soft_zero(SoftFloatOf(result_type));
            }
            return if ty.is_float() {
                Ok(crate::compat::cpp_try!(self.floating(
                    ty,
                    &crate::compat::cpp_try!(float_literal(
                        ty.kind(),
                        LongDouble::from_words(0, 0),
                    )),
                )))
            } else {
                Ok(crate::compat::cpp_try!(self.integer(ty, 0)))
            };
        }
        if node.r#trait == GnuTrait::ConvertVector {
            return self.convert_vector(node);
        }
        if node.r#trait == GnuTrait::BitCast {
            return self.bit_cast(node);
        }
        if node.r#trait == GnuTrait::Offsetof {
            let plan = facts.offsetof_plan().must();
            let result_type = facts.r#type.get().must();
            let ty = crate::compat::cpp_try!(self.lowering_.storage_type(result_type));
            let mut result = crate::compat::cpp_try!(self.integer(ty, plan.base));
            let mut term = plan.terms.get();
            while let Some(current) = term {
                let current_index = current.index.get().must();
                let index = crate::compat::cpp_try!(
                    self.operand(current_index, ConversionContext::Operand)
                );
                let from = WithoutParentheses(current_index)
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must();
                let converted = crate::compat::cpp_try!(self.convert(
                    &index,
                    from,
                    result_type,
                    ConversionContext::Additive,
                    false,
                ));
                let stride = crate::compat::cpp_try!(self.integer(ty, current.stride));
                let scaled =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Mul, ty, &converted, &stride, 0));
                result =
                    crate::compat::cpp_try!(self.binary(BinaryOp::Add, ty, &result, &scaled, 0));
                term = current.next.get();
            }
            return Ok(result);
        }
        if node.r#trait != GnuTrait::VaArg {
            return Err(crate::compat::cpp_try!(LoweringError::new(
                node.base_.location,
                c"an unfolded type trait",
            ))
            .into());
        }
        let result_type = facts.r#type.get().must();
        let ty = crate::compat::cpp_try!(self.lowering_.storage_type(result_type));
        let entity = result_type.unqualified_type().class_entity();
        if let Some(entity) = entity
            && !((self.lowering_.object_mode() || needs_aggregate_shape(self.program_.target()))
                && crate::compat::cpp_try!(self.lowering_.passed_directly(entity)))
        {
            let pointer = self.program_.pointer_type();
            let mut inst = make_instruction(Opcode::VaArg, pointer);
            inst.ops[0] =
                crate::compat::cpp_try!(self.va_list_tag(node.get().operand.get().must()));
            let mut copy: Place = crate::compat::zeroed::zeroed();
            copy.storage = crate::compat::cpp_try!(self.emit_value(inst, pointer));
            return self.load(ty, &copy);
        }
        let wide = ty.kind() == TypeKind::I128
            && (self.lowering_.object_mode()
                || self.lowering_.aarch64_member_pointer_pair(result_type)
                || (is_wasm(self.program_.target()) && result_type.kind == SK::BitInt));
        let read = if wide {
            self.variadic_wide_type(result_type)
        } else {
            ty
        };
        let mut inst = make_instruction(Opcode::VaArg, read);
        inst.ops[0] = crate::compat::cpp_try!(self.va_list_tag(node.get().operand.get().must()));
        let value = RValue {
            value: crate::compat::cpp_try!(self.emit_value(inst, read)),
            r#type: read,
        };
        let classes = if self.lowering_.object_mode() {
            crate::compat::cpp_try!(self.lowering_.object_classes(Some(result_type)))
        } else {
            0
        };
        let instruction = self
            .builder_
            .last_instruction(self.builder_.insertion_block());
        if needs_aggregate_shape(self.program_.target()) && read.is_object() {
            let shape = crate::compat::cpp_try!(self.lowering_.aggregate_shape(Some(result_type)));
            let entry = super::super::lowir_program_h::ArgumentFacts::with_shape(
                instruction,
                0,
                classes,
                shape,
            );
            crate::compat::cpp_try!(
                self.builder_
                    .with_body_mut(|body| { vector::push(&mut body.argument_facts, entry) })
            );
        } else if classes != 0 {
            let entry = super::super::lowir_program_h::ArgumentFacts::new(
                instruction,
                0,
                classes,
                TypeKind::Void,
            );
            crate::compat::cpp_try!(
                self.builder_
                    .with_body_mut(|body| { vector::push(&mut body.argument_facts, entry) })
            );
        }
        if !wide {
            return self.normalize_bit_int(&value, result_type);
        }
        let mut bytes: Place = crate::compat::zeroed::zeroed();
        bytes.storage = Value::slot(crate::compat::cpp_try!(
            self.generated_slot(SlotKind::Arg, read)
        ));
        crate::compat::cpp_try!(self.store(read, &value, &bytes));
        let mut view: Place = crate::compat::zeroed::zeroed();
        view.storage = crate::compat::cpp_try!(self.address_of(&bytes));
        Self::qualify(&mut view, result_type);
        self.load(ty, &view)
    }
    pub fn block_call(
        &self,
        expr: Node<'u, CallExpr>,
        destination: Value,
        throws: bool,
        result: &mut Type,
        signature: &mut u32,
    ) -> Result<Value, EmissionFailure> {
        let callee_expr = expr.get().callee.node().must();
        let block = WithoutParentheses(callee_expr)
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type();
        let function = block.element_type().must().canonical_type();
        let types = &self.lowering_.unit_graph().types;
        let void = types.fundamental_ref(FundamentalType::Void).must();
        let pointer = crate::compat::cpp_try!(types.pointer(void));
        let mut parameters: Vec<&'u SemanticType> = Vec::new();
        crate::compat::cpp_try!(vector::push(&mut parameters, pointer));
        let extra = function.param_list();
        crate::compat::cpp_try!(vector::insert_copy(&mut parameters, extra));
        let returned = function.element_type().must();
        let invoke = crate::compat::cpp_try!(types.function(
            returned,
            &parameters,
            function.variadic,
            0,
            super::super::semantic_types_h::RefQualifier::None,
        ));
        crate::compat::cpp_try!(self.begin_call(throws));
        let literal =
            crate::compat::cpp_try!(self.operand(callee_expr, ConversionContext::Operand));
        if crate::compat::cpp_try!(self.lowering_.indirect_result_type(returned, invoke)) {
            crate::compat::cpp_try!(self.arguments_.push(destination));
        }
        crate::compat::cpp_try!(self.arguments_.push(literal.value));
        crate::compat::cpp_try!(self.arguments(
            expr.get().arguments.as_nodes(),
            function,
            None,
            expr.base_.location,
        ));
        let mut slot: Place = crate::compat::zeroed::zeroed();
        slot.storage = crate::compat::cpp_try!(self.element_address(literal.value, 2, 8));
        *result = crate::compat::cpp_try!(self.result_type_signature(returned, invoke));
        *signature = crate::compat::cpp_try!(self.lowering_.call_signature(invoke, false));
        Ok(crate::compat::cpp_try!(self.load(self.program_.pointer_type(), &slot)).value)
    }
    #[inline(never)]
    pub fn call(
        &self,
        expr: Node<'u, CallExpr>,
        destination: Value,
    ) -> Result<RValue, EmissionFailure> {
        let facts = expr.get().base_.facts.get().must();
        let location = expr.base_.location;
        if facts.flags() & kPseudoDestructor != 0 {
            let access = WithoutParentheses(expr.get().callee.node().must()).cast::<MemberExpr>();
            let base_expr = access.get().base.node().must();
            if access.op == TokenKind::OP_ARROW {
                crate::compat::cpp_try!(self.operand(base_expr, ConversionContext::Operand));
            } else {
                crate::compat::cpp_try!(self.glvalue(base_expr));
            }
            return Ok(RValue {
                r#type: Type::scalar(TypeKind::Void),
                value: Value::none(),
            });
        }
        let base = self.arguments_.len();
        let callee;
        let mut result = Type::scalar(TypeKind::Void);
        let mut signature = kNoId;
        let throws = facts.flags() & kDirectCall == 0
            || crate::compat::cpp_try!(
                self.call_may_throw(facts.entity.get_as::<FunctionEntity>())
            );
        if facts.flags() & kDirectCall != 0
            && facts.entity.get_as::<FunctionEntity>().must().builtin.get()
                == BuiltinFunction::Expect
            && expr.arguments.len() == 2
        {
            let operand = crate::compat::cpp_try!(self.operand(
                expr.get().arguments.get(0).must().get().must(),
                ConversionContext::Argument,
            ));
            let value = crate::compat::cpp_try!(
                self.fit(
                    &operand,
                    facts
                        .entity
                        .get_as::<FunctionEntity>()
                        .must()
                        .base
                        .r#type
                        .get()
                        .must()
                        .canonical_type()
                        .param_list()[0],
                )
            );
            crate::compat::cpp_try!(self.discard(expr.get().arguments.get(1).must().get().must()));
            return Ok(value);
        }
        if facts.flags() & kDirectCall != 0
            && (facts.entity.get_as::<FunctionEntity>().must().builtin.get()
                == BuiltinFunction::Unreachable
                || facts.entity.get_as::<FunctionEntity>().must().builtin.get()
                    == BuiltinFunction::Trap)
        {
            if facts.entity.get_as::<FunctionEntity>().must().builtin.get() == BuiltinFunction::Trap
            {
                let trap = crate::compat::cpp_try!(self.lowering_.trap_function());
                crate::compat::cpp_try!(self.emit_call(
                    Type::scalar(TypeKind::Void),
                    Value::symbol(trap),
                    self.arguments_.len(),
                    kNoId,
                    false,
                    false,
                ));
            }
            crate::compat::cpp_try!(self.terminate(&make_instruction(
                Opcode::Unreachable,
                Type::scalar(TypeKind::Void),
            )));
            return Ok(RValue {
                r#type: Type::scalar(TypeKind::Void),
                value: Value::none(),
            });
        }
        if facts.flags() & kDirectCall != 0 {
            return self.direct_expression_call(
                (expr, facts),
                location,
                destination,
                base,
                throws,
                (result, signature),
            );
        } else if WithoutParentheses(expr.get().callee.node().must())
            .get()
            .facts
            .get()
            .must()
            .flags()
            & kBoundMember
            != 0
        {
            let access = WithoutParentheses(expr.get().callee.node().must()).cast::<BinaryExpr>();
            let member_pointer = WithoutParentheses(access.get().right.get().must())
                .get()
                .facts
                .get()
                .must()
                .r#type
                .get()
                .must();
            let function = member_pointer
                .unqualified_type()
                .element_type()
                .must()
                .canonical_type();
            let returned = function.element_type().must();
            crate::compat::cpp_try!(self.begin_call(throws));
            if crate::compat::cpp_try!(self.lowering_.indirect_result_type(returned, function)) {
                crate::compat::cpp_try!(self.arguments_.push(destination));
            }
            let object_argument = self.arguments_.len();
            let object = crate::compat::cpp_try!(self.member_pointer_object(access));
            crate::compat::cpp_try!(self.arguments_.push(object));
            crate::compat::cpp_try!(self.arguments(
                expr.get().arguments.as_nodes(),
                function,
                None,
                location,
            ));
            callee = crate::compat::cpp_try!(self.member_pointer_callee(access, object_argument));
            result = crate::compat::cpp_try!(self.result_type_signature(returned, function));
            if callee.kind != ValueKind::Symbol {
                let nothrow = crate::compat::cpp_try!(
                    self.lowering_.callee_nothrow(expr.get().callee.node())
                );
                signature = crate::compat::cpp_try!(
                    self.lowering_
                        .member_call_signature(member_pointer, nothrow)
                );
            }
        } else if WithoutParentheses(expr.get().callee.node().must())
            .get()
            .facts
            .get()
            .must()
            .r#type
            .get()
            .must()
            .unqualified_type()
            .kind
            == SK::BlockPointer
        {
            callee = crate::compat::cpp_try!(self.block_call(
                expr,
                destination,
                throws,
                &mut result,
                &mut signature,
            ));
        } else {
            let callee_expr = expr.get().callee.node().must();
            let callee_facts = WithoutParentheses(callee_expr).get().facts.get().must();
            let callee_ty = callee_facts.r#type.get().must();
            let mut function = if callee_ty.kind == SK::Function {
                callee_ty
            } else {
                callee_ty.unqualified_type().element_type().must()
            };
            if function.c_unprototyped() {
                function = facts.target().must();
            }
            let returned = function.canonical_type().element_type().must();
            crate::compat::cpp_try!(self.begin_call(throws));
            if crate::compat::cpp_try!(self.lowering_.indirect_result_type(returned, function)) {
                crate::compat::cpp_try!(self.arguments_.push(destination));
            }
            crate::compat::cpp_try!(self.arguments(
                expr.get().arguments.as_nodes(),
                function,
                None,
                location,
            ));
            let mut selected = if callee_ty.kind == SK::Function {
                crate::compat::cpp_try!(self.address(callee_expr))
            } else {
                crate::compat::cpp_try!(self.operand(callee_expr, ConversionContext::Operand)).value
            };
            let mut null_bits = 0;
            let literal_callee = RValue {
                value: selected,
                r#type: Type::scalar(TypeKind::Void),
            };
            if self.is_integer_literal(&literal_callee, &mut null_bits) {
                selected =
                    crate::compat::cpp_try!(self.constant(self.program_.pointer_type(), null_bits))
                        .value;
            }
            result = crate::compat::cpp_try!(self.result_type_signature(returned, function));
            let nothrow =
                crate::compat::cpp_try!(self.lowering_.callee_nothrow(expr.get().callee.node()));
            signature = crate::compat::cpp_try!(self.lowering_.call_signature(function, nothrow));
            callee = selected;
        }
        self.finish_expression_call(
            (facts, location),
            destination,
            base,
            throws,
            (callee, result),
            signature,
        )
    }

    fn finish_expression_call(
        &self,
        (facts, location): (&'u ExprFacts, u32),
        destination: Value,
        base: usize,
        throws: bool,
        (callee, result): (Value, Type),
        mut signature: u32,
    ) -> Result<RValue, EmissionFailure> {
        if self.fenv_access() {
            signature =
                crate::compat::cpp_try!(self.lowering_.fenv_library_signature(callee, signature));
        }
        let value = RValue {
            r#type: result,
            value: crate::compat::cpp_try!(
                self.emit_call(result, callee, base, signature, throws, false)
            ),
        };
        self.end_call(throws);
        if result.kind() == TypeKind::Obj {
            crate::compat::cpp_try!(self.copy_result(
                &value,
                facts.r#type.get().must(),
                destination,
                location,
            ));
        }
        self.normalize_bit_int(&value, facts.r#type.get().must())
    }

    fn direct_expression_call(
        &self,
        (expr, facts): (Node<'u, CallExpr>, &'u ExprFacts),
        location: u32,
        destination: Value,
        base: usize,
        throws: bool,
        (mut result, mut signature): (Type, u32),
    ) -> Result<RValue, EmissionFailure> {
        let function = facts.entity.get_as::<FunctionEntity>().must();
        let target = self.program_.target();
        if (super::super::target_model_h::is_wasm(target)
            || super::super::target_model_h::is_aarch64(target))
            && function.gnu_builtin.get() == GnuBuiltin::Library
        {
            let mut result = RValue {
                value: Value::none(),
                r#type: Type::scalar(TypeKind::Void),
            };
            if crate::compat::cpp_try!(self.float_instruction_builtin(expr, function, &mut result))
            {
                return Ok(result);
            }
        }
        if function.gnu_builtin.get() == GnuBuiltin::FloatAbs {
            let ty =
                crate::compat::cpp_try!(self.lowering_.storage_type(facts.r#type.get().must()));
            if ty.kind() == TypeKind::F32 || ty.kind() == TypeKind::F64 {
                let operand = crate::compat::cpp_try!(self.operand(
                    expr.get().arguments.get(0).must().get().must(),
                    ConversionContext::Argument,
                ));
                let fit = crate::compat::cpp_try!(
                    self.fit(
                        &operand,
                        function
                            .base
                            .r#type
                            .get()
                            .must()
                            .canonical_type()
                            .param_list()[0],
                    )
                );
                return self.absolute_float(&fit);
            }
        }
        if function.destructor.get() && function.trivial.get() {
            let callee_expr = WithoutParentheses(expr.get().callee.node().must());
            if let Some(access) = callee_expr.downcast::<MemberExpr>() {
                let base_expr = access.get().base.node().must();
                if access.op == TokenKind::OP_ARROW {
                    crate::compat::cpp_try!(self.operand(base_expr, ConversionContext::Operand));
                } else {
                    crate::compat::cpp_try!(self.object_address(base_expr));
                }
            }
            return Ok(RValue {
                r#type: Type::scalar(TypeKind::Void),
                value: Value::none(),
            });
        }
        let converting = if function.conversion.get() {
            self.member_closure(function)
        } else {
            None
        };
        if let Some(converting) = converting
            && converting
                .conversion
                .get()
                .is_some_and(|conv| ptr::eq(conv, function))
        {
            let callee_expr = WithoutParentheses(expr.get().callee.node().must());
            if let Some(access) = callee_expr.downcast::<MemberExpr>() {
                let base_expr = access.get().base.node().must();
                if base_expr.kind != ExprKind::Lambda
                    && !Self::side_effect_free(base_expr, false, 0)
                {
                    if access.op == TokenKind::OP_ARROW {
                        crate::compat::cpp_try!(
                            self.operand(base_expr, ConversionContext::Operand)
                        );
                    } else {
                        crate::compat::cpp_try!(self.object_address(base_expr));
                    }
                }
            }
            return Ok(RValue {
                r#type: self.program_.pointer_type(),
                value: crate::compat::cpp_try!(
                    self.function_address(converting.invoker.get().must(), location)
                ),
            });
        }
        crate::compat::cpp_try!(
            self.note_call_arguments(Some(function), expr.get().arguments.as_nodes())
        );
        crate::compat::cpp_try!(self.begin_call(throws));
        let callee_expr = WithoutParentheses(expr.get().callee.node().must());
        let returned = function
            .base
            .r#type
            .get()
            .must()
            .canonical_type()
            .element_type();
        if crate::compat::cpp_try!(self.lowering_.indirect_result_function(function)) {
            crate::compat::cpp_try!(self.arguments_.push(destination));
        }
        let mut object = Value::none();
        let closure = if function.member.get() && !function.is_static.get() {
            self.member_closure(function)
        } else {
            None
        };
        let invoked = closure.is_some_and(|closure| {
            closure
                .call
                .get()
                .is_some_and(|call| ptr::eq(call, function))
                && !closure.invoker.is_null()
        }) && callee_expr.kind == ExprKind::Lambda
            && function
                .body
                .borrow()
                .must()
                .body
                .get()
                .must()
                .base_
                .function_body_syntax
                .get()
                & super::super::ast_statements_h::kCoroutineOperation
                == 0;
        let mut selected = Value::none();
        if invoked {
            let closure = closure.must();
            let invoker = closure.invoker.get().must();
            crate::compat::cpp_try!(self.arguments(
                expr.get().arguments.as_nodes(),
                invoker.base.r#type.get().must().canonical_type(),
                Some(function),
                location,
            ));
            selected = crate::compat::cpp_try!(self.function_address(invoker, location));
            result = crate::compat::cpp_try!(self.result_type_function(invoker));
            let nothrow = crate::compat::cpp_try!(self.lowering_.function_nothrow(function));
            signature = crate::compat::cpp_try!(
                self.lowering_
                    .call_signature(invoker.base.r#type.get().must(), nothrow)
            );
        } else if function.member.get() && !function.is_static.get() {
            object = crate::compat::cpp_try!(self.call_object(expr, function));
            crate::compat::cpp_try!(self.arguments_.push(object));
        } else if function.explicit_object().get() {
            // Already present as the first converted argument.
        } else if callee_expr.kind == ExprKind::Member {
            crate::compat::cpp_try!(self.member_object(callee_expr.cast::<MemberExpr>()));
        } else if function.member.get()
            && facts.flags() & kOperatorCall != 0
            && !Self::side_effect_free(callee_expr, false, 0)
        {
            crate::compat::cpp_try!(self.discard(callee_expr));
        }
        if !invoked {
            crate::compat::cpp_try!(self.arguments(
                expr.get().arguments.as_nodes(),
                function.base.r#type.get().must().canonical_type(),
                Some(function),
                location,
            ));
            if self.arguments_.len() == base + 2
                && crate::compat::cpp_try!(self.copy_assignment(
                    function,
                    object,
                    self.arguments_.at(base + 1),
                    location,
                ))
            {
                let copied = RValue {
                    r#type: crate::compat::cpp_try!(self.result_type_function(function)),
                    value: object,
                };
                self.arguments_.truncate(base);
                self.end_call(throws);
                return Ok(copied);
            }
            selected = crate::compat::cpp_try!(self.member_callee(
                function,
                object,
                facts.flags() & kVirtualCall != 0,
                &mut signature,
            ));
            // A block prototype can supply the call boundary for an
            // unprototyped linked C symbol.
            if let Some(denotes) = function.denotes.get()
                && denotes.base.r#type.get().must().c_unprototyped()
                && self.lowering_.analyzer().c_source()
            {
                let nothrow = self.lowering_.function_nothrow(function)?;
                signature = self
                    .lowering_
                    .call_signature(function.base.r#type.get().must(), nothrow)?;
            }
            result = crate::compat::cpp_try!(self.result_type_function(function));
            if facts.flags() & kVirtualCall != 0
                && let Some(call_cls) = self.call_object_class_.get()
                && VirtualBaseCount(call_cls) != 0
                && !self.lowering_.host_objects()
            {
                crate::compat::cpp_try!(self.lowering_.class_table(Some(call_cls)));
            }
        }
        let _ = returned;
        self.finish_expression_call(
            (facts, location),
            destination,
            base,
            throws,
            (selected, result),
            signature,
        )
    }

    fn member_closure(
        &self,
        function: &'u FunctionEntity,
    ) -> Option<&'u super::super::function_records_h::ClosureFacts> {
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
            .unqualified_type()
            .class_entity()
            .and_then(|cls| {
                self.lowering_
                    .unit_graph()
                    .closure_facts_ref(ptr::from_ref(cls))
            })
    }
}
