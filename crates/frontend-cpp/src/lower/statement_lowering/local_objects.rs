use super::*;
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn condition_variable(
        &self,
        declaration: &'u ConditionDeclaration,
        to_bool: bool,
        region: &mut bool,
    ) -> Result<RValue, EmissionFailure> {
        let init = LocalInit {
            declarator: declaration.declarator.get(),
            initializer: declaration.initializer.get(),
            declared: declaration.declared.get(),
            source: None,
        };
        crate::compat::cpp_try!(self.local_variable(init, false));
        let variable = declaration
            .declared
            .get()
            .must()
            .entity
            .handle()
            .must()
            .cast::<VariableEntity>();
        let variable_type = variable.get().base.r#type.get().must();
        let ty = if variable_type.is_reference() {
            variable_type.element_type().must()
        } else {
            variable_type
        };
        let conversion = declaration.conversion.get();
        if Self::conversion_function(conversion) {
            let conversion = conversion.must();
            let function = conversion.constructor.borrow().must();
            let throws = crate::compat::cpp_try!(self.call_may_throw(Some(function)))
                && !self.cleanups_.is_empty()
                && !self.full_expression_.get();
            let contexts = !self.eh_contexts_.is_empty();
            let mut dispatch = kNoId;
            if throws {
                dispatch = if contexts {
                    crate::compat::cpp_try!(self.region_landing(self.cleanups_.len()))
                } else {
                    crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindDispatch))
                };
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhTry, dispatch));
                self.full_expression_.set(true);
            }
            let location = declaration.declarator.get().must().get().location;
            let object = crate::compat::cpp_try!(self.variable_place(
                Some(variable.upcast()),
                Some(ty),
                location,
            ));
            let base = self.arguments_.len();
            let to = function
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
            let from = ty.unqualified_type().class_entity().must();
            let address = crate::compat::cpp_try!(self.address_of(&object));
            let converted = crate::compat::cpp_try!(self.to_base(
                address,
                from,
                to,
                location,
                BaseAccess::Table,
            ));
            crate::compat::cpp_try!(self.arguments_.push(converted));
            let mut signature = kNoId;
            let callee = crate::compat::cpp_try!(self.member_callee(
                function,
                converted,
                function.is_virtual.get(),
                &mut signature,
            ));
            let returned = function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must();
            let result_type = crate::compat::cpp_try!(self.result_type_function(function));
            let value = RValue {
                r#type: result_type,
                value: crate::compat::cpp_try!(self.emit_call(
                    result_type,
                    callee,
                    base,
                    signature,
                    false,
                    false,
                )),
            };
            if throws {
                self.full_expression_.set(false);
                crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
                let next = crate::compat::cpp_try!(self.new_block(BlockKind::CallUnwindEnd));
                crate::compat::cpp_try!(self.jump(next));
                if !contexts {
                    crate::compat::cpp_try!(self.place(dispatch));
                    let cleanup = self.cleanups_.last().must();
                    crate::compat::cpp_try!(self.destroy_local(&cleanup, kNoId, true));
                    if self.cleanups_.len() > 1 {
                        let entry =
                            crate::compat::cpp_try!(self.unwind_entry(self.cleanups_.len() - 1));
                        crate::compat::cpp_try!(self.jump(entry));
                    } else {
                        crate::compat::cpp_try!(self.emit_resume(false));
                    }
                }
                crate::compat::cpp_try!(self.place_chain_blocks());
                crate::compat::cpp_try!(self.place(next));
            }
            let _ = region;
            let Some(after) = conversion.after.borrow() else {
                return Ok(value);
            };
            let Some(after_result) = after.result.borrow() else {
                return Ok(value);
            };
            if after_result.unqualified_type().class_entity().is_some() {
                return Ok(value);
            }
            if to_bool && !IsVoid(after_result) && after.second == ValueConversion::None {
                return Ok(value);
            }
            return self.convert(
                &value,
                returned,
                after_result,
                ConversionContext::Operand,
                false,
            );
        }
        let place = crate::compat::cpp_try!(self.variable_place(
            Some(variable.upcast()),
            Some(ty),
            declaration.declarator.get().must().get().location,
        ));
        let value = if ty.kind == TypeKind::Array {
            RValue {
                value: crate::compat::cpp_try!(self.address_of(&place)),
                r#type: self.program_.pointer_type(),
            }
        } else {
            let storage = crate::compat::cpp_try!(self.lowering_.storage_type(ty));
            crate::compat::cpp_try!(self.load(storage, &place))
        };
        if to_bool {
            if IsFloating(ty) {
                let bits = crate::compat::cpp_try!(super::super::lowir_literals_h::float_literal(
                    value.r#type.kind(),
                    crate::compat::long_double::LongDouble::from_unsigned(0),
                ));
                let zero = crate::compat::cpp_try!(self.floating(value.r#type, &bits));
                return Ok(crate::compat::cpp_try!(self.compare(
                    super::super::lowir_types_h::ComparePredicate::Ne,
                    value.r#type,
                    &value,
                    &zero,
                )));
            }
            return Ok(value);
        }
        let Some(conversion) = conversion else {
            return Ok(value);
        };
        self.convert(
            &value,
            ty,
            conversion.result.borrow().must(),
            ConversionContext::Operand,
            false,
        )
    }
}
pub(super) fn BFloatArithmeticIn(expr: Node<'_, Expr>, depth: u32) -> bool {
    let e = WithoutParentheses(expr);
    if depth > 64 {
        return false;
    }
    let Some(ty) = e.get().facts.get().and_then(|facts| facts.r#type.get()) else {
        return false;
    };
    match e.kind {
        ExprKind::Binary => {
            let binary = e.cast::<BinaryExpr>();
            if SoftFloatOf(ty) == SoftFloat::BFloat
                && (binary.op == TokenKind::OP_PLUS
                    || binary.op == TokenKind::OP_MINUS
                    || binary.op == TokenKind::OP_STAR
                    || binary.op == TokenKind::OP_DIV)
            {
                return true;
            }
            BFloatArithmeticIn(binary.get().left.get().must(), depth.wrapping_add(1))
                || BFloatArithmeticIn(binary.get().right.get().must(), depth.wrapping_add(1))
        }
        ExprKind::Unary => {
            let unary = e.cast::<UnaryExpr>();
            (SoftFloatOf(ty) == SoftFloat::BFloat
                && (unary.op == TokenKind::OP_PLUS || unary.op == TokenKind::OP_MINUS))
                || BFloatArithmeticIn(unary.get().operand.get().must(), depth.wrapping_add(1))
        }
        ExprKind::Conditional => {
            let choice = e.cast::<ConditionalExpr>();
            BFloatArithmeticIn(choice.get().condition.get().must(), depth.wrapping_add(1))
                || choice
                    .get()
                    .then_expr
                    .get()
                    .is_some_and(|then| BFloatArithmeticIn(then, depth.wrapping_add(1)))
                || BFloatArithmeticIn(choice.get().else_expr.get().must(), depth.wrapping_add(1))
        }
        ExprKind::Cast => BFloatArithmeticIn(
            e.cast::<CastExpr>().get().operand.get().must(),
            depth.wrapping_add(1),
        ),
        _ => false,
    }
}
pub(super) fn ScalarImageArray(ty: &Type) -> bool {
    if ty.kind != TypeKind::Array {
        return false;
    }
    let mut element = ty;
    while let Some(inner) = element.array_element() {
        if element.bound == 0 || element.cv & (kVolatile | kAtomic) != 0 {
            return false;
        }
        element = inner;
    }
    if element.cv & (kVolatile | kAtomic) != 0 {
        return false;
    }
    match element.unqualified_type().kind {
        TypeKind::Fundamental => element.unqualified_type().fundamental != FundamentalType::Void,
        TypeKind::Enum | TypeKind::Pointer => true,
        _ => false,
    }
}
impl<'p, 'a, 'u> FunctionLowering<'p, 'a, 'u> {
    pub fn declaration_statement(&self, decl: Node<'u, Decl>) -> Result<(), EmissionFailure> {
        if let Some(object) = ProgramLowering::anonymous_object(decl) {
            crate::compat::cpp_try!(self.local_object_variable(object, LocalInit::empty(), false));
        }
        if decl.kind != DeclKind::Simple {
            if decl.kind == DeclKind::Function {
                return Err(crate::compat::cpp_try!(LoweringError::new(
                    decl.location,
                    c"a local function definition",
                ))
                .into());
            }
            return Ok(());
        }
        use super::super::declaration_records_h::{
            RepeatedTypeEvaluation, RuntimeTypeEvaluationPayload,
        };
        let mut repeated: Option<&'u RepeatedTypeEvaluation> = None;
        if self.lowering_.analyzer().c_source()
            && let Some(evaluation) = self
                .lowering_
                .unit_graph()
                .runtime_bounds_ref(decl.as_ptr().cast())
        {
            if let RuntimeTypeEvaluationPayload::Repeated(ref rep) = evaluation.payload {
                let rep = rep.get().must();
                repeated = Some(rep);
                self.initialize_repeated_type(rep)?;
            } else {
                self.evaluate_runtime_bounds(Some(evaluation), None, decl.location)?;
            }
        }
        let mut first = true;
        for init in decl.cast::<SimpleDecl>().get().declarators.iter() {
            if let Some(repeated) = repeated {
                self.evaluate_runtime_bounds(repeated.sequence.get(), None, decl.location)?;
                if first {
                    self.reuse_repeated_type_bounds(repeated)?;
                }
            }
            first = false;
            let mut local_init = LocalInit::from_init(init);
            if let Some(declared) = init.declared.get() {
                local_init.initializer = VariableInitializer(
                    declared.entity.handle(),
                    init.initializer.get().map(RefNode::get),
                )
                .map(RefNode::from_ref);
            }
            crate::compat::cpp_try!(self.local_variable(local_init, false));
        }
        Ok(())
    }
    pub fn unreachable_declaration(&self, decl: Node<'u, Decl>) -> Result<(), EmissionFailure> {
        if decl.kind != DeclKind::Simple {
            return Ok(());
        }
        self.unreachable_storage_.set(true);
        for init in decl.cast::<SimpleDecl>().get().declarators.iter() {
            let binding = init.declared.get();
            let mut storage_only = LocalInit::from_init(init);
            let is_static_var = binding.is_some_and(|b| {
                b.kind == BindingKind::Variable
                    && b.entity.get_as::<VariableEntity>().must().is_static.get()
            });
            if !is_static_var {
                storage_only.initializer = None;
            } else {
                storage_only.initializer = VariableInitializer(
                    binding.must().entity.handle(),
                    init.initializer.get().map(RefNode::get),
                )
                .map(RefNode::from_ref);
            }
            let bypassed_initializer = self.lowering_.zero_automatic_variables_.get()
                && binding.is_some_and(|b| {
                    b.kind == BindingKind::Variable
                        && VariableInitializer(
                            b.entity.handle(),
                            init.initializer.get().map(RefNode::get),
                        )
                        .is_some()
                });
            crate::compat::cpp_try!(self.local_variable(storage_only, bypassed_initializer));
        }
        self.unreachable_storage_.set(false);
        Ok(())
    }
    #[inline(never)]
    pub(super) fn local_variable(
        &self,
        init: LocalInit<'u>,
        bypassed_initializer: bool,
    ) -> Result<(), EmissionFailure> {
        let Some(binding) = init.declared else {
            return Ok(());
        };
        if binding.kind == BindingKind::Variable {
            let variable = binding.entity.handle().must().cast::<VariableEntity>();
            crate::compat::cpp_try!(self.local_object_variable(
                variable,
                init,
                bypassed_initializer,
            ));
            let var_ref = variable.get();
            if var_ref.c_scope_cleanup().get()
                && !self.unreachable_storage_.get()
                && !self.terminated_.get()
            {
                let index = self.local_index_.find(ptr::from_ref(var_ref).cast()) as usize;
                let local = self.locals_.at(index);
                let mut cleanup: Cleanup<'u> = crate::compat::zeroed::zeroed();
                cleanup.storage =
                    if local.address.kind == super::super::lowir_types_h::ValueKind::None {
                        Value::slot(local.slot)
                    } else {
                        local.address
                    };
                cleanup.r#type = Some(var_ref.base.r#type.get().must());
                cleanup.variable = Some(variable.upcast());
                cleanup.unwind = kNoId;
                cleanup.shared_return = kNoId;
                cleanup.conditional = kNoId;
                cleanup.scope_cleanup = true;
                crate::compat::cpp_try!(self.cleanups_.push(cleanup));
                {
                    let stored = self.cleanups_.len();
                    let mut updated = self.locals_.at(index);
                    updated.depth = stored;
                    self.locals_.set_at(index, updated);
                }
            }
        } else if binding.kind == BindingKind::TypeAlias
            && binding
                .r#type
                .get()
                .must()
                .layout_flags
                .c_variably_modified()
            && !self.unreachable_storage_.get()
        {
            let declarator = init.declarator.must().get();
            let bounds = self
                .lowering_
                .unit_graph()
                .runtime_bounds_ref(ptr::from_ref(declarator).cast());
            self.evaluate_runtime_bounds(bounds, None, declarator.location)?;
        }
        Ok(())
    }
    pub(super) fn local_object_variable(
        &self,
        variable: GraphRef<'u, VariableEntity>,
        init: LocalInit<'u>,
        bypassed_initializer: bool,
    ) -> Result<(), EmissionFailure> {
        let declaration = variable.get();
        if declaration.is_extern.get()
            || declaration.base.owner.get().must().kind
                == super::super::semantic_graph_h::ScopeKind::Namespace
        {
            return Ok(());
        }
        let location = init.declarator.map_or(0, |d| d.get().location);
        if declaration
            .base
            .r#type
            .get()
            .must()
            .layout_flags
            .c_variably_modified()
        {
            let decl_ptr = init
                .declarator
                .map_or(ptr::null(), |d| ptr::from_ref(d.get()));
            let bounds = self
                .lowering_
                .unit_graph()
                .runtime_bounds_ref(decl_ptr.cast());
            if declaration.base.r#type.get().must().runtime_array() {
                if !self.unreachable_storage_.get() {
                    self.local_runtime_array(
                        variable,
                        bounds,
                        init.initializer.is_some()
                            || (self.lowering_.zero_automatic_variables_.get()
                                && self.auto_init_eligible(declaration)),
                        location,
                    )?;
                }
                return Ok(());
            }
            if !self.unreachable_storage_.get() {
                self.evaluate_runtime_bounds(bounds, None, location)?;
            }
        }
        if declaration.is_static.get() || declaration.is_thread_local().get() {
            crate::compat::cpp_try!(self.local_static_variable(
                variable,
                init.source,
                init.initializer,
                location,
            ));
            return Ok(());
        }
        self.create_automatic_object(variable, declaration, init, location, bypassed_initializer)
    }

    fn create_automatic_object(
        &self,
        variable: GraphRef<'u, VariableEntity>,
        declaration: &'u VariableEntity,
        init: LocalInit<'u>,
        location: u32,
        bypassed_initializer: bool,
    ) -> Result<(), EmissionFailure> {
        let ty = declaration.base.r#type.get().must();
        let mut local = Local {
            slot: 0,
            reference: ty.is_reference(),
            captured: false,
            address: Value::none(),
            depth: 0,
        };
        let mut slot_type = if local.reference {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.lowering_.storage_type(ty))
        };
        let requested = u64::from(declaration.alignment_request.get());
        if requested != 0
            && !local.reference
            && requested > crate::compat::cpp_try!(self.lowering_.alignment_of(ty, location))
        {
            let mut log2 = 0;
            while (1u64 << log2) < requested {
                log2 += 1;
            }
            let size = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
            slot_type = IrType::object(
                size.wrapping_add(requested).wrapping_sub(1) / requested * requested,
                log2,
            );
        }
        if self.lowering_.object_mode()
            && ty.kind == TypeKind::Array
            && slot_type.bytes() >= 16
            && slot_type.align_log2() < 4
        {
            slot_type.set_align_log2(4);
        }
        let ident = declaration.base.name.borrow();
        let mut place: Place = crate::compat::zeroed::zeroed();
        if self
            .returned_local_
            .get()
            .is_some_and(|ret| ptr::eq(ret.get(), &declaration.base))
        {
            local.slot = kNoId;
            local.address = self.result_destination_.get();
            place.storage = self.result_destination_.get();
        } else {
            local.slot = if let Some(ident) = ident {
                let bytes = ident.spelling_cstr().to_bytes();
                let name = crate::compat::cpp_try!(self.lowering_.intern_bytes(bytes));
                crate::compat::cpp_try!(self.new_slot(name, slot_type))
            } else {
                crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::AnonymousUnionStorage, slot_type)
                )
            };
            place.storage = Value::slot(local.slot);
        }
        if self.debug_ {
            let debug_scope = self.debug_scope_.get();
            crate::compat::cpp_try!(self.lowering_.demand_source_debug(|debug, lowering| {
                debug.local(
                    lowering,
                    self.debug_function_,
                    local.slot,
                    declaration,
                    location,
                    debug_scope,
                )
            }));
        }
        crate::compat::cpp_try!(
            self.local_index_
                .set(ptr::from_ref(declaration).cast(), self.locals_.len() as u32)
        );
        crate::compat::cpp_try!(self.locals_.push(local));
        Self::qualify(&mut place, ty);
        if self.lowering_.zero_automatic_variables_.get() {
            crate::compat::cpp_try!(self.initialize_automatic(
                declaration,
                place.storage,
                init.initializer.is_some() || bypassed_initializer,
                location,
            ));
        }
        let index = self.locals_.len() as u32 - 1;
        if !local.reference && Self::object_class(ty).is_some() {
            if !self.unreachable_storage_.get() {
                crate::compat::cpp_try!(self.local_object(
                    variable,
                    &place,
                    init.initializer,
                    location,
                    None,
                    None,
                ));
            }
            {
                let stored = self.cleanups_.len();
                let mut updated = self.locals_.at(index as usize);
                updated.depth = stored;
                self.locals_.set_at(index as usize, updated);
            }
            return Ok(());
        }
        let Some(written) = init.initializer else {
            return Ok(());
        };
        let written_ref = written.get();
        let first = self.cleanups_.len();
        let single = if written_ref.kind == InitializerKind::Parenthesized {
            if written_ref.arguments.len() == 1 {
                written_ref.arguments.get(0).must().get()
            } else {
                None
            }
        } else {
            written_ref.expression.get()
        };
        let inner = single.map(WithoutParentheses);
        let mut element = ty;
        while let Some(next) = element.array_element() {
            element = next;
        }
        if (declaration.is_constexpr.get() || ScalarImageArray(ty))
            && ty.kind == TypeKind::Array
            && element.cv & (kVolatile | kAtomic) == 0
            && let Some(inner) = inner
            && (inner.kind == ExprKind::BracedInit
                || (inner.kind == ExprKind::Literal
                    && inner.get().facts.get().must().r#type.get().must().kind == TypeKind::Array))
            && !self.unreachable_storage_.get()
        {
            let image =
                crate::compat::cpp_try!(self.lowering_.constexpr_image(declaration, written));
            if image.zero || image.symbol != kNoId {
                crate::compat::cpp_try!(Self::imaged_discard_slots(inner, 0, &|ty| {
                    let storage = self.lowering_.storage_type(ty)?;
                    self.generated_slot(SlotKind::Discard, storage)?;
                    Ok(())
                }));
                if image.zero {
                    let alignment =
                        crate::compat::cpp_try!(self.lowering_.alignment_of(ty, location));
                    let size = crate::compat::cpp_try!(self.lowering_.size_of(ty, location));
                    let address = crate::compat::cpp_try!(self.address_of(&place));
                    crate::compat::cpp_try!(self.zero_bytes(address, size, alignment));
                } else {
                    let address = crate::compat::cpp_try!(self.address_of(&place));
                    crate::compat::cpp_try!(self.copy_object(
                        Some(ty),
                        Value::symbol(image.symbol),
                        address,
                        location,
                    ));
                }
                return Ok(());
            }
        }
        let storable = !local.reference
            && !self.unreachable_storage_.get()
            && ty.kind != TypeKind::Array
            && single.is_some();
        let mut evaluated = if storable
            && (declaration.is_constexpr.get()
                || declaration.constant.get() == ConstantState::Value)
        {
            crate::compat::cpp_try!(
                self.lowering_
                    .evaluated_value(declaration)
                    .map_err(SymbolFailure::from)
            )
        } else {
            None
        };
        if evaluated.is_none()
            && storable
            && ty.cv & (kConst | kVolatile) == kConst
            && Self::object_class(ty).is_none()
            && BFloatArithmeticIn(single.must(), 0)
        {
            evaluated = crate::compat::cpp_try!(
                self.lowering_
                    .initialization_value(declaration, Some(written))
                    .map_err(SymbolFailure::from)
            );
        }
        let mut constant: RValue = crate::compat::zeroed::zeroed();
        if let Some(evaluated) = evaluated
            && crate::compat::cpp_try!(self.constant_rvalue(
                &evaluated.to_draft(),
                ty,
                &mut constant,
                location,
            ))
        {
            crate::compat::cpp_try!(self.store_initializer(slot_type, &constant, &place));
            return Ok(());
        }
        let region = crate::compat::cpp_try!(self.begin_full_expression(single, false, false));
        let saved = self.full_root(single);
        crate::compat::cpp_try!(self.local_initializer(
            ty,
            &local,
            &place,
            written,
            location,
            variable.upcast(),
        ));
        self.choice_root_.set(saved);
        crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        crate::compat::cpp_try!(self.end_full_expression(region));
        {
            let stored = self.cleanups_.len();
            let mut updated = self.locals_.at(index as usize);
            updated.depth = stored;
            self.locals_.set_at(index as usize, updated);
        }
        Ok(())
    }

    pub fn local_initializer(
        &self,
        ty: &'u Type,
        local: &Local,
        place: &Place,
        written: RefNode<'u, Initializer>,
        location: u32,
        variable: GraphRef<'u, Entity>,
    ) -> Result<(), EmissionFailure> {
        let slot_type = if local.reference {
            self.program_.pointer_type()
        } else {
            crate::compat::cpp_try!(self.lowering_.storage_type(ty))
        };
        if local.reference {
            let initializer = written.get();
            let mut single = if initializer.kind == InitializerKind::Parenthesized {
                initializer.arguments.get(0).must().get().must()
            } else {
                initializer.expression.get().must()
            };
            single = Self::reference_initializer(single);
            let saved = self.passing_empty_.get();
            let binding = WithoutParentheses(single)
                .get()
                .facts
                .get()
                .must()
                .conversion
                .borrow();
            self.passing_empty_
                .set(binding.is_none_or(|b| b.second != ValueConversion::DerivedToBase));
            let address = crate::compat::cpp_try!(self.bind_extended(single, ty, Some(variable)));
            self.passing_empty_.set(saved);
            crate::compat::cpp_try!(self.store(
                slot_type,
                &RValue {
                    value: address,
                    r#type: slot_type,
                },
                place,
            ));
            return Ok(());
        }
        self.initialize_storage(ty, place, written, location)
    }
    #[inline(never)]
    pub fn returned_local(
        &self,
        stmt: Node<'u, Stmt>,
        local: &mut Option<GraphRef<'u, Entity>>,
        single: &mut bool,
    ) -> Result<(), EmissionFailure> {
        crate::compat::cpp_try!(self.check_stack(stmt.location));
        match stmt.kind {
            StmtKind::Compound => {
                for item in stmt.cast::<CompoundStmt>().get().items.iter() {
                    crate::compat::cpp_try!(self.returned_local(item, local, single));
                }
                Ok(())
            }
            StmtKind::Ambiguous => self.returned_local(
                AmbiguousStmt::reading(stmt.cast::<AmbiguousStmt>()),
                local,
                single,
            ),
            StmtKind::Return => {
                let value = stmt.cast::<ValueStmt>().get().value.get();
                let named = if let Some(expr) = value.map(WithoutParentheses)
                    && expr.kind == ExprKind::Id
                    && let Some(facts) = expr.get().facts.get()
                {
                    facts.entity.handle()
                } else {
                    None
                };
                let variable = named.and_then(|entity| entity.downcast::<VariableEntity>());
                let candidate = variable.is_some_and(|var| {
                    let variable = var.get();
                    if variable.base.owner.is_null()
                        || variable.is_structured_binding()
                        || variable.base.owner.get().must().kind
                            != super::super::semantic_graph_h::ScopeKind::Block
                        || variable.is_static.get()
                        || variable.is_extern.get()
                        || variable.is_thread_local().get()
                    {
                        return false;
                    }
                    let ty = variable.base.r#type.get().must();
                    !ty.is_reference()
                        && ty.cv & (kVolatile | kAtomic) == 0
                        && ptr::eq(
                            ty.unqualified_type(),
                            self.function()
                                .must()
                                .base
                                .r#type
                                .get()
                                .must()
                                .canonical_type()
                                .element_type()
                                .must()
                                .unqualified_type(),
                        )
                });
                let mut own = false;
                let mut scope = if candidate {
                    variable.must().get().base.owner.get()
                } else {
                    None
                };
                let function_scope = self.function().must().scope.get();
                while let Some(current) = scope {
                    if own {
                        break;
                    }
                    own = function_scope.is_some_and(|fs| ptr::eq(current, fs));
                    scope = current.parent.get();
                }
                let returned_entity = variable.map(GraphRef::upcast);
                if !own
                    || (local.is_some()
                        && returned_entity.is_none_or(|v| !ptr::eq(v.get(), local.must().get())))
                {
                    *single = false;
                }
                *local = returned_entity;
                Ok(())
            }
            StmtKind::If => {
                let branch = stmt.cast::<IfStmt>();
                if !LiveThen(branch.get()).is_null() {
                    crate::compat::cpp_try!(self.returned_local(
                        branch.get().then_branch.get().must(),
                        local,
                        single,
                    ));
                }
                if !LiveElse(branch.get()).is_null() {
                    crate::compat::cpp_try!(self.returned_local(
                        branch.get().else_branch.get().must(),
                        local,
                        single,
                    ));
                }
                Ok(())
            }
            StmtKind::While | StmtKind::Switch => self.returned_local(
                stmt.cast::<ConditionalLoopStmt>().get().body.get().must(),
                local,
                single,
            ),
            StmtKind::Do => {
                self.returned_local(stmt.cast::<DoStmt>().get().body.get().must(), local, single)
            }
            StmtKind::For => self.returned_local(
                stmt.cast::<ForStmt>().get().body.get().must(),
                local,
                single,
            ),
            StmtKind::RangeFor => self.returned_local(
                stmt.cast::<RangeForStmt>().get().body.get().must(),
                local,
                single,
            ),
            StmtKind::Case => self.returned_local(
                stmt.cast::<CaseStmt>().get().body.get().must(),
                local,
                single,
            ),
            StmtKind::Default | StmtKind::Labeled => self.returned_local(
                stmt.cast::<LabeledStmt>().get().body.get().must(),
                local,
                single,
            ),
            _ => Ok(()),
        }
    }
    pub fn class_return(
        &self,
        stmt: Node<'u, ValueStmt>,
        result: &'u Type,
    ) -> Result<(), EmissionFailure> {
        let mut inst =
            super::super::lowir_builder_cpp::make_instruction(Opcode::Return, self.result_type_);
        let shared = self.result_destination_.get().kind
            == super::super::lowir_types_h::ValueKind::None
            && crate::compat::cpp_try!(self.shared_return(false));
        let first = self.cleanups_.len();
        self.hidden_context_.set(true);
        self.result_root_
            .set(result.unqualified_type().class_entity());
        let stmt_value = stmt.get().value.get().must();
        let region =
            crate::compat::cpp_try!(self.begin_full_expression(Some(stmt_value), false, false));
        self.result_root_.set(None);
        let temporaries = self.temporaries_made_.get();
        let value = WithoutParentheses(stmt_value);
        let mut throwing_local = false;
        let mut i = self.region_floor();
        while i < self.cleanups_.len()
            && self.result_destination_.get().kind != super::super::lowir_types_h::ValueKind::None
        {
            throwing_local = throwing_local
                || crate::compat::cpp_try!(
                    self.destructor_may_throw(self.cleanups_.at(i).object_type())
                );
            i += 1;
        }
        let mut at_construction = value.kind == ExprKind::Id;
        if value.kind == ExprKind::FunctionalCast
            && value.cast::<FunctionalCastExpr>().braced.is_null()
        {
            at_construction = true;
            let cast = value.cast::<FunctionalCastExpr>();
            for i in 0..cast.arguments.len() {
                at_construction = at_construction
                    && !crate::compat::cpp_try!(self.creates_temporaries(
                        cast.get().arguments.get(i).must().get(),
                        None,
                        false,
                        None,
                    ));
            }
        }
        let saved_here = self.result_here_.get();
        self.result_here_
            .set(region && throwing_local && at_construction);
        let e = WithoutParentheses(stmt_value);
        let conversion = e.get().facts.get().must().conversion.borrow();
        let saved_empty = self.passing_empty_.get();
        let returned = result.unqualified_type().class_entity().must();
        {
            let stored = returned.bases.is_null()
                && e.kind == ExprKind::FunctionalCast
                && e.cast::<FunctionalCastExpr>().arguments.is_empty()
                && e.cast::<FunctionalCastExpr>().braced.is_null();
            self.passing_empty_.set(stored);
        }
        let mut made: Cleanup<'u> = crate::compat::zeroed::zeroed();
        made.r#type = Some(result);
        if self.result_destination_.get().kind != super::super::lowir_types_h::ValueKind::None {
            if self.returned_local_.get().is_none()
                || e.kind != ExprKind::Id
                || e.get()
                    .facts
                    .get()
                    .must()
                    .entity
                    .get()
                    .is_none_or(|ent| !ptr::eq(ent, self.returned_local_.get().must().get()))
            {
                made.storage = self.result_destination_.get();
                crate::compat::cpp_try!(self.initialize_result(
                    stmt_value,
                    conversion,
                    returned,
                    self.result_destination_.get(),
                    stmt.base_.location,
                ));
            }
        } else {
            if self.return_slot_.get() == kNoId {
                let stored = crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::Retobj, self.result_type_)
                );
                self.return_slot_.set(stored);
            }
            inst.ops[0] = Value::slot(self.return_slot_.get());
            let mut place: Place = crate::compat::zeroed::zeroed();
            place.storage = inst.ops[0];
            made.storage = inst.ops[0];
            let address = crate::compat::cpp_try!(self.address_of(&place));
            crate::compat::cpp_try!(self.initialize_result(
                stmt_value,
                conversion,
                returned,
                address,
                stmt.base_.location,
            ));
        }
        self.passing_empty_.set(saved_empty);
        crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        let saved_defer = self.defer_landings_.get();
        self.defer_landings_.set(
            throwing_local
                && self.temporaries_made_.get() == temporaries
                && value.kind != ExprKind::Conditional
                && value.kind != ExprKind::Call,
        );
        crate::compat::cpp_try!(self.end_full_expression(region));
        self.defer_landings_.set(saved_defer);
        self.result_here_.set(saved_here);
        let saved_returning = self.returning_result_.get();
        if made.storage.kind != super::super::lowir_types_h::ValueKind::None
            && Self::needs_destruction(result)
        {
            self.returned_result_.set(made);
            self.returning_result_.set(true);
        }
        if shared {
            let entry = crate::compat::cpp_try!(self.return_entry());
            crate::compat::cpp_try!(self.jump(entry));
            crate::compat::cpp_try!(self.place_chain_blocks());
        } else {
            crate::compat::cpp_try!(self.return_from_body(&inst));
            if self.terminated_.get() && !self.chain_blocks_.is_empty() && !saved_defer {
                let mut lexical = Vec::new();
                self.lexical_pending_.swap(&mut lexical);
                crate::compat::cpp_try!(self.place_chain_blocks());
                crate::compat::cpp_try!(self.lexical_pending_.insert_copy(&lexical));
                self.lexical_pending_.rotate_right_tail(0, lexical.len());
            }
        }
        self.returning_result_.set(saved_returning);
        Ok(())
    }
    #[inline(never)]
    pub fn initialize_result(
        &self,
        expr: Node<'u, Expr>,
        conversion: Option<&'u Conversion>,
        target: &'u ClassEntity,
        object: Value,
        location: u32,
    ) -> Result<(), EmissionFailure> {
        let e = WithoutParentheses(expr);
        if e.kind != ExprKind::Conditional
            || (e.get().facts.get().must().category() == ValueCategory::PRValue
                && !e
                    .get()
                    .facts
                    .get()
                    .must()
                    .r#type
                    .get()
                    .must()
                    .unqualified_type()
                    .class_entity()
                    .is_some_and(|cls| ptr::eq(cls, target)))
        {
            crate::compat::cpp_try!(self.initialize_from(expr, conversion, object, location));
            return Ok(());
        }
        let choice = e.cast::<ConditionalExpr>();
        let glvalue = e.get().facts.get().must().category() != ValueCategory::PRValue;
        let operands = [
            choice.get().then_expr.get().must(),
            choice.get().else_expr.get().must(),
        ];
        let blocks = [
            crate::compat::cpp_try!(self.new_block(BlockKind::CondobjThen)),
            crate::compat::cpp_try!(self.new_block(BlockKind::CondobjElse)),
        ];
        let end = crate::compat::cpp_try!(self.new_block(BlockKind::CondobjEnd));
        let condition = crate::compat::cpp_try!(self.truth(choice.get().condition.get().must()));
        crate::compat::cpp_try!(self.branch(&condition, blocks[0], blocks[1]));
        for i in 0..2 {
            crate::compat::cpp_try!(self.place(blocks[i]));
            let first = self.cleanups_.len();
            let own = WithoutParentheses(operands[i])
                .get()
                .facts
                .get()
                .must()
                .conversion
                .borrow();
            if WithoutParentheses(operands[i]).kind == ExprKind::Throw {
                crate::compat::cpp_try!(self.discard(operands[i]));
            } else if glvalue
                && let Some(conv) = conversion
                && let Some(ctor) = conv.constructor.borrow()
                && ctor.constructor.get()
            {
                crate::compat::cpp_try!(self.call_constructor(
                    ctor,
                    object,
                    operands[i],
                    conv.argument.borrow(),
                    location,
                    false,
                ));
            } else {
                crate::compat::cpp_try!(self.initialize_result(
                    operands[i],
                    if glvalue { conversion } else { own },
                    target,
                    object,
                    location,
                ));
            }
            if !self.tracked_.get().active {
                crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            }
            crate::compat::cpp_try!(self.jump(end));
        }
        crate::compat::cpp_try!(self.place(end));
        Ok(())
    }
    pub fn return_statement(&self, stmt: Node<'u, ValueStmt>) -> Result<(), EmissionFailure> {
        let saved = self.full_root(stmt.get().value.get());
        crate::compat::cpp_try!(self.returned_value(stmt));
        self.choice_root_.set(saved);
        Ok(())
    }
    pub fn returned_value(&self, stmt: Node<'u, ValueStmt>) -> Result<(), EmissionFailure> {
        let result = self.function().map(|function| {
            function
                .base
                .r#type
                .get()
                .must()
                .canonical_type()
                .element_type()
                .must()
        });
        let stmt_value = stmt.get().value.get();
        if stmt_value.is_some()
            && let Some(result) = result
            && !result.is_reference()
            && result.unqualified_type().kind == TypeKind::Class
        {
            crate::compat::cpp_try!(self.class_return(stmt, result));
            return Ok(());
        }
        let mut inst =
            super::super::lowir_builder_cpp::make_instruction(Opcode::Return, self.result_type_);
        let shared = crate::compat::cpp_try!(self.shared_return(true));
        let first = self.cleanups_.len();
        self.hidden_context_.set(stmt_value.is_some());
        let region = stmt_value.is_some()
            && crate::compat::cpp_try!(self.begin_full_expression(stmt_value, false, false));
        if stmt_value.is_none() || self.result_type_.is_void() {
            if let Some(value) = stmt_value {
                crate::compat::cpp_try!(self.discard(value));
            }
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
            if shared {
                let entry = crate::compat::cpp_try!(self.return_entry());
                crate::compat::cpp_try!(self.jump(entry));
                crate::compat::cpp_try!(self.place_chain_blocks());
                return Ok(());
            }
            crate::compat::cpp_try!(self.return_from_body(&inst));
            return Ok(());
        }
        let stmt_value = stmt_value.must();
        let result = result.must();
        if result.is_reference() {
            inst.ops[0] = crate::compat::cpp_try!(self.bind_reference(
                stmt_value,
                result,
                ConversionContext::Return,
                false,
            ));
        } else if stmt_value.kind == ExprKind::BracedInit
            && LaneList(result, Some(stmt_value.cast::<BracedInitList>()))
        {
            inst.ops[0] = crate::compat::cpp_try!(
                self.vector_list(result, stmt_value.cast::<BracedInitList>())
            )
            .value;
        } else if stmt_value.kind == ExprKind::BracedInit {
            let list = stmt_value.cast::<BracedInitList>();
            inst.ops[0] = if list.elements.is_empty() {
                crate::compat::cpp_try!(self.zero_value(result)).value
            } else {
                let operand = crate::compat::cpp_try!(self.operand(
                    list.get().elements.get(0).must().get().must(),
                    ConversionContext::Return,
                ));
                crate::compat::cpp_try!(self.fit(&operand, result)).value
            };
        } else {
            let operand =
                crate::compat::cpp_try!(self.operand(stmt_value, ConversionContext::Return));
            inst.ops[0] = crate::compat::cpp_try!(self.fit(&operand, result)).value;
        }
        if shared {
            if self.return_slot_.get() == kNoId {
                let stored = crate::compat::cpp_try!(
                    self.generated_slot(SlotKind::CleanupReturn, self.result_type_)
                );
                self.return_slot_.set(stored);
            }
            let mut slot: Place = crate::compat::zeroed::zeroed();
            slot.storage = Value::slot(self.return_slot_.get());
            let value = RValue {
                value: inst.ops[0],
                r#type: self.result_type_,
            };
            crate::compat::cpp_try!(self.store(self.result_type_, &value, &slot));
            crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
            crate::compat::cpp_try!(self.end_full_expression(region));
            let entry = crate::compat::cpp_try!(self.return_entry());
            crate::compat::cpp_try!(self.jump(entry));
            crate::compat::cpp_try!(self.place_chain_blocks());
            return Ok(());
        }
        crate::compat::cpp_try!(self.destroy_temporaries(first, true, None));
        crate::compat::cpp_try!(self.end_full_expression(region));
        self.return_from_body(&inst)
    }
    pub fn return_from_body(&self, inst: &Instruction) -> Result<(), EmissionFailure> {
        let contexts = if self.destructor_region_.get() && self.function_try_block() {
            1
        } else {
            0
        };
        crate::compat::cpp_try!(self.destroy_cleanups(0, true, contexts));
        if self.destructor_region_.get() {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
            if self.destructor_epilogue_.get() == kNoId {
                let stored =
                    crate::compat::cpp_try!(self.new_block(BlockKind::DestructorReturnEpilogue));
                self.destructor_epilogue_.set(stored);
            }
            crate::compat::cpp_try!(self.jump(self.destructor_epilogue_.get()));
            return Ok(());
        }
        if self.constructor_region_.get() {
            crate::compat::cpp_try!(self.emit_marker(Opcode::EhEnd, kNoId));
        }
        crate::compat::cpp_try!(self.terminate(inst));
        Ok(())
    }
}
